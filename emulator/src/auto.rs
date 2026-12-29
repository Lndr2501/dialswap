//! Ein virtueller W124 am Prüfstand. Er fährt, und seine Fühler melden das so,
//! wie es die echten täten: GPS-Meldungen auf der seriellen Leitung,
//! Zündimpulse auf dem Pin, Spannung am ADC, Beschleunigung im Lagesensor,
//! Temperaturen am 1-Wire. Die Firmware merkt keinen Unterschied und erfährt
//! nie, was hier als Wahrheit steht.
//!
//! Erfunden sind Fahrverhalten, Rauschen, Wetter und Strecke. Reifen und
//! Werkstatt-Termine kommen als Textzeilen über USB, denn Bluetooth gibt es in
//! der Firmware noch nicht.

use crate::chip::Chip;
use crate::Erg;
use serde::Deserialize;
use serde_json::{json, Value};
use std::f64::consts::TAU;

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct AutoPlan {
    pub sensor: String,
    pub display: String,
    pub gps_tx: u32,
    pub gps_rx: u32,
    pub zuendung: u32,
    pub batterie: u32,
}

const UE: [f64; 5] = [3.86, 2.18, 1.38, 1.0, 0.8];
const ACHSE: f64 = 3.07;
const UMFANG: f64 = 1.96;
const G: f64 = 9.81;
/// So schräg lehnt das Display im Kombi nach hinten.
const NEIGUNG: f64 = 18.0;
const TEILER: f64 = 115.0 / 15.0;
/// 25.12.2026, 14:20 Uhr deutscher Zeit
const START_UTC: f64 = 1_798_204_800.0;
const RUNDE_S: f64 = 136.0;

fn drehzahl(v: f64, gang: usize) -> f64 {
    v / 3.6 / UMFANG * 60.0 * UE[gang - 1] * ACHSE
}

struct Zufall(u64);
impl Zufall {
    fn gleich(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Ungefähr normalverteilt.
    fn um(&mut self, breite: f64) -> f64 {
        ((0..6).map(|_| self.gleich()).sum::<f64>() - 3.0) * 1.414 * breite
    }
}

pub struct Auto {
    pub plan: AutoPlan,
    zufall: Zufall,
    t: f64,
    probefahrt: bool,
    runde: f64,
    dran: usize,
    wunsch: [f64; 2],
    // Wahrheit
    v: f64,
    gas: f64,
    bremse: f64,
    gang: usize,
    schalten: f64,
    /// Sekunden seit dem letzten Gangwechsel
    seit: f64,
    rpm: f64,
    laengs: f64,
    quer: f64,
    steig: f64,
    kurs: f64,
    hoehe: f64,
    lat: f64,
    lon: f64,
    km: f64,
    volt: f64,
    /// Was die Fühler messen: innen, außen, Öl
    temp: [f64; 3],
    /// Luft draußen, und was der Motor im Stand am Außenfühler dazugibt
    luft: f64,
    stauwaerme: f64,
    druck: [f64; 4],
    leck: bool,
    nacht: bool,
    /// Sekunden, die das Auto schon geparkt hat (stellt nur die GPS-Uhr vor)
    geparkt: f64,
    motor_aus: bool,
    batterie_schwach: bool,
    // Fühler
    phase: f64,
    gps: Gps,
    faellig: [f64; 3],
    rad: usize,
    gesagt: bool,
    /// So schräg lehnt das Display gerade, in Grad
    neigung: f64,
}

const FUEHLER: [&str; 3] = ["innen", "aussen", "oel"];
const PROBEFAHRT: [(f64, f64); 17] = [
    (0.0, 0.0), (6.0, 0.0), (14.0, 50.0), (22.0, 50.0), (27.0, 0.0), (31.0, 0.0), (42.0, 100.0), (50.0, 130.0), (67.0, 130.0), (75.0, 65.0),
    (83.0, 65.0), (89.0, 90.0), (98.0, 90.0), (101.0, 0.0), (111.0, 0.0), (119.0, 50.0), (133.0, 0.0),
];
const PASSIERT: [(f64, &str); 7] = [
    (84.0, "reifen"), (100.0, "reifen=0"), (109.0, "nacht"), (110.0, "glatt"), (134.0, "glatt=0"), (135.0, "nacht=0"), (0.0, ""),
];

impl Auto {
    pub fn neu(plan: AutoPlan) -> Self {
        Auto {
            plan, zufall: Zufall(0x5712_4300_E198_7001), t: 0.0, probefahrt: true, runde: 0.0, dran: 0, wunsch: [0.0; 2],
            v: 0.0, gas: 0.0, bremse: 0.0, gang: 1, schalten: 0.0, seit: 9.0, rpm: 0.0, laengs: 0.0, quer: 0.0, steig: 0.0, kurs: 212.0,
            hoehe: 184.0, lat: 51.3, lon: 9.5, km: 0.0, volt: 12.5, temp: [14.0, 5.0, 64.0], luft: 5.0, stauwaerme: 0.0, druck: [2.2, 2.2, 2.5, 2.5],
            leck: false, nacht: false, geparkt: 0.0, motor_aus: false, batterie_schwach: false, phase: 0.0, gps: Gps::neu(), faellig: [0.0; 3], rad: 0, gesagt: false, neigung: NEIGUNG,
        }
    }

    fn motor_an(&self) -> bool {
        !self.motor_aus && self.t > 2.9
    }

    fn soll(&self, r: f64) -> f64 {
        let i = PROBEFAHRT.iter().position(|p| p.0 > r).unwrap_or(PROBEFAHRT.len());
        let (a, b) = (PROBEFAHRT[i - 1], PROBEFAHRT.get(i).copied().unwrap_or((RUNDE_S, 0.0)));
        a.1 + (b.1 - a.1) * (r - a.0) / (b.0 - a.0)
    }

    fn fahre(&mut self, dt: f64) {
        if !self.motor_an() {
            // Anlasser
            self.rpm = if self.t > 2.2 && !self.motor_aus { 260.0 + 30.0 * (self.t * 50.0).sin() } else { 0.0 };
            return;
        }
        let zu = |ist: &mut f64, ziel: f64, auf: f64, ab: f64| *ist += (ziel - *ist).clamp(-ab * dt, auf * dt);
        let (mut gas, mut bremse) = (self.wunsch[0], self.wunsch[1]);
        if self.probefahrt {
            let r = self.runde;
            let d = self.soll(r + 0.6) - self.v;
            gas = (d * 0.11 + if self.v > 2.0 { 0.12 + self.v * 0.0011 } else { 0.0 }).clamp(0.0, 0.42);
            bremse = if d < -3.0 { (-d * 0.05).clamp(0.0, 0.4) } else { 0.0 };
            if self.soll(r) == 0.0 && self.v < 3.0 {
                (gas, bremse) = (0.0, 0.4);
            }
            // Einmal Vollgas bis 130, einmal voll bremsen
            if (31.0..56.0).contains(&r) && self.v < 128.0 {
                (gas, bremse) = (1.0, 0.0);
            }
            if (98.0..108.0).contains(&r) {
                (gas, bremse) = (0.0, if self.v > 0.0 { 0.9 } else { 0.4 });
            }
        }
        zu(&mut self.gas, gas, 5.0, 6.0);
        zu(&mut self.bremse, bremse, 6.0, 8.0);
        self.schalten = (self.schalten - dt).max(0.0);
        self.seit += dt;
        let kuppelt = self.schalten > 0.0;
        let zug = if kuppelt { 0.0 } else { self.gas * (4.6 / (self.gang as f64 * 0.55 + 0.45)).min(118_000.0 / 1500.0 / (self.v / 3.6).max(4.0)) };
        let mut a = zug - self.bremse * 9.0;
        if self.v > 0.0 {
            a -= 0.12 + self.v * self.v * 0.000033 + if self.gas < 0.02 && !kuppelt { 0.35 } else { 0.0 };
        }
        let alt = self.v;
        self.v = (self.v + a * 3.6 * dt).max(0.0);
        // Das Auto nickt und wankt: Kräfte bauen sich nicht schlagartig auf.
        self.laengs += ((self.v - alt) / 3.6 / dt / G - self.laengs) * (dt * 12.0).min(1.0);
        let hoch = 1900.0 + self.gas * 3900.0;
        if !kuppelt {
            if self.gang < 5 && drehzahl(self.v, self.gang) > hoch {
                self.gang += 1;
                self.seit = 0.0;
                self.schalten = 0.38;
            } else if self.gang > 1 && self.seit > 1.5 && drehzahl(self.v, self.gang) < 1250.0 + self.gas * 1100.0 && drehzahl(self.v, self.gang - 1) < hoch - 500.0 {
                self.gang -= 1;
                self.seit = 0.0;
                self.schalten = 0.3;
            }
        }
        if self.v < 4.0 {
            self.gang = 1;
        }
        let ziel = if self.v < 7.0 { 700.0 + self.gas * 1800.0 } else if self.schalten > 0.0 { (self.rpm - 1600.0 * 0.06).max(900.0) } else { drehzahl(self.v, self.gang).max(700.0) };
        self.rpm += (ziel - self.rpm) * (dt * if self.schalten > 0.0 { 20.0 } else { 22.0 }).min(1.0);
        let kurve = if self.probefahrt && (75.5..82.0).contains(&self.runde) {
            0.44 * ((self.runde - 75.5) / 6.5 * TAU).sin()
        } else {
            0.04 * (self.t * 0.5).sin()
        };
        self.quer += (kurve * (self.v / 30.0).min(1.0) - self.quer) * (dt * 5.0).min(1.0);
        let ms = self.v / 3.6;
        if ms > 1.0 {
            self.kurs = (self.kurs + (self.quer * G / ms).to_degrees() * dt).rem_euclid(360.0);
        }
        let steig = if ms > 1.0 { 0.04 * (self.t * 0.11).sin() } else { self.steig };
        self.steig += (steig - self.steig) * dt;
        self.hoehe += ms * self.steig * dt;
        self.lat += ms * self.kurs.to_radians().cos() * dt / 111_200.0;
        self.lon += ms * self.kurs.to_radians().sin() * dt / 69_500.0;
        self.km += ms * dt / 1000.0;
        // Kurz abgestellt gewesen: Öl noch lauwarm, Innenraum kühl, Heizung an.
        self.temp[2] += (92.0 - self.temp[2]) * dt / 260.0;
        self.temp[0] += (21.5 - self.temp[0]) * dt / 240.0;
        let (ziel, zeit) = if self.v < 10.0 { (3.0, 90.0) } else { (0.0, 12.0) };
        self.stauwaerme += (ziel - self.stauwaerme) * dt / zeit;
        self.temp[1] += (self.luft + self.stauwaerme - self.temp[1]) * dt / 7.0;
        if self.leck && self.druck[2] > 1.6 {
            self.druck[2] -= dt * 0.28;
        }
    }

    /// Ein Takt Fahrt, danach die Signale für die nächsten `ns` an beide Chips.
    pub fn takt(&mut self, ns: u64, chips: &mut [Chip]) -> Erg<()> {
        let dt = ns as f64 / 1e9;
        self.t += dt;
        let mut funk = Vec::new();
        if self.probefahrt && self.motor_an() {
            self.runde += dt;
            while PASSIERT[self.dran].0 > 0.0 && self.runde >= PASSIERT[self.dran].0 {
                funk.extend(self.eingabe(PASSIERT[self.dran].1)?);
                self.dran += 1;
            }
            if self.runde >= RUNDE_S {
                (self.runde, self.dran) = (0.0, 0);
            }
        }
        self.fahre(dt);
        let (Some(s), Some(d)) = (chips.iter().position(|c| c.name == self.plan.sensor), chips.iter().position(|c| c.name == self.plan.display)) else {
            return Err("[auto]: Chip gibt es nicht".into());
        };

        // Zündung: drei Impulse je Umdrehung
        self.phase += self.rpm / 20.0 * dt;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            let vor = (self.phase / (self.rpm / 20.0) * 1e9) as u64;
            chips[s].impuls(self.plan.zuendung, ns.saturating_sub(vor), 1_000_000)?;
        }
        // Lagesensor: misst auch die Schwerkraft, rauscht und spürt den Motor
        let mut miss = |x: f64| x + self.zufall.um(0.008);
        let w = self.steig.atan();
        let (vorn, rechts, oben) = (miss(self.laengs + w.sin()), miss(self.quer), miss(w.cos() + if self.rpm > 0.0 { 0.01 * (self.t * 400.0).sin() } else { 0.0 }));
        let (sn, cn) = self.neigung.to_radians().sin_cos();
        if let Some(l) = &mut chips[d].lage {
            l.stelle([rechts, oben * cn + vorn * sn, oben * sn - vorn * cn]);
        }
        // Batterie und Temperaturen
        if self.t >= self.faellig[0] {
            self.faellig[0] = self.t + 0.1;
            let ziel = match () {
                _ if !self.motor_an() => if self.t > 2.2 && !self.motor_aus { 10.4 } else { 12.5 },
                _ if self.batterie_schwach => 11.7,
                _ => 13.9,
            };
            self.volt += (ziel - self.volt) * 0.3;
            let mv = (self.volt + self.zufall.um(0.03)) / TEILER * 1000.0;
            chips[s].spannung(self.plan.batterie, mv as u32)?;
        }
        if self.t >= self.faellig[1] {
            self.faellig[1] = self.t + 1.0;
            for (i, n) in FUEHLER.iter().enumerate() {
                chips[s].fuehler_temperatur(n, self.temp[i] + self.zufall.um(0.05));
            }
        }
        // GPS
        let utc = START_UTC + self.t + self.geparkt + if self.nacht { 10_800.0 } else { 0.0 };
        self.gps.takt(self.t, utc, (self.v, self.kurs, self.hoehe, self.lat, self.lon), &mut self.zufall, &mut chips[s], self.plan.gps_tx)?;

        // Was per Bluetooth käme
        if !self.gesagt && self.t > 1.2 {
            self.gesagt = true;
            funk.extend(["wlan pruefstand", "werkstatt 0|Ölwechsel|km|1850", "werkstatt 1|Hauptuntersuchung|am|Mai 2027", "werkstatt 2|Zündkerzen|km|12400", "fahrt 312.4|17573|11.2"].map(String::from));
        }
        if self.t >= self.faellig[2] && self.t > 3.0 {
            self.faellig[2] = self.t + 0.7;
            self.rad = (self.rad + 1) % 4;
            funk.push(format!("reifen {} {:.2} {}", self.rad, self.druck[self.rad], 20 + self.rad));
        }
        for z in funk {
            chips[d].tippe(&format!("{z}\n"))?;
        }
        Ok(())
    }

    /// Etwas passiert. Zurück kommt, was das Display per Funk erführe.
    pub fn eingabe(&mut self, was: &str) -> Erg<Vec<String>> {
        let (k, w) = was.split_once('=').unwrap_or((was, "1"));
        let w: f64 = w.parse().map_err(|_| format!("auto: {was}: Zahl erwartet"))?;
        let an = w > 0.0;
        match k {
            "gas" | "bremse" => {
                self.probefahrt = false;
                self.wunsch[(k == "bremse") as usize] = w.clamp(0.0, 1.0);
            }
            "probefahrt" => {
                self.probefahrt = an;
                self.wunsch = [0.0; 2];
                // Dort einsteigen, wo das Tempo passt.
                let mut r = 0.0;
                for i in 0..(RUNDE_S * 2.0) as usize {
                    let x = i as f64 / 2.0;
                    if (self.soll(x) - self.v).abs() + 0.5 < (self.soll(r) - self.v).abs() {
                        r = x;
                    }
                }
                self.runde = r;
                self.dran = PASSIERT.iter().position(|p| p.0 > r || p.0 == 0.0).unwrap_or(0);
            }
            // Direkt zu einer Stelle der Probefahrt
            "runde" => {
                self.probefahrt = true;
                self.runde = w.clamp(0.0, RUNDE_S);
                self.dran = PASSIERT.iter().position(|p| p.0 > w || p.0 == 0.0).unwrap_or(0);
            }
            "reifen" => {
                self.leck = an;
                if !an {
                    self.druck[2] = 2.5;
                }
            }
            "glatt" => self.luft = if an { 1.5 } else { 5.0 },
            "kalt" => self.temp[2] = if an { 24.0 } else { 88.0 },
            "volt" => self.batterie_schwach = an,
            "nacht" => self.nacht = an,
            "parken" => self.geparkt += w.max(0.0),
            "motor" => self.motor_aus = !an,
            // Das Display liegt flach auf dem Tisch statt im Kombi.
            "tisch" => self.neigung = if an { 90.0 } else { NEIGUNG },
            "gps" => self.gps.empfang = an,
            // Wackelkontakt: Das Modul startet neu und verschluckt so oft den Befehl für NAV-PVT.
            "gps_neu" => self.gps = Gps { naechste: self.t + 0.4, schluckt: w as u32, ..Gps::neu() },
            "oelwechsel" => return Ok(vec![format!("werkstatt 0|Ölwechsel|km|{}", if an { 0 } else { 1850 })]),
            _ => return Err(format!("auto kennt „{k}“ nicht")),
        }
        Ok(Vec::new())
    }

    pub fn zustand(&self) -> Value {
        let r = |x: f64, n: i32| (x * 10f64.powi(n)).round() / 10f64.powi(n);
        json!({
            "v": r(self.v, 1), "rpm": r(self.rpm, 0), "gang": if self.v < 7.0 { 0 } else { self.gang }, "schaltet": self.schalten > 0.0,
            "gas": r(self.gas, 2), "bremse": r(self.bremse, 2), "laengs": r(self.laengs, 3), "quer": r(self.quer, 3),
            "steig": r(self.steig * 100.0, 1), "kurs": r(self.kurs, 0), "hoehe": r(self.hoehe, 0), "km": r(self.km, 3), "volt": r(self.volt, 2),
            "innen": r(self.temp[0], 1), "aussen": r(self.temp[1], 1), "oel": r(self.temp[2], 1), "probefahrt": self.probefahrt, "runde": r(self.runde, 1),
            "stoerung": {"reifen": self.leck, "glatt": self.luft < 4.0, "kalt": self.temp[2] < 60.0, "volt": self.batterie_schwach, "nacht": self.nacht, "gps": self.gps.empfang, "motor": !self.motor_aus},
        })
    }
}

/// Empfänger wie ein u-blox M10: spricht nach dem Einschalten NMEA mit 38400
/// Baud, eine Messung je Sekunde, und hört auf UBX-CFG-VALSET.
struct Gps {
    empfang: bool,
    baud: f64,
    abstand: f64,
    nmea: bool,
    pvt: bool,
    naechste: f64,
    ein: Vec<u8>,
    schluckt: u32,
    /// Baudrate des Chips; sie nachzusehen kostet Zeit, darum selten.
    chip_baud: Option<f64>,
    geprueft: f64,
    v: f64,
    drift: f64,
}

type Ort = (f64, f64, f64, f64, f64);

impl Gps {
    fn neu() -> Self {
        Gps { empfang: true, baud: 38_400.0, abstand: 1.0, nmea: true, pvt: false, naechste: 0.4, ein: Vec::new(), schluckt: 0, chip_baud: None, geprueft: 0.0, v: 0.0, drift: 0.0 }
    }

    fn passt(&self) -> bool {
        self.chip_baud.is_some_and(|b| (b / self.baud - 1.0).abs() < 0.04)
    }

    fn takt(&mut self, t: f64, utc: f64, (v, kurs, hoehe, lat, lon): Ort, z: &mut Zufall, c: &mut Chip, tx: u32) -> Erg<()> {
        // Der Empfänger glättet: Sein Tempo hängt rund 50 ms nach.
        self.v += (v - self.v) * 0.02;
        let daten = c.seriell_lies();
        if !daten.is_empty() {
            // Die Bytes sind schon unterwegs, wenn der Chip umschaltet: Es zählt auch die Rate davor.
            let eben = self.passt();
            self.chip_baud = c.baud(tx)?;
            if eben || self.passt() {
                self.ein.extend(daten);
                let antwort = self.befehle();
                c.seriell_sende(antwort)?;
            }
        }
        if t < self.naechste {
            return Ok(());
        }
        self.naechste += self.abstand;
        if t >= self.geprueft || !self.passt() {
            self.chip_baud = c.baud(tx)?;
            self.geprueft = t + 10.0;
        }
        self.drift = self.drift * 0.98 + z.um(0.15);
        let fix = self.empfang && t > 3.0;
        let v = (self.v / 3.6 + z.um(0.04)).abs();
        let kurs = if v < 0.5 { z.gleich() * 360.0 } else { (kurs + z.um(0.4 + 1.5 / v)).rem_euclid(360.0) };
        let mut aus = Vec::new();
        if self.pvt {
            aus.extend(pvt(utc, fix, v, kurs, hoehe + self.drift, lat, lon));
        }
        if self.nmea {
            aus.extend(nmea(utc, fix, v, kurs, hoehe + self.drift, lat, lon));
        }
        if !self.passt() {
            aus.iter_mut().for_each(|b| *b = b.rotate_left(3) ^ 0xA5 | 0x80);
        }
        c.seriell_sende(aus)
    }

    fn befehle(&mut self) -> Vec<u8> {
        let mut aus = Vec::new();
        while let Some(i) = self.ein.windows(2).position(|w| w == [0xB5, 0x62]) {
            self.ein.drain(..i);
            if self.ein.len() < 6 {
                break;
            }
            let l = u16::from_le_bytes([self.ein[4], self.ein[5]]) as usize;
            if self.ein.len() < l + 8 {
                break;
            }
            let m: Vec<u8> = self.ein.drain(..l + 8).collect();
            if ubx(m[2], m[3], &m[6..6 + l]) != m {
                continue;
            }
            let mut ok = m[2..4] == [0x06, 0x8A] && l > 4;
            let mut d = &m[10.min(m.len())..6 + l];
            while ok && d.len() >= 5 {
                let k = u32::from_le_bytes([d[0], d[1], d[2], d[3]]);
                let n = [0, 1, 1, 2, 4, 8, 0, 0][(k >> 28 & 7) as usize];
                if n == 0 || d.len() < 4 + n {
                    ok = false;
                    break;
                }
                let w = d[4..4 + n].iter().rev().fold(0u64, |a, &b| a << 8 | b as u64);
                match k {
                    0x4052_0001 => self.baud = w as f64,
                    0x3021_0001 => self.abstand = (w as f64 / 1000.0).clamp(0.04, 10.0),
                    0x2091_0007 if self.schluckt > 0 => self.schluckt -= 1,
                    0x2091_0007 => self.pvt = w > 0,
                    0x1074_0002 => self.nmea = w > 0,
                    0x2011_0021 => {}
                    _ => ok = false,
                }
                d = &d[4 + n..];
            }
            aus.extend(ubx(0x05, ok as u8, &[m[2], m[3]]));
        }
        aus
    }
}

fn ubx(klasse: u8, id: u8, d: &[u8]) -> Vec<u8> {
    let mut m = vec![0xB5, 0x62, klasse, id, d.len() as u8, (d.len() >> 8) as u8];
    m.extend(d);
    let (a, b) = m[2..].iter().fold((0u8, 0u8), |(a, b), &x| (a.wrapping_add(x), b.wrapping_add(a.wrapping_add(x))));
    m.extend([a, b]);
    m
}

/// Jahr, Monat, Tag, Stunde, Minute, Sekunde
fn datum(utc: f64) -> (i64, i64, i64, i64, i64, i64) {
    let (tage, s) = ((utc / 86_400.0).floor() as i64, utc.rem_euclid(86_400.0) as i64);
    let z = tage + 719_468;
    let (e, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + e * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1, s / 3600, s / 60 % 60, s % 60)
}

fn pvt(utc: f64, fix: bool, v: f64, kurs: f64, hoehe: f64, lat: f64, lon: f64) -> Vec<u8> {
    let (j, m, t, h, min, s) = datum(utc);
    let mut d = [0u8; 92];
    d[4..6].copy_from_slice(&(j as u16).to_le_bytes());
    d[6..11].copy_from_slice(&[m, t, h, min, s].map(|x| x as u8));
    d[11] = 7;
    d[20] = if fix { 3 } else { 0 };
    d[21] = fix as u8;
    d[23] = if fix { 14 } else { 2 };
    if fix {
        for (o, x) in [(24, lon * 1e7), (28, lat * 1e7), (32, (hoehe + 47.0) * 1e3), (36, hoehe * 1e3), (60, v * 1e3), (64, kurs * 1e5)] {
            d[o..o + 4].copy_from_slice(&(x.round() as i32).to_le_bytes());
        }
    }
    ubx(0x01, 0x07, &d)
}

fn nmea(utc: f64, fix: bool, v: f64, kurs: f64, hoehe: f64, lat: f64, lon: f64) -> Vec<u8> {
    let (j, m, t, h, min, s) = datum(utc);
    let g = |x: f64, n: usize| format!("{:0n$}{:08.5}", x as i64, x.fract() * 60.0);
    let ort = if fix { format!("{},N,{},E", g(lat, 2), g(lon, 3)) } else { ",,,".into() };
    let zeit = format!("{h:02}{min:02}{s:02}.00");
    [
        format!("GNRMC,{zeit},{},{ort},{:.3},{:.2},{t:02}{m:02}{:02},,,{}", if fix { 'A' } else { 'V' }, v / 0.514444, kurs, j % 100, if fix { 'A' } else { 'N' }),
        format!("GNGGA,{zeit},{ort},{},{:02},0.8,{hoehe:.1},M,47.0,M,,", fix as u8, if fix { 14 } else { 2 }),
    ]
    .iter()
    .flat_map(|z| format!("${z}*{:02X}\r\n", z.bytes().fold(0, |a, b| a ^ b)).into_bytes())
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datum_stimmt() {
        assert_eq!(datum(START_UTC), (2026, 12, 25, 13, 20, 0));
        assert_eq!(datum(951_782_400.0), (2000, 2, 29, 0, 0, 0));
    }

    #[test]
    fn gps_hoert_auf_valset() {
        let mut g = Gps::neu();
        g.ein = ubx(0x06, 0x8A, &[0, 1, 0, 0, 1, 0, 0x21, 0x30, 100, 0]);
        assert_eq!(g.befehle(), ubx(0x05, 1, &[0x06, 0x8A]));
        assert_eq!(g.abstand, 0.1);
    }

    #[test]
    fn nmea_pruefsumme() {
        let z = String::from_utf8(nmea(START_UTC, true, 10.0, 90.0, 100.0, 51.3, 9.5)).unwrap();
        assert!(z.starts_with("$GNRMC,132000.00,A,5118.00000,N,00930.00000,E,19.438,90.00,251226"), "{z}");
    }
}
