//! Ein 1-Wire-Bus mit seinen Fühlern, und wie weit der Chip laufen darf,
//! ohne dass eine Antwort zu spät kommt.
//!
//! Der Master zieht für einen Lese-Slot nur rund 2 µs; bis dahin muss der
//! Fühler übernommen haben. Darum steht der Chip in dieser Zeit alle 1 µs an.
//! Damit das nicht jede Millisekunde Emulation tausend Schritte kostet, merkt
//! sich der Bus den kürzesten Abstand zweier Flanken je Gesprächsphase und
//! läuft bis kurz davor in einem Zug.
//!
//! Und noch eine Eigenheit: Hat ein Bauteil einen Pin je getrieben, sieht der
//! Empfänger des Chips dort nur noch das Bauteil, nicht mehr den Chip selbst.
//! Auf der echten Leitung sieht er beide. Darum spiegelt der Bus zurück, was
//! der Chip an Startpulsen und Resets sendet.

use crate::ds18b20::Ds18b20;
use std::collections::BTreeMap;

const FEIN_NS: u64 = 1_000;
/// Kürzer als ein Reset-Puls (480 µs), sonst käme die Anwesenheitsantwort zu spät.
const GROB_NS: u64 = 400_000;
/// Später als das ist die Antwort für den Master nicht mehr zu sehen.
const ZU_SPAET_NS: u64 = 1_500;

/// Kürzer ist ein Schreib- oder Lese-Slot, länger ein Reset-Puls.
const RESET_AB_NS: u64 = 200_000;
/// Ein Lese-Slot beginnt mit 1–15 µs Low; länger ist auch dort ein Reset.
const LESESTART_NS: u64 = 15_000;
/// Was weiter auseinander liegt, ist eine Pause des Programms und kein Slot-Abstand.
const SLOT_MAX_NS: u64 = 3_000_000;
/// So lang steht der Startpuls eines Lese-Slots gespiegelt auf der Leitung.
const EINS_NS: u32 = 1_000;

/// Was der Bus auf die Leitung legt: `hoch` lang nichts, dann ein Tief.
#[derive(Debug, PartialEq)]
pub struct Welle {
    pub hoch_ns: u32,
    pub tief_ns: u32,
}

pub struct Bus {
    pub pin: u32,
    pub fuehler: Vec<(String, Ds18b20)>,
    letzte_flanke: u64,
    abstaende: BTreeMap<(bool, u8), u64>,
    /// War der letzte Slot einer, in dem gelesen wurde?
    las: bool,
    hoch: bool,
    gespiegelt: bool,
    zu_spaet: bool,
    /// Im laufenden Slot hält ein Fühler die Leitung unten.
    gezogen: bool,
    /// Antworten, die der Chip nicht mehr rechtzeitig sah.
    pub verspaetet: u64,
    /// Nie abkürzen.
    pub immer_fein: bool,
}

impl Bus {
    pub fn neu(pin: u32) -> Self {
        Bus {
            pin,
            fuehler: Vec::new(),
            letzte_flanke: 0,
            abstaende: BTreeMap::new(),
            las: false,
            hoch: true,
            gespiegelt: false,
            gezogen: false,
            zu_spaet: false,
            verspaetet: 0,
            immer_fein: false,
        }
    }

    pub fn kurzschluss(&self) -> bool {
        self.fuehler.iter().any(|(_, f)| f.kurzschluss())
    }

    fn antwortet(&self) -> bool {
        !self.kurzschluss() && self.fuehler.iter().any(|(_, f)| f.antwortet())
    }

    fn art(&self) -> (bool, u8) {
        (self.las, self.fuehler.iter().map(|(_, f)| f.phasenart()).max().unwrap_or(0))
    }

    /// Wie weit der Chip von `jetzt` an höchstens laufen darf.
    pub fn schritt(&self, jetzt: u64) -> u64 {
        let seit = jetzt.saturating_sub(self.letzte_flanke);
        if !self.hoch && self.las {
            // Lese-Slot: das Loslassen sofort sehen. Dauert es zu lange, ist es
            // ein Reset, und der ist zu spiegeln, solange der Fühler noch hält.
            match seit {
                0..LESESTART_NS => return FEIN_NS,
                LESESTART_NS..20_000 => return 20_000 - seit,
                _ => {}
            }
        } else if self.antwortet() {
            // Danach ist das Gespräch vorbei. Wandelt der Fühler, liest der
            // Master meist erst nach der Wartezeit wieder.
            let ruhe = if self.art().1 == 3 { 2_000_000 } else { 5_000_000 };
            return match self.abstaende.get(&self.art()) {
                Some(&a) if !self.immer_fein => {
                    // Nach einem Schreib-Slot schwankt der Abstand stärker.
                    let frei = a.saturating_sub((a / 20).max(if self.las { 4_000 } else { 12_000 }));
                    match seit {
                        s if s < frei => frei - s,
                        s if s > ruhe => GROB_NS,
                        _ => FEIN_NS,
                    }
                }
                _ if seit > ruhe && !self.immer_fein => GROB_NS,
                _ if seit > 20_000_000 => GROB_NS,
                _ => FEIN_NS,
            };
        }
        if !self.hoch {
            // Auf das Loslassen warten: nach einem Schreib-Slot (rund 62 µs) oder
            // einem Reset-Puls (ab 480 µs) kommt es wieder auf Mikrosekunden an.
            return match seit {
                0..=64_999 => 65_000 - seit,
                65_000..RESET_AB_NS => 5_000,
                RESET_AB_NS..480_000 => 480_000 - seit,
                _ => 2_000,
            };
        }
        let redet = self.fuehler.iter().any(|(_, f)| f.im_gespraech() && !f.wandelt());
        if redet { 40_000 } else { GROB_NS }
    }

    /// Steht der Chip mitten in einem Reset-Puls? Dann soll der Pin jetzt
    /// auch von außen auf Low (einmal je Puls).
    pub fn reset_spiegeln(&mut self, jetzt: u64) -> bool {
        let ab = if self.las { LESESTART_NS } else { RESET_AB_NS };
        let ja = !self.hoch && !self.gespiegelt && jetzt.saturating_sub(self.letzte_flanke) >= ab;
        self.gespiegelt |= ja;
        ja
    }

    /// Eine Flanke des Chips zur Zeit `t`; er steht inzwischen bei `steht`.
    /// Zurück kommt, was Fühler und Spiegelung ab `steht` auf die Leitung legen.
    pub fn flanke(&mut self, hoch: bool, t: u64, steht: u64) -> Option<Welle> {
        if hoch == self.hoch {
            return None;
        }
        self.hoch = hoch;
        if t < self.letzte_flanke {
            // Der Chip wurde neu gestartet.
            self.letzte_flanke = 0;
            self.las = false;
        }
        let redet = self.fuehler.iter().any(|(_, f)| f.im_gespraech());
        if !hoch {
            let abstand = t - self.letzte_flanke;
            if self.antwortet() && abstand < SLOT_MAX_NS {
                let a = self.abstaende.entry(self.art()).or_insert(abstand);
                *a = abstand.min(*a);
            }
            self.zu_spaet = steht.saturating_sub(t) > ZU_SPAET_NS;
            self.las = self.fuehler.iter().any(|(_, f)| f.liest_gerade());
            self.letzte_flanke = t;
        }
        // Erst beim Loslassen steht fest, dass es ein Lese-Slot war und kein Reset.
        let leseslot = hoch && self.las && t.saturating_sub(self.letzte_flanke) < LESESTART_NS;
        self.verspaetet += (leseslot && self.zu_spaet) as u64;
        let kurz = self.kurzschluss();
        let tiefs = self.fuehler.iter_mut().filter_map(|(_, f)| f.flanke(hoch, t));
        let tief = tiefs.reduce(|(a, da), (b, db)| (a.min(b), da.max(db)));
        let gezogen = std::mem::replace(&mut self.gezogen, !hoch && tief.is_some());
        let spiegel = hoch && std::mem::take(&mut self.gespiegelt);
        if kurz {
            return None;
        }
        match tief {
            Some((ab, tief_ns)) => Some(Welle { hoch_ns: ab.saturating_sub(steht) as u32, tief_ns }),
            // Nach dem Reset meldet sich niemand: nur loslassen.
            None if spiegel => Some(Welle { hoch_ns: 0, tief_ns: 0 }),
            // Startpuls eines Lese-Slots, und niemand zieht: Der Empfänger soll
            // eine 1 lesen. Schon beim Fallen ginge das nicht, denn da kann es
            // noch der Anfang eines Resets sein.
            None if hoch && (self.las || !redet) && !gezogen && t.saturating_sub(self.letzte_flanke) < LESESTART_NS => {
                Some(Welle { hoch_ns: 0, tief_ns: EINS_NS })
            }
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_ruhe_grob_im_leseslot_fein_und_danach_gelernt() {
        let mut b = Bus::neu(10);
        b.fuehler.push(("t1".into(), Ds18b20::neu(1)));
        assert_eq!(b.schritt(0), GROB_NS);
        let us = 1_000;
        let mut t = 1_000 * us;
        let mut slot = |b: &mut Bus, tief: u64, weiter: u64| {
            let a = b.flanke(false, t, t);
            b.flanke(true, t + tief * us, t + tief * us);
            t += weiter * us;
            (a, t)
        };
        let (a, _) = slot(&mut b, 500, 980);
        assert_eq!(a, None, "ein Reset darf keinen Geisterpuls erzeugen");
        // READ ROM: danach sendet der Fühler 0x28, also drei Nullen zuerst.
        for i in 0..8 {
            assert_eq!(b.schritt(0), 40_000);
            slot(&mut b, if 0x33 >> i & 1 == 1 { 2 } else { 62 }, 67);
        }
        let (a, t) = slot(&mut b, 2, 67);
        assert!(a.is_some(), "die erste 0 wird gezogen");
        slot(&mut b, 2, 67);
        slot(&mut b, 2, 67);
        assert!(b.flanke(false, t + 201 * us, t + 201 * us).is_none(), "bei der 1 zieht niemand");
        assert_eq!(b.schritt(t + 202 * us), FEIN_NS);
        let eins = b.flanke(true, t + 203 * us, t + 203 * us);
        assert_eq!(eins, Some(Welle { hoch_ns: 0, tief_ns: EINS_NS }));
        let t = t + 201 * us;
        let frei = b.schritt(t + 10 * us);
        assert!((40 * us..63 * us).contains(&frei), "bis kurz vor die nächste Flanke: {frei}");
        assert_eq!(b.schritt(t + 66 * us), FEIN_NS);
        assert_eq!(b.verspaetet, 0);
    }
}
