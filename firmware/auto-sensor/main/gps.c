// GPS-Empfänger von u-blox (ab M9, geplant ist ein M10): sucht die Baudrate, stellt auf 10
// Messungen je Sekunde und liest die Meldung NAV-PVT. Hört das Modul nicht auf
// die Befehle (M8 oder Nachbau), liest er dessen NMEA-Zeilen RMC und GGA.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "box.h"
#include "driver/uart.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

#define GPS UART_NUM_0
#define ZIEL_BAUD 115200

static const int BAUD[] = {ZIEL_BAUD, 38400, 9600, 57600};
static int64_t ubx_um, nmea_um;   // wann zuletzt etwas Gültiges kam

static uint32_t u4(const uint8_t *p) { return p[0] | p[1] << 8 | p[2] << 16 | (uint32_t)p[3] << 24; }

// Tage seit 1.1.1970 (Gregorianischer Kalender)
static int64_t tage(int j, int m, int d) {
  j -= m <= 2;
  int64_t e = j / 400;
  int y = j - e * 400, t = (153 * (m + (m > 2 ? -3 : 9)) + 2) / 5 + d - 1;
  return e * 146097 + y * 365 + y / 4 - y / 100 + t - 719468;
}

// G,Fix,Satelliten,Tempo cm/s,Kurs 0,1°,Höhe dm,Zeit UTC s,Breite,Länge
static void melde(int fix, int sats, float cms, float kurs, float hoehe, int64_t utc, double lat, double lon) {
  static int war = -1;
  // Prüfsumme gut, Inhalt Unsinn (auch nan): lieber kein Empfang als ein falscher Wert.
  if (!(cms >= 0 && cms < 11000 && fabsf(kurs) <= 360 && fabsf(hoehe) < 10000 && fabs(lat) <= 90 && fabs(lon) <= 180)) fix = 0;
  if (sats < 0 || sats > 255) sats = 0;
  if (fix != war) printf("GPS %s, %d Satelliten\n", fix ? "hat Empfang" : "sucht", sats);
  war = fix;
  if (fix) sende("G,1,%d,%.0f,%.0f,%.0f,%lld,%.5f,%.5f", sats, cms, kurs * 10, hoehe * 10, utc, lat, lon);
  else sende("G,0,%d,0,0,0,%lld,0,0", sats, utc);
}

static void pvt(const uint8_t *p) {
  ubx_um = esp_timer_get_time();
  int64_t utc = (p[11] & 3) == 3 ? tage(p[4] | p[5] << 8, p[6], p[7]) * 86400 + p[8] * 3600 + p[9] * 60 + p[10] : 0;
  bool fix = p[20] >= 2 && p[20] <= 4 && p[21] & 1;
  melde(fix, p[23], (int32_t)u4(p + 60) / 10.0f, (int32_t)u4(p + 64) * 1e-5f, (int32_t)u4(p + 36) / 1000.0f, utc,
        (int32_t)u4(p + 28) * 1e-7, (int32_t)u4(p + 24) * 1e-7);
}

static double grad(const char *f, const char *seite) {
  double v = atof(f), g = floor(v / 100);
  g += (v - g * 100) / 60;
  return *seite == 'S' || *seite == 'W' ? -g : g;
}

static void nmea(char *z) {
  char *st = strchr(z, '*');
  if (!st) return;
  uint8_t p = 0;
  for (char *c = z; c < st; c++) p ^= *c;
  if (strtol(st + 1, NULL, 16) != p) return;
  nmea_um = esp_timer_get_time();
  *st = 0;
  char *f[20];
  int n = 0;
  for (char *c = z; c && n < 20; n++) {
    f[n] = c;
    if ((c = strchr(c, ','))) *c++ = 0;
  }
  static float hoehe;
  static int sats;
  if (strlen(f[0]) != 5) return;
  if (!strcmp(f[0] + 2, "GGA") && n > 9) {
    sats = atoi(f[7]);
    hoehe = atof(f[9]);
  } else if (!strcmp(f[0] + 2, "RMC") && n > 9 && nmea_um - ubx_um > 2000000) {
    int h = atoi(f[1]), d = atoi(f[9]);
    int64_t utc = d && *f[2] == 'A' ? tage(2000 + d % 100, d / 100 % 100, d / 10000) * 86400 + h / 10000 * 3600 + h / 100 % 100 * 60 + h % 100 : 0;
    // Ohne Empfang erfinden manche Module ein Datum.
    melde(*f[2] == 'A', sats, atof(f[7]) * 51.4444f, atof(f[8]), hoehe, utc, grad(f[3], f[4]), grad(f[5], f[6]));
  }
}

static void byte(uint8_t c) {
  static uint8_t b[256];
  static int n;
  if (!n && c != 0xB5 && c != '$') return;
  b[n++] = c;
  if (b[0] == '$') {
    if (c == '\n' || n == 120) {
      b[n - 1] = 0;
      nmea((char *)b + 1);
      n = 0;
    }
    return;
  }
  if (n == 2 && c != 0x62) n = 0;
  if (n < 6) return;
  int l = b[4] | b[5] << 8;
  if (l > sizeof b - 8) { n = 0; return; }
  if (n < l + 8) return;
  uint8_t a = 0, k = 0;
  for (int i = 2; i < l + 6; i++) k += a += b[i];
  if (a == b[l + 6] && k == b[l + 7] && b[2] == 0x01 && b[3] == 0x07 && l >= 92) pvt(b + 6);
  n = 0;
}

static void ubx(uint8_t klasse, uint8_t id, const uint8_t *d, int l) {
  uint8_t k[6] = {0xB5, 0x62, klasse, id, l, l >> 8}, a = 0, b = 0;
  for (int i = 2; i < 6; i++) b += a += k[i];
  for (int i = 0; i < l; i++) b += a += d[i];
  uart_write_bytes(GPS, k, 6);
  uart_write_bytes(GPS, d, l);
  uart_write_bytes(GPS, (uint8_t[]){a, b}, 2);
  uart_wait_tx_done(GPS, pdMS_TO_TICKS(200));
}

// CFG-VALSET: ein Wert, gilt bis zum Ausschalten.
static void stelle(uint32_t schluessel, uint32_t wert, int bytes) {
  uint8_t d[12] = {0, 1, 0, 0, schluessel, schluessel >> 8, schluessel >> 16, schluessel >> 24,
                   wert, wert >> 8, wert >> 16, wert >> 24};
  ubx(0x06, 0x8A, d, 8 + bytes);
}

static bool hoere(int ms) {
  uint8_t b[128];
  int64_t ab = esp_timer_get_time();
  while (esp_timer_get_time() - ab < ms * 1000LL) {
    int n = uart_read_bytes(GPS, b, sizeof b, pdMS_TO_TICKS(20));
    for (int i = 0; i < n; i++) byte(b[i]);
    if (ubx_um > ab || nmea_um > ab) return true;
  }
  return false;
}

static void aufgabe(void *x) {
  for (;;) {
    int da = 0;
    for (int i = 0; !da; i = (i + 1) % 4) {
      uart_set_baudrate(GPS, BAUD[i]);
      uart_flush_input(GPS);
      if (hoere(1300)) da = BAUD[i];
    }
    printf("GPS gefunden, %d Baud\n", da);
    if (da != ZIEL_BAUD) {
      stelle(0x40520001, ZIEL_BAUD, 4);  // CFG-UART1-BAUDRATE
      uart_set_baudrate(GPS, ZIEL_BAUD);
      if (!hoere(1500)) uart_set_baudrate(GPS, da);  // Nachbau: bleibt, wie er war
    }
    stelle(0x20910007, 1, 1);    // CFG-MSGOUT-UBX_NAV_PVT_UART1
    stelle(0x20110021, 4, 1);    // CFG-NAVSPG-DYNMODEL: Auto
    stelle(0x30210001, 100, 2);  // CFG-RATE-MEAS: alle 100 ms
    // NMEA erst abschalten, wenn NAV-PVT wirklich kommt. Ging der Befehl oben verloren, wäre es sonst ganz still.
    bool nmea_an = true;
    int64_t ab = esp_timer_get_time();
    while (hoere(3000)) {
      if (!nmea_an) continue;
      if (ubx_um > ab) {
        stelle(0x10740002, 0, 1);  // CFG-UART1OUTPROT-NMEA aus
        nmea_an = false;
      } else if (esp_timer_get_time() - ab > 3000000) {
        stelle(0x20910007, 1, 1);
        stelle(0x30210001, 100, 2);
        ab = esp_timer_get_time();
      }
    }
    printf("GPS verstummt\n");
    melde(0, 0, 0, 0, 0, 0, 0, 0);
  }
}

void gps_start(void) {
  uart_config_t c = {.baud_rate = ZIEL_BAUD, .data_bits = UART_DATA_8_BITS, .parity = UART_PARITY_DISABLE,
                     .stop_bits = UART_STOP_BITS_1, .source_clk = UART_SCLK_DEFAULT};
  ESP_ERROR_CHECK(uart_driver_install(GPS, 1024, 0, 0, NULL, 0));
  ESP_ERROR_CHECK(uart_param_config(GPS, &c));
  ESP_ERROR_CHECK(uart_set_pin(GPS, PIN_GPS_TX, PIN_GPS_RX, -1, -1));
  xTaskCreate(aufgabe, "gps", 4096, NULL, 6, NULL);
}
