//! Alles, was auf dem Waveshare ESP32-S3-LCD-2.8C (ohne Touch) neben dem Chip
//! sitzt: Portbaustein TCA9554, Uhr PCF85063A, Lagesensor QMI8658, Panel
//! ST7701, Beleuchtung, Akkumessung, Summer. Die Verdrahtung ist fest.
//!
//! Reset (EXIO1) und Chip-Select (EXIO3) des Panels hängen am Portbaustein,
//! nicht am Chip. Darum sitzt alles in einem Teil.

mod chips;
mod init;
mod panel;

use chips::{Lage, Port, Uhr};
use esp_part::prelude::*;
use panel::Panel;

const SDA: u32 = 15;
const SCL: u32 = 7;
const PANEL_CLK: u32 = 2;
const PANEL_MOSI: u32 = 1;
/// Kein Chip-Pin führt das Chip-Select des Panels, der Emulator verlangt aber
/// einen Ausgang, der beim Senden „gewählt“ steht. GPIO 16 (Touch-Interrupt) ist
/// an diesem Board ohne Touch frei; `labor` schaltet ihn als Ausgang auf High,
/// sobald die Firmware den SPI-Bus startet. Ob das Panel wirklich hört,
/// entscheidet EXIO3 im Portbaustein.
const CS_ERSATZ: u32 = 16;
const LICHT: u32 = 6;
const AKKU: u32 = 4;

pub struct Board {
    port: Port,
    uhr: Uhr,
    lage: Lage,
    panel: Panel,
    licht: f64,
    akku_v: f64,
    akku_neu: bool,
    jetzt: u64,
    /// Den Lagesensor stellt der Prüfstand (virtuelles Auto).
    lage_fremd: bool,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            port: Port::default(),
            uhr: Uhr::default(),
            lage: Lage::default(),
            panel: Panel::default(),
            licht: 0.0,
            akku_v: 4.1,
            akku_neu: true,
            jetzt: 0,
            lage_fremd: false,
        }
    }
}

impl Board {
    fn zeit(&mut self, jetzt: u64) {
        // Rückwärts heißt: nur der Chip wurde neu gestartet, das Board nicht.
        let vergangen = if jetzt < self.jetzt { jetzt } else { jetzt - self.jetzt };
        self.jetzt = jetzt;
        self.uhr.laufen(vergangen);
        self.lage.laufen(vergangen);
        self.panel.laufen(vergangen);
    }
}

impl Device for Board {
    const NAME: &'static str = "waveshare28c";
    const ON_BUS: bool = true;
    const ON_MESSAGE: bool = true;

    fn configure(&mut self, c: &PartConfig) {
        self.lage_fremd = c.pins.contains_key("LAGE_FREMD");
    }

    fn claims(&self) -> Vec<Claim> {
        let i2c = |addr| Claim {
            what: Some(claim::What::I2c(I2cClaim { addr, scl_pin: Some(SCL), sda_pin: Some(SDA) })),
        };
        let spi = SpiClaim {
            cs_pin: Some(CS_ERSATZ),
            clk_pin: Some(PANEL_CLK),
            mosi_pin: Some(PANEL_MOSI),
            cs_active_high: Some(true),
            ..Default::default()
        };
        let mut c: Vec<Claim> = [Port::ADRESSE, Uhr::ADRESSE].map(i2c).into();
        if !self.lage_fremd {
            c.push(i2c(Lage::ADRESSE));
        }
        c.extend([Claim { what: Some(claim::What::Spi(spi)) }, analog(AKKU), reads_pwm(1 << LICHT)]);
        c
    }

    fn on_pins(&mut self, _: u64, jetzt: u64) {
        self.zeit(jetzt);
    }

    fn on_pwm(&mut self, p: &PwmState) {
        if p.pin == LICHT {
            self.licht = if p.period_ns == 0 { 0.0 } else { p.high_ns as f64 / p.period_ns as f64 };
        }
    }

    fn on_bus(&mut self, r: &BusRequest) -> Option<BusReply> {
        let antwort = |op: BusOp, data: Option<Vec<u8>>| BusReply {
            correlation_id: r.correlation_id,
            op: op as i32,
            ack: data.is_some(),
            data: data.unwrap_or_default(),
        };
        match r.op.as_ref()? {
            bus_request::Op::I2c(t) => {
                let n = t.read_len as usize;
                let data = match t.addr {
                    Port::ADRESSE => {
                        let d = self.port.bus(&t.write, n);
                        self.panel.leitungen(self.port.pegel(0), !self.port.pegel(2));
                        Some(d)
                    }
                    Uhr::ADRESSE => Some(self.uhr.bus(&t.write, n)),
                    Lage::ADRESSE => Some(self.lage.bus(&t.write, n)),
                    _ => None,
                };
                Some(antwort(BusOp::I2c, data))
            }
            bus_request::Op::Spi(t) => {
                self.panel.spi(t);
                (t.rx_len > 0).then(|| antwort(BusOp::Spi, None))
            }
            _ => None,
        }
    }

    fn poll(&mut self, jetzt: u64) -> Option<EmulatorMessage> {
        self.zeit(jetzt);
        // Spannungsteiler 1:3; 0,980952 ist Waveshares Korrekturfaktor.
        std::mem::take(&mut self.akku_neu)
            .then(|| hold(AKKU, (self.akku_v * 1000.0 * 0.980952 / 3.0).round() as u32, jetzt))
    }

    /// `set:ax|ay|az=` (g), `set:gx|gy|gz=` (°/s), `kippen:X,Y` (Grad),
    /// `set:innentemperatur=`, `set:akku=` (Volt), `uhr:2026-12-25T14:30:00`.
    fn on_input(&mut self, name: &str) {
        if let Some(("akku", v)) = set_value(name) {
            self.akku_v = v.clamp(0.0, 5.0);
            self.akku_neu = true;
        } else if let Some(t) = name.strip_prefix("uhr:") {
            self.uhr.stellen(t);
        } else {
            self.lage.eingabe(name);
        }
    }

    fn state(&self) -> Option<State> {
        let s = State::new()
            .set("akku_v", self.akku_v)
            .set("beleuchtung_prozent", (self.licht * 1000.0).round() / 10.0)
            .set("summer", self.port.pegel(7) && self.port.ist_ausgang(7))
            .set("exio", format!("{:08b}", self.port.alle()))
            .set("uhr", self.uhr.text())
            .set("uhr_gestellt", self.uhr.gestellt());
        Some(self.panel.zustand(self.lage.zustand(s)))
    }
}

esp_part::export_part!(Board, buffer = 16384);
