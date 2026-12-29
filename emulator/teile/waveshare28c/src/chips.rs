//! Die drei I2C-Bausteine.

use esp_part::prelude::*;

/// Portbaustein TCA9554: Register Eingang, Ausgang, Umkehr, Richtung.
pub struct Port {
    zeiger: u8,
    aus: u8,
    umkehr: u8,
    richtung: u8,
}

impl Default for Port {
    fn default() -> Self {
        Port { zeiger: 0, aus: 0xFF, umkehr: 0, richtung: 0xFF }
    }
}

impl Port {
    pub const ADRESSE: u32 = 0x20;

    /// Pegel an den acht Pins; ein Eingang liegt am internen Pull-up.
    pub fn alle(&self) -> u8 {
        self.aus | self.richtung
    }
    pub fn pegel(&self, bit: u8) -> bool {
        self.alle() >> bit & 1 == 1
    }
    pub fn ist_ausgang(&self, bit: u8) -> bool {
        self.richtung >> bit & 1 == 0
    }

    pub fn bus(&mut self, w: &[u8], n: usize) -> Vec<u8> {
        if let [reg, daten @ ..] = w {
            self.zeiger = reg & 3;
            for &d in daten {
                match self.zeiger {
                    1 => self.aus = d,
                    2 => self.umkehr = d,
                    3 => self.richtung = d,
                    _ => {}
                }
            }
        }
        let v = [self.alle() ^ self.umkehr, self.aus, self.umkehr, self.richtung][self.zeiger as usize];
        vec![v; n]
    }
}

fn bcd(v: u8) -> u8 {
    v / 10 << 4 | v % 10
}
fn dez(v: u8) -> u8 {
    (v >> 4) * 10 + (v & 15)
}

/// Uhr PCF85063A.
pub struct Uhr {
    r: [u8; 18],
    zeiger: usize,
    rest_ns: u64,
}

const UHR_START: [u8; 18] =
    [0, 0, 0, 0, 0x80, 0, 0, 0x01, 0x06, 0x01, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0, 0x18];
const UHR_MASKE: [u8; 18] = [
    0xA7, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F, 0x3F, 0x3F, 0x07, 0x1F, 0xFF, 0xFF, 0xFF, 0xBF, 0xBF, 0x87, 0xFF, 0x1F,
];

impl Default for Uhr {
    fn default() -> Self {
        Uhr { r: UHR_START, zeiger: 0, rest_ns: 0 }
    }
}

impl Uhr {
    pub const ADRESSE: u32 = 0x51;

    pub fn bus(&mut self, w: &[u8], n: usize) -> Vec<u8> {
        if let [reg, daten @ ..] = w {
            self.zeiger = *reg as usize % 18;
            for &d in daten {
                if self.zeiger == 0 && d == 0x58 {
                    self.r = UHR_START;
                } else {
                    self.r[self.zeiger] = d & UHR_MASKE[self.zeiger];
                    if self.zeiger == 4 {
                        // Sekunden schreiben stellt den Vorteiler zurück.
                        self.rest_ns = 0;
                    }
                }
                self.zeiger = (self.zeiger + 1) % 18;
            }
        }
        (0..n)
            .map(|_| {
                let v = self.r[self.zeiger];
                self.zeiger = (self.zeiger + 1) % 18;
                v
            })
            .collect()
    }

    pub fn laufen(&mut self, ns: u64) {
        if self.r[0] & 0x20 != 0 {
            return;
        }
        self.rest_ns += ns;
        while self.rest_ns >= 1_000_000_000 {
            self.rest_ns -= 1_000_000_000;
            self.sekunde();
        }
    }

    fn sekunde(&mut self) {
        let os = self.r[4] & 0x80;
        let hoch = |r: &mut u8, ende: u8, start: u8| {
            let v = dez(*r) + 1;
            *r = bcd(if v >= ende { start } else { v });
            v >= ende
        };
        let mut s = self.r[4] & 0x7F;
        let um = hoch(&mut s, 60, 0);
        self.r[4] = s | os;
        if !um || !hoch(&mut self.r[5], 60, 0) || !hoch(&mut self.r[6], 24, 0) {
            return;
        }
        self.r[8] = (self.r[8] + 1) % 7;
        let tage = match dez(self.r[9]) {
            2 if dez(self.r[10]) % 4 == 0 => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if hoch(&mut self.r[7], tage + 1, 1) && hoch(&mut self.r[9], 13, 1) {
            hoch(&mut self.r[10], 100, 0);
        }
    }

    /// `2026-12-25T14:30:00`: als hätte eine frühere Firmware sie gestellt.
    #[allow(dead_code)]
    pub fn stellen(&mut self, t: &str) {
        let z: Vec<u32> = t.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect();
        let [j, m, d, h, min, s] = z[..] else { return };
        if !(2000..2100).contains(&j) || !(1..=12).contains(&m) || !(1..=31).contains(&d) || h > 23 || min > 59 || s > 59 {
            return;
        }
        // Sakamotos Wochentagsformel, 0 = Sonntag wie im Register.
        let jj = if m < 3 { j - 1 } else { j };
        let wt = (jj + jj / 4 - jj / 100 + jj / 400 + [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][m as usize - 1] + d) % 7;
        for (r, v) in [(4, s), (5, min), (6, h), (7, d), (8, wt), (9, m), (10, j - 2000)] {
            self.r[r] = bcd(v as u8);
        }
        self.rest_ns = 0;
    }

    pub fn gestellt(&self) -> bool {
        self.r[4] & 0x80 == 0
    }
    pub fn text(&self) -> String {
        let v = |i: usize| dez(self.r[i] & 0x7F);
        format!("20{:02}-{:02}-{:02}T{:02}:{:02}:{:02}", v(10), v(9), v(7), v(6), v(5), v(4))
    }
}

/// Lagesensor QMI8658: Beschleunigung, Drehrate, Temperatur.
pub struct Lage {
    r: [u8; 128],
    zeiger: u8,
    a: [f64; 3],
    g: [f64; 3],
    temp: f64,
    proben: f64,
}

impl Default for Lage {
    fn default() -> Self {
        let mut l = Lage { r: [0; 128], zeiger: 0, a: [0.0, 0.0, 1.0], g: [0.0; 3], temp: 25.0, proben: 0.0 };
        l.neustart();
        l
    }
}

impl Lage {
    pub const ADRESSE: u32 = 0x6B;

    fn neustart(&mut self) {
        self.r = [0; 128];
        self.r[0x00] = 0x05;
        self.r[0x01] = 0x7C;
        self.r[0x02] = 0x20;
    }

    pub fn laufen(&mut self, ns: u64) {
        let ein = self.r[0x08];
        if self.r[0x02] & 1 != 0 || ein & 3 == 0 {
            return;
        }
        // Mit Drehrate läuft alles in deren Takt.
        let takt = |odr: u8, basis: f64| if odr > 8 { 0.0 } else { basis / f64::from(1u32 << odr) };
        let hz = if ein & 2 != 0 { takt(self.r[0x04] & 15, 7174.4) } else { takt((self.r[0x03] & 15).max(3), 8000.0) };
        self.proben += ns as f64 * hz / 1e9;
        if self.proben < 1.0 {
            return;
        }
        let n = self.proben as u32;
        self.proben = self.proben.fract();
        let zeit = u32::from_le_bytes([self.r[0x30], self.r[0x31], self.r[0x32], 0]).wrapping_add(n);
        self.r[0x30..0x33].copy_from_slice(&zeit.to_le_bytes()[..3]);
        let mut setze = |reg: usize, v: f64| {
            self.r[reg..reg + 2].copy_from_slice(&(v.round().clamp(-32768.0, 32767.0) as i16).to_le_bytes())
        };
        setze(0x33, self.temp * 256.0);
        let (ca, cg) = (ein & 1 != 0, ein & 2 != 0);
        let a_lsb = f64::from(16384u32 >> (self.r[0x03] >> 4 & 3));
        let g_lsb = f64::from(2048u32 >> (self.r[0x04] >> 4 & 7));
        let mut setze = |reg: usize, v: f64| {
            self.r[reg..reg + 2].copy_from_slice(&(v.round().clamp(-32768.0, 32767.0) as i16).to_le_bytes())
        };
        for i in 0..3 {
            if ca {
                setze(0x35 + 2 * i, self.a[i] * a_lsb);
            }
            if cg {
                setze(0x3B + 2 * i, self.g[i] * g_lsb);
            }
        }
        self.r[0x2E] |= ein & 3;
        self.r[0x2D] |= 3;
    }

    fn lies(&mut self) -> u8 {
        let z = self.zeiger as usize;
        // Bit BE dreht die 16-Bit-Messwerte um (Voreinstellung!).
        let q = if self.r[0x02] & 0x20 != 0 && (0x33..=0x40).contains(&z) { ((z - 0x33) ^ 1) + 0x33 } else { z };
        let v = self.r[q];
        match z {
            0x2E => self.r[0x2E] = 0,
            0x2D => self.r[0x2D] &= 0x80,
            _ => {}
        }
        v
    }

    pub fn bus(&mut self, w: &[u8], n: usize) -> Vec<u8> {
        if let [reg, daten @ ..] = w {
            self.zeiger = reg & 0x7F;
            for &d in daten {
                match self.zeiger {
                    0x60 if d == 0xB0 => {
                        self.neustart();
                        self.r[0x4D] = 0x80;
                    }
                    0x0A => {
                        self.r[0x0A] = d;
                        // CTRL9: Befehl sofort fertig; 0 quittiert.
                        self.r[0x2D] = self.r[0x2D] & 0x7F | if d == 0 { 0 } else { 0x80 };
                    }
                    z @ (0x02..=0x09 | 0x0B..=0x14) => self.r[z as usize] = d,
                    _ => {}
                }
                self.weiter();
            }
        }
        (0..n)
            .map(|_| {
                let v = self.lies();
                self.weiter();
                v
            })
            .collect()
    }

    /// Ohne ADDR_AI (CTRL1 Bit 6) bleibt die Adresse stehen.
    fn weiter(&mut self) {
        if self.r[0x02] & 0x40 != 0 {
            self.zeiger = (self.zeiger + 1) & 0x7F;
        }
    }

    /// Beschleunigung in g, für das virtuelle Auto.
    #[allow(dead_code)]
    pub fn stelle(&mut self, a: [f64; 3]) {
        self.a = a;
    }

    pub fn eingabe(&mut self, name: &str) {
        if let Some(k) = name.strip_prefix("kippen:") {
            let z: Vec<f64> = k.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            if let [x, y] = z[..] {
                let (x, y) = (x.to_radians(), y.to_radians());
                self.a = [x.sin() * y.cos(), y.sin(), x.cos() * y.cos()];
            }
            return;
        }
        match set_value(name) {
            Some(("innentemperatur", v)) => self.temp = v.clamp(-40.0, 85.0),
            Some((k, v)) => {
                let Some(i) = "xyz".find(&k[1.min(k.len())..]).filter(|_| k.len() == 2) else { return };
                match &k[..1] {
                    "a" => self.a[i] = v,
                    "g" => self.g[i] = v,
                    _ => {}
                }
            }
            None => {}
        }
    }

    pub fn zustand(&self, s: State) -> State {
        let drei = |v: [f64; 3]| v.map(|x| format!("{x:.3}")).join(",");
        s.set("beschleunigung_g", drei(self.a))
            .set("drehrate_dps", drei(self.g))
            .set("innentemperatur", self.temp)
            .set("lagesensor_an", self.r[0x08] & 3 != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portbaustein() {
        let mut p = Port::default();
        assert!(p.pegel(2), "nach dem Einschalten Eingang mit Pull-up");
        p.bus(&[1, 0b1111_1011], 0);
        assert!(p.pegel(2), "noch Eingang");
        p.bus(&[3, 0], 0);
        assert!(!p.pegel(2));
        assert_eq!(p.bus(&[0], 1), [0b1111_1011]);
    }

    #[test]
    fn uhr_laeuft_ueber_silvester_und_schaltjahr() {
        let mut u = Uhr::default();
        assert!(!u.gestellt());
        u.stellen("2026-12-31T23:59:59");
        assert!(u.gestellt());
        assert_eq!(u.r[8], 4, "Donnerstag");
        u.laufen(1_000_000_000);
        assert_eq!((u.text().as_str(), u.r[8]), ("2027-01-01T00:00:00", 5));
        u.stellen("2028-02-28T23:59:59");
        u.laufen(1_000_000_000);
        assert_eq!(u.text(), "2028-02-29T00:00:00");
    }

    #[test]
    fn uhr_lesen_springt_um_und_stop_haelt() {
        let mut u = Uhr::default();
        assert_eq!(u.bus(&[0x11], 2), [0x18, 0x00]);
        u.bus(&[4, 0x30], 0);
        u.bus(&[0, 0x20], 0);
        u.laufen(5_000_000_000);
        assert_eq!(u.bus(&[4], 1), [0x30]);
    }

    #[test]
    fn lagesensor() {
        let mut l = Lage::default();
        assert_eq!(l.bus(&[0], 2), [0x05, 0x05], "ohne ADDR_AI bleibt die Adresse");
        l.bus(&[2, 0x40], 0);
        assert_eq!(l.bus(&[0], 2), [0x05, 0x7C]);
        l.bus(&[3, 0x15, 0x65], 0);
        l.laufen(100_000_000);
        assert_eq!(l.bus(&[0x35], 6), [0; 6], "noch ausgeschaltet");
        l.bus(&[8, 0x03], 0);
        l.eingabe("kippen:90,0");
        l.eingabe("set:gz=-10");
        l.laufen(100_000_000);
        let d: Vec<i16> = l.bus(&[0x35], 12).chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert_eq!(d, [8192, 0, 0, 0, 0, -320]);
        l.bus(&[2, 0x60], 0);
        assert_eq!(l.bus(&[0x35], 2), [0x20, 0x00], "BE: hohes Byte zuerst");
    }
}
