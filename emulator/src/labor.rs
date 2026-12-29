//! Der Prüfstand: beide Chips im Gleichschritt, die Leitung dazwischen und
//! die Schritte, die Mensch, Agent und Testdatei gleichermaßen benutzen.

use crate::auto::{Auto, AutoPlan};
use crate::chip::{bauordner, Anschluss, Chip, ChipPlan, Sicht};
use crate::{bild, Erg};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const TAKT_NS: u64 = 1_000_000;

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Brett {
    pub chip: BTreeMap<String, ChipPlan>,
    #[serde(default)]
    pub leitung: Option<LeitungPlan>,
    #[serde(default)]
    pub auto: Option<AutoPlan>,
}

/// UART zwischen zwei Chips; die Pins nennt jeder von sich aus.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct LeitungPlan {
    pub a: String,
    pub a_tx: u32,
    pub a_rx: u32,
    pub b: String,
    pub b_tx: u32,
    pub b_rx: u32,
}

struct Leitung {
    /// Chip-Nummern und Sendepins beider Enden.
    ende: [(usize, u32); 2],
    verbunden: bool,
    baud: [Option<f64>; 2],
    geprueft_ns: u64,
    bytes: [u64; 2],
    letzte_zeile: [String; 2],
    rest: [Vec<u8>; 2],
    verstuemmelt: u64,
}

pub struct Labor {
    pub chips: Vec<Chip>,
    leitung: Option<Leitung>,
    pub auto: Option<Auto>,
    pub zeit_ns: u64,
    begonnen: Instant,
    gerechnet: Duration,
    /// Bis zu welcher Konsolenzeile jedes Chips `warte_auf` schon geschaut hat.
    gelesen: Vec<usize>,
}

pub fn lies_brett(pfad: &Path) -> Erg<Brett> {
    let t = std::fs::read_to_string(pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
    let mut b: Brett = toml::from_str(&t).map_err(|e| format!("{}: {e}", pfad.display()))?;
    let ordner = pfad.parent().unwrap_or(Path::new("."));
    for c in b.chip.values_mut() {
        let p = ordner.join(&c.firmware);
        c.firmware = p.canonicalize().unwrap_or(p);
    }
    Ok(b)
}

fn text(s: &Value, k: &str) -> Erg<String> {
    match s.get(k) {
        Some(Value::String(t)) => Ok(t.clone()),
        Some(Value::Null) | None => Err(format!("Angabe „{k}“ fehlt")),
        Some(v) => Ok(v.to_string()),
    }
}

fn zahl(s: &Value, k: &str) -> Option<f64> {
    s.get(k).and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()))
}

const ABSTURZ: &[&str] = &[
    "Guru Meditation Error", "abort() was called", "assert failed", "Stack smashing", "stack overflow in task",
    "CORRUPT HEAP", "Task watchdog got triggered", "ESP_ERROR_CHECK failed",
];

impl Labor {
    pub fn neu(brett: Brett, wurzel: &Path, arbeit: &Path, fein: bool) -> Erg<Self> {
        let namen: Vec<String> = brett.chip.keys().cloned().collect();
        let nr = |n: &str| namen.iter().position(|x| x == n).ok_or(format!("leitung: Chip „{n}“ gibt es nicht"));
        let leitung = match &brett.leitung {
            Some(l) => Some(Leitung {
                ende: [(nr(&l.a)?, l.a_tx), (nr(&l.b)?, l.b_tx)],
                verbunden: true,
                baud: [None; 2],
                geprueft_ns: 0,
                bytes: [0; 2],
                letzte_zeile: Default::default(),
                rest: Default::default(),
                verstuemmelt: 0,
            }),
            None => None,
        };
        let mut chips = Vec::new();
        for (name, plan) in brett.chip {
            let uart = brett.leitung.as_ref().and_then(|l| {
                if l.a == name { Some((l.a_tx, l.a_rx)) } else if l.b == name { Some((l.b_tx, l.b_rx)) } else { None }
            });
            let mut an = Anschluss::default();
            if let Some(a) = &brett.auto {
                if a.sensor == name {
                    an = Anschluss { impuls: Some(a.zuendung), spannung: Some(a.batterie), seriell: Some((a.gps_tx, a.gps_rx)), lage: false };
                }
                an.lage = a.display == name;
            }
            let bau = bauordner(&plan, wurzel, &name);
            chips.push(Chip::neu(&name, plan, &bau, &arbeit.join(&name), wurzel, uart, &an, fein)?);
        }
        let gelesen = vec![0; chips.len()];
        Ok(Labor { chips, leitung, auto: brett.auto.map(Auto::neu), zeit_ns: 0, begonnen: Instant::now(), gerechnet: Duration::ZERO, gelesen })
    }

    fn chip(&self, name: &str) -> Erg<usize> {
        self.chips.iter().position(|c| c.name == name).ok_or_else(|| {
            let n: Vec<_> = self.chips.iter().map(|c| c.name.as_str()).collect();
            format!("Chip „{name}“ gibt es nicht, nur: {}", n.join(", "))
        })
    }

    /// Alle Chips eine Millisekunde (oder weniger) weiter, dann die Leitung.
    fn takt(&mut self, ns: u64) -> Erg<()> {
        if let Some(a) = &mut self.auto {
            a.takt(ns, &mut self.chips)?;
        }
        for c in &mut self.chips {
            c.beginne(ns)?;
        }
        for c in &mut self.chips {
            c.beende()?;
        }
        self.zeit_ns += ns;
        self.uebertrage()
    }

    fn uebertrage(&mut self) -> Erg<()> {
        let Some(l) = &mut self.leitung else { return Ok(()) };
        for von in 0..2 {
            let daten = std::mem::take(&mut self.chips[l.ende[von].0].uart_aus);
            if daten.is_empty() {
                continue;
            }
            l.bytes[von] += daten.len() as u64;
            for &b in &daten {
                if b == b'\n' {
                    l.letzte_zeile[von] = String::from_utf8_lossy(&std::mem::take(&mut l.rest[von])).trim().into();
                } else if l.rest[von].len() < 512 {
                    l.rest[von].push(b);
                }
            }
            if l.geprueft_ns <= self.zeit_ns || l.baud.contains(&None) {
                l.geprueft_ns = self.zeit_ns + 5_000_000_000;
                for i in 0..2 {
                    l.baud[i] = self.chips[l.ende[i].0].baud(l.ende[i].1)?;
                }
            }
            if !l.verbunden {
                continue;
            }
            // Über 4 % Abweichung liest ein UART Müll; auf dem Tisch auch.
            let daten = match l.baud {
                [Some(a), Some(b)] if (a / b - 1.0).abs() > 0.04 => {
                    l.verstuemmelt += daten.len() as u64;
                    daten.iter().map(|b| b.rotate_left(3) ^ 0xA5 | 0x80).collect()
                }
                _ => daten,
            };
            self.chips[l.ende[1 - von].0].uart_ein(daten)?;
        }
        Ok(())
    }

    /// Lässt alles `ns` laufen; mit `echtzeit` nicht schneller als die Wanduhr.
    fn laufe(&mut self, ns: u64, echtzeit: bool, mut bis: impl FnMut(&mut Self) -> bool) -> Erg<bool> {
        let (t0, start, ende) = (Instant::now(), self.zeit_ns, self.zeit_ns + ns);
        let mut da = bis(self);
        while !da && self.zeit_ns < ende {
            self.takt(TAKT_NS.min(ende - self.zeit_ns))?;
            if echtzeit {
                let soll = Duration::from_nanos(self.zeit_ns - start);
                std::thread::sleep(soll.saturating_sub(t0.elapsed()));
            }
            da = bis(self);
        }
        self.gerechnet += t0.elapsed();
        Ok(da)
    }

    /// Zeilennummern der Absturzmeldungen.
    fn abstuerze(&self, c: usize) -> Vec<usize> {
        let z = &self.chips[c].zeilen;
        (0..z.len()).filter(|&i| ABSTURZ.iter().any(|a| z[i].text.contains(a))).collect()
    }

    /// Was auf dem Tisch nicht ginge oder am Ergebnis zweifeln lässt.
    pub fn warnungen(&self) -> Vec<String> {
        let mut w = Vec::new();
        for (i, c) in self.chips.iter().enumerate() {
            let a = self.abstuerze(i);
            if let Some(&z) = a.first() {
                let ort = c.absturzort(z);
                let ort = if ort.is_empty() { String::new() } else { format!(" Ort: {}", ort.join(" < ")) };
                w.push(format!("{}: {} Absturzmeldung(en), die erste: {:.0} ms: {}{ort}", c.name, a.len(), c.zeilen[z].ms, c.zeilen[z].text));
            }
            if c.eigene_neustarts > 0 {
                w.push(format!("{}: {} Neustart(s) von selbst", c.name, c.eigene_neustarts));
            }
            let spaet: u64 = c.busse.iter().map(|b| b.verspaetet).sum();
            if spaet > 0 {
                w.push(format!("{}: {spaet} 1-Wire-Antwort(en) kamen im Prüfstand zu spät; Lauf mit --fein wiederholen", c.name));
            }
        }
        if let Some(l) = &self.leitung {
            let [a, b] = l.ende.map(|(i, _)| self.chips[i].name.clone());
            if l.verstuemmelt > 0 {
                let r = l.baud.map(|b| b.map_or("?".into(), |b| format!("{b:.0}")));
                w.push(format!("Leitung: Baudraten passen nicht ({a} {}, {b} {}), {} Byte verstümmelt", r[0], r[1], l.verstuemmelt));
            }
            for (von, nach) in [(0, 1), (1, 0)] {
                if l.verbunden && l.bytes[von] > 0 && l.baud[nach].is_none() {
                    w.push(format!("Leitung: {} sendet, aber {} hat an GPIO {} keinen UART", [&a, &b][von], [&a, &b][nach], l.ende[nach].1));
                }
            }
            for (i, c) in self.chips.iter().enumerate() {
                // Hängt die Leitung am UART der Konsole, verbindet der Emulator sie nicht.
                let log = std::fs::read_to_string(c.arbeit.join("emulator.log")).unwrap_or_default();
                let verdrahtet = log.lines().any(|z| z.contains("UART") && z.contains("is wired to a part now"));
                if c.uhr_ns > 2_000_000_000 && l.ende.iter().any(|e| e.0 == i) && log.contains("is the console, so tcp:") && !verdrahtet {
                    w.push(format!("{}: Die Konsole belegt den UART der Leitung. CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG=y setzen.", c.name));
                }
            }
        }
        w
    }

    fn teil(&mut self, adresse: &str) -> Erg<Value> {
        if adresse == "auto" {
            return Ok(self.auto.as_ref().ok_or("Am Brett steht kein Auto")?.zustand());
        }
        if let Some(c) = adresse.strip_suffix(".werte") {
            return Ok(Value::Object(self.chips[self.chip(c)?].werte()));
        }
        let (c, t) = adresse.split_once('.').ok_or("Bauteil als CHIP.TEIL angeben, z. B. sensor.t1")?;
        let i = self.chip(c)?;
        let chip = &mut self.chips[i];
        if let Some((_, f)) = chip.busse.iter().flat_map(|b| &b.fuehler).find(|(n, _)| n == t) {
            return Ok(f.zustand());
        }
        if !chip.plan.bauteile.contains_key(t) {
            let mut n: Vec<_> = chip.plan.bauteile.keys().cloned().collect();
            n.extend(chip.busse.iter().flat_map(|b| &b.fuehler).map(|(n, _)| n.clone()));
            return Err(format!("{c} hat kein Bauteil „{t}“, nur: {}", n.join(", ")));
        }
        let mut m = Map::new();
        for paar in chip.steuer(&format!("part {t} state"))?.split(' ') {
            if let Some((k, v)) = paar.split_once('=') {
                m.insert(k.into(), serde_json::from_str(v).unwrap_or_else(|_| json!(v)));
            }
        }
        Ok(Value::Object(m))
    }

    fn setze(&mut self, adresse: &str, eingabe: &str) -> Erg<Value> {
        self.teil(adresse)?;
        let (c, t) = adresse.split_once('.').unwrap();
        let i = self.chip(c)?;
        let chip = &mut self.chips[i];
        if chip.busse.iter().flat_map(|b| &b.fuehler).any(|(n, _)| n == t) {
            chip.fuehler_eingabe(t, eingabe)?;
        } else {
            let vorher = self.teil(adresse)?;
            // Zahlen heißen bei den .wasm-Teilen `set:name=wert`.
            let e = if eingabe.contains('=') { format!("set:{eingabe}") } else { eingabe.to_string() };
            self.chips[i].steuer(&format!("part {t} input {e}"))?;
            self.takt(TAKT_NS)?;
            if self.teil(adresse)? == vorher {
                return Ok(json!({"teil": adresse, "hinweis": "Eingabe hat nichts verändert (Name richtig?)", "zustand": vorher}));
            }
        }
        Ok(json!({"teil": adresse, "zustand": self.teil(adresse)?}))
    }

    /// Das nächste Bild für Webseite und Film, meist in rund 20 ms.
    pub fn schnellbild(&mut self) -> Erg<Vec<u8>> {
        let i = self.chips.iter().position(|c| c.hat_display()).ok_or("Kein Chip mit Display am Brett")?;
        match self.chips[i].schnellbild()? {
            Some(b) => Ok(b),
            None => Ok(self.vollbild(None, false)?.0),
        }
    }

    fn bild(&mut self, chip: Option<String>, datei: &Path, roh: bool) -> Erg<Value> {
        let (rgb, mut aus) = self.vollbild(chip, roh)?;
        bild::speichere(datei, &rgb)?;
        aus["bild"] = json!(datei);
        Ok(aus)
    }

    /// Bild und alles, was daran zu prüfen ist.
    pub fn vollbild(&mut self, chip: Option<String>, roh: bool) -> Erg<(Vec<u8>, Value)> {
        let i = match chip {
            Some(c) => self.chip(&c)?,
            None => self.chips.iter().position(|c| c.hat_display()).ok_or("Kein Chip mit Display am Brett")?,
        };
        let teil = self.chips[i].plan.bauteile.iter().find(|(_, m)| *m == "waveshare28c").map(|(n, _)| n.clone());
        let z = self.teil(&format!("{}.{}", self.chips[i].name, teil.ok_or("Dieser Chip hat kein Display")?))?;
        let mut fehler = Vec::new();
        let an = |k: &str| z[k].as_bool() == Some(true);
        let mut g = self.chips[i].gdb()?;
        let mut b = match bild::lies(&mut g) {
            Ok(b) => b,
            Err(e) => bild::Bild { rgb: vec![0; bild::BREITE * bild::HOEHE * 3], weg: None, fehler: vec![e], werte: json!({}) },
        };
        let ausgang = g.wort(0x6000_4020)? >> 6 & 1 == 1;
        let ausgabe = g.wort(0x6000_456C)? & 0x1FF;
        let pegel = g.wort(0x6000_4004)? >> 6 & 1 == 1;
        drop(g);
        // Ohne PWM zählt der Pegel des Pins.
        let licht = if ausgang && ausgabe == 256 { if pegel { 100.0 } else { 0.0 } } else { z["beleuchtung_prozent"].as_f64().unwrap_or(0.0) };
        if !an("panel_an") {
            fehler.push(match (an("panel_reset_gehalten"), z["panel_spi_verloren"].as_u64() > Some(0), an("panel_wach")) {
                (true, ..) => "Panel dunkel: Reset (EXIO1) wird gehalten".to_string(),
                (_, true, false) => "Panel dunkel: SPI-Befehle kamen ohne Chip-Select (EXIO3) oder während Reset".into(),
                (.., false) => "Panel dunkel: SLPOUT (0x11) fehlt".into(),
                _ => "Panel dunkel: DISPON (0x29) fehlt".into(),
            });
        } else if z["panel_init"] != "ok" {
            fehler.push(format!("Panel-Start weicht von Waveshare ab: {}", z["panel_init"].as_str().unwrap_or("?")));
        }
        if licht <= 0.0 {
            fehler.push("Beleuchtung (GPIO 6) ist aus".into());
        }
        if let Some(w) = z["panel_warnung"].as_str().filter(|w| *w != "keine") {
            fehler.push(w.replace('_', " "));
        }
        let sichtbar = an("panel_an") && licht > 0.0;
        let sicht = Sicht { invertiert: an("panel_invertiert"), bgr: an("panel_bgr"), sichtbar };
        if !sichtbar && !roh {
            b.rgb.fill(0);
        } else {
            sicht.zeige(&mut b.rgb);
        }
        let alt = self.chips[i].bildweg.take();
        self.chips[i].bildweg = b.weg.take().map(|mut w| {
            if let Some((a, _)) = &alt {
                w.lerne(a);
            }
            (w, sicht)
        });
        fehler.extend(b.fehler);
        let farben = b.rgb.chunks(3).collect::<std::collections::HashSet<_>>().len();
        let mut aus = json!({
            "sichtbar": sichtbar, "beleuchtung_prozent": licht,
            "farben": farben, "fehler": fehler,
        });
        aus.as_object_mut().unwrap().extend(b.werte.as_object().cloned().unwrap_or_default());
        Ok((b.rgb, aus))
    }

    /// Ein Takt für die Webseite.
    pub fn vor(&mut self) -> Erg<()> {
        self.takt(TAKT_NS)
    }

    /// Wie `status`, aber ohne die Bauteile im Emulator: deren Abfrage kostet
    /// je 50 ms.
    pub fn kurzstand(&self) -> Value {
        let mut fuehler = Map::new();
        for (n, f) in self.chips.iter().flat_map(|c| &c.busse).flat_map(|b| &b.fuehler) {
            fuehler.insert(n.clone(), f.zustand());
        }
        json!({
            "zeit_ms": self.zeit_ns / 1_000_000,
            "fuehler": fuehler,
            "kabel": self.leitung.as_ref().map(|l| l.verbunden),
            "warnungen": self.warnungen(),
            "auto": self.auto.as_ref().map(Auto::zustand),
            "werte": self.auto.as_ref().and_then(|a| self.chips.iter().find(|c| c.name == a.plan.display)).map(Chip::werte),
        })
    }

    pub fn status(&mut self) -> Erg<Value> {
        let mut chips = Map::new();
        for i in 0..self.chips.len() {
            let namen: Vec<String> = {
                let c = &self.chips[i];
                c.busse.iter().flat_map(|b| &b.fuehler).map(|(n, _)| n.clone()).chain(c.plan.bauteile.keys().cloned()).collect()
            };
            let mut teile = Map::new();
            for n in namen {
                let z = self.teil(&format!("{}.{n}", self.chips[i].name))?;
                teile.insert(n, z);
            }
            let c = &self.chips[i];
            chips.insert(c.name.clone(), json!({
                "typ": c.plan.typ, "firmware": c.firmware, "seit_neustart_ms": c.uhr_ns / 1_000_000,
                "neustarts": c.neustarts, "zeilen": c.zeilen.len(),
                "letzte_zeile": c.zeilen.last().map(|z| z.text.clone()), "teile": teile,
            }));
        }
        let gerechnet = self.gerechnet.as_secs_f64();
        let mut aus = json!({
            "zeit_ms": self.zeit_ns / 1_000_000,
            "tempo": if gerechnet > 0.0 { (self.zeit_ns as f64 / 1e9 / gerechnet * 10.0).round() / 10.0 } else { 0.0 },
            "chips": chips,
        });
        if let Some(l) = &self.leitung {
            let [a, b] = l.ende.map(|(i, _)| self.chips[i].name.clone());
            aus["leitung"] = json!({
                "verbunden": l.verbunden,
                format!("{a}_sendet"): {"bytes": l.bytes[0], "letzte_zeile": l.letzte_zeile[0], "baud": l.baud[0].map(f64::round)},
                format!("{b}_sendet"): {"bytes": l.bytes[1], "letzte_zeile": l.letzte_zeile[1], "baud": l.baud[1].map(f64::round)},
            });
        }
        aus["warnungen"] = json!(self.warnungen());
        Ok(aus)
    }

    pub fn laufzeit(&self) -> Value {
        json!({
            "emuliert_s": self.zeit_ns as f64 / 1e9,
            "gedauert_s": (self.begonnen.elapsed().as_secs_f64() * 100.0).round() / 100.0,
        })
    }

    /// Ein Schritt, wie ihn die Testdatei und die Befehlszeile schicken.
    pub fn schritt(&mut self, s: &Value, ordner: &Path) -> Erg<Value> {
        let o = s.as_object().ok_or("Schritt ist keine Tabelle")?;
        let pfad = |p: String| -> PathBuf { ordner.join(p) };
        let was = ["laufe", "warte_auf", "nicht", "setze", "pruefe", "bild", "neustart", "tippe", "sende", "leitung", "log", "status", "auto", "handy", "hole", "stimmt", "film"]
            .into_iter().find(|k| o.contains_key(*k)).ok_or(format!("Unbekannter Schritt: {s}"))?;
        let zeit = |l: &Labor| l.zeit_ns / 1_000_000;
        match was {
            "laufe" => {
                let ms = zahl(s, "laufe").filter(|m| *m >= 0.0).ok_or("laufe: Millisekunden angeben")?;
                self.laufe((ms * 1e6) as u64, s["echtzeit"] == true, |_| false)?;
                Ok(json!({"zeit_ms": zeit(self), "warnungen": self.warnungen()}))
            }
            "warte_auf" => {
                let (c, t) = (self.chip(&text(s, "chip")?)?, text(s, "warte_auf")?);
                let ms = zahl(s, "ms").unwrap_or(10_000.0);
                let mut ab = self.gelesen[c];
                let mut fund = None;
                self.laufe((ms * 1e6) as u64, false, |l| {
                    let z = &l.chips[c].zeilen;
                    fund = z[ab..].iter().find(|z| z.text.contains(&t)).cloned();
                    ab = z.len();
                    fund.is_some()
                })?;
                let letzte: Vec<_> = self.chips[c].zeilen.iter().rev().take(5).map(|z| z.text.clone()).collect();
                let f = fund.ok_or_else(|| {
                    format!("„{t}“ kam in {ms} ms nicht. Letzte Zeilen: {}", letzte.into_iter().rev().collect::<Vec<_>>().join(" | "))
                })?;
                self.gelesen[c] = f.nr + 1;
                Ok(json!({"zeile": f.text, "ms_seit_neustart": f.ms, "zeit_ms": zeit(self)}))
            }
            "nicht" => {
                let (c, t) = (self.chip(&text(s, "chip")?)?, text(s, "nicht")?);
                match self.chips[c].zeilen.iter().find(|z| z.text.contains(&t)) {
                    Some(z) => Err(format!("„{t}“ steht im Protokoll ({:.0} ms): {}", z.ms, z.text)),
                    None => Ok(json!({"nicht": t})),
                }
            }
            "setze" => self.setze(&text(s, "setze")?, &text(s, "eingabe")?),
            "pruefe" => {
                let (adr, feld) = (text(s, "pruefe")?, text(s, "feld")?);
                let quelle = if adr == "leitung" { self.status()?["leitung"].clone() } else { self.teil(&adr)? };
                let v = feld.split('.').try_fold(&quelle, |v, k| v.get(k));
                let v = v.ok_or_else(|| format!("{adr} hat kein Feld „{feld}“: {quelle}"))?.clone();
                let nackt = |v: &Value| v.as_str().map_or(v.to_string(), str::to_string);
                if let Some(soll) = s.get("ist") {
                    let gleich = match (v.as_f64(), soll.as_f64()) { (Some(a), Some(b)) => a == b, _ => nackt(&v) == nackt(soll) };
                    if !gleich {
                        return Err(format!("{adr}.{feld} ist {v}, soll {soll}"));
                    }
                }
                if zahl(s, "min").is_some_and(|m| v.as_f64().is_none_or(|v| v < m)) || zahl(s, "max").is_some_and(|m| v.as_f64().is_none_or(|v| v > m)) {
                    return Err(format!("{adr}.{feld} ist {v}, erlaubt {}..{}", s["min"], s["max"]));
                }
                Ok(json!({"teil": adr, "feld": feld, "wert": v}))
            }
            "bild" => {
                let r = self.bild(o.get("chip").and_then(Value::as_str).map(Into::into), &pfad(text(s, "bild")?), s["roh"] == true)?;
                if s["sichtbar"] == true && (r["sichtbar"] != true || r["fehler"].as_array().is_some_and(|f| !f.is_empty())) {
                    return Err(format!("Anzeige nicht in Ordnung: {}", r["fehler"]));
                }
                if let Some(v) = o.get("vergleiche") {
                    let soll = std::fs::read(pfad(nackter(v))).map_err(|e| format!("Vergleichsbild: {e}"))?;
                    let ist = std::fs::read(pfad(text(s, "bild")?)).map_err(|e| e.to_string())?;
                    if soll != ist {
                        return Err(format!("Bild weicht vom Vergleichsbild {v} ab"));
                    }
                }
                Ok(r)
            }
            "neustart" => {
                let c = self.chip(&text(s, "neustart")?)?;
                self.gelesen[c] = self.chips[c].zeilen.len();
                self.chips[c].neustart()?;
                self.laufe(TAKT_NS, false, |_| false)?;
                Ok(json!({"neustart": self.chips[c].name, "zeit_ms": zeit(self)}))
            }
            "auto" => {
                let a = self.auto.as_mut().ok_or("Am Brett steht kein Auto")?;
                let (funk, d) = (a.eingabe(&text(s, "auto")?)?, a.plan.display.clone());
                let d = self.chip(&d)?;
                for z in funk {
                    self.chips[d].tippe(&format!("{z}\n"))?;
                }
                self.teil("auto")
            }
            // Eine Zeile, wie sie später vom Handy käme.
            "handy" => {
                let d = self.auto.as_ref().ok_or("Am Brett steht kein Auto")?.plan.display.clone();
                let (d, z) = (self.chip(&d)?, text(s, "handy")?.replace(['\n', '\r'], " "));
                self.chips[d].tippe(&format!("{z}\n"))?;
                Ok(json!({"handy": z}))
            }
            // Wie das Handy im WLAN des Displays: GET, mit `schicke` POST.
            "hole" => {
                let port = self.chips.iter().find_map(|c| c.web_port).ok_or("Kein Chip mit `web` am Brett")?;
                let (pfad, schicke) = (text(s, "hole")?, o.get("schicke").map(nackter));
                let faden = std::thread::spawn(move || {
                    let kopf = if schicke.is_some() { "X-W124: 1\r\n" } else { "" };
                    hole(port, if schicke.is_some() { "POST" } else { "GET" }, &pfad, kopf, schicke.unwrap_or_default().as_bytes())
                });
                self.laufe((zahl(s, "ms").unwrap_or(5000.0) * 1e6) as u64, true, |_| faden.is_finished())?;
                if !faden.is_finished() {
                    return Err("Der Webserver antwortet nicht".into());
                }
                let a = faden.join().map_err(|_| "hole gescheitert")?.map_err(|e| e.to_string())?;
                let a = String::from_utf8_lossy(&a).into_owned();
                if let Some(t) = o.get("enthaelt").map(nackter).filter(|t| !a.contains(t.as_str())) {
                    return Err(format!("„{t}“ steht nicht in der Antwort: {}", a.chars().take(400).collect::<String>()));
                }
                Ok(json!({"antwort": a.chars().take(3000).collect::<String>()}))
            }
            // Weiß das Display, was am Auto wirklich los ist?
            "stimmt" => {
                let k = text(s, "stimmt")?;
                let d = format!("{}.werte", self.auto.as_ref().ok_or("Am Brett steht kein Auto")?.plan.display);
                let hol = |v: Value| v.get(&k).and_then(Value::as_f64).ok_or(format!("„{k}“ gibt es nicht"));
                let (ist, soll) = (hol(self.teil(&d)?)?, hol(self.teil("auto")?)?);
                if (ist - soll).abs() > zahl(s, "toleranz").unwrap_or(0.0) {
                    return Err(format!("{k}: Display sagt {ist}, in Wahrheit {soll}"));
                }
                Ok(json!({"stimmt": k, "display": ist, "wahrheit": soll}))
            }
            // Verlustfrei mitschneiden, alle 40 ms Autozeit ein Bild.
            "film" => {
                let datei = pfad(text(s, "film")?);
                let ms = zahl(s, "ms").ok_or("film: ms angeben")? as u64;
                let mut f = std::process::Command::new("ffmpeg")
                    .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "480x480", "-r", "25", "-i", "-"])
                    .args(["-c:v", "libx264rgb", "-crf", "0", "-preset", "ultrafast"]).arg(&datei)
                    .stdin(std::process::Stdio::piped()).spawn().map_err(|e| format!("ffmpeg: {e}"))?;
                let mut ein = f.stdin.take().unwrap();
                let mut neben = Vec::new();
                let mut licht = json!(0);
                for n in 0..ms / 40 {
                    // Helligkeit nur jede halbe Sekunde: Sie abzufragen dauert.
                    let b = if n % 12 == 0 {
                        let (b, r) = self.vollbild(None, false)?;
                        licht = r["beleuchtung_prozent"].clone();
                        b
                    } else {
                        self.schnellbild()?
                    };
                    std::io::Write::write_all(&mut ein, &b).map_err(|e| format!("ffmpeg: {e}"))?;
                    neben.push(json!({"licht": licht, "auto": self.auto.as_ref().map(Auto::zustand)}).to_string());
                    self.laufe(40 * TAKT_NS, false, |_| false)?;
                }
                drop(ein);
                if !f.wait().map_err(|e| e.to_string())?.success() {
                    return Err("ffmpeg ist gescheitert".into());
                }
                std::fs::write(datei.with_extension("jsonl"), neben.join("\n")).map_err(|e| e.to_string())?;
                Ok(json!({"film": datei, "bilder": ms / 40}))
            }
            "tippe" => {
                let c = self.chip(&text(s, "chip")?)?;
                self.chips[c].tippe(&text(s, "tippe")?)?;
                Ok(json!({"getippt": true}))
            }
            "sende" => {
                let c = self.chip(&text(s, "chip")?)?;
                let t = text(s, "sende")?;
                self.chips[c].uart_ein(t.clone().into_bytes())?;
                Ok(json!({"an": self.chips[c].name, "bytes": t.len()}))
            }
            "leitung" => {
                let l = self.leitung.as_mut().ok_or("Am Brett ist keine Leitung")?;
                l.verbunden = match text(s, "leitung")?.as_str() {
                    "verbinden" => true,
                    "trennen" => false,
                    x => return Err(format!("leitung: verbinden oder trennen, nicht „{x}“")),
                };
                Ok(json!({"verbunden": l.verbunden}))
            }
            "log" => {
                let c = self.chip(&text(s, "log")?)?;
                let ab = zahl(s, "ab").map(|v| v as usize);
                let z = &self.chips[c].zeilen;
                let n = zahl(s, "zeilen").unwrap_or(40.0) as usize;
                let von = ab.unwrap_or(z.len().saturating_sub(n)).min(z.len());
                let zeilen: Vec<Value> = z[von..].iter().take(n).map(|z| json!([z.ms.round(), z.text])).collect();
                Ok(json!({"chip": self.chips[c].name, "ab": von, "naechste": von + zeilen.len(), "zeilen": zeilen}))
            }
            _ => self.status(),
        }
    }
}

/// Eine Anfrage an den Webserver eines Chips, zurück kommt alles samt Kopf.
pub fn hole(port: u16, art: &str, pfad: &str, kopf: &str, inhalt: &[u8]) -> std::io::Result<Vec<u8>> {
    use std::io::{Read, Write};
    let mut v = std::net::TcpStream::connect(("127.0.0.1", port))?;
    // Vor dem WLAN nimmt der Emulator Anfragen an und lässt sie liegen.
    v.set_read_timeout(Some(Duration::from_secs(3)))?;
    write!(v, "{art} {pfad} HTTP/1.1\r\nHost: w124\r\n{kopf}Content-Length: {}\r\n\r\n", inhalt.len())?;
    v.write_all(inhalt)?;
    // Der Chip hält die Verbindung offen: nur lesen, was er ankündigt.
    let mut a = Vec::new();
    let mut stueck = [0; 4096];
    loop {
        if let Some(k) = a.windows(4).position(|w| w == b"\r\n\r\n") {
            let kopf = String::from_utf8_lossy(&a[..k]).to_ascii_lowercase();
            let n = kopf.lines().find_map(|z| z.strip_prefix("content-length:")?.trim().parse::<usize>().ok()).unwrap_or(0);
            // In Stücken geschickt (Fahrtenbuch): Das leere Stück ist das Ende.
            let fertig = !kopf.contains("transfer-encoding: chunked") || a[k + 2..].ends_with(b"\r\n0\r\n\r\n");
            if fertig && a.len() >= k + 4 + n {
                return Ok(a);
            }
        }
        let n = v.read(&mut stueck)?;
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        a.extend(&stueck[..n]);
    }
}

fn nackter(v: &Value) -> String {
    v.as_str().map_or(v.to_string(), str::to_string)
}
