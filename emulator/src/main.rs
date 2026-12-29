//! `labor`: Befehlszeile und Hintergrunddienst des Prüfstands. Jede Ausgabe
//! ist eine Zeile JSON; Rückgabewert 0 = gut, 1 = Test/Befehl schlug fehl,
//! 2 = falsch bedient.

mod auto;
mod bild;
mod chip;
mod ds18b20;
mod einwire;
mod gdb;
mod labor;
mod web;

use labor::{lies_brett, Brett, Labor};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};
use std::time::{Duration, Instant};

pub type Erg<T> = Result<T, String>;

const HILFE: &str = "\
labor – virtueller Prüfstand für ESP32-C3 und ESP32-S3. Ausgabe: eine Zeile JSON.

Bauen und testen
  labor bauen [CHIP...]            Firmware übersetzen (Docker, ESP-IDF)
  labor test DATEI.toml...         Testdateien ausführen, Rückgabewert 1 bei Fehler

Von Hand (die Zeit steht zwischen den Befehlen)
  labor start | stopp | status
  labor laufe MS [--echtzeit]      Zeit weiterlaufen lassen
  labor warte CHIP TEXT [MS]       laufen, bis TEXT auf der Konsole steht
  labor log CHIP [ZEILEN]          Konsole lesen
  labor setze CHIP.TEIL EINGABE    z. B. sensor.t1 temperatur=-3.5
  labor bild DATEI.png [--roh]     was man auf dem Display sieht
  labor neustart CHIP              Reset-Taste
  labor tippe CHIP TEXT            Eingabe in die Konsole
  labor sende CHIP TEXT            Bytes auf die UART-Leitung zum Chip
  labor leitung trennen|verbinden

Webseite
  labor web [ADRESSE:PORT]         Display live im Browser, Vorgabe 127.0.0.1:8791

Schalter: --brett DATEI (Vorgabe bretter/w124.toml), --firmware CHIP=PFAD, --fein";

struct Wahl {
    brett: PathBuf,
    firmware: Vec<(String, PathBuf)>,
    fein: bool,
}

impl Wahl {
    fn laden(&self) -> Erg<Brett> {
        let mut b = lies_brett(&self.brett)?;
        for (c, f) in &self.firmware {
            let p = b.chip.get_mut(c).ok_or(format!("--firmware: Chip „{c}“ gibt es nicht"))?;
            p.firmware = f.canonicalize().map_err(|e| format!("{}: {e}", f.display()))?;
        }
        Ok(b)
    }
}

/// Der Ordner `emulator/`: die Binärdatei liegt in `bin/` oder `target/…/`.
fn wurzel() -> PathBuf {
    let exe = std::env::current_exe().and_then(|e| e.canonicalize()).unwrap_or_default();
    exe.ancestors().find(|a| a.join("bretter").is_dir()).unwrap_or(Path::new(".")).to_path_buf()
}

fn main() {
    let mut frei = Vec::new();
    let w = wurzel();
    let mut wahl = Wahl { brett: w.join("bretter/w124.toml"), firmware: Vec::new(), fein: false };
    let (mut roh, mut echtzeit) = (false, false);
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        match x.as_str() {
            "--brett" => wahl.brett = a.next().unwrap_or_default().into(),
            "--firmware" => match a.next().as_deref().and_then(|v| v.split_once('=')) {
                Some((c, f)) => wahl.firmware.push((c.into(), f.into())),
                None => falsch("--firmware CHIP=PFAD"),
            },
            "--fein" => wahl.fein = true,
            "--roh" => roh = true,
            "--echtzeit" => echtzeit = true,
            "-h" | "--help" | "hilfe" => {
                println!("{HILFE}");
                return;
            }
            _ => frei.push(x),
        }
    }
    let f: Vec<&str> = frei.iter().map(String::as_str).collect();
    let dose = w.join("lauf/labor.sock");
    let hier = std::env::current_dir().unwrap_or_default();
    let r = match f[..] {
        ["dienst"] => dienst(&wahl, &w, &dose),
        ["web"] => web::starte(wahl, w, "127.0.0.1:8791"),
        ["web", an] => web::starte(wahl, w, an),
        ["start"] => start(&w, &dose),
        ["test", ref dateien @ ..] if !dateien.is_empty() => test(&wahl, &w, dateien),
        ["bauen", ref chips @ ..] => bauen(&wahl, &w, chips),
        ["stopp"] => frage(&dose, &json!({"stopp": true})),
        ["status"] => frage(&dose, &json!({"status": true})),
        ["laufe", ms] => frage(&dose, &json!({"laufe": ms, "echtzeit": echtzeit})),
        ["warte", c, t] => frage(&dose, &json!({"warte_auf": t, "chip": c})),
        ["warte", c, t, ms] => frage(&dose, &json!({"warte_auf": t, "chip": c, "ms": ms})),
        ["log", c] => frage(&dose, &json!({"log": c})),
        ["log", c, n] => frage(&dose, &json!({"log": c, "zeilen": n})),
        ["setze", t, e] => frage(&dose, &json!({"setze": t, "eingabe": e})),
        ["bild", d] => frage(&dose, &json!({"bild": hier.join(d), "roh": roh})),
        ["neustart", c] => frage(&dose, &json!({"neustart": c})),
        ["tippe", c, t] => frage(&dose, &json!({"tippe": format!("{t}\n"), "chip": c})),
        ["sende", c, t] => frage(&dose, &json!({"sende": format!("{t}\n"), "chip": c})),
        ["leitung", v] => frage(&dose, &json!({"leitung": v})),
        _ => falsch("unbekannter Befehl oder falsche Angaben"),
    };
    match r {
        Ok(v) => {
            println!("{v}");
            exit((v["ok"] == false) as i32);
        }
        Err(e) => {
            println!("{}", json!({"ok": false, "fehler": e}));
            exit(1);
        }
    }
}

fn falsch(was: &str) -> ! {
    eprintln!("{was}\n\n{HILFE}");
    exit(2)
}

fn frage(dose: &Path, s: &Value) -> Erg<Value> {
    let mut v = UnixStream::connect(dose).map_err(|_| "Der Prüfstand läuft nicht. Erst: labor start")?;
    writeln!(v, "{s}").map_err(|e| e.to_string())?;
    let mut z = String::new();
    BufReader::new(v).read_line(&mut z).map_err(|e| e.to_string())?;
    serde_json::from_str(&z).map_err(|_| "Der Prüfstand hat sich beendet (lauf/dienst.log)".into())
}

fn verpacke(r: Erg<Value>) -> Value {
    match r {
        Ok(Value::Object(m)) => {
            let mut o = serde_json::Map::from_iter([("ok".to_string(), json!(true))]);
            o.extend(m);
            Value::Object(o)
        }
        Ok(v) => json!({"ok": true, "wert": v}),
        Err(e) => json!({"ok": false, "fehler": e}),
    }
}

fn start(w: &Path, dose: &Path) -> Erg<Value> {
    if UnixStream::connect(dose).is_ok() {
        return Err("Der Prüfstand läuft schon. Neu beginnen: labor stopp, dann labor start".into());
    }
    std::fs::create_dir_all(w.join("lauf")).map_err(|e| e.to_string())?;
    let log = std::fs::File::create(w.join("lauf/dienst.log")).map_err(|e| e.to_string())?;
    let mut k = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    k.args(std::env::args().skip(1).map(|a| if a == "start" { "dienst".into() } else { a }));
    k.stdin(Stdio::null()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log);
    unsafe {
        use std::os::unix::process::CommandExt;
        k.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut k = k.spawn().map_err(|e| e.to_string())?;
    let bis = Instant::now() + Duration::from_secs(20);
    while Instant::now() < bis {
        if UnixStream::connect(dose).is_ok() {
            return frage(dose, &json!({"status": true}));
        }
        if let Ok(Some(_)) = k.try_wait() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let l = std::fs::read_to_string(w.join("lauf/dienst.log")).unwrap_or_default();
    match serde_json::from_str::<Value>(l.trim()) {
        Ok(v) => Err(v["fehler"].as_str().unwrap_or("?").into()),
        Err(_) => Err(format!("Start fehlgeschlagen: {}", l.trim())),
    }
}

fn dienst(wahl: &Wahl, w: &Path, dose: &Path) -> Erg<Value> {
    let mut l = Labor::neu(wahl.laden()?, w, &w.join("lauf/dienst"), wahl.fein)?;
    let _ = std::fs::remove_file(dose);
    let ohr = UnixListener::bind(dose).map_err(|e| e.to_string())?;
    for v in ohr.incoming().flatten() {
        let mut z = String::new();
        if BufReader::new(&v).read_line(&mut z).unwrap_or(0) == 0 {
            continue;
        }
        let s: Value = serde_json::from_str(&z).unwrap_or(Value::Null);
        let ende = s["stopp"] == true;
        let r = if ende { Ok(l.laufzeit()) } else { l.schritt(&s, Path::new("/")) };
        if ende {
            let _ = std::fs::remove_file(dose);
        }
        let _ = writeln!(&v, "{}", verpacke(r));
        if ende {
            break;
        }
    }
    Ok(json!({"ok": true}))
}

/// Eine Testdatei: Kopf und eine Liste von Schritten (siehe README).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Szenario {
    name: String,
    #[serde(default)]
    brett: Option<PathBuf>,
    /// Firmware je Chip, statt der vom Brett.
    #[serde(default)]
    firmware: std::collections::BTreeMap<String, PathBuf>,
    /// Abstürze gehören zum Test und lassen ihn nicht durchfallen.
    #[serde(default)]
    warnungen_erlaubt: bool,
    schritt: Vec<toml::Value>,
}

fn test(wahl: &Wahl, w: &Path, dateien: &[&str]) -> Erg<Value> {
    // Jede Datei bekommt eigene Chips; alle laufen gleichzeitig.
    let alle: Vec<Value> = std::thread::scope(|s| {
        let laeufe: Vec<_> = dateien.iter().map(|d| s.spawn(move || {
            let e = ein_test(wahl, w, Path::new(d));
            e.unwrap_or_else(|f| json!({"ok": false, "datei": d, "fehler": f}))
        })).collect();
        laeufe.into_iter().map(|l| l.join().unwrap_or(json!({"ok": false, "fehler": "abgebrochen"}))).collect()
    });
    let gut = alle.iter().filter(|e| e["ok"] == true).count();
    Ok(json!({"ok": gut == alle.len(), "bestanden": gut, "von": alle.len(), "tests": alle}))
}

fn ein_test(wahl: &Wahl, w: &Path, datei: &Path) -> Erg<Value> {
    let t = std::fs::read_to_string(datei).map_err(|e| e.to_string())?;
    let s: Szenario = toml::from_str(&t).map_err(|e| e.to_string())?;
    let ordner = datei.parent().unwrap_or(Path::new("."));
    let mut wahl = Wahl { brett: wahl.brett.clone(), firmware: wahl.firmware.clone(), fein: wahl.fein };
    if let Some(b) = &s.brett {
        wahl.brett = ordner.join(b);
    }
    for (c, f) in &s.firmware {
        wahl.firmware.insert(0, (c.clone(), ordner.join(f)));
    }
    let stamm = datei.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let arbeit = w.join("lauf/tests").join(format!("{stamm}-{}", std::process::id()));
    let mut l = Labor::neu(wahl.laden()?, w, &arbeit, wahl.fein)?;
    let mut schritte = Vec::new();
    let mut fehler = None;
    for (i, sch) in s.schritt.iter().enumerate() {
        let sch = serde_json::to_value(sch).map_err(|e| e.to_string())?;
        match l.schritt(&sch, ordner) {
            Ok(v) => schritte.push(v),
            Err(e) => {
                fehler = Some(json!({"schritt": i + 1, "war": sch, "fehler": e}));
                break;
            }
        }
    }
    let warnungen = l.warnungen();
    if fehler.is_none() && !s.warnungen_erlaubt && !warnungen.is_empty() {
        fehler = Some(json!({"fehler": "Alle Schritte liefen, aber es gab Warnungen"}));
    }
    let mut aus = json!({"ok": fehler.is_none(), "name": s.name, "datei": datei, "schritte": schritte.len(), "lauf": l.laufzeit()});
    if let Some(f) = fehler {
        aus["fehler"] = f;
        aus["letzte_schritte"] = json!(schritte.iter().rev().take(2).collect::<Vec<_>>());
        let mut konsole = serde_json::Map::new();
        for c in &l.chips {
            let n = c.zeilen.len().saturating_sub(12);
            konsole.insert(c.name.clone(), c.zeilen[n..].iter().map(|z| json!(z.text)).collect());
        }
        aus["konsole"] = Value::Object(konsole);
    }
    if !warnungen.is_empty() {
        aus["warnungen"] = json!(warnungen);
    }
    drop(l);
    let _ = std::fs::remove_dir_all(&arbeit);
    Ok(aus)
}

/// Übersetzt eine Kopie des Projekts unter `bau/CHIP`: der Projektordner
/// bleibt sauber, und beim nächsten Mal wird nur Geändertes gebaut.
fn bauen(wahl: &Wahl, w: &Path, chips: &[&str]) -> Erg<Value> {
    let b = wahl.laden()?;
    if let Some(x) = chips.iter().find(|c| !b.chip.contains_key(**c)) {
        return Err(format!("Chip „{x}“ gibt es nicht"));
    }
    let dran: Vec<_> = b.chip.iter().filter(|(n, c)| c.firmware.is_dir() && (chips.is_empty() || chips.contains(&n.as_str()))).collect();
    let alle: Vec<(String, Erg<f64>)> = std::thread::scope(|s| {
        let l: Vec<_> = dran.iter().map(|(n, c)| s.spawn(move || {
            let t = Instant::now();
            (n.to_string(), ein_bau(c, &chip::bauordner(c, w, n)).map(|_| t.elapsed().as_secs_f64()))
        })).collect();
        l.into_iter().map(|l| l.join().unwrap()).collect()
    });
    let mut aus = json!({"ok": alle.iter().all(|a| a.1.is_ok())});
    for (n, r) in alle {
        aus[n] = match r {
            Ok(t) => json!({"ok": true, "sekunden": (t * 10.0).round() / 10.0}),
            Err(e) => json!({"ok": false, "fehler": e}),
        };
    }
    Ok(aus)
}

fn ein_bau(c: &chip::ChipPlan, bau: &Path) -> Erg<()> {
    std::fs::create_dir_all(bau).map_err(|e| e.to_string())?;
    let alt = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    if !c.firmware.join("sdkconfig").exists() && alt(c.firmware.join("sdkconfig.defaults")) > alt(bau.join("sdkconfig")) {
        let _ = std::fs::remove_file(bau.join("sdkconfig"));
    }
    let ok = Command::new("rsync").args(["-a", "--delete", "--exclude=/build", "--exclude=/managed_components", "--exclude=/sdkconfig", "--exclude=/sdkconfig.old", "--exclude=/dependencies.lock", "--exclude=/bau.log"])
        .arg(format!("{}/", c.firmware.display())).arg(format!("{}/", bau.display())).status();
    if !ok.map_err(|e| format!("rsync: {e}"))?.success() {
        return Err("Projekt ließ sich nicht kopieren".into());
    }
    for f in ["sdkconfig", "dependencies.lock"] {
        if c.firmware.join(f).exists() {
            std::fs::copy(c.firmware.join(f), bau.join(f)).map_err(|e| e.to_string())?;
        }
    }
    let _ = std::fs::remove_file(bau.join("build/merged.bin"));
    let skript = format!(
        ". /opt/esp/idf/export.sh >/dev/null 2>&1; ([ -f sdkconfig ] || idf.py set-target {typ}) && idf.py build && cd build && esptool.py --chip {typ} merge_bin -o merged.bin @flash_args",
        typ = c.typ
    );
    let aus = Command::new("docker")
        .args(["run", "--rm", "--entrypoint", "bash", "-v", &format!("{}:/p", bau.display()), "-w", "/p"])
        .arg(format!("espressif/idf:{}", c.idf.as_deref().unwrap_or("v5.3.2")))
        .args(["-c", &skript]).output().map_err(|e| format!("docker: {e}"))?;
    let text = String::from_utf8_lossy(&aus.stdout).to_string() + &String::from_utf8_lossy(&aus.stderr);
    std::fs::write(bau.join("bau.log"), &text).ok();
    if aus.status.success() {
        return Ok(());
    }
    let f: Vec<&str> = text.lines().filter(|z| z.contains("error:") || z.contains("undefined reference") || z.contains("CMake Error")).take(8).collect();
    Err(if f.is_empty() { text.lines().rev().take(6).collect::<Vec<_>>().join(" | ") } else { f.join("\n") })
}
