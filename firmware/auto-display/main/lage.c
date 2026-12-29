#include "lage.h"
#include <stdio.h>
#include <time.h>
#include "anzeige.h"

static i2c_master_dev_handle_t lage, uhr;
static int stumm;
static bool richte_ein(void);

static bool schreibe(i2c_master_dev_handle_t d, uint8_t reg, uint8_t wert) {
  return i2c_master_transmit(d, (uint8_t[]){reg, wert}, 2, 20) == ESP_OK;
}
static bool lies(i2c_master_dev_handle_t d, uint8_t reg, uint8_t *b, int n) {
  return i2c_master_transmit_receive(d, &reg, 1, b, n, 20) == ESP_OK;
}

bool lage_start(void) {
  i2c_device_config_t c = {.device_address = 0x6B, .scl_speed_hz = 400000};
  ESP_ERROR_CHECK(i2c_master_bus_add_device(anzeige_i2c(), &c, &lage));
  c.device_address = 0x51;
  ESP_ERROR_CHECK(i2c_master_bus_add_device(anzeige_i2c(), &c, &uhr));
  return richte_ein();
}

static bool richte_ein(void) {
  uint8_t id;
  return lies(lage, 0x00, &id, 1) && id == 0x05 &&
         schreibe(lage, 0x02, 0x40) &&  // CTRL1: Adresse zählt mit, kleines Byte zuerst
         schreibe(lage, 0x03, 0x16) &&  // CTRL2: ±4 g, 125 Messungen/s
         schreibe(lage, 0x06, 0x07) &&  // CTRL5: Tiefpass 17 Hz gegen das Brummen des Motors
         schreibe(lage, 0x08, 0x01);    // CTRL7: nur Beschleunigung
}

bool lage_lies(float g[3]) {
  uint8_t b[6];
  bool da = lies(lage, 0x35, b, 6);
  for (int i = 0; da && i < 3; i++) g[i] = (int16_t)(b[2 * i] | b[2 * i + 1] << 8) / 8192.0f;
  // Ohne Schwerkraft misst er nicht: Nach einem Aussetzer hat er seine Einstellungen vergessen.
  if (da && g[0] * g[0] + g[1] * g[1] + g[2] * g[2] > 0.1f) { stumm = 0; return true; }
  if (++stumm % 50 == 0 && richte_ein()) printf("LAGE Sensor neu gestartet\n");
  return false;
}

static int aus_bcd(uint8_t v) { return (v >> 4) * 10 + (v & 15); }
static uint8_t in_bcd(int v) { return v / 10 << 4 | v % 10; }

int64_t uhr_lies(void) {
  uint8_t r[7];
  if (!lies(uhr, 0x04, r, 7) || r[0] & 0x80) return 0;  // Bit 7: stand zwischendurch
  struct tm t = {.tm_sec = aus_bcd(r[0]), .tm_min = aus_bcd(r[1] & 0x7F), .tm_hour = aus_bcd(r[2] & 0x3F),
                 .tm_mday = aus_bcd(r[3] & 0x3F), .tm_mon = aus_bcd(r[5] & 0x1F) - 1, .tm_year = aus_bcd(r[6]) + 100};
  // timegm gibt es hier nicht: Tage selbst zählen.
  int j = t.tm_year + 1900 - (t.tm_mon < 2), m = t.tm_mon + (t.tm_mon < 2 ? 10 : -2);
  int64_t tage = j * 365LL + j / 4 - j / 100 + j / 400 + (153 * m + 2) / 5 + t.tm_mday - 1 - 719468;
  return tage * 86400 + t.tm_hour * 3600 + t.tm_min * 60 + t.tm_sec;
}

void uhr_stelle(int64_t utc) {
  time_t s = utc;
  struct tm t;
  gmtime_r(&s, &t);
  uint8_t b[] = {0x04, in_bcd(t.tm_sec), in_bcd(t.tm_min), in_bcd(t.tm_hour), in_bcd(t.tm_mday), t.tm_wday, in_bcd(t.tm_mon + 1), in_bcd(t.tm_year % 100)};
  i2c_master_transmit(uhr, b, sizeof b, 20);
}
