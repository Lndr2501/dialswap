//! Das Bild auf dem runden Display, so wie es aus dem Chip kommt: Der
//! RGB-Block wird über seine DMA-Kette bis zum Bildspeicher verfolgt, und
//! jede Datenleitung zählt so, wie die Firmware sie auf die Pins gelegt hat.

use crate::gdb::Sitzung;
use crate::Erg;
use serde_json::{json, Value};

pub const BREITE: usize = 480;
pub const HOEHE: usize = 480;
/// Panel-Eingang B0..B4, G0..G5, R0..R4 → GPIO (Schaltplan Waveshare 2.8C).
const DATEN: [u32; 16] = [5, 45, 48, 47, 21, 14, 13, 12, 11, 10, 9, 46, 3, 8, 18, 17];
/// DE, HSYNC, VSYNC, PCLK: GPIO und das Signal, das dort hingehört.
const TAKT: [(&str, u32, u32); 4] = [("DE", 40, 150), ("HSYNC", 38, 151), ("VSYNC", 39, 152), ("PCLK", 41, 154)];

pub struct Bild {
    /// RGB, zeilenweise.
    pub rgb: Vec<u8>,
    /// Damit geht das nächste Bild schneller.
    pub weg: Option<Weg>,
    pub fehler: Vec<String>,
    pub werte: Value,
}

/// Wie aus den Bytes im Speicher Farben am Panel werden.
#[derive(Clone)]
struct Farben {
    ha: usize,
    va: usize,
    user: u32,
    bit: [Option<u32>; 16],
}

impl Farben {
    fn rgb(&self, roh: &[u8]) -> Vec<u8> {
        let mut rgb = vec![0; BREITE * HOEHE * 3];
        let (f5, f6): ([u8; 32], [u8; 64]) = (std::array::from_fn(|i| (i * 255 / 31) as u8), std::array::from_fn(|i| (i * 255 / 63) as u8));
        let gerade = self.bit.iter().enumerate().all(|(i, b)| *b == Some(i as u32));
        for y in 0..HOEHE.min(self.va) {
            for x in 0..BREITE.min(self.ha) {
                let i = 2 * (y * self.ha + x);
                let mut p = u16::from_le_bytes([roh[i], roh[i + 1]]);
                if self.user >> 22 & 1 == 1 || self.user >> 19 & 1 == 1 {
                    p = p.swap_bytes();
                }
                if self.user >> 21 & 1 == 1 {
                    p = p.reverse_bits();
                }
                if !gerade {
                    p = self.bit.iter().enumerate().fold(0, |a, (i, b)| a | b.map_or(0, |b| p >> b & 1) << i);
                }
                let p = p as usize;
                let o = 3 * (y * BREITE + x);
                rgb[o..o + 3].copy_from_slice(&[f5[p >> 11], f6[p >> 5 & 63], f5[p & 31]]);
            }
        }
        rgb
    }
}

/// Der einmal geprüfte Weg zum Bild. Danach reichen wenige Bytes Kette und
/// der Bildspeicher, in einer einzigen Anfrage.
#[derive(Clone)]
pub struct Weg {
    farben: Farben,
    /// Register mit dem Anfang der Kette und was dort stand.
    start: (u32, u32),
    /// Hier steht, welcher Bildspeicher als Nächstes kommt.
    naht: u32,
    /// Bekannte Bildspeicher: Kettenglied, Adresse.
    speicher: Vec<(u32, u32)>,
}

impl Weg {
    /// `None`: Etwas ist anders als beim letzten Mal, bitte ganz lesen.
    pub fn schnell(&self, port: u16) -> Erg<Option<Vec<u8>>> {
        let mut was = vec![(self.start.0, 4), (self.naht, 4)];
        was.extend(self.speicher.iter().map(|s| (s.1, self.farben.ha * self.farben.va * 2)));
        let mut da = Sitzung::auf_einmal(port, &was)?;
        let wort = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let (start, kopf) = (wort(&da[0]), wort(&da[1]));
        let nr = self.speicher.iter().position(|s| s.0 == kopf);
        Ok(nr.filter(|_| start == self.start.1).map(|n| self.farben.rgb(&da.swap_remove(n + 2))))
    }

    /// Was der ältere Weg schon wusste, gilt weiter.
    pub fn lerne(&mut self, alt: &Weg) {
        if alt.start == self.start && alt.naht == self.naht {
            self.speicher.extend(alt.speicher.iter().filter(|s| s.0 != self.speicher[0].0).copied().collect::<Vec<_>>());
        }
    }
}

pub fn lies(g: &mut Sitzung) -> Erg<Bild> {
    let mut fehler = Vec::new();
    g.vorab(0x6000_4000, 0x620); // GPIO
    g.vorab(0x6004_1000, 0x24); // LCD
    g.vorab(0x6003_F000, 5 * 0xC0); // DMA
    let r = |g: &mut Sitzung, o: u32| g.wort(0x6004_1000 + o);
    let (takt, user, ctrl, ctrl1) = (r(g, 0)?, r(g, 0x14)?, r(g, 0x1C)?, r(g, 0x20)?);
    if ctrl >> 31 == 0 || user >> 27 & 1 == 0 {
        return Err("Die Firmware hat die RGB-Ausgabe nicht gestartet.".into());
    }
    let (va, vt) = ((ctrl >> 11 & 0x3FF) as usize + 1, (ctrl >> 21 & 0x3FF) as usize + 1);
    let (ha, ht) = ((ctrl1 >> 8 & 0xFFF) as usize + 1, (ctrl1 >> 20 & 0xFFF) as usize + 1);
    if (ha, va) != (BREITE, HOEHE) {
        fehler.push(format!("Firmware gibt {ha}x{va} aus, das Panel hat {BREITE}x{HOEHE}"));
    }
    // LCD_CLOCK: Quelle Bit 29-30, Teiler n 9-16 plus b/a (17-22 / 23-28), danach PCLK-Teiler 0-5.
    let quelle = match takt >> 29 & 3 { 1 => 40.0, 2 => 240.0, _ => 160.0 };
    let (n, b, a) = ((takt >> 9 & 0xFF) as f64, (takt >> 17 & 63) as f64, (takt >> 23 & 63) as f64);
    let gruppe = quelle / (n + if a > 0.0 { b / a } else { 0.0 });
    let pclk = if takt >> 6 & 1 == 1 { gruppe } else { gruppe / f64::from((takt & 63) + 1) };

    // Welches Bit des Pixels liegt an welchem Panel-Eingang?
    let mut bit = [None; 16];
    for (i, pin) in DATEN.iter().enumerate() {
        let s = g.wort(0x6000_4554 + 4 * pin)? & 0x1FF;
        bit[i] = (133..149).contains(&s).then(|| s - 133);
        if bit[i] != Some(i as u32) {
            let name = format!("{}{}", ["B", "G", "R"][(i > 4) as usize + (i > 10) as usize], [i, i.wrapping_sub(5), i.wrapping_sub(11)][(i > 4) as usize + (i > 10) as usize]);
            fehler.push(match bit[i] {
                Some(s) => format!("Panel-Eingang {name} (GPIO {pin}) bekommt Datenleitung {s} statt {i}"),
                None => format!("Panel-Eingang {name} (GPIO {pin}) ist nicht mit dem RGB-Block verbunden"),
            });
        }
    }
    let mut takt_fehlt = false;
    for (name, pin, soll) in TAKT {
        if g.wort(0x6000_4554 + 4 * pin)? & 0x1FF != soll {
            fehler.push(format!("{name} liegt nicht auf GPIO {pin}"));
            takt_fehlt = true;
        }
    }
    if !(8.0..=30.0).contains(&pclk) {
        fehler.push(format!("Pixeltakt {pclk:.1} MHz, Waveshare fährt 18 MHz"));
    }

    let mut kanal = None;
    for k in 0..5u32 {
        let b = 0x6003_F000 + 0xC0 * k;
        if g.wort(b + 0xA8)? & 0x3F == 5 && g.wort(b + 0x80)? & 0xF_FFFF != 0 {
            kanal = Some(b);
        }
    }
    let brauche = ha * va * 2;
    let kanal = kanal.ok_or("Kein DMA-Kanal bedient das Display.")?;
    let start = 0x3FC0_0000 | g.wort(kanal + 0x80)? & 0xF_FFFF;
    let (stuecke, summe, naht) = kette(g, start, brauche)?;
    if summe < brauche {
        return Err(format!(
            "Die Firmware nutzt einen Zwischenpuffer (bounce_buffer_size_px): im DMA stehen nur {summe} von {brauche} Byte. \
             Für Bilder im Prüfstand bounce_buffer_size_px = 0 setzen."
        ));
    }
    let mut roh = Vec::with_capacity(brauche);
    for &(a, l) in &stuecke {
        roh.extend(g.lies(a, l)?);
    }
    let farben = Farben { ha, va, user, bit };
    let rgb = if takt_fehlt { vec![0; BREITE * HOEHE * 3] } else { farben.rgb(&roh) };
    let anfang = g.wort(kanal + 0x80)?;
    let weg = (!takt_fehlt && stuecke.len() == 1 && summe == brauche)
        .then(|| Weg { farben, start: (kanal + 0x80, anfang), naht: naht.0, speicher: vec![(naht.1, stuecke[0].0)] });
    let werte = json!({
        "pixeltakt_mhz": (pclk * 100.0).round() / 100.0,
        "bilder_pro_sekunde": (pclk * 1e6 / (ht * vt) as f64 * 10.0).round() / 10.0,
    });
    Ok(Bild { rgb, weg, fehler, werte })
}

/// Speicherstücke des Bildes, das als Nächstes gezeigt wird, und ihre Summe.
/// Es beginnt dort, wo die DMA-Kette den laufenden Bildspeicher verlässt: Mit
/// zwei Bildspeichern hängt die Firmware das fertige Bild hinten an, in den
/// anderen malt sie gerade. Und nach einem Neustart im Bildwechsel fehlen dem
/// laufenden Bild vorn die Bytes, die schon im FIFO stehen. Dazu die Naht: wo
/// der Verweis auf dieses Bild steht, und das Glied, auf das er zeigt.
fn kette(g: &mut Sitzung, mut d: u32, brauche: usize) -> Erg<(Vec<(u32, usize)>, usize, (u32, u32))> {
    let mut naht = (0, 0);
    let (mut ende, mut stuecke, mut summe, mut spruenge, mut vorher) = (0, Vec::<(u32, usize)>::new(), 0, 0, 0);
    for _ in 0..brauche / 512 {
        // Die Glieder liegen meist hintereinander: 12 Byte je 4032 Bildbytes.
        if d != vorher + 12 {
            g.vorab(d, (brauche / 4032 + 2) * 12);
        }
        let w = g.lies(d, 12)?;
        let f = |i: usize| u32::from_le_bytes([w[i], w[i + 1], w[i + 2], w[i + 3]]);
        let (len, puffer, weiter) = ((f(0) >> 12 & 0xFFF) as usize, f(4), f(8));
        if len == 0 {
            return Err("Die DMA-Kette des Displays ist leer.".into());
        }
        if ende != 0 && puffer != ende {
            spruenge += 1;
            if spruenge == 1 {
                naht = (vorher + 8, d);
            }
        }
        vorher = d;
        ende = puffer + len as u32;
        if spruenge > 1 {
            break;
        }
        if spruenge == 1 {
            match stuecke.last_mut() {
                Some((_, l)) => *l += len,
                None => stuecke.push((puffer, len)),
            }
            summe += len;
        }
        if summe >= brauche || weiter == 0 {
            break;
        }
        d = weiter;
    }
    Ok((stuecke, summe, naht))
}

/// Rund ausgeschnitten, außerhalb durchsichtig.
pub fn speichere(pfad: &std::path::Path, rgb: &[u8]) -> Erg<()> {
    let mut rgba = Vec::with_capacity(BREITE * HOEHE * 4);
    for (i, p) in rgb.chunks(3).enumerate() {
        let (x, y) = ((i % BREITE) as f64 - 239.5, (i / BREITE) as f64 - 239.5);
        let a = ((240.0 - x.hypot(y) + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
        rgba.extend([p[0], p[1], p[2], a]);
    }
    if let Some(o) = pfad.parent() {
        std::fs::create_dir_all(o).ok();
    }
    std::fs::write(pfad, png(&rgba, png::ColorType::Rgba)?).map_err(|e| format!("{}: {e}", pfad.display()))
}

pub fn png(d: &[u8], farben: png::ColorType) -> Erg<Vec<u8>> {
    let mut aus = Vec::new();
    let mut e = png::Encoder::new(&mut aus, BREITE as u32, HOEHE as u32);
    e.set_color(farben);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Fast);
    e.write_header().and_then(|mut w| w.write_image_data(d)).map_err(|e| e.to_string())?;
    Ok(aus)
}
