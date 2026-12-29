// Wirft Unsinn auf alles, was im Display ankommt: Kabel, Befehle, Lagesensor, Webseite.
// Absturz oder Speicherfehler meldet der Sanitizer, kaputtes JSON prüft lauf.sh.
#include <stdlib.h>
#include "esp.h"
#include "../../firmware/auto-display/main/main.c"
int64_t jetzt_us = 1000000;
const uint8_t leer_a[1] asm("_binary_handy_html_start"), leer_b[1] asm("_binary_handy_html_end"), leer_c[1] asm("_binary_Medium_woff2_start"),
    leer_d[1] asm("_binary_Medium_woff2_end"), leer_e[1] asm("_binary_SemiBold_woff2_start"), leer_f[1] asm("_binary_SemiBold_woff2_end"),
    leer_g[1] asm("_binary_wach_mp4_start"), leer_h[1] asm("_binary_wach_mp4_end");
#include "esp_partition.h"
static uint8_t flash[16384];
static const esp_partition_t TEIL = {sizeof flash};
const esp_partition_t *esp_partition_find_first(int a, int b, const char *n) { return &TEIL; }
int esp_partition_read(const esp_partition_t *t, size_t o, void *z, size_t n) { memcpy(z, flash + o, n); return 0; }
int esp_partition_write(const esp_partition_t *t, size_t o, const void *q, size_t n) { for (size_t i = 0; i < n; i++) flash[o + i] &= ((uint8_t *)q)[i]; return 0; }
int esp_partition_erase_range(const esp_partition_t *t, size_t o, size_t n) { memset(flash + o, 0xFF, n); return 0; }
uint32_t esp_rom_crc32_le(uint32_t c, const uint8_t *b, uint32_t n) { while (n--) c = c * 31 + *b++; return c; }

static float g_[3] = {0, 0.95, 0.31}; static bool lage_da = true;
bool lage_start(void) { return true; }
bool lage_lies(float g[3]) { memcpy(g, g_, sizeof g_); return lage_da; }
int64_t uhr_lies(void) { return 0; }
void uhr_stelle(int64_t u) {}
esp_lcd_panel_handle_t anzeige_start(void) { return NULL; }
void anzeige_warte_bildwechsel(void) {}
void anzeige_licht(int p) {}

// Malen: jeden Text ganz lesen, jede Zahl ansehen.
static long texte;
static const char *seite_jetzt = "";
static void zahl_ok(double x) { if (!isfinite(x) || fabs(x) > 5000) { printf("UNSINN Bild auf %s: %g\n", seite_jetzt, x); exit(3); } }
void malen_start(void) {}
void malen_neu(uint32_t g) {}
void malen_fertig(void) {}
void T(const char *t, int x, int y, int g, uint32_t f, int a, int b) {
  texte += strlen(t);
  zahl_ok(x); zahl_ok(y);
  if (strstr(t, "nan") || strstr(t, "inf")) { printf("UNSINN Text auf %s: %s\n", seite_jetzt, t); exit(3); }
}
void Tf(int x, int y, int g, uint32_t f, const char *fmt, ...) { char z[64]; va_list a; va_start(a, fmt); vsnprintf(z, sizeof z, fmt, a); va_end(a); T(z, x, y, g, f, 0, 0); }
void L(float a, float b, float c, float d, int e, uint32_t f) { zahl_ok(a); zahl_ok(b); zahl_ok(c); zahl_ok(d); }
void B(int a, int b, int c, int d, int e, int f, uint32_t g) { zahl_ok(d); zahl_ok(e); }
void R(int a, int b, int c, int d, int e, uint32_t f) { zahl_ok(a); zahl_ok(b); zahl_ok(c); }
void Q(const char *t, int x, int y, int g) { texte += strlen(t); }
void K(int a, int b, int c, uint32_t f) { zahl_ok(a); zahl_ok(b); }

static char post[4096]; static size_t post_n, post_i;
int uart_read_bytes(int u, void *z, uint32_t n, uint32_t w) { if (post_i >= post_n) return 0; *(char *)z = post[post_i++]; return 1; }
int uart_write_bytes(int u, const void *q, size_t n) { return n; }
static FILE *json;
esp_err_t httpd_resp_send(httpd_req_t *r, const char *b, ssize_t n) { if (json && n > 2) { fwrite(b, 1, n, json); fputc('\n', json); } return 0; }
esp_err_t httpd_resp_send_chunk(httpd_req_t *r, const char *b, ssize_t n) { if (json) { if (b) fwrite(b, 1, n, json); else fputc('\n', json); } return 0; }
int httpd_req_recv(httpd_req_t *r, char *b, size_t n) { memcpy(b, r->rein, n); return n; }
esp_err_t probe_werte(httpd_req_t *), probe_fahrten(httpd_req_t *), probe_befehl(httpd_req_t *), probe_tabelle(httpd_req_t *);

static uint32_t rnd(uint32_t n) { return (uint32_t)rand() % n; }
static const char *zahl_(void) {
  static char b[8][24]; static int i;
  static const char *const X[] = {"nan", "inf", "-inf", "1e30", "-1e30", "1e9", "-1", "0", "", "-0", "99999999999999999999", "0x10", "2147483648", "-2147483649", "360", "85"};
  char *z = b[i = (i + 1) % 8];
  if (rnd(3)) snprintf(z, 24, "%.*f", (int)rnd(4), (rand() / (double)RAND_MAX - 0.2) * pow(10, rnd(6)));
  else strcpy(z, X[rnd(sizeof X / sizeof *X)]);
  return z;
}
static const char *wort_(void) {
  static const char *const X[] = {"", "Ölwechsel", "\"\\", "=1+1", "Übergrößenschlüsselmaßstäbe", "%s%n%d", "a;b", "ääääääääääääääääääääääääääää", "\x01\x1f", "Zuhause", "km", "am", "\xff\xfe", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"};
  return X[rnd(sizeof X / sizeof *X)];
}
static void befehl_(char *z, size_t n) {
  static const char *const S[] = {"uebersicht", "sport", "reise", "reifen", "temp", "werkstatt", "kompass", "handy", "auto", "x"};
  static const char *const BL[] = {"klassik", "zeiger", "balken", "ruhe", "", "x"};
  static const char *const DE[] = {"tabak", "werk", "bernstein", "digital80", "hell", "x"};
  switch (rnd(17)) {
    case 0: snprintf(z, n, "reifen %s %s %s", zahl_(), zahl_(), zahl_()); break;
    case 1: snprintf(z, n, "seite %s", S[rnd(10)]); break;
    case 2: snprintf(z, n, "%s %s", rnd(2) ? "tag" : "nacht", DE[rnd(6)]); break;
    case 3: snprintf(z, n, "blatt %s", BL[rnd(6)]); break;
    case 4: snprintf(z, n, "ort %s|%s|%s", wort_(), zahl_(), zahl_()); break;
    case 5: snprintf(z, n, "%s %s", rnd(2) ? "blitz" : "tempo", zahl_()); break;
    case 6: snprintf(z, n, "%s %s", rnd(2) ? "hell" : "buch", zahl_()); break;
    case 7: snprintf(z, n, "selbst %s %s", S[rnd(10)], zahl_()); break;
    case 8: snprintf(z, n, "tanken %s", zahl_()); break;
    case 9: snprintf(z, n, "fahrt %s|%s|%s", zahl_(), zahl_(), zahl_()); break;
    case 10: case 11: snprintf(z, n, "werkstatt %d|%s|%s|%s", (int)rnd(4), wort_(), wort_(), wort_()); break;
    case 12: snprintf(z, n, "getriebe %s %s %s %s %s %s %s", rnd(4) ? "3.86" : zahl_(), "2.18", "1.38", "1", "0.8", rnd(4) ? "3.07" : zahl_(), rnd(4) ? "1.96" : zahl_()); break;
    case 13: snprintf(z, n, "wlan %s", wort_()); break;
    case 14: snprintf(z, n, "%s", rnd(9) ? "eichen" : "fahrten loeschen"); break;
    case 15: snprintf(z, n, "werkstatt %d|Kerzen|km|%s", (int)rnd(3), zahl_()); break;
    default: { int k = rnd(n < 60 ? n : 60); for (int i = 0; i < k; i++) z[i] = 1 + rnd(255); z[k] = 0; }
  }
}
static void kabel_(void) {
  char z[200];
  post_n = post_i = 0;
  for (int k = rnd(4); k >= 0; k--) {
    switch (rnd(7)) {
      case 0: snprintf(z, sizeof z, "R,%s", zahl_()); break;
      case 1: snprintf(z, sizeof z, "U,%s", zahl_()); break;
      case 2: snprintf(z, sizeof z, "T,%s,%s", rnd(3) ? "1" : zahl_(), rnd(3) ? zahl_() : "-"); break;
      case 3: case 4: snprintf(z, sizeof z, "G,%d,%s,%s,%s,%s,%s,%s,%s", (int)rnd(2), zahl_(), zahl_(), zahl_(), zahl_(), rnd(2) ? "1798204800" : zahl_(), zahl_(), zahl_()); break;
      case 5: snprintf(z, sizeof z, "G,1,12,%d,%d,1840,%lld,51.3,9.5", (int)rnd(5000), (int)rnd(3601), 1798204800LL + jetzt_us / 1000000); break;
      default: { int n = rnd(199); for (int i = 0; i < n; i++) z[i] = rand(); z[n] = 0; }
    }
    uint8_t p = 0;
    for (char *c = z; *c; c++) p ^= *c;
    if (rnd(8)) sprintf(z + strlen(z) - (strlen(z) > 190 ? 10 : 0), "*%02X\n", p);
    size_t n = strlen(z);
    if (post_n + n < sizeof post) { memcpy(post + post_n, z, n); post_n += n; }
  }
}

int main(int c, char **v) {
  srand(c > 1 ? atoi(v[1]) : 1);
  int runden = c > 2 ? atoi(v[2]) : 20000;
  json = c > 3 ? fopen(v[3], "w") : NULL;
  FILE *still = freopen("/dev/null", "w", stderr); (void)still;
  setenv("TZ", "CET-1CEST,M3.5.0,M10.5.0/3", 1); tzset();
  memset(flash, 0xFF, sizeof flash);
  schloss = (void *)1;
  einst_lade(); fahrt_lade(); denke_start();
  char z[200];
  FILE *j = json; json = NULL;
  for (int r = 0; r < runden; r++) {
    jetzt_us += rnd(50) ? 20000 : rnd(3000000);
    float dt = 0.02f;
    if (rnd(3)) kabel_();
    lies_kabel();
    if (!rnd(4)) {
      befehl_(z, 160);
      if (rnd(2)) { stand_befehl(z); }
      else { httpd_req_t q = {.content_len = strlen(z), .rein = z}; probe_befehl(&q); }
    }
    if (!rnd(5)) for (int i = 0; i < 3; i++) g_[i] = rnd(4) ? (float[]){0, 0.95, 0.31}[i] : (rand() / (float)RAND_MAX - 0.5f) * 8;
    lage_da = rnd(20);
    lies_lage(dt);
    ein.kabel_ok = jetzt_us - kabel_um < 1000000; ein.gps_ok = gps_um >= 0 && jetzt_us - gps_um < 1500000;
    if (utc_da) ein.utc = utc_da + (jetzt_us - utc_um) / 1000000;
    if (rnd(500) == 0) ein.utc += rnd(5000);
    ein.handy = rnd(3);
    denke(&ein, &aus, dt);
    fahrt_takt(&ein, &aus, dt);
    if (!rnd(50)) fahrt_sichere();
    if (!isfinite(aus.v) || !isfinite(aus.laengs) || !isfinite(aus.quer) || !isfinite(aus.steig) || !isfinite(merk.km) || !isfinite(merk.zeit) || !isfinite(merk.fahrt.km)) {
      printf("UNSINN Rechnen: v=%g laengs=%g quer=%g steig=%g km=%g zeit=%g fahrt=%g (Runde %d, Befehl %s)\n", aus.v, aus.laengs, aus.quer, aus.steig, merk.km, merk.zeit, merk.fahrt.km, r, z);
      return 3;
    }
    if (r % 7 == 0) {
      Aus a = aus;
      seite_jetzt = "eigene Seite"; seiten_male(&ein, &a, 5 + r / 3.f);
      a.warn_t = 0; a.seite = rnd(S_ZAHL); a.sport = rnd(SP_STEHT + 1);
      seite_jetzt = SEITE[a.seite]; seiten_male(&ein, &a, 5);
      json = r % 70 == 0 ? j : NULL;
      httpd_req_t q = {0};
      probe_werte(&q); probe_fahrten(&q);
      json = NULL;
      probe_tabelle(&q);
    }
  }
  if (j) fclose(j);
  printf("%d Runden, %ld Zeichen gemalt\n", runden, texte);
}
