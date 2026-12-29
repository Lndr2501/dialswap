#include "handy.h"
#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include "esp_event.h"
#include "esp_http_server.h"
#include "esp_mac.h"
#include "esp_netif.h"
#include "esp_timer.h"
#include "esp_wifi.h"
#include "fahrt.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "seiten.h"

#define DATEI(n) extern const uint8_t n##_a[] asm("_binary_" #n "_start"), n##_e[] asm("_binary_" #n "_end")
DATEI(handy_html); DATEI(Medium_woff2); DATEI(SemiBold_woff2); DATEI(wach_mp4);

static volatile int geraete;
static volatile int64_t gefragt = -1;

int handy_da(void) {
  if (gefragt >= 0 && esp_timer_get_time() - gefragt < 3000000) return 2;
  return geraete > 0;
}

static void ereignis(void *x, esp_event_base_t b, int32_t id, void *d) {
  if (id == WIFI_EVENT_AP_STACONNECTED) geraete++;
  else if (id == WIFI_EVENT_AP_STADISCONNECTED) geraete--;
  else return;
  printf("HANDY %d im WLAN\n", geraete);
}

// ---------- JSON ----------
typedef struct { char *p; size_t n, voll; } Puffer;
__attribute__((format(printf, 2, 3))) static void f(Puffer *b, const char *fmt, ...) {
  va_list a;
  va_start(a, fmt);
  int k = vsnprintf(b->p + b->n, b->voll - b->n, fmt, a);
  va_end(a);
  b->n = k < 0 || b->n + k >= b->voll ? b->voll - 1 : b->n + k;
}
static void wort(Puffer *b, const char *t) {
  f(b, "\"");
  for (; *t; t++) if ((uint8_t)*t >= 32) f(b, *t == '"' || *t == '\\' ? "\\%c" : "%c", *t);
  f(b, "\"");
}

static esp_err_t werte(httpd_req_t *r) {
  static Ein e;
  static Aus a;
  static char roh[2048];
  stand_hole(&e, &a);
  gefragt = esp_timer_get_time();
  Puffer b = {roh, 0, sizeof roh};
  f(&b, "{\"seite\":\"%s\",\"v\":%.1f,\"gps\":%d,\"kabel\":%d,\"lage\":%d,\"rpm\":%.0f,\"gang\":%d,\"hoch\":%d,\"laengs\":%.2f,\"quer\":%.2f,\"spitze\":%.2f",
    SEITE[a.seite], a.v, a.v_ok, e.kabel_ok, e.lage_ok, e.rpm, a.gang, a.hochschalten, a.laengs, a.quer, a.spitze);
  f(&b, ",\"sport\":%d,\"t100\":%.1f,\"t80\":%.1f,\"brems\":%.0f,\"von\":%.0f,\"volt\":%.1f,\"kurs\":%.0f,\"hoehe\":%.0f,\"steig\":%.0f,\"nacht\":%d",
    a.sport, a.t100, a.t80_120, a.brems_m, a.brems_von, e.volt, e.kurs, e.hoehe, a.steig * 100, a.nacht);
  if (a.uhr_ok) f(&b, ",\"uhr\":\"%02d:%02d\"", a.stunde, a.minute);
  if (a.sonne_unter > 0) f(&b, ",\"sonne\":%d", a.nacht ? a.sonne_auf : a.sonne_unter);
  static const char *const T[] = {"innen", "aussen", "oel"};
  for (int i = 0; i < 3; i++) if (e.temp_ok[i]) f(&b, ",\"%s\":%.0f", T[i], a.grad[i]);
  f(&b, ",\"km\":%.1f,\"zeit\":%.0f", merk.km, merk.zeit);
  if (einst.liter_100 > 0) f(&b, ",\"verbrauch\":%.1f,\"rest\":%.0f", einst.liter_100, fmax(0, einst.tank_l / einst.liter_100 * 100 - merk.km));
  f(&b, ",\"reifen\":[");
  for (int i = 0; i < 4; i++) {
    if (e.reifen_ok[i]) f(&b, "%s[%.1f,%.0f]", i ? "," : "", e.druck[i], e.rtemp[i]);
    else f(&b, "%snull", i ? "," : "");
  }
  f(&b, "],\"heft\":[");
  for (int i = 0; i < 3; i++) {
    const Termin *t = &einst.heft[i];
    f(&b, "%s{\"name\":", i ? "," : ""); wort(&b, t->name);
    f(&b, ",\"termin\":"); wort(&b, t->termin);
    f(&b, ",\"km\":%.0f}", t->termin[0] ? 0 : ceil(t->km));
  }
  f(&b, "],\"offen\":%d,\"offen_was\":", a.offen); wort(&b, a.offen_was);
  if (a.warn_t > 0) {
    f(&b, ",\"warnung\":{\"rot\":%d,\"was\":", a.warn.rot); wort(&b, a.warn.was);
    f(&b, ",\"wert\":"); wort(&b, a.warn.wert);
    f(&b, ",\"hilfe\":"); wort(&b, a.warn.hilfe);
    f(&b, "}");
  }
  f(&b, ",\"einst\":{\"tag\":\"%s\",\"nacht\":\"%s\",\"tempo\":%d,\"blitz\":%d,\"hell\":%d,\"blatt\":\"%s\",\"buch\":%d}}",
    DESIGN[einst.tag].id, DESIGN[einst.nacht].id, einst.tempo, einst.blitz, einst.hell, BLATT[einst.blatt], einst.buch);
  httpd_resp_set_type(r, "application/json");
  httpd_resp_set_hdr(r, "Cache-Control", "no-store");
  return httpd_resp_send(r, roh, b.n);
}

// ---------- Fahrtenbuch ----------
static void fahrt_json(Puffer *b, const Fahrt *x) {
  f(b, "[%lu,%lu,%lu,%lu,%.2f,%.5f,%.5f,%.5f,%.5f]", (unsigned long)x->nr, (unsigned long)x->start, (unsigned long)x->ende,
    (unsigned long)x->sek, x->km, x->la1, x->lo1, x->la2, x->lo2);
}
// Die neuesten 500 Fahrten. Erst Namen und die laufende Fahrt, dann stückweise die Liste.
static esp_err_t fahrten(httpd_req_t *r) {
  static char roh[2048];
  Puffer b = {roh, 0, sizeof roh};
  httpd_resp_set_type(r, "application/json");
  httpd_resp_set_hdr(r, "Cache-Control", "no-store");
  f(&b, "{\"orte\":[");
  bool k = false;
  for (int i = 0; i < ORTE; i++) if (einst.ort[i].name[0]) {
    f(&b, k ? ",[" : "["); wort(&b, einst.ort[i].name);
    f(&b, ",%.5f,%.5f]", einst.ort[i].la, einst.ort[i].lo);
    k = true;
  }
  Fahrt x = merk.fahrt;
  f(&b, "],\"jetzt\":");
  if (x.start) fahrt_json(&b, &x);
  else f(&b, "null");
  f(&b, ",\"liste\":[");
  for (int i = 0, n = 0; n < 500 && n < fahrt_zahl() && fahrt_lies(i, &x); i++) {
    if (!x.start) continue;
    if (b.n > sizeof roh - 160) { if (httpd_resp_send_chunk(r, roh, b.n) != ESP_OK) return ESP_FAIL; b.n = 0; }
    if (n++) f(&b, ",");
    fahrt_json(&b, &x);
  }
  f(&b, "]}");
  if (httpd_resp_send_chunk(r, roh, b.n) != ESP_OK) return ESP_FAIL;
  return httpd_resp_send_chunk(r, NULL, 0);
}

static void csv_ort(Puffer *b, float la, float lo) {
  const Ort *o = fahrt_ort(la, lo);
  if (!o) { f(b, "%.5f %.5f;", la, lo); return; }
  // Trennzeichen raus. Ein Name wie =1+1 soll in Excel ein Name bleiben.
  if (strchr("=+-@", o->name[0])) f(b, " ");
  for (const char *c = o->name; *c; c++) f(b, "%c", *c == ';' || *c == '"' ? ' ' : *c);
  f(b, ";");
}
// Alle Fahrten als Tabelle, so wie Excel und Numbers sie auf Deutsch lesen.
static esp_err_t tabelle(httpd_req_t *r) {
  static char roh[2048];
  Puffer b = {roh, 0, sizeof roh};
  httpd_resp_set_type(r, "text/csv; charset=utf-8");
  httpd_resp_set_hdr(r, "Cache-Control", "no-store");
  httpd_resp_set_hdr(r, "Content-Disposition", "attachment; filename=\"W124-Fahrten.csv\"");
  f(&b, "\xEF\xBB\xBFNr;Datum;Abfahrt;Ankunft;Start;Ziel;Kilometer;Fahrminuten\r\n");
  Fahrt x;
  for (int i = 0, n = 0; n < fahrt_zahl() && fahrt_lies(i, &x); i++) {
    if (!x.start) continue;
    n++;
    if (b.n > sizeof roh - 256) { if (httpd_resp_send_chunk(r, roh, b.n) != ESP_OK) return ESP_FAIL; b.n = 0; }
    char t[40];
    time_t u = x.start;
    struct tm l;
    strftime(t, sizeof t, "%d.%m.%Y;%H:%M;", localtime_r(&u, &l));
    f(&b, "%lu;%s", (unsigned long)x.nr, t);
    u = x.ende;
    strftime(t, sizeof t, "%H:%M;", localtime_r(&u, &l));
    f(&b, "%s", t);
    csv_ort(&b, x.la1, x.lo1);
    csv_ort(&b, x.la2, x.lo2);
    snprintf(t, sizeof t, "%.1f", x.km);
    for (char *c = t; *c; c++) if (*c == '.') *c = ',';
    f(&b, "%s;%lu\r\n", t, (unsigned long)(x.sek + 30) / 60);
  }
  if (httpd_resp_send_chunk(r, roh, b.n) != ESP_OK) return ESP_FAIL;
  return httpd_resp_send_chunk(r, NULL, 0);
}

// Ein Befehl als Text, dieselben wie über USB. Nur im Stand.
static esp_err_t befehl(httpd_req_t *r) {
  static Ein e;
  static Aus a;
  char z[160];
  // Fremde Webseiten können diese Kopfzeile nicht ungefragt mitschicken.
  if (!httpd_req_get_hdr_value_len(r, "X-W124")) return httpd_resp_send_err(r, HTTPD_403_FORBIDDEN, "X-W124 fehlt");
  int n = 0, k;
  if (r->content_len >= sizeof z) return httpd_resp_send_err(r, HTTPD_400_BAD_REQUEST, "zu lang");
  while (n < r->content_len && (k = httpd_req_recv(r, z + n, r->content_len - n)) > 0) n += k;
  z[n] = 0;
  for (char *c = z; *c; c++) if (*c == '\n' || *c == '\r') *c = ' ';
  stand_hole(&e, &a);
  if (a.v > 3) return httpd_resp_send_err(r, HTTPD_403_FORBIDDEN, "nur im Stand");
  if (!stand_befehl(z)) return httpd_resp_send_err(r, HTTPD_400_BAD_REQUEST, "passt nicht");
  return httpd_resp_sendstr(r, "OK");
}

typedef struct { const char *typ; const uint8_t *a, *e; } Datei;
static esp_err_t datei(httpd_req_t *r) {
  const Datei *d = r->user_ctx;
  httpd_resp_set_type(r, d->typ);
  httpd_resp_set_hdr(r, "Cache-Control", d->a == handy_html_a ? "no-cache" : "max-age=604800");
  return httpd_resp_send(r, (const char *)d->a, d->e - d->a);
}

static void lauf(void *x) {
  vTaskDelay(pdMS_TO_TICKS(3000));
  ESP_ERROR_CHECK(esp_netif_init());
  ESP_ERROR_CHECK(esp_event_loop_create_default());
  esp_netif_t *netz = esp_netif_create_default_wifi_ap();
  // Kein Weg ins Internet angeben: Dann nimmt das Handy dafür weiter Mobilfunk.
  uint8_t nein = 0;
  esp_netif_dhcps_stop(netz);
  esp_netif_dhcps_option(netz, ESP_NETIF_OP_SET, ESP_NETIF_ROUTER_SOLICITATION_ADDRESS, &nein, sizeof nein);
  esp_netif_dhcps_start(netz);
  wifi_init_config_t c = WIFI_INIT_CONFIG_DEFAULT();
  ESP_ERROR_CHECK(esp_wifi_init(&c));
  ESP_ERROR_CHECK(esp_wifi_set_storage(WIFI_STORAGE_RAM));
  esp_event_handler_register(WIFI_EVENT, ESP_EVENT_ANY_ID, ereignis, NULL);
  wifi_config_t w = {.ap = {.ssid = HANDY_NAME, .ssid_len = strlen(HANDY_NAME), .channel = 6, .max_connection = 3, .authmode = WIFI_AUTH_WPA2_PSK}};
  strlcpy((char *)w.ap.password, einst.wlan, sizeof w.ap.password);
  ESP_ERROR_CHECK(esp_wifi_set_mode(WIFI_MODE_AP));
  ESP_ERROR_CHECK(esp_wifi_set_config(WIFI_IF_AP, &w));
  ESP_ERROR_CHECK(esp_wifi_start());
  esp_wifi_set_max_tx_power(44);  // 11 dBm: Es muss nur bis zur Mittelkonsole reichen.

  static const Datei D[] = {{"text/html; charset=utf-8", handy_html_a, handy_html_e}, {"font/woff2", Medium_woff2_a, Medium_woff2_e},
                            {"font/woff2", SemiBold_woff2_a, SemiBold_woff2_e}, {"video/mp4", wach_mp4_a, wach_mp4_e}};
  static const char *const PFAD[] = {"/", "/m.woff2", "/s.woff2", "/wach.mp4"};
  httpd_config_t h = HTTPD_DEFAULT_CONFIG();
  h.core_id = 0;
  h.task_priority = 2;
  h.stack_size = 6144;
  h.lru_purge_enable = true;
  h.max_uri_handlers = 12;
  httpd_handle_t s;
  ESP_ERROR_CHECK(httpd_start(&s, &h));
  for (int i = 0; i < 4; i++) httpd_register_uri_handler(s, &(httpd_uri_t){.uri = PFAD[i], .method = HTTP_GET, .handler = datei, .user_ctx = (void *)&D[i]});
  httpd_register_uri_handler(s, &(httpd_uri_t){.uri = "/w", .method = HTTP_GET, .handler = werte});
  httpd_register_uri_handler(s, &(httpd_uri_t){.uri = "/f", .method = HTTP_GET, .handler = fahrten});
  httpd_register_uri_handler(s, &(httpd_uri_t){.uri = "/fahrten.csv", .method = HTTP_GET, .handler = tabelle});
  httpd_register_uri_handler(s, &(httpd_uri_t){.uri = "/b", .method = HTTP_POST, .handler = befehl});
  printf("WLAN bereit, %lu kB frei\n", (unsigned long)(heap_caps_get_free_size(MALLOC_CAP_INTERNAL) / 1024));
  vTaskDelete(NULL);
}

void handy_start(void) { xTaskCreatePinnedToCore(lauf, "handy", 6144, NULL, 2, NULL, 0); }
