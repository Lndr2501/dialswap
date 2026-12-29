// Bordcomputer im rechten Ausschnitt. Ein Task rechnet 50-mal je Sekunde mit
// den Messwerten, ein zweiter malt auf dem anderen Kern.
#include <fcntl.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "anzeige.h"
#include "driver/uart.h"
#include "einst.h"
#include "esp_heap_caps.h"
#include "esp_lcd_panel_rgb.h"
#include "esp_timer.h"
#include "fahrt.h"
#include "handy.h"
#include "freertos/FreeRTOS.h"
#include "freertos/semphr.h"
#include "freertos/task.h"
#include "lage.h"
#include "lvgl.h"
#include "malen.h"
#include "seiten.h"

#define KABEL UART_NUM_1
#define TAKT_MS 20

static Ein ein;
static Aus aus;
static SemaphoreHandle_t schloss;
static int64_t utc_um, utc_da;  // Uhrzeit und wann sie kam
static int64_t kabel_um = -1, gps_um = -1, temp_um[3];
static uint32_t gesendet, kaputt, bilder;

static uint32_t uhr_ms(void) { return esp_timer_get_time() / 1000; }
static float sekunden(void) { return esp_timer_get_time() / 1e6f; }

// Falsch auch bei nan. Die Prüfsumme fängt nicht jeden Fehler auf dem Kabel.
static bool in(double x, double min, double max) { return x >= min && x <= max; }

// ---------- Zeilen von der Sensorbox: INHALT*PRÜFSUMME ----------
static void zeile(char *z) {
  char *s = strrchr(z, '*');
  uint8_t p = 0;
  for (char *c = z; s && c < s; c++) p ^= *c;
  if (!s || strtol(s + 1, NULL, 16) != p) { kaputt++; return; }
  *s = 0;
  gesendet++;
  int64_t t = esp_timer_get_time();
  if (kabel_um < 0) printf("KABEL Sensorbox da\n");
  kabel_um = t;
  float x;
  int i;
  if (sscanf(z, "R,%f", &x) == 1) { if (in(x, 0, 12000)) ein.rpm = x; }
  else if (sscanf(z, "U,%f", &x) == 1) { if (in(x, 0, 30)) ein.volt = x; }
  else if (sscanf(z, "T,%d,%f", &i, &x) == 2 && i >= 0 && i < 3) {
    if (!in(x, -60, 200)) return;
    ein.temp[i] = x;
    ein.temp_ok[i] = true;
    temp_um[i] = t;
  } else if (sscanf(z, "T,%d,-", &i) == 1 && i >= 0 && i < 3) ein.temp_ok[i] = false;
  else if (z[0] == 'G') {
    int fix, sats;
    float v, k, h;
    long long utc;
    double la, lo;
    if (sscanf(z, "G,%d,%d,%f,%f,%f,%lld,%lf,%lf", &fix, &sats, &v, &k, &h, &utc, &la, &lo) != 8) return;
    if (!in(sats, 0, 255) || !in(v, 0, 11000) || !in(k, -3600, 3600) || !in(h, -5000, 100000) || !in(la, -90, 90) || !in(lo, -180, 180)) return;
    ein.sats = sats;
    // 2026 bis 2099: Mehr kann auch der Uhrenbaustein nicht.
    if (utc > 1767225600 && utc < 4070908800) {
      static int64_t gestellt;
      if (llabs(utc - gestellt) > 3600) { uhr_stelle(utc); gestellt = utc; }
      utc_da = utc; utc_um = t;
    }
    if (!fix) return;
    ein.gps_nr++;
    gps_um = t;
    ein.gps_v = v * 0.036f;
    // Im Stand rät das GPS die Richtung nur: die letzte behalten.
    if (ein.gps_v > 3) ein.kurs = fmodf(k / 10 + 360, 360);
    ein.hoehe += (h / 10 - ein.hoehe) * (ein.hoehe ? 0.1f : 1);
    ein.lat = la; ein.lon = lo;
  }
}

static void lies_kabel(void) {
  static char z[128];
  static int n;
  uint8_t c;
  while (uart_read_bytes(KABEL, &c, 1, 0) == 1) {
    if (c != '\n') { if (n < sizeof z - 1) z[n++] = c; continue; }
    z[n] = 0;
    n = 0;
    zeile(z);
  }
}

// Nach einem Befehl im nächsten Stand sichern
static bool geaendert;

void stand_hole(Ein *e, Aus *a) {
  xSemaphoreTake(schloss, portMAX_DELAY);
  *e = ein;
  *a = aus;
  xSemaphoreGive(schloss);
}
bool stand_befehl(char *z) {
  xSemaphoreTake(schloss, portMAX_DELAY);
  bool ok = einst_befehl(z, &ein, &aus);
  geaendert |= ok;
  xSemaphoreGive(schloss);
  return ok;
}

static void lies_usb(void) {
  static char z[160];
  static int n;
  char c;
  while (read(STDIN_FILENO, &c, 1) == 1) {
    if (c != '\n' && c != '\r') { if (n < sizeof z - 1) z[n++] = c; continue; }
    if (!n) continue;
    z[n] = 0;
    n = 0;
    char alt[24];
    strlcpy(alt, z, sizeof alt);
    bool ok = einst_befehl(z, &ein, &aus);
    if (ok && strncmp(alt, "reifen", 6)) geaendert = true;
    printf(ok ? "OK %s\n" : "UNBEKANNT %s\n", alt);
  }
}

// ---------- Lagesensor: aus Sensor- in Fahrzeugrichtung ----------
static void lies_lage(float dt) {
  static float summe[3], still;
  float g[3];
  ein.lage_ok = lage_lies(g);
  if (!ein.lage_ok) return;
  // Im Stand zeigt nur die Schwerkraft: So weiß er, wie schräg er sitzt. Sitzt
  // er plötzlich ganz anders, wurde er umgebaut, etwa vom Tisch ins Auto.
  bool ruhig = !(ein.rpm > 0) && (gps_um < 0 || ein.gps_v < 1);
  for (int i = 0; i < 3; i++) if (still > 0 && fabsf(g[i] - summe[i] / still) > 0.06f) ruhig = false;
  if (!ruhig) { still = 0; memset(summe, 0, sizeof summe); }
  else { for (int i = 0; i < 3; i++) summe[i] += g[i] * dt; still += dt; }
  if (still >= (merk.geeicht ? 2 : 0.8f)) {
    float b = sqrtf(summe[0] * summe[0] + summe[1] * summe[1] + summe[2] * summe[2]), gleich = 0;
    for (int i = 0; i < 3; i++) gleich += (summe[i] /= b) * merk.unten[i];
    // cos 15°: So steil parkt niemand. Flach auf dem Tisch weiß er nicht, wo vorn ist.
    bool flach = fabsf(summe[2]) > 0.98f;
    if (merk.geeicht && gleich < 0.966f) merk.geeicht = false;
    if (!merk.geeicht && !flach) {
      memcpy(merk.unten, summe, sizeof summe);
      merk.geeicht = geaendert = true;
      printf("LAGE geeicht %.2f %.2f %.2f\n", merk.unten[0], merk.unten[1], merk.unten[2]);
    }
    still = 0;
    memset(summe, 0, sizeof summe);
  }
  if (!merk.geeicht) { ein.lage_ok = false; return; }
  // oben = Richtung der Schwerkraftmessung, vorn = vom Fahrer weg, waagerecht
  const float *o = merk.unten;
  float vorn[3] = {o[2] * o[0], o[2] * o[1], o[2] * o[2] - 1};
  float l = sqrtf(vorn[0] * vorn[0] + vorn[1] * vorn[1] + vorn[2] * vorn[2]);
  for (int i = 0; i < 3; i++) vorn[i] /= l;
  float rechts[3] = {vorn[1] * o[2] - vorn[2] * o[1], vorn[2] * o[0] - vorn[0] * o[2], vorn[0] * o[1] - vorn[1] * o[0]};
  ein.ax = g[0] * vorn[0] + g[1] * vorn[1] + g[2] * vorn[2];
  ein.ay = g[0] * rechts[0] + g[1] * rechts[1] + g[2] * rechts[2];
}

// ---------- Rechnen ----------
static void rechne(void *x) {
  TickType_t takt = xTaskGetTickCount();
  float licht = 0;
  int64_t vor = esp_timer_get_time();
  int gang_war = 0, licht_war = -1;
  for (uint32_t i = 0;; i++) {
    int64_t t = esp_timer_get_time();
    float dt = fminf((t - vor) / 1e6f, 0.1f);
    vor = t;
    xSemaphoreTake(schloss, portMAX_DELAY);
    lies_kabel();
    lies_usb();
    lies_lage(dt);
    if (utc_da) ein.utc = utc_da + (t - utc_um) / 1000000;  // läuft auch ohne GPS weiter
    ein.kabel_ok = kabel_um >= 0 && t - kabel_um < 1000000;
    if (!ein.kabel_ok) { ein.rpm = 0; if (kabel_um >= 0) { kabel_um = -1; printf("KABEL Sensorbox weg\n"); } }
    ein.gps_ok = gps_um >= 0 && t - gps_um < 1500000;
    for (int k = 0; k < 3; k++) if (t - temp_um[k] > 15000000) ein.temp_ok[k] = false;
    ein.handy = handy_da();
    denke(&ein, &aus, dt);
    bool fertig = fahrt_takt(&ein, &aus, dt);
    Aus a = aus;
    Ein e = ein;
    static bool offen;
    static float still;
    static double km_da;     // so weit ist es gesichert
    if (a.v > 5 || fertig) offen = true;
    if (geaendert) offen = true, geaendert = false;
    still = a.v < 1 && (a.v_ok || e.rpm < 1) ? still + dt : 0;
    // Wer parkt und sofort den Schlüssel dreht, nimmt dem Display den Strom.
    // Darum früh sichern, nach längerer Fahrt schon beim Ausrollen.
    bool sichern = offen && (still > 0.6f || (a.v_ok && a.v < 12 && fabs(merk.km - km_da) > 2));
    xSemaphoreGive(schloss);
    if (sichern) { offen = false; km_da = merk.km; fahrt_sichere(); einst_speichere(); }

    if (a.gang != gang_war) printf("GANG %d\n", gang_war = a.gang);
    float ziel = einst.hell * (a.nacht ? 0.4f : 1);
    licht += (ziel - licht) * fminf(1, dt * 2);
    int l = lroundf(licht);
    if (l != licht_war && bilder) anzeige_licht(licht_war = l);
    if (i % 25 == 0) {
      static uint32_t b;
      printf("WERTE v=%.1f gps=%.1f rpm=%.0f gang=%d laengs=%.3f quer=%.3f steig=%.1f volt=%.2f innen=%.1f aussen=%.1f oel=%.1f kurs=%.0f hoehe=%.0f km=%.3f bps=%lu kaputt=%lu seite=%d tag=%d nacht=%d licht=%d frei=%u stapel=%u\n",
             a.v, e.gps_ok ? e.gps_v : -1, e.rpm, a.gang, a.laengs, a.quer, a.steig * 100, e.volt, e.temp[INNEN], e.temp[AUSSEN], e.temp[OEL], e.kurs, e.hoehe, merk.km,
             (unsigned long)(bilder - b) * 2, (unsigned long)kaputt, einst.seite, einst.tag, einst.nacht, l,
             (unsigned)(heap_caps_get_free_size(MALLOC_CAP_INTERNAL) / 1024), (unsigned)uxTaskGetStackHighWaterMark(NULL));
      b = bilder;
    }
    vTaskDelayUntil(&takt, pdMS_TO_TICKS(TAKT_MS));
  }
}

// ---------- Malen ----------
static void zeichne(lv_display_t *d, const lv_area_t *a, uint8_t *bild) {
  if (lv_display_flush_is_last(d)) {
    esp_lcd_panel_draw_bitmap(lv_display_get_user_data(d), 0, 0, BREITE, HOEHE, bild);
    anzeige_warte_bildwechsel();
    bilder++;
  }
  lv_display_flush_ready(d);
}

static void male(void *panel) {
  void *a, *b;
  ESP_ERROR_CHECK(esp_lcd_rgb_panel_get_frame_buffer(panel, 2, &a, &b));
  lv_init();
  lv_tick_set_cb(uhr_ms);
  lv_display_t *d = lv_display_create(BREITE, HOEHE);
  lv_display_set_user_data(d, panel);
  lv_display_set_flush_cb(d, zeichne);
  // Erst in das Bild zeichnen, das gerade nicht gezeigt wird.
  lv_display_set_buffers(d, b, a, BREITE * HOEHE * 2, LV_DISPLAY_RENDER_MODE_DIRECT);
  malen_start();
  float ab = sekunden();
  static Ein e;
  static Aus s;
  for (;;) {
    int64_t t = esp_timer_get_time();
    xSemaphoreTake(schloss, portMAX_DELAY);
    e = ein;
    s = aus;
    xSemaphoreGive(schloss);
    seiten_male(&e, &s, sekunden() - ab);
    lv_refr_now(d);
    int rest = 33 - (int)((esp_timer_get_time() - t) / 1000);
    vTaskDelay(pdMS_TO_TICKS(rest > 1 ? rest : 1));
  }
}

void app_main(void) {
  setenv("TZ", "CET-1CEST,M3.5.0,M10.5.0/3", 1);
  tzset();
  schloss = xSemaphoreCreateMutex();
  fcntl(STDIN_FILENO, F_SETFL, O_NONBLOCK);
  einst_lade();
  fahrt_lade();
  uart_config_t uc = {.baud_rate = 115200, .data_bits = UART_DATA_8_BITS, .parity = UART_PARITY_DISABLE,
                      .stop_bits = UART_STOP_BITS_1, .source_clk = UART_SCLK_DEFAULT};
  ESP_ERROR_CHECK(uart_driver_install(KABEL, 2048, 0, 0, NULL, 0));
  ESP_ERROR_CHECK(uart_param_config(KABEL, &uc));
  ESP_ERROR_CHECK(uart_set_pin(KABEL, 43, 44, -1, -1));
  esp_lcd_panel_handle_t panel = anzeige_start();
  if (!lage_start()) printf("LAGE Sensor antwortet nicht\n");
  utc_da = uhr_lies();
  utc_um = esp_timer_get_time();
  aus.sonne_auf = aus.sonne_unter = -1;
  denke_start();
  xTaskCreatePinnedToCore(male, "male", 16384, panel, 3, NULL, 1);
  xTaskCreatePinnedToCore(rechne, "rechne", 8192, NULL, 6, NULL, 0);
  handy_start();
  printf("BEREIT nach %lu ms\n", (unsigned long)uhr_ms());
}
