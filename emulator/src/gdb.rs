//! Speicherzugriff über den GDB-Anschluss des Emulators: für das Bild, die
//! Pin-Zuordnung und die Baudraten. Der Chip steht dabei, es vergeht keine
//! Emulationszeit.

use crate::Erg;
use std::io::{Read, Write};
use std::net::TcpStream;

/// Eine Sitzung: Der Chip hält beim Verbinden und läuft beim Fallenlassen
/// weiter.
pub struct Sitzung {
    s: TcpStream,
    puffer: Vec<u8>,
    /// Schon geholte Blöcke. Der Chip steht, also bleiben sie gültig.
    bloecke: Vec<(u32, Vec<u8>)>,
}

impl Sitzung {
    pub fn neu(port: u16) -> Erg<Self> {
        let s = TcpStream::connect(("127.0.0.1", port)).map_err(|e| format!("GDB-Anschluss: {e}"))?;
        s.set_nodelay(true).ok();
        s.set_read_timeout(Some(std::time::Duration::from_secs(10))).ok();
        let mut g = Sitzung { s, puffer: Vec::new(), bloecke: Vec::new() };
        g.frage("?")?;
        Ok(g)
    }

    fn sende(&mut self, p: &str) -> Erg<()> {
        let summe = p.bytes().fold(0u8, |a, b| a.wrapping_add(b));
        self.s.write_all(format!("${p}#{summe:02x}").as_bytes()).map_err(|e| format!("GDB: {e}"))
    }

    /// Eine ganze Sitzung in einem Rutsch: Der Emulator sieht nur alle 10 ms
    /// nach, ob etwas ankam.
    pub fn auf_einmal(port: u16, was: &[(u32, usize)]) -> Erg<Vec<Vec<u8>>> {
        let s = TcpStream::connect(("127.0.0.1", port)).map_err(|e| format!("GDB-Anschluss: {e}"))?;
        s.set_nodelay(true).ok();
        s.set_read_timeout(Some(std::time::Duration::from_secs(10))).ok();
        let mut g = Sitzung { s, puffer: Vec::new(), bloecke: Vec::new() };
        let mut alles = String::new();
        for p in std::iter::once("?".to_string()).chain(was.iter().map(|(a, n)| format!("m{a:x},{n:x}"))) {
            alles += &format!("${p}#{:02x}", p.bytes().fold(0u8, |a, b| a.wrapping_add(b)));
        }
        g.s.write_all(alles.as_bytes()).map_err(|e| format!("GDB: {e}"))?;
        g.antwort()?;
        was.iter().map(|(a, n)| aus_hex(&g.antwort()?).filter(|b| b.len() == *n).ok_or(format!("Adresse {a:#x} ist nicht lesbar"))).collect()
    }

    fn frage(&mut self, p: &str) -> Erg<Vec<u8>> {
        self.sende(p)?;
        self.antwort()
    }

    fn antwort(&mut self) -> Erg<Vec<u8>> {
        // Ab hier noch nicht nach dem Ende gesucht: Antworten sind bis 1 MB groß.
        let mut ab = 0;
        let mut b = vec![0; 1 << 18];
        loop {
            if let Some(n) = self.puffer[ab..].iter().position(|&c| c == b'#').map(|n| n + ab) {
                if self.puffer.len() >= n + 3 {
                    let a = self.puffer[..n].iter().position(|&c| c == b'$').ok_or("GDB: unlesbare Antwort")?;
                    let antwort = self.puffer[a + 1..n].to_vec();
                    self.puffer.drain(..n + 3);
                    self.s.write_all(b"+").ok();
                    return Ok(antwort);
                }
                ab = n;
            } else {
                ab = self.puffer.len();
            }
            let n = self.s.read(&mut b).map_err(|e| format!("GDB: {e}"))?;
            if n == 0 {
                return Err("GDB: Emulator hat aufgelegt".into());
            }
            self.puffer.extend(&b[..n]);
        }
    }

    /// Holt einen Block auf einmal: Jede Anfrage kostet rund 10 ms, egal wie
    /// groß sie ist. Geht es nicht, liest `lies` eben einzeln.
    pub fn vorab(&mut self, adr: u32, len: usize) {
        if let Ok(b) = self.lies(adr, len) {
            self.bloecke.push((adr, b));
        }
    }

    pub fn lies(&mut self, adr: u32, len: usize) -> Erg<Vec<u8>> {
        for (a, b) in &self.bloecke {
            if let Some(t) = adr.checked_sub(*a).and_then(|o| b.get(o as usize..o as usize + len)) {
                return Ok(t.to_vec());
            }
        }
        let mut aus = Vec::with_capacity(len);
        while aus.len() < len {
            let n = (len - aus.len()).min(0x8_0000);
            let a = self.frage(&format!("m{:x},{n:x}", adr as usize + aus.len()))?;
            match aus_hex(&a) {
                Some(t) if t.len() == n => aus.extend(t),
                _ => return Err(format!("Adresse {adr:#x} ist nicht lesbar")),
            }
        }
        Ok(aus)
    }

    pub fn wort(&mut self, adr: u32) -> Erg<u32> {
        let b = self.lies(adr, 4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn schreibe(&mut self, adr: u32, wert: u32) -> Erg<()> {
        self.bloecke.clear();
        let hex: String = wert.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect();
        match self.frage(&format!("M{adr:x},4:{hex}"))?.as_slice() {
            b"OK" => Ok(()),
            _ => Err(format!("Adresse {adr:#x} ist nicht beschreibbar")),
        }
    }
}

fn aus_hex(a: &[u8]) -> Option<Vec<u8>> {
    let hex = |c: u8| match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0xFF,
    };
    let mut gut = a.len() % 2 == 0;
    let b = a.chunks_exact(2).map(|c| { let (h, l) = (hex(c[0]), hex(c[1])); gut &= (h | l) < 16; h << 4 | l }).collect();
    gut.then_some(b)
}

impl Drop for Sitzung {
    fn drop(&mut self) {
        // Auf die Quittung warten: erst dann läuft der Chip wirklich weiter.
        let _ = self.frage("D");
    }
}
