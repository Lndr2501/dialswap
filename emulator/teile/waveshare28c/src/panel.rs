//! Das Panel ST7701: Befehle über 3-Draht-SPI (1 Bit D/C, 8 Bit Wert), die
//! Bildpunkte kommen getrennt über den RGB-Bus und liegen beim Steuerprogramm.

use crate::init::REFERENZ;
use esp_part::prelude::*;
use std::collections::BTreeMap;

type Register = BTreeMap<(u8, u8), Vec<u8>>;

#[derive(Default)]
pub struct Panel {
    /// Pegel an RESET (EXIO1) und ob CS (EXIO3) wählt.
    laeuft: bool,
    gewaehlt: bool,
    bank: u8,
    befehl: Option<u8>,
    reg: Register,
    wach: bool,
    an: bool,
    invertiert: bool,
    resets: u32,
    verloren: u32,
    seit_wach_ns: u64,
    warnung: String,
}

/// Ein Befehl mit seinen Daten in die Registertafel; `FF … bank` schaltet um.
fn eintragen(reg: &mut Register, bank: &mut u8, befehl: u8, daten: &[u8]) {
    if befehl == 0xFF {
        if let Some(b) = daten.get(4) {
            *bank = *b;
        }
    } else {
        reg.insert((*bank, befehl), daten.to_vec());
    }
}

/// Nur für die Anzeige: SLPOUT, DISPON und Kollegen sind keine Einstellung.
fn ist_schalter(b: u8) -> bool {
    matches!(b, 0x01 | 0x10 | 0x11 | 0x20 | 0x21 | 0x28 | 0x29)
}

fn soll() -> Register {
    let (mut r, mut bank) = (Register::new(), 0);
    for (b, d) in REFERENZ {
        if !ist_schalter(*b) {
            eintragen(&mut r, &mut bank, *b, d);
        }
    }
    r
}

impl Panel {
    pub fn laufen(&mut self, ns: u64) {
        self.seit_wach_ns = self.seit_wach_ns.saturating_add(ns);
    }

    pub fn leitungen(&mut self, reset_hoch: bool, gewaehlt: bool) {
        if self.laeuft && !reset_hoch {
            let (resets, verloren) = (self.resets + 1, self.verloren);
            *self = Panel { resets, verloren, ..Default::default() };
        }
        self.laeuft = reset_hoch;
        self.gewaehlt = gewaehlt;
    }

    pub fn spi(&mut self, t: &SpiTransfer) {
        // 9-Bit-Wort: D/C in der Befehlsphase, der Wert in der Adressphase,
        // so wie Waveshares Treiber und esp_lcd (3-Draht über GPSPI) senden.
        let phase = |p: &Option<_>| p.as_ref().map(|p: &esp_part::proto::SpiPhase| (p.bits, p.data.clone()));
        let (dc, werte) = match (phase(&t.cmd), phase(&t.addr)) {
            (Some((1, c)), Some((8, a))) => (c.first().is_some_and(|&b| b != 0), a),
            _ => {
                self.warnung = "SPI-Wort ist nicht 1+8 Bit; das Panel versteht es nicht".into();
                self.verloren += 1;
                return;
            }
        };
        if !self.gewaehlt || !self.laeuft {
            self.verloren += 1;
            return;
        }
        for w in werte.into_iter().chain(t.tx.iter().copied()) {
            if dc { self.daten(w) } else { self.kommando(w) }
        }
    }

    fn kommando(&mut self, b: u8) {
        self.befehl = Some(b);
        match b {
            0x01 => {
                let (r, v) = (self.resets + 1, self.verloren);
                *self = Panel { laeuft: true, gewaehlt: true, resets: r, verloren: v, ..Default::default() };
            }
            0x10 => self.wach = false,
            0x11 => {
                self.wach = true;
                self.seit_wach_ns = 0;
            }
            0x20 | 0x21 => self.invertiert = b == 0x21,
            0x28 => self.an = false,
            0x29 => {
                self.an = true;
                if !self.wach || self.seit_wach_ns < 5_000_000 {
                    self.warnung = "DISPON kommt vor oder unter 5 ms nach SLPOUT".into();
                }
            }
            0xFF => {}
            _ => {
                self.reg.insert((self.bank, b), Vec::new());
            }
        }
        if b == 0xFF {
            self.reg.insert((0xFF, 0xFF), Vec::new());
        }
    }

    fn daten(&mut self, w: u8) {
        let Some(b) = self.befehl else { return };
        let k = if b == 0xFF { (0xFF, 0xFF) } else { (self.bank, b) };
        let d = self.reg.entry(k).or_default();
        d.push(w);
        if b == 0xFF && d.len() == 5 {
            self.bank = w;
        }
    }

    /// `ok`, `keine` oder die ersten Abweichungen von Waveshares Sequenz.
    fn vergleich(&self) -> String {
        if self.reg.is_empty() {
            return "keine".into();
        }
        let ab: Vec<String> = soll()
            .iter()
            .filter(|(k, v)| self.reg.get(k) != Some(v))
            .map(|(k, _)| format!("{:02X}/{:02X}{}", k.0, k.1, if self.reg.contains_key(k) { "" } else { "(fehlt)" }))
            .collect();
        match ab.len() {
            0 => "ok".into(),
            n => format!("{n}_abweichungen:{}", ab.iter().take(6).cloned().collect::<Vec<_>>().join(",")),
        }
    }

    pub fn zustand(&self, s: State) -> State {
        let madctl = self.reg.get(&(0, 0x36)).and_then(|d| d.first()).copied().unwrap_or(0);
        s.set("panel_an", self.laeuft && self.wach && self.an)
            .set("panel_reset_gehalten", !self.laeuft)
            .set("panel_wach", self.wach)
            .set("panel_init", self.vergleich())
            .set("panel_invertiert", self.invertiert)
            .set("panel_bgr", madctl & 8 != 0)
            .set("panel_resets", self.resets)
            .set("panel_spi_verloren", self.verloren)
            .set("panel_warnung", if self.warnung.is_empty() { "keine".to_string() } else { self.warnung.replace(' ', "_") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use esp_part::proto::SpiPhase;

    fn wort(p: &mut Panel, dc: bool, w: u8) {
        let ph = |bits, d| Some(SpiPhase { bits, lines: 1, data: vec![d] });
        p.spi(&SpiTransfer { cmd: ph(1, if dc { 0x80 } else { 0 }), addr: ph(8, w), ..Default::default() });
    }
    fn referenz(p: &mut Panel) {
        for (b, d) in REFERENZ {
            if *b == 0x29 {
                p.laufen(120_000_000);
            }
            wort(p, false, *b);
            d.iter().for_each(|w| wort(p, true, *w));
        }
    }
    fn lies(p: &Panel, k: &str) -> String {
        p.zustand(State::new()).get(k).unwrap().to_string()
    }

    #[test]
    fn mit_reset_und_cs_geht_es_an() {
        let mut p = Panel::default();
        p.leitungen(true, true);
        referenz(&mut p);
        assert_eq!((lies(&p, "panel_an"), lies(&p, "panel_init")), ("true".into(), "ok".into()));
        assert_eq!(lies(&p, "panel_warnung"), "keine");
        p.leitungen(false, true);
        p.leitungen(true, true);
        assert_eq!((lies(&p, "panel_an"), lies(&p, "panel_init")), ("false".into(), "keine".into()));
    }

    #[test]
    fn ohne_cs_bleibt_es_dunkel() {
        let mut p = Panel::default();
        p.leitungen(true, false);
        referenz(&mut p);
        assert_eq!(lies(&p, "panel_an"), "false");
        assert_ne!(lies(&p, "panel_spi_verloren"), "0");
    }

    #[test]
    fn ein_falsches_byte_faellt_auf() {
        let mut p = Panel::default();
        p.leitungen(true, true);
        referenz(&mut p);
        p.reg.get_mut(&(0x11, 0xB0)).unwrap()[0] = 0;
        assert_eq!(lies(&p, "panel_init"), "1_abweichungen:11/B0");
    }
}
