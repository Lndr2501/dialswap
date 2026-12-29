//! DS18B20 am 1-Wire-Bus, Slot für Slot nach Datenblatt.
//!
//! Der Fühler läuft hier im Steuerprogramm und nicht als .wasm im Emulator:
//! Er muss binnen 2 µs auf eine Flanke antworten, ein .wasm-Teil kommt erst
//! nach 3 µs zu Wort. Das Steuerprogramm hält die Uhr und geht in den
//! Lese-Slots in 1-µs-Schritten vor (siehe `einwire.rs`).

const RESET_MIN_NS: u64 = 480_000;
/// Nach dem Loslassen wartet der Fühler 15–60 µs und zieht dann 60–240 µs.
const PRAESENZ_WARTEN_NS: u64 = 30_000;
const PRAESENZ_NS: u32 = 120_000;
/// Der Fühler tastet Schreib-Slots 15–60 µs nach der Flanke ab.
const ABTASTEN_NS: u64 = 30_000;
const HALTEN_NS: u32 = 30_000;
/// Nach dem Einschalten steht 85 °C im Speicher, bis gemessen wurde.
const EINSCHALTWERT: i16 = 85 * 16;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// Wartet auf einen Reset-Puls.
    Ruhe,
    RomBefehl,
    /// 64 Bit Adresse vergleichen.
    Vergleichen(u32),
    /// Adresssuche: Bitnummer und Schritt (0 = Bit, 1 = Gegenbit, 2 = Wahl).
    Suchen(u32, u8),
    Funktion,
    /// Bytes TH, TL, Konfiguration entgegennehmen.
    Schreiben(usize),
    /// `sende` ausgeben.
    Senden(u32),
    /// Wandelt: 0 solange beschäftigt, danach 1.
    Beschaeftigt,
}

#[derive(Clone)]
pub struct Ds18b20 {
    rom: [u8; 8],
    gesteckt: bool,
    temperatur: f64,
    /// Rohwert der letzten Messung, 1/16 °C.
    roh: i16,
    th: u8,
    tl: u8,
    konfig: u8,
    eeprom: [u8; 3],
    phase: Phase,
    eingang: u8,
    bits: u32,
    sende: Vec<u8>,
    leitung: bool,
    tief_seit: Option<u64>,
    /// Dieser Slot ist ein Lese-Slot: die Dauer des Tiefs sagt dann nichts.
    las: bool,
    fertig_um: Option<u64>,
    letzte: u64,
    messungen: u64,
    zu_frueh: u64,
    kurzschluss: bool,
}

impl Default for Ds18b20 {
    fn default() -> Self {
        Self {
            rom: rom(1),
            gesteckt: true,
            temperatur: 20.0,
            roh: EINSCHALTWERT,
            th: 0x4B,
            tl: 0x46,
            konfig: 0x7F,
            eeprom: [0x4B, 0x46, 0x7F],
            phase: Phase::Ruhe,
            eingang: 0,
            bits: 0,
            sende: Vec::new(),
            leitung: true,
            tief_seit: None,
            las: false,
            fertig_um: None,
            letzte: 0,
            messungen: 0,
            zu_frueh: 0,
            kurzschluss: false,
        }
    }
}

fn crc8(daten: &[u8]) -> u8 {
    daten.iter().fold(0, |crc, &b| {
        (0..8).fold(crc ^ b, |c, _| if c & 1 == 1 { c >> 1 ^ 0x8C } else { c >> 1 })
    })
}

/// Familie 0x28, eine frei gewählte Seriennummer, Prüfsumme.
fn rom(nummer: u32) -> [u8; 8] {
    let n = nummer.to_le_bytes();
    let mut r = [0x28, n[0], n[1], 0xE1, 0x24, 0x12, 0x00, 0];
    r[7] = crc8(&r[..7]);
    r
}

fn bit(bytes: &[u8], i: u32) -> bool {
    // Hinter dem letzten Byte liest der Master Einsen: niemand zieht.
    bytes.get(i as usize / 8).is_none_or(|b| b >> (i % 8) & 1 == 1)
}

impl Ds18b20 {
    fn aufloesung(&self) -> u32 {
        9 + (self.konfig >> 5 & 3) as u32
    }

    fn speicher(&self) -> Vec<u8> {
        let t = self.roh.to_le_bytes();
        let mut s = vec![t[0], t[1], self.th, self.tl, self.konfig, 0xFF, 0x0C, 0x10];
        s.push(crc8(&s));
        s
    }

    fn uhr(&mut self, jetzt: u64) {
        if jetzt < self.letzte {
            // Der Chip wurde neu gestartet, der Fühler behält Strom.
            self.phase = Phase::Ruhe;
            self.tief_seit = None;
            self.leitung = true;
            self.fertig_um = self.fertig_um.map(|f| f.saturating_sub(self.letzte) + jetzt);
        }
        self.letzte = jetzt;
        if self.fertig_um.is_some_and(|f| jetzt >= f) {
            self.fertig_um = None;
            self.messungen += 1;
            let schritt = 1 << (12 - self.aufloesung());
            let roh = (self.temperatur * 16.0).floor() as i16;
            self.roh = roh.div_euclid(schritt) * schritt;
        }
    }

    /// Was der Fühler in diesem Slot sendet; `None`: er hört zu.
    fn antwort(&self) -> Option<bool> {
        match self.phase {
            Phase::Suchen(i, 0) => Some(bit(&self.rom, i)),
            Phase::Suchen(i, 1) => Some(!bit(&self.rom, i)),
            Phase::Senden(i) => Some(bit(&self.sende, i)),
            Phase::Beschaeftigt => Some(self.fertig_um.is_none()),
            _ => None,
        }
    }

    fn gelesen(&mut self) {
        self.phase = match self.phase {
            Phase::Suchen(i, s) => Phase::Suchen(i, s + 1),
            Phase::Senden(i) => Phase::Senden(i + 1),
            p => p,
        };
    }

    fn geschrieben(&mut self, b: bool) {
        match self.phase {
            Phase::Suchen(i, _) => {
                self.phase = match b == bit(&self.rom, i) {
                    false => Phase::Ruhe,
                    true if i == 63 => Phase::Funktion,
                    true => Phase::Suchen(i + 1, 0),
                };
                return;
            }
            Phase::Vergleichen(i) => {
                self.phase = match b == bit(&self.rom, i) {
                    false => Phase::Ruhe,
                    true if i == 63 => Phase::Funktion,
                    true => Phase::Vergleichen(i + 1),
                };
                return;
            }
            _ => {}
        }
        self.eingang = self.eingang >> 1 | (b as u8) << 7;
        self.bits += 1;
        if self.bits == 8 {
            self.bits = 0;
            self.byte(self.eingang);
        }
    }

    fn byte(&mut self, b: u8) {
        self.phase = match self.phase {
            Phase::RomBefehl => match b {
                0xF0 => Phase::Suchen(0, 0),
                0x55 => Phase::Vergleichen(0),
                0xCC => Phase::Funktion,
                0x33 => {
                    self.sende = self.rom.to_vec();
                    Phase::Senden(0)
                }
                // 0xEC (Alarmsuche): kein Alarm gesetzt, also still.
                _ => Phase::Ruhe,
            },
            Phase::Funktion => match b {
                0x44 => {
                    let dauer = 750_000_000u64 >> (12 - self.aufloesung());
                    self.fertig_um = Some(self.letzte + dauer);
                    Phase::Beschaeftigt
                }
                0xBE => {
                    self.zu_frueh += self.fertig_um.is_some() as u64;
                    self.sende = self.speicher();
                    Phase::Senden(0)
                }
                0x4E => Phase::Schreiben(0),
                0x48 => {
                    self.eeprom = [self.th, self.tl, self.konfig];
                    Phase::Beschaeftigt
                }
                0xB8 => {
                    [self.th, self.tl, self.konfig] = self.eeprom;
                    Phase::Beschaeftigt
                }
                // Versorgung: 1 = eigener Plus-Draht.
                0xB4 => {
                    self.sende = vec![0xFF];
                    Phase::Senden(0)
                }
                _ => Phase::Ruhe,
            },
            Phase::Schreiben(n) => {
                match n {
                    0 => self.th = b,
                    1 => self.tl = b,
                    _ => self.konfig = b & 0x60 | 0x1F,
                }
                if n < 2 { Phase::Schreiben(n + 1) } else { Phase::Ruhe }
            }
            p => p,
        };
    }
}

/// Ein Tief, das der Fühler auf die Leitung legt: Beginn und Dauer in ns.
pub type Tief = (u64, u32);

impl Ds18b20 {
    pub fn neu(nummer: u32) -> Self {
        Self { rom: rom(nummer), ..Self::default() }
    }

    /// Hält der Fühler die Leitung dauernd auf Masse?
    pub fn kurzschluss(&self) -> bool {
        self.kurzschluss
    }

    /// Der nächste Slot ist ein Lese-Slot: die Antwort muss auf die
    /// Mikrosekunde sitzen.
    pub fn antwortet(&self) -> bool {
        self.gesteckt && !self.kurzschluss && self.im_gespraech() && self.antwort().is_some()
    }

    /// Mitten im Gespräch, also können jederzeit Lese-Slots kommen.
    pub fn im_gespraech(&self) -> bool {
        match self.phase {
            Phase::Ruhe => false,
            Phase::Senden(i) => (i as usize) < self.sende.len() * 8,
            Phase::Beschaeftigt => self.fertig_um.is_some(),
            _ => true,
        }
    }

    /// Steht der Fühler im Sendebetrieb, sodass der Slot ein Lese-Slot ist?
    pub fn liest_gerade(&self) -> bool {
        self.antwort().is_some()
    }

    /// Gesprächsphasen mit eigenem Slot-Abstand.
    pub fn phasenart(&self) -> u8 {
        match self.phase {
            Phase::Suchen(..) => 1,
            Phase::Senden(_) => 2,
            Phase::Beschaeftigt => 3,
            _ => 0,
        }
    }

    pub fn wandelt(&self) -> bool {
        self.phase == Phase::Beschaeftigt
    }

    /// Die Leitung, wie der Chip sie treibt, hat gewechselt.
    pub fn flanke(&mut self, hoch: bool, jetzt: u64) -> Option<Tief> {
        self.uhr(jetzt);
        if hoch == self.leitung {
            return None;
        }
        self.leitung = hoch;
        if !self.gesteckt || self.kurzschluss {
            self.tief_seit = None;
            return None;
        }
        if !hoch {
            self.tief_seit = Some(jetzt);
            let a = self.antwort();
            self.las = a.is_some();
            // Bei einer 1 lässt er die Leitung in Ruhe.
            return (a == Some(false)).then_some((jetzt, HALTEN_NS));
        }
        let dauer = jetzt - self.tief_seit.take()?;
        if dauer >= RESET_MIN_NS {
            self.phase = Phase::RomBefehl;
            self.bits = 0;
            return Some((jetzt + PRAESENZ_WARTEN_NS, PRAESENZ_NS));
        }
        if self.las {
            self.gelesen();
        } else if self.phase != Phase::Ruhe {
            self.geschrieben(dauer < ABTASTEN_NS);
        }
        None
    }

    /// `temperatur=21.5`, `abziehen`, `stecken` (frisch eingesteckt:
    /// Einschaltwert 85 °C), `kurzschluss` (Leitung dauernd auf Masse).
    pub fn eingabe(&mut self, name: &str) -> Result<(), String> {
        match name {
            "abziehen" => {
                self.gesteckt = false;
                self.kurzschluss = false;
                self.phase = Phase::Ruhe;
                self.fertig_um = None;
            }
            "stecken" => {
                let [th, tl, konfig] = self.eeprom;
                *self = Self {
                    rom: self.rom,
                    temperatur: self.temperatur,
                    letzte: self.letzte,
                    th,
                    tl,
                    konfig,
                    eeprom: self.eeprom,
                    leitung: self.leitung,
                    messungen: self.messungen,
                    ..Self::default()
                };
            }
            "kurzschluss" => self.kurzschluss = true,
            _ => {
                let v = name.strip_prefix("temperatur=").and_then(|v| v.parse::<f64>().ok());
                let v = v.filter(|v| (-55.0..=125.0).contains(v));
                self.temperatur = v.ok_or(
                    "der DS18B20 kennt: temperatur=<-55..125>, abziehen, stecken, kurzschluss",
                )?;
            }
        }
        Ok(())
    }

    pub fn zustand(&self) -> serde_json::Value {
        serde_json::json!({
            "adresse": self.rom.iter().rev().map(|b| format!("{b:02X}")).collect::<String>(),
            "aufloesung_bit": self.aufloesung(),
            "gesteckt": self.gesteckt,
            "kurzschluss": self.kurzschluss,
            "messungen": self.messungen,
            "speicher_c": f64::from(self.roh) / 16.0,
            "temperatur": self.temperatur,
            "zu_frueh_gelesen": self.zu_frueh,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const US: u64 = 1_000;

    /// Ein Master, der mehrere Fühler an einer Leitung bedient.
    struct Bus(Vec<Ds18b20>, u64);
    impl Bus {
        fn neu(n: u32) -> Self {
            Bus((1..=n).map(Ds18b20::neu).collect(), 1000 * US)
        }
        /// Zieht `tief` µs; ob nach `probe` µs noch jemand die Leitung hält.
        fn slot(&mut self, tief: u64, probe: u64, gesamt: u64) -> bool {
            let t = self.1;
            let mut unten = tief > probe;
            for d in &mut self.0 {
                for (hoch, wann) in [(false, t), (true, t + tief * US)] {
                    if let Some((ab, dauer)) = d.flanke(hoch, wann) {
                        unten |= (ab..ab + dauer as u64).contains(&(t + probe * US));
                    }
                }
            }
            self.1 = t + gesamt * US;
            unten
        }
        fn reset(&mut self) -> bool {
            self.slot(500, 560, 980)
        }
        fn schreibe(&mut self, b: u8) {
            for i in 0..8 {
                self.bit(b >> i & 1 == 1);
            }
        }
        fn bit(&mut self, b: bool) {
            self.slot(if b { 2 } else { 62 }, 100, 67);
        }
        fn lies_bit(&mut self) -> bool {
            !self.slot(2, 15, 67)
        }
        fn lies(&mut self, n: usize) -> Vec<u8> {
            (0..n).map(|_| (0..8).fold(0, |b, i| b | (self.lies_bit() as u8) << i)).collect()
        }
        fn temperatur(&mut self) -> f64 {
            assert!(self.reset());
            self.schreibe(0xCC);
            self.schreibe(0xBE);
            let s = self.lies(9);
            assert_eq!(crc8(&s[..8]), s[8]);
            i16::from_le_bytes([s[0], s[1]]) as f64 / 16.0
        }
        fn wandle(&mut self) {
            assert!(self.reset());
            self.schreibe(0xCC);
            self.schreibe(0x44);
        }
    }

    #[test]
    fn pruefsumme_wie_im_datenblatt() {
        // Maxim Application Note 27.
        assert_eq!(crc8(&[0x02, 0x1C, 0xB8, 0x01, 0, 0, 0]), 0xA2);
    }

    #[test]
    fn erst_85_grad_dann_der_messwert_und_zu_frueh_ist_alt() {
        let mut b = Bus::neu(1);
        b.0[0].eingabe("temperatur=-10.125").unwrap();
        assert_eq!(b.temperatur(), 85.0);
        b.wandle();
        assert!(!b.lies_bit(), "wandelt noch");
        assert_eq!(b.temperatur(), 85.0, "zu früh gelesen");
        b.1 += 750_000 * US;
        assert_eq!(b.temperatur(), -10.125);
        assert_eq!(b.0[0].zu_frueh, 1);
    }

    #[test]
    fn neun_bit_ist_schneller_und_groeber() {
        let mut b = Bus::neu(1);
        b.0[0].eingabe("temperatur=21.9").unwrap();
        b.reset();
        for x in [0xCC, 0x4E, 0, 0, 0x1F] {
            b.schreibe(x);
        }
        b.wandle();
        b.1 += 94_000 * US;
        assert_eq!(b.temperatur(), 21.5);
    }

    #[test]
    fn die_suche_findet_beide() {
        let mut b = Bus::neu(2);
        let mut gefunden = Vec::new();
        let (mut letzte_wahl, mut alt) = (64, [0u8; 8]);
        loop {
            assert!(b.reset());
            b.schreibe(0xF0);
            let (mut neu, mut null) = ([0u8; 8], 64);
            for i in 0..64 {
                let (a, na) = (b.lies_bit(), b.lies_bit());
                assert!(!(a && na), "niemand antwortet");
                let w = if a != na { a } else if i < letzte_wahl && letzte_wahl != 64 { bit(&alt, i) } else { i == letzte_wahl };
                if a == na && !w {
                    null = i;
                }
                neu[i as usize / 8] |= (w as u8) << (i % 8);
                b.bit(w);
            }
            gefunden.push(neu);
            if null == 64 {
                break;
            }
            (letzte_wahl, alt) = (null, neu);
        }
        gefunden.sort();
        let mut soll = vec![rom(1), rom(2)];
        soll.sort();
        assert_eq!(gefunden, soll);
    }

    #[test]
    fn abgezogen_schweigt() {
        let mut b = Bus::neu(1);
        b.0[0].eingabe("abziehen").unwrap();
        assert!(!b.reset());
        b.0[0].eingabe("stecken").unwrap();
        assert!(b.reset());
    }
}
