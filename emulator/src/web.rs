//! Die Webseite: Das Brett läuft in Echtzeit, solange jemand zusieht. Ein
//! Faden hält den Prüfstand, die HTTP-Fäden reichen ihm nur Befehle und lesen
//! den letzten Stand.

use crate::bild::png;
use crate::labor::Labor;
use crate::{test, verpacke, Erg, Wahl};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

const TISCH: &str = include_str!("web.html");
const AUTO: &str = include_str!("auto.html");
/// Kommt sofort, solange der Webserver im Chip noch nicht antwortet.
const WARTE: &str = include_str!("warte.html");
/// Ein eigenes Foto darf als `eigenes-foto.jpg` neben `bin/` liegen (1500 × 600, Öffnung wie im Rendering).
const FOTO: &[u8] = include_bytes!("kombi.jpg");
const BILD_ALLE: Duration = Duration::from_millis(90);
/// So oft wird das Bild samt allem geprüft, was daran falsch sein kann.
const PRUEFE_ALLE: Duration = Duration::from_secs(2);
const STAND_ALLE: Duration = Duration::from_millis(500);
/// Das Lesen hält den Chip an: höchstens ein Viertel der Zeit dafür.
const BILD_ANTEIL: u32 = 4;
/// So lange nach dem letzten Abruf rechnet er weiter, danach steht die Zeit.
const PAUSE_NACH: Duration = Duration::from_secs(10);
/// Und danach werden die Emulatoren beendet.
const ENDE_NACH: Duration = Duration::from_secs(600);
const ZEILEN: usize = 200;

type Auftrag = (Value, Sender<Erg<Value>>);

struct Geteilt {
    gesehen: Instant,
    stand: Value,
    bild: Arc<Vec<u8>>,
    bild_nr: u64,
    /// Webserver im Chip, für `/handy/`
    web_port: Option<u16>,
    /// Er hat seit dem Start schon geantwortet.
    web_da: bool,
}

/// Ein Brett mit eigener Seite, eigenen Chips und eigenen Tests.
struct Platz {
    wahl: Wahl,
    w: PathBuf,
    arbeit: PathBuf,
    szenarien: PathBuf,
    seite: &'static str,
    g: Mutex<Geteilt>,
    tx: Sender<Auftrag>,
    testet: Mutex<()>,
}

impl Platz {
    fn neu(wahl: Wahl, w: &Path, name: &str, szenarien: &str, seite: &'static str) -> Arc<Platz> {
        let (tx, rx) = channel();
        let g = Geteilt { gesehen: Instant::now() - ENDE_NACH, stand: json!({"laeuft": false}), bild: Arc::default(), bild_nr: 0, web_port: None, web_da: false };
        let p = Arc::new(Platz {
            wahl, w: w.into(), arbeit: w.join("lauf").join(name), szenarien: w.join(szenarien), seite, g: Mutex::new(g), tx, testet: Mutex::new(()),
        });
        let q = p.clone();
        std::thread::spawn(move || {
            betreibe(&q, &rx);
            // Ohne diesen Faden ist die Seite tot: systemd startet neu.
            std::process::exit(1);
        });
        p
    }
}

/// `/` ist das Auto, `/tisch/` der Aufbau für den ersten Test auf dem Tisch.
pub fn starte(wahl: Wahl, w: PathBuf, an: &str) -> Erg<Value> {
    let ohr = TcpListener::bind(an).map_err(|e| format!("{an}: {e}"))?;
    println!("{}", json!({"ok": true, "seite": format!("http://{an}")}));
    let auto = Wahl { brett: w.join("bretter/auto.toml"), firmware: Vec::new(), fein: wahl.fein };
    let auto = Platz::neu(auto, &w, "web-auto", "szenarien-auto", AUTO);
    let tisch = Platz::neu(wahl, &w, "web", "szenarien", TISCH);
    for v in ohr.incoming().flatten() {
        let (auto, tisch) = (auto.clone(), tisch.clone());
        std::thread::spawn(move || {
            let _ = bediene(v, &auto, &tisch);
        });
    }
    Ok(json!({"ok": true}))
}

/// Wann die Firmware der Chips zuletzt gebaut wurde.
fn baustand(wahl: &Wahl, w: &Path) -> Option<Vec<SystemTime>> {
    let b = wahl.laden().ok()?;
    b.chip.iter().map(|(n, c)| {
        let (abbild, _) = crate::chip::abbild(c, &crate::chip::bauordner(c, w, n)).ok()?;
        std::fs::metadata(abbild).and_then(|m| m.modified()).ok()
    }).collect()
}

fn betreibe(p: &Arc<Platz>, rx: &Receiver<Auftrag>) {
    let Platz { wahl, w, arbeit, g, .. } = &**p;
    // Das Packen der Bilder soll den Takt nicht aufhalten.
    let (roh, packe) = sync_channel::<Vec<u8>>(1);
    let q = p.clone();
    std::thread::spawn(move || {
        let mut alt = Vec::new();
        for rgb in packe {
            if rgb == alt {
                continue;
            }
            if let Ok(png) = png(&rgb, png::ColorType::Rgb) {
                let mut g = q.g.lock().unwrap();
                g.bild = Arc::new(png);
                g.bild_nr += 1;
            }
            alt = rgb;
        }
    });
    let mut labor: Option<Labor> = None;
    let mut fehler: Option<String> = None;
    let mut gebaut = None;
    let mut faellig = [Instant::now(); 3];
    loop {
        let still = g.lock().unwrap().gesehen.elapsed();
        if still > PAUSE_NACH {
            if still > ENDE_NACH && labor.take().is_some() {
                let mut g = g.lock().unwrap();
                g.stand = json!({"laeuft": false});
                (g.web_port, g.web_da) = (None, false);
            }
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }
        // Neu gebaute Firmware sofort laden, wie frisch geflasht.
        let jetzt = baustand(wahl, w);
        if jetzt.is_some() && jetzt != gebaut {
            labor = None;
            fehler = None;
            gebaut = jetzt;
        }
        if labor.is_none() && fehler.is_none() {
            { let mut g = g.lock().unwrap(); (g.web_port, g.web_da) = (None, false); }
            match wahl.laden().and_then(|b| Labor::neu(b, w, arbeit, wahl.fein)) {
                Ok(l) => labor = Some(l),
                Err(e) => fehler = Some(e),
            }
        }
        let Some(l) = labor.as_mut() else {
            let mut g = g.lock().unwrap();
            g.stand = json!({"laeuft": false, "fehler": fehler});
            drop(g);
            if let Ok((a, antwort)) = rx.recv_timeout(Duration::from_millis(300)) {
                if a.get("neu").is_some() {
                    fehler = None;
                }
                let _ = antwort.send(Ok(json!({})));
            }
            continue;
        };
        match sekunde(l, &roh, g, rx, &mut faellig) {
            Ok(false) => {}
            Ok(true) => labor = None,
            Err(e) => {
                labor = None;
                fehler = Some(e);
            }
        }
    }
}

/// Rechnet eine Sekunde in Echtzeit. `true`: Das Brett soll neu starten.
fn sekunde(l: &mut Labor, roh: &SyncSender<Vec<u8>>, g: &Mutex<Geteilt>, rx: &Receiver<Auftrag>, [bild_um, stand_um, pruefe_um]: &mut [Instant; 3]) -> Erg<bool> {
    let anfang = Instant::now();
    let mut ms = 0u64;
    while anfang.elapsed() < Duration::from_secs(1) {
        while let Ok((a, antwort)) = rx.try_recv() {
            let neu = a.get("neu").is_some();
            let r = if neu { Ok(json!({})) } else { l.schritt(&a, Path::new("/")) };
            let _ = antwort.send(r);
            *stand_um = Instant::now();
            if neu {
                return Ok(true);
            }
        }
        if Instant::now() >= *bild_um {
            let t = Instant::now();
            let rgb = if t >= *pruefe_um {
                let (rgb, r) = l.vollbild(None, false)?;
                g.lock().unwrap().stand["anzeige"] = r;
                *pruefe_um = t + PRUEFE_ALLE;
                rgb
            } else {
                l.schnellbild()?
            };
            let _ = roh.try_send(rgb);
            *bild_um = t + BILD_ALLE.max(t.elapsed() * BILD_ANTEIL);
        }
        if Instant::now() >= *stand_um {
            let mut s = l.kurzstand();
            s["laeuft"] = json!(true);
            for c in &l.chips {
                let z = &c.zeilen[c.zeilen.len().saturating_sub(ZEILEN)..];
                s["konsole"][&c.name] = z.iter().map(|z| json!([z.nr, z.text])).collect();
            }
            let mut g = g.lock().unwrap();
            g.web_port = l.chips.iter().find_map(|c| c.web_port);
            s["anzeige"] = g.stand["anzeige"].clone();
            s["tempo"] = g.stand["tempo"].clone();
            g.stand = s;
            *stand_um = Instant::now() + STAND_ALLE;
        }
        let vor = Duration::from_millis(ms).saturating_sub(anfang.elapsed());
        if vor > Duration::from_millis(2) {
            std::thread::sleep(vor);
        }
        l.vor()?;
        ms += 1;
    }
    g.lock().unwrap().stand["tempo"] = json!((ms as f64 / anfang.elapsed().as_secs_f64() / 10.0).round() / 100.0);
    Ok(false)
}

fn bediene(v: TcpStream, auto: &Platz, tisch: &Platz) -> std::io::Result<()> {
    v.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut ein = BufReader::new((&v).take(65_536));
    let mut kopf = String::new();
    ein.read_line(&mut kopf)?;
    let (mut laenge, mut ist_json, mut vom_handy) = (0usize, false, false);
    loop {
        let mut z = String::new();
        if ein.read_line(&mut z)? == 0 || z.trim().is_empty() {
            break;
        }
        let z = z.to_ascii_lowercase();
        if let Some(n) = z.strip_prefix("content-length:") {
            laenge = n.trim().parse().unwrap_or(0);
        }
        vom_handy |= z.starts_with("x-w124:");
        ist_json |= z.starts_with("content-type:") && z.contains("application/json");
    }
    let mut worte = kopf.split_whitespace();
    let (art, pfad) = (worte.next().unwrap_or(""), worte.next().unwrap_or(""));
    let (pfad, frage) = pfad.split_once('?').unwrap_or((pfad, ""));
    let (p, pfad) = match pfad.strip_prefix("/tisch") {
        Some(r) if r.is_empty() || r.starts_with('/') => (tisch, r),
        _ => (auto, pfad),
    };
    let Platz { wahl, w, g, tx, testet, .. } = p;
    let sende = |stand: &str, typ: &str, b: &[u8]| -> std::io::Result<()> {
        let mut v = &v;
        write!(v, "HTTP/1.1 {stand}\r\nContent-Type: {typ}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n", b.len())?;
        v.write_all(b)
    };
    let als_json = |x: Value| sende("200 OK", "application/json", x.to_string().as_bytes());
    if art == "GET" && ["/", "/handy", "/handy/"].contains(&pfad) {
        // Hilft, wenn „die Seite geht nicht auf“: Kam das Gerät überhaupt an?
        println!("{} öffnet {pfad}", v.peer_addr().map_or(String::new(), |a| a.ip().to_string()));
    }
    if pfad == "/handy" {
        return write!(&v, "HTTP/1.1 302 Found\r\nLocation: handy/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
    // Die Handy-Seite kommt aus dem Chip, durch sein eigenes WLAN.
    if let (Some(pfad), "GET" | "POST") = (pfad.strip_prefix("/handy/"), art) {
        let mut b = vec![0; laenge.min(4096)];
        ein.read_exact(&mut b)?;
        let bis = Instant::now() + Duration::from_secs(25);
        let da = { let mut g = g.lock().unwrap(); g.gesehen = Instant::now(); g.web_da };
        if pfad.is_empty() && art == "GET" && !da {
            return sende("200 OK", "text/html; charset=utf-8", WARTE.as_bytes());
        }
        loop {
            let port = { let mut g = g.lock().unwrap(); g.gesehen = Instant::now(); g.web_port };
            match port.map(|p| crate::labor::hole(p, art, &format!("/{pfad}"), if vom_handy { "X-W124: 1\r\n" } else { "" }, &b)) {
                Some(Ok(a)) => {
                    g.lock().unwrap().web_da = true;
                    return (&v).write_all(&a);
                }
                _ if Instant::now() > bis => return sende("503 Service Unavailable", "text/plain", b"Das Display startet noch"),
                _ => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    }
    match (art, pfad) {
        ("GET", "/") => sende("200 OK", "text/html; charset=utf-8", p.seite.as_bytes()),
        // Die Seite nennt ihre Adressen relativ, darum der Schrägstrich.
        ("GET", "") => write!(&v, "HTTP/1.1 301 Moved Permanently\r\nLocation: /tisch/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        ("GET", "/foto.jpg") => {
            let eigenes = std::env::current_exe().ok().and_then(|p| std::fs::read(p.parent()?.parent()?.join("eigenes-foto.jpg")).ok());
            sende("200 OK", "image/jpeg", eigenes.as_deref().unwrap_or(FOTO))
        }
        ("GET", "/api/stand") => {
            let mut g = g.lock().unwrap();
            g.gesehen = Instant::now();
            let mut s = g.stand.clone();
            s["bild_nr"] = json!(g.bild_nr);
            drop(g);
            als_json(s)
        }
        // Wartet, bis es ein neueres Bild als das genannte gibt.
        ("GET", "/api/bild.png") => {
            let alt: u64 = frage.parse().unwrap_or(0);
            let bis = Instant::now() + Duration::from_secs(2);
            loop {
                let (b, nr) = { let g = g.lock().unwrap(); (g.bild.clone(), g.bild_nr) };
                if nr != alt && !b.is_empty() {
                    let mut v = &v;
                    write!(v, "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nX-Nr: {nr}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", b.len())?;
                    return v.write_all(&b);
                }
                if Instant::now() > bis {
                    return write!(&v, "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        // Nur echtes JSON: Fremde Webseiten dürfen das nicht ungefragt schicken.
        ("POST", "/api/tun" | "/api/test") if !ist_json => sende("415 Unsupported Media Type", "text/plain", b"JSON"),
        ("POST", "/api/tun") => {
            let mut b = vec![0; laenge.min(4096)];
            ein.read_exact(&mut b)?;
            let a: Value = serde_json::from_slice(&b).unwrap_or(Value::Null);
            // Die übrigen Schritte schreiben Dateien oder halten den Takt auf.
            if !["setze", "neustart", "leitung", "neu", "auto", "handy"].iter().any(|k| a.get(k).is_some()) || a.get("bild").is_some() {
                return als_json(json!({"ok": false, "fehler": "Unbekannter Befehl"}));
            }
            let (antwort, warte) = channel();
            let _ = tx.send((a, antwort));
            als_json(verpacke(warte.recv_timeout(Duration::from_secs(10)).unwrap_or(Err("Der Prüfstand antwortet nicht".into()))))
        }
        ("POST", "/api/test") => {
            let Ok(_nur_einer) = testet.try_lock() else {
                return als_json(json!({"ok": false, "fehler": "Die Tests laufen schon"}));
            };
            let mut d: Vec<String> = std::fs::read_dir(&p.szenarien)?.flatten()
                .map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".toml")).collect();
            d.sort();
            let d: Vec<&str> = d.iter().map(String::as_str).collect();
            als_json(test(wahl, w, &d).unwrap_or_else(|e| json!({"ok": false, "fehler": e})))
        }
        _ => sende("404 Not Found", "text/plain", b"Gibt es nicht"),
    }
}
