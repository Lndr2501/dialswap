//! Ein emulierter Chip: der Prozess `esp-emu`, seine Uhr, seine Leitungen.

use crate::einwire::Bus;
#[allow(dead_code)]
#[path = "../teile/waveshare28c/src/chips.rs"]
mod chips;

use chips::Lage;
use crate::gdb::Sitzung;
use crate::Erg;
use esp_part::prost::Message;
use esp_part::proto::{AnalogDrive, BusOp, BusReply, I2cClaim, TimeClaim, TimeGrant};
use esp_part::{bus_request, claim, Claim, EmulatorMessage, GpioDrive, Payload, PulseDrive, Register, UartClaim, UartRx};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct ChipPlan {
    pub typ: String,
    /// Projektordner (dann zählt das zuletzt Gebaute) oder fertiges Flash-Abbild.
    pub firmware: PathBuf,
    /// ESP-IDF-Version zum Bauen.
    #[serde(default)]
    pub idf: Option<String>,
    #[serde(default)]
    pub bauteile: BTreeMap<String, String>,
    #[serde(default)]
    pub einwire: Vec<EinwirePlan>,
    /// Port des eigenen Webservers im WLAN des Chips, zusammen mit dem Passwort.
    #[serde(default)]
    pub web: Option<(u16, String)>,
    /// Weitere Schalter für esp-emu.
    #[serde(default)]
    pub schalter: Vec<String>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct EinwirePlan {
    pub name: String,
    pub pin: u32,
    pub nummer: u32,
}

/// Eine Zeile der Konsole mit der Zeit seit dem letzten Neustart.
#[derive(Clone)]
pub struct Zeile {
    pub nr: usize,
    /// Wann die Zeile ankam, auf wenige Millisekunden genau: Der Emulator reicht
    /// sie nebenläufig heraus. Der Chip selbst läuft in jedem Durchgang gleich.
    pub ms: f64,
    pub text: String,
}

pub struct Chip {
    /// Seit der letzten Zeitfreigabe ging etwas anderes hinaus.
    ungelesen: bool,
    /// Hält die Ports, bis der Emulator beendet ist.
    _ports: std::fs::File,
    /// Zum Übersetzen von Absturzadressen in Codezeilen.
    elf: Option<PathBuf>,
    pub name: String,
    pub plan: ChipPlan,
    pub firmware: PathBuf,
    kind: Child,
    pub arbeit: PathBuf,
    leitung: BufReader<TcpStream>,
    steuer: BufReader<TcpStream>,
    gdb_port: u16,
    /// Hier antwortet der Webserver des Chips, falls er einen hat.
    pub web_port: Option<u16>,
    pub busse: Vec<Bus>,
    pub zeilen: Vec<Zeile>,
    angefangen: Vec<u8>,
    /// Emulierte Zeit seit dem letzten Neustart des Chips, wie er sie zählt.
    pub uhr_ns: u64,
    offen_ns: u64,
    pub neustarts: u32,
    /// Neustarts, die nicht vom Prüfstand kamen (Absturz, `esp_restart`).
    pub eigene_neustarts: u32,
    erwarteter_neustart: bool,
    pub uart_aus: Vec<u8>,
    /// Pins, auf denen der Chip für die Leitung sendet und empfängt.
    pub uart: Option<(u32, u32)>,
    panel: Panel,
    /// Der schnelle Weg zum Bild, und wie es dort zuletzt aussah.
    pub bildweg: Option<(crate::bild::Weg, Sicht)>,
    /// Lagesensor des virtuellen Autos, er sitzt am I2C-Bus der Display-Platine.
    pub lage: Option<Lage>,
    lage_um: u64,
    /// Zweite serielle Leitung, an der das GPS hängt.
    seriell: Option<Seriell>,
}

/// Wie das Panel die Farben zeigt.
#[derive(Clone, Default)]
pub struct Sicht {
    pub invertiert: bool,
    pub bgr: bool,
    pub sichtbar: bool,
}

impl Sicht {
    pub fn zeige(&self, rgb: &mut [u8]) {
        for p in rgb.chunks_mut(3) {
            if self.invertiert {
                p.iter_mut().for_each(|v| *v = 255 - *v);
            }
            if self.bgr {
                p.swap(0, 2);
            }
        }
    }
}

/// Was das virtuelle Auto an diesem Chip anschließt.
#[derive(Default, Clone)]
pub struct Anschluss {
    pub impuls: Option<u32>,
    pub spannung: Option<u32>,
    pub seriell: Option<(u32, u32)>,
    pub lage: bool,
}

/// Je Verbindung erlaubt der Emulator eine serielle Leitung.
struct Seriell {
    leitung: TcpStream,
    ein: std::sync::mpsc::Receiver<Vec<u8>>,
}

impl Seriell {
    fn neu(leitung: TcpStream, (tx, rx): (u32, u32)) -> Erg<Self> {
        leitung.set_read_timeout(None).ok();
        let mut lies = BufReader::new(leitung.try_clone().map_err(|e| e.to_string())?);
        let (hin, ein) = std::sync::mpsc::channel();
        let mut s = Seriell { leitung, ein };
        s.sende(Payload::Register(Register {
            proto_version: 1,
            name: "gps".into(),
            claims: vec![Claim { what: Some(claim::What::Uart(UartClaim { tx_pin: Some(tx), rx_pin: Some(rx) })) }],
        }))?;
        std::thread::spawn(move || {
            while let Ok(m) = lies_rahmen(&mut lies) {
                if let Some(Payload::UartTx(u)) = m.payload {
                    if hin.send(u.data).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(s)
    }

    fn sende(&mut self, p: Payload) -> Erg<()> {
        self.leitung.write_all(&rahmen(0, p)).map_err(|e| format!("GPS-Leitung: {e}"))
    }
}

fn rahmen(zeit: u64, p: Payload) -> Vec<u8> {
    let m = EmulatorMessage { sim_time_ns: zeit, payload: Some(p) }.encode_to_vec();
    let mut r = (m.len() as u32).to_le_bytes().to_vec();
    r.extend(m);
    r
}

fn lies_rahmen(l: &mut impl Read) -> std::io::Result<EmulatorMessage> {
    let mut n = [0; 4];
    l.read_exact(&mut n)?;
    let mut b = vec![0; u32::from_le_bytes(n) as usize];
    l.read_exact(&mut b)?;
    let thema = u16::from_le_bytes([b[0], b[1]]) as usize;
    EmulatorMessage::decode(&b[2 + thema..]).map_err(std::io::Error::other)
}

/// GPIO 16 ist beim Modell ohne Touch frei. Er steht dem Emulator als
/// Chip-Select des Panels Modell, das in Wahrheit am Portbaustein hängt.
const CS_HILFSPIN: u32 = 16;
/// Taktleitung des Panels. Startet die Firmware den SPI-Bus, geht sie auf Low.
/// Bis zum ersten Befehl muss sie noch EXIO3 per I2C umschalten (rund 80 µs),
/// darum genügen bis dahin 50-µs-Schritte.
const PANEL_TAKT: u32 = 2;
const VOR_PANEL_NS: u64 = 50_000;
/// Der Emulator liest neue Signale und Zeitfreigaben nebenläufig: Gibt man ihm
/// gleich nach einem Signal einen langen Schritt frei, wirkt es manchmal erst
/// an dessen Ende. Nach einem winzigen Schritt hat er es sicher gelesen.
const NACH_SIGNAL_NS: u64 = 200;
/// Kommt der SPI-Bus so lange nicht, gibt es wohl keine Anzeige.
const PANEL_FRIST_NS: u64 = 5_000_000_000;

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Wartet,
    Startet,
    Erledigt,
}

/// Vier Ports für einen Emulator und die Sperrdatei, die sie freihält. Sie
/// liegen unter dem Bereich, aus dem das System ausgehende Verbindungen
/// bedient: Ein von dort geliehener Port kann bis zum Start wieder weg sein.
fn ports(wurzel: &Path) -> Erg<(std::fs::File, [u16; 4])> {
    use std::os::fd::AsRawFd;
    let ordner = wurzel.join("lauf/ports");
    std::fs::create_dir_all(&ordner).map_err(|e| e.to_string())?;
    for n in 0..500u16 {
        let sperre = std::fs::File::create(ordner.join(n.to_string())).map_err(|e| e.to_string())?;
        if unsafe { libc::flock(sperre.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            continue;
        }
        let p = [0, 1, 2, 3].map(|i| 20_000 + 4 * n + i);
        if p.iter().all(|p| TcpListener::bind(("127.0.0.1", *p)).is_ok()) {
            return Ok((sperre, p));
        }
    }
    Err("Keine freien Ports von 20000 bis 21999".into())
}

fn verbinde(port: u16, kind: &mut Child) -> Erg<TcpStream> {
    let bis = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(s) = TcpStream::connect(("127.0.0.1", port)) {
            s.set_nodelay(true).ok();
            s.set_read_timeout(Some(Duration::from_secs(60))).ok();
            return Ok(s);
        }
        if matches!(kind.try_wait(), Ok(Some(_))) || Instant::now() > bis {
            return Err("esp-emu ist nicht gestartet".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Wohin diese Firmware übersetzt wird: je Projektordner ein eigener Platz.
pub fn bauordner(plan: &ChipPlan, wurzel: &Path, name: &str) -> PathBuf {
    let ordner = plan.firmware.is_dir().then(|| plan.firmware.file_name()).flatten();
    wurzel.join("bau").join(ordner.unwrap_or(name.as_ref()))
}

/// Flash-Abbild und ELF zu dem, was im Brett als `firmware` steht.
pub fn abbild(plan: &ChipPlan, bau: &Path) -> Erg<(PathBuf, Option<PathBuf>)> {
    let f = &plan.firmware;
    if f.is_file() {
        let elf = f.parent().and_then(finde_elf);
        return Ok((f.clone(), elf));
    }
    for ordner in [bau.join("build"), f.join("build")] {
        let m = ordner.join("merged.bin");
        if m.is_file() {
            return Ok((m, finde_elf(&ordner)));
        }
    }
    Err(format!("{} ist noch nicht gebaut", f.display()))
}

fn finde_elf(ordner: &Path) -> Option<PathBuf> {
    [ordner.to_path_buf(), ordner.join("build")].iter().filter_map(|o| std::fs::read_dir(o).ok()).flatten().flatten()
        .map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "elf"))
}

impl Chip {
    pub fn neu(name: &str, plan: ChipPlan, bau: &Path, arbeit: &Path, wurzel: &Path, uart: Option<(u32, u32)>, an: &Anschluss, fein: bool) -> Erg<Self> {
        let (quelle, elf) = abbild(&plan, bau)?;
        std::fs::create_dir_all(arbeit).map_err(|e| e.to_string())?;
        // Eigene Kopie: der Emulator soll nichts am Gebauten ändern.
        let firmware = arbeit.join("flash.bin");
        std::fs::copy(&quelle, &firmware).map_err(|e| format!("{}: {e}", quelle.display()))?;
        std::fs::write(arbeit.join("einstellung.json"), "{\"autoupdate\":false}").ok();
        let teile: serde_json::Map<_, _> = plan.bauteile.iter()
            .map(|(n, m)| {
                let modul = wurzel.join("bin").join(format!("{m}.wasm"));
                let pins = if an.lage && m == "waveshare28c" { serde_json::json!({"LAGE_FREMD": CS_HILFSPIN}) } else { serde_json::json!({}) };
                (n.clone(), serde_json::json!({"module": modul, "pins": pins}))
            })
            .collect();
        if teile.is_empty() {
            return Err(format!("{name}: mindestens ein Bauteil muss am Brett stehen (z. B. board = \"supermini\")"));
        }
        std::fs::write(arbeit.join("brett.json"), serde_json::json!({"parts": teile}).to_string()).map_err(|e| e.to_string())?;
        let (sperre, [p_cosim, p_steuer, p_gdb, p_web]) = ports(wurzel)?;
        let log = std::fs::File::create(arbeit.join("emulator.log")).map_err(|e| e.to_string())?;
        let mut k = Command::new(wurzel.join("bin/esp-emu"));
        k.args(["--chip", &plan.typ, "--no-panic-intercept", "--log-color", "never"])
            .arg("--config").arg(arbeit.join("einstellung.json"))
            .arg("--firmware").arg(&firmware)
            .arg("--cosim-board").arg(arbeit.join("brett.json"))
            .arg("--cosim-tcp").arg(format!("127.0.0.1:{p_cosim}"))
            .arg("--control-tcp").arg(format!("127.0.0.1:{p_steuer}"))
            .arg("--gdb").arg(p_gdb.to_string())
            .args(&plan.schalter)
            .args(std::env::var("LABOR_SPUR").ok().iter().flat_map(|_| ["--cosim-log".to_string(), arbeit.join("spur.jsonl").display().to_string()]))
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(log);
        // Der Emulator geht wie ein Handy ins WLAN des Chips und reicht den Port heraus.
        if let Some((port, wort)) = &plan.web {
            k.args(["--net", &format!("user,hostfwd=tcp:127.0.0.1:{p_web}-:{port}"), "--wifi-fw-ap-password", wort]);
        }
        if let Some(e) = &elf {
            k.arg("--elf").arg(e);
        }
        // Stirbt der Prüfstand, stirbt der Emulator mit.
        unsafe {
            use std::os::unix::process::CommandExt;
            k.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                Ok(())
            });
        }
        let mut kind = k.spawn().map_err(|e| format!("bin/esp-emu: {e} (erst ./einrichten.sh ausführen)"))?;
        use std::os::fd::AsRawFd;
        unsafe {
            let fd = kind.stdout.as_ref().unwrap().as_raw_fd();
            libc::fcntl(fd, libc::F_SETFL, libc::fcntl(fd, libc::F_GETFL) | libc::O_NONBLOCK);
            libc::fcntl(fd, libc::F_SETPIPE_SZ, 1 << 20);
        }
        let verbunden = verbinde(p_cosim, &mut kind).and_then(|l| Ok((l, verbinde(p_steuer, &mut kind)?)));
        let (leitung, steuer) = match verbunden {
            Ok(v) => v,
            Err(e) => {
                let _ = kind.kill();
                let l = std::fs::read_to_string(arbeit.join("emulator.log")).unwrap_or_default();
                let ende: Vec<&str> = l.lines().rev().take(4).collect();
                return Err(format!("{name}: {e}: {}", ende.into_iter().rev().collect::<Vec<_>>().join(" | ")));
            }
        };
        let mut busse: Vec<Bus> = Vec::new();
        for f in &plan.einwire {
            let i = busse.iter().position(|b| b.pin == f.pin).unwrap_or_else(|| {
                busse.push(Bus::neu(f.pin));
                busse.len() - 1
            });
            busse[i].immer_fein = fein;
            busse[i].fuehler.push((f.name.clone(), crate::ds18b20::Ds18b20::neu(f.nummer)));
        }
        let mut c = Chip {
            name: name.into(), plan, firmware: quelle, kind, arbeit: arbeit.into(),
            leitung: BufReader::with_capacity(1 << 16, leitung), steuer: BufReader::new(steuer), gdb_port: p_gdb, web_port: None,
            busse, zeilen: Vec::new(), angefangen: Vec::new(), uhr_ns: 0, offen_ns: 0, neustarts: 0,
            eigene_neustarts: 0, erwarteter_neustart: false, uart_aus: Vec::new(), uart, panel: Panel::Wartet, elf, _ports: sperre, ungelesen: false,
            bildweg: None, lage: an.lage.then(Lage::default), lage_um: 0, seriell: None,
        };
        if let Some(p) = an.seriell {
            let l = verbinde(p_cosim, &mut c.kind)?;
            c.seriell = Some(Seriell::neu(l, p)?);
        }
        c.web_port = c.plan.web.as_ref().map(|_| p_web);
        c.anmelden(an)?;
        Ok(c)
    }

    pub fn hat_display(&self) -> bool {
        self.plan.bauteile.values().any(|m| m == "waveshare28c")
    }

    fn sende(&mut self, zeit: u64, p: Payload) -> Erg<()> {
        self.ungelesen = !matches!(p, Payload::TimeGrant(_));
        // Nach dem Reset-Befehl gilt schon die neue Uhr, uhr_ns ist noch die alte. Ein Impuls mit
        // alter Zeit läge weit in der Zukunft und hielte alle weiteren an diesem Pin auf.
        let zeit = if self.erwarteter_neustart { 0 } else { zeit };
        self.leitung.get_mut().write_all(&rahmen(zeit, p)).map_err(|e| self.tot(e.to_string()))
    }

    fn empfange(&mut self) -> Erg<EmulatorMessage> {
        lies_rahmen(&mut self.leitung).map_err(|e| self.tot(e.to_string()))
    }

    fn tot(&mut self, grund: String) -> String {
        let l = std::fs::read_to_string(self.arbeit.join("emulator.log")).unwrap_or_default();
        format!("{}: Emulator antwortet nicht ({grund}); letzte Zeile: {}", self.name, l.lines().last().unwrap_or("-"))
    }

    fn anmelden(&mut self, an: &Anschluss) -> Erg<()> {
        let pins = self.busse.iter().fold(0u64, |a, b| a | 1 << b.pin);
        let mut claims = vec![Claim { what: Some(claim::What::Time(TimeClaim {})) }];
        if pins != 0 {
            claims.extend([esp_part::drives(pins), esp_part::watches(pins)]);
        }
        if self.hat_display() {
            claims.push(esp_part::watches(1 << PANEL_TAKT));
        }
        claims.extend(an.impuls.map(|p| esp_part::drives(1 << p)));
        claims.extend(an.spannung.map(esp_part::analog));
        if an.lage {
            claims.push(Claim { what: Some(claim::What::I2c(I2cClaim { addr: Lage::ADRESSE, scl_pin: Some(7), sda_pin: Some(15) })) });
        }
        if let Some((tx, rx)) = self.uart {
            claims.push(Claim { what: Some(claim::What::Uart(UartClaim { tx_pin: Some(tx), rx_pin: Some(rx) })) });
        }
        self.sende(0, Payload::Register(Register { proto_version: 1, name: "labor".into(), claims }))?;
        loop {
            match self.empfange()?.payload {
                Some(Payload::RegisterAck(a)) if a.accepted => break,
                Some(Payload::RegisterAck(a)) => return Err(format!("{}: {}", self.name, a.reject_reason)),
                _ => {}
            }
        }
        self.warte_bis_steht()
    }

    /// Gibt dem Chip `ns` frei; [`Chip::beende`] wartet, bis sie um sind.
    pub fn beginne(&mut self, ns: u64) -> Erg<()> {
        self.offen_ns = ns;
        self.schritt()
    }

    fn schritt(&mut self) -> Erg<()> {
        let vor_panel = self.panel == Panel::Wartet && self.uhr_ns < PANEL_FRIST_NS && self.hat_display();
        let grenze = match (self.ungelesen, vor_panel) {
            (true, _) => NACH_SIGNAL_NS,
            (_, true) => VOR_PANEL_NS,
            _ => u64::MAX,
        };
        let n = self.busse.iter().map(|b| b.schritt(self.uhr_ns)).fold(self.offen_ns.min(grenze), u64::min).max(1);
        self.offen_ns = self.offen_ns.saturating_sub(n);
        self.uhr_ns += n;
        self.sende(0, Payload::TimeGrant(TimeGrant { advance_ns: n }))
    }

    pub fn beende(&mut self) -> Erg<()> {
        self.warte_bis_steht()?;
        self.cs_hilfspin()?;
        while self.offen_ns > 0 {
            self.schritt()?;
            self.warte_bis_steht()?;
            self.cs_hilfspin()?;
        }
        self.konsole();
        Ok(())
    }

    fn warte_bis_steht(&mut self) -> Erg<()> {
        loop {
            let m = self.empfange()?;
            match m.payload {
                Some(Payload::TimeWaiting(_)) => {
                    self.uhr_ns = m.sim_time_ns;
                    for i in 0..self.busse.len() {
                        if self.busse[i].reset_spiegeln(self.uhr_ns) {
                            let pin = self.busse[i].pin;
                            self.sende(self.uhr_ns, Payload::GpioDrive(GpioDrive { pin, level: false }))?;
                        }
                    }
                    return Ok(());
                }
                Some(Payload::GpioLevel(g)) => {
                    if g.pin == PANEL_TAKT && !g.level && self.panel == Panel::Wartet {
                        self.panel = Panel::Startet;
                    }
                    let steht = self.uhr_ns;
                    let Some(b) = self.busse.iter_mut().find(|b| b.pin == g.pin) else { continue };
                    let Some(w) = b.flanke(g.level, m.sim_time_ns, steht) else { continue };
                    let welle = match (w.hoch_ns, w.tief_ns) {
                        (_, 0) => Payload::GpioDrive(GpioDrive { pin: g.pin, level: true }),
                        (0, t) => Payload::PulseDrive(PulseDrive { pin: g.pin, first_level: false, widths_ns: vec![t] }),
                        (h, t) => Payload::PulseDrive(PulseDrive { pin: g.pin, first_level: true, widths_ns: vec![h, t] }),
                    };
                    self.sende(steht, welle)?;
                }
                Some(Payload::UartTx(u)) => self.uart_aus.extend(u.data),
                Some(Payload::BusRequest(r)) => {
                    let (Some(l), Some(bus_request::Op::I2c(t))) = (&mut self.lage, &r.op) else { continue };
                    l.laufen(m.sim_time_ns.saturating_sub(self.lage_um));
                    self.lage_um = m.sim_time_ns;
                    let data = l.bus(&t.write, t.read_len as usize);
                    let antwort = BusReply { correlation_id: r.correlation_id, op: BusOp::I2c as i32, ack: true, data };
                    self.sende(m.sim_time_ns, Payload::BusReply(antwort))?;
                }
                Some(Payload::ChipReset(_)) => {
                    self.konsole();
                    self.neustarts += 1;
                    self.bildweg = None;
                    if !std::mem::take(&mut self.erwarteter_neustart) {
                        self.eigene_neustarts += 1;
                    }
                    self.uhr_ns = m.sim_time_ns;
                    self.panel = Panel::Wartet;
                    self.lage_um = 0;
                }
                _ => {}
            }
        }
    }

    /// Setzt den Hilfspin auf High, kurz bevor die ersten Panel-Befehle kommen.
    /// Nicht früher: Ein GDB-Zugriff vor oder während des Bluetooth-Starts lässt
    /// die Bluetooth-Nachbildung hängen.
    fn cs_hilfspin(&mut self) -> Erg<()> {
        if self.panel != Panel::Startet || !self.hat_display() {
            return Ok(());
        }
        self.panel = Panel::Erledigt;
        let mut g = self.gdb()?;
        g.schreibe(0x6000_4008, 1 << CS_HILFSPIN)?;
        g.schreibe(0x6000_4024, 1 << CS_HILFSPIN)
    }

    /// Wo im Quelltext der Absturz passierte, der ab Zeile `ab` gemeldet wird:
    /// aus `MEPC`/`RA` (C3) oder `Backtrace:` (S3), innerste Stelle zuerst.
    pub fn absturzort(&self, ab: usize) -> Vec<String> {
        let Some(l) = self.elf.as_ref().and_then(|e| addr2line::Loader::new(e).ok()) else { return Vec::new() };
        let mut orte: Vec<String> = Vec::new();
        for z in self.zeilen[ab..].iter().take(40) {
            let worte: Vec<&str> = z.text.split_whitespace().collect();
            let adressen: Vec<&str> = match worte.first() {
                Some(&"MEPC") => [2, 5].iter().filter_map(|i| worte.get(*i).copied()).collect(),
                Some(&"Backtrace:") => worte[1..].iter().filter_map(|w| w.split(':').next()).collect(),
                _ => continue,
            };
            for (i, a) in adressen.iter().enumerate() {
                let Some(a) = a.strip_prefix("0x").and_then(|a| u64::from_str_radix(a, 16).ok()) else { continue };
                // Rücksprungadressen zeigen hinter den Aufruf.
                let ort = l.find_location(a.saturating_sub((i > 0) as u64)).ok().flatten();
                if let Some((datei, zeile)) = ort.and_then(|o| Some((o.file?.to_string(), o.line?))) {
                    let o = format!("{}:{zeile}", datei.trim_start_matches("/p/"));
                    if !orte.contains(&o) {
                        orte.push(o);
                    }
                }
            }
            break;
        }
        orte
    }

    /// Holt, was der Chip auf die Konsole geschrieben hat.
    fn konsole(&mut self) {
        let mut b = [0; 65536];
        let aus = self.kind.stdout.as_mut().unwrap();
        while let Ok(n @ 1..) = aus.read(&mut b) {
            self.angefangen.extend(&b[..n]);
        }
        while let Some(i) = self.angefangen.iter().position(|&c| c == b'\n') {
            let z: Vec<u8> = self.angefangen.drain(..=i).collect();
            let text = ohne_farben(&String::from_utf8_lossy(&z));
            self.zeilen.push(Zeile { nr: self.zeilen.len(), ms: self.uhr_ns as f64 / 1e6, text });
        }
    }

    /// Eingabe an einen Fühler; ein Kurzschluss hält die ganze Leitung unten.
    pub fn fuehler_eingabe(&mut self, name: &str, eingabe: &str) -> Erg<()> {
        let Some(b) = self.busse.iter_mut().find(|b| b.fuehler.iter().any(|(n, _)| n == name)) else { return Ok(()) };
        b.fuehler.iter_mut().find(|(n, _)| n == name).unwrap().1.eingabe(eingabe)?;
        let (pin, level) = (b.pin, !b.kurzschluss());
        self.sende(self.uhr_ns, Payload::GpioDrive(GpioDrive { pin, level }))
    }

    pub fn fuehler_temperatur(&mut self, name: &str, t: f64) {
        for (_, f) in self.busse.iter_mut().flat_map(|b| &mut b.fuehler).filter(|(n, _)| n == name) {
            let _ = f.eingabe(&format!("temperatur={t:.4}"));
        }
    }

    /// Zieht den Pin in `in_ns` für `lang_ns` auf Low.
    pub fn impuls(&mut self, pin: u32, in_ns: u64, lang_ns: u32) -> Erg<()> {
        self.sende(self.uhr_ns + in_ns, Payload::PulseDrive(PulseDrive { pin, first_level: false, widths_ns: vec![lang_ns] }))
    }

    pub fn spannung(&mut self, pin: u32, millivolts: u32) -> Erg<()> {
        self.sende(self.uhr_ns, Payload::AnalogDrive(AnalogDrive { pin, millivolts }))
    }

    pub fn seriell_lies(&mut self) -> Vec<u8> {
        self.seriell.iter().flat_map(|s| s.ein.try_iter()).flatten().collect()
    }

    pub fn seriell_sende(&mut self, data: Vec<u8>) -> Erg<()> {
        if data.is_empty() {
            return Ok(());
        }
        self.ungelesen = true;
        self.seriell.as_mut().map_or(Ok(()), |s| s.sende(Payload::UartRx(UartRx { data })))
    }

    /// Die letzte Zeile `WERTE name=zahl ...`, mit der die Firmware sagt, was
    /// sie gerade weiß.
    pub fn werte(&self) -> serde_json::Map<String, serde_json::Value> {
        let z = self.zeilen.iter().rev().take(400).find_map(|z| z.text.strip_prefix("WERTE "));
        z.unwrap_or("").split(' ').filter_map(|p| p.split_once('=')).filter_map(|(k, v)| Some((k.into(), v.parse::<f64>().ok()?.into()))).collect()
    }

    pub fn uart_ein(&mut self, data: Vec<u8>) -> Erg<()> {
        self.sende(0, Payload::UartRx(UartRx { data }))
    }

    pub fn tippe(&mut self, text: &str) -> Erg<()> {
        let e = self.kind.stdin.as_mut().unwrap();
        e.write_all(text.as_bytes()).and_then(|_| e.flush()).map_err(|e| e.to_string())
    }

    pub fn steuer(&mut self, befehl: &str) -> Erg<String> {
        self.steuer.get_mut().write_all(format!("{befehl}\n").as_bytes()).map_err(|e| e.to_string())?;
        let mut a = String::new();
        self.steuer.read_line(&mut a).map_err(|e| e.to_string())?;
        match a.trim().strip_prefix("ok") {
            Some(r) => Ok(r.trim().into()),
            None => Err(format!("{}: {}", self.name, a.trim())),
        }
    }

    pub fn neustart(&mut self) -> Erg<()> {
        self.erwarteter_neustart = true;
        self.steuer("reset").map(|_| ())
    }

    /// Das Bild ohne die ganze Prüfung davor; `None`, wenn der Weg nicht (mehr) stimmt.
    pub fn schnellbild(&self) -> Erg<Option<Vec<u8>>> {
        let Some((weg, sicht)) = self.bildweg.as_ref().filter(|w| w.1.sichtbar) else { return Ok(None) };
        let mut b = weg.schnell(self.gdb_port)?;
        if let Some(b) = &mut b {
            sicht.zeige(b);
        }
        Ok(b)
    }

    pub fn gdb(&self) -> Erg<Sitzung> {
        Sitzung::neu(self.gdb_port)
    }

    /// Baudrate des UART, der auf Pin `tx` sendet, aus dessen Registern.
    pub fn baud(&self, tx: u32) -> Erg<Option<f64>> {
        let s3 = self.plan.typ == "esp32s3";
        let (signale, konsole): (&[(u32, u32)], u32) = if s3 {
            (&[(12, 0x6000_0000), (15, 0x6001_0000), (18, 0x6002_E000)], 43)
        } else {
            (&[(6, 0x6000_0000), (9, 0x6001_0000)], 21)
        };
        let mut g = self.gdb()?;
        let sel = g.wort(0x6000_4554 + 4 * tx)? & if s3 { 0x1FF } else { 0xFF };
        let frei = if s3 { 256 } else { 128 };
        let Some(&(_, basis)) = signale.iter().find(|(s, _)| sel == *s || sel == frei && *s == signale[0].0 && tx == konsole)
        else {
            return Ok(None);
        };
        let (teiler, takt) = (g.wort(basis + 0x14)?, g.wort(basis + 0x78)?);
        let quelle = match takt >> 20 & 3 { 1 => 80e6, 2 => 17.5e6, _ => 40e6 };
        let (a, b, n) = ((takt >> 6 & 63) as f64, (takt & 63) as f64, (takt >> 12 & 255) as f64);
        let vor = n + 1.0 + if a > 0.0 { b / a } else { 0.0 };
        let t = (teiler & 0xFFF) as f64 + (teiler >> 20 & 15) as f64 / 16.0;
        Ok((t > 0.0).then(|| quelle / vor / t))
    }
}

impl Drop for Chip {
    fn drop(&mut self) {
        let _ = self.kind.kill();
        let _ = self.kind.wait();
    }
}

fn ohne_farben(z: &str) -> String {
    let mut aus = String::new();
    let mut c = z.trim_end_matches(['\r', '\n']).chars();
    while let Some(x) = c.next() {
        if x == '\x1b' {
            for y in c.by_ref() {
                if y.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            aus.push(x);
        }
    }
    aus
}
