//! Was auf dem ESP32-C3 SuperMini neben dem Chip sitzt: die blaue LED an
//! GPIO 8 (leuchtet bei Low) und der BOOT-Taster an GPIO 9 (zieht auf Low).

use esp_part::prelude::*;

const LED: u32 = 8;
const BOOT: u32 = 9;

#[derive(Default)]
struct SuperMini {
    led: bool,
    boot: bool,
    neu: bool,
}

impl Device for SuperMini {
    const NAME: &'static str = "supermini";
    fn configure(&mut self, _: &PartConfig) {}
    fn claims(&self) -> Vec<Claim> {
        vec![drives(1 << BOOT)]
    }
    fn on_pins(&mut self, pegel: u64, _: u64) {
        self.led = pegel >> LED & 1 == 0;
    }
    fn poll(&mut self, jetzt: u64) -> Option<EmulatorMessage> {
        std::mem::take(&mut self.neu).then(|| drive(BOOT, !self.boot, jetzt))
    }
    /// `boot:druecken`, `boot:loslassen`
    fn on_input(&mut self, name: &str) {
        self.boot = match name {
            "boot:druecken" => true,
            "boot:loslassen" => false,
            _ => return,
        };
        self.neu = true;
    }
    fn state(&self) -> Option<State> {
        Some(State::new().set("led", self.led).set("boot_gedrueckt", self.boot))
    }
}

esp_part::export_part!(SuperMini);
