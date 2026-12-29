#include "einst.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "bootloader_random.h"
#include "esp_random.h"
#include "fahrt.h"
#include "nvs.h"
#include "nvs_flash.h"
#include "seiten.h"

#define VERSION 4

Einst einst;
Merk merk;

static void vorgabe(void) {
  einst = (Einst){
      .tag = 1, .nacht = 2, .blatt = BL_ZEIGER, .seite = S_AUTO, .hell = 100, .buch = 1, .autos = 0xFF, .blitz = 5600, .tempo = 140,
      // Übersetzungen und Reifenumfang sind angenommen. Zeigt die Ganganzeige
      // im Auto nichts, hier die echten Werte eintragen (Befehl `getriebe`).
      .ue = {3.86, 2.18, 1.38, 1, 0.8}, .achse = 3.07, .umfang = 1.96, .tank_l = 70, .liter_100 = 0};
  merk = (Merk){0};
  // Ohne Zeichen, die man verwechselt. Vor dem Funk braucht der Zufall Hilfe.
  static const char Z[] = "abcdefghjkmnpqrstuvwxyz23456789";
  bootloader_random_enable();
  for (int i = 0; i < 10; i++) einst.wlan[i] = Z[esp_random() % (sizeof Z - 1)];
  bootloader_random_disable();
}

static bool lies(nvs_handle_t h, const char *k, void *p, size_t n) {
  size_t da = n;
  return nvs_get_blob(h, k, p, &da) == ESP_OK && da == n;
}

void einst_lade(void) {
  vorgabe();
  if (nvs_flash_init() != ESP_OK) {
    ESP_ERROR_CHECK(nvs_flash_erase());
    ESP_ERROR_CHECK(nvs_flash_init());
  }
  nvs_handle_t h;
  uint8_t v = 0;
  if (nvs_open("bc", NVS_READONLY, &h) != ESP_OK) { einst_speichere(); return; }
  nvs_get_u8(h, "version", &v);
  bool ok = v == VERSION && lies(h, "einst", &einst, sizeof einst) && lies(h, "merk", &merk, sizeof merk);
  nvs_close(h);
  if (!ok) { vorgabe(); einst_speichere(); }
}

// Beim Schreiben steht der Speicher für Millisekunden still, auch der fürs
// Bild. Darum ruft main.c das nur im Stand auf.
void einst_speichere(void) {
  nvs_handle_t h;
  if (nvs_open("bc", NVS_READWRITE, &h) != ESP_OK) return;
  nvs_set_u8(h, "version", VERSION);
  nvs_set_blob(h, "einst", &einst, sizeof einst);
  nvs_set_blob(h, "merk", &merk, sizeof merk);
  nvs_commit(h);
  nvs_close(h);
}

static int suche(const char *w, const char *const *l, int n) {
  for (int i = 0; i < n; i++) if (!strcmp(w, l[i])) return i;
  return -1;
}
static int design(const char *w) {
  for (int i = 0; i < DESIGNS; i++) if (!strcmp(w, DESIGN[i].id)) return i;
  return -1;
}
static bool ganz(const char *w, int min, int max, int *z) {
  char *ende;
  long v = strtol(w, &ende, 10);
  if (ende == w || *ende || v < min || v > max) return false;
  *z = v;
  return true;
}
// Kommazahl in Grenzen. Nimmt weder Buchstaben noch „nan“ oder „inf“.
static bool komma(const char *w, double min, double max, double *z) {
  char *ende;
  double v = strtod(w, &ende);
  if (ende == w || *ende || !(v >= min && v <= max)) return false;
  *z = v;
  return true;
}
// Kürzt auf den Platz, aber nie mitten in einem Umlaut.
static void text(char *z, const char *q, size_t platz) {
  size_t n = strlen(q);
  if (n >= platz) for (n = platz - 1; n && (q[n] & 0xC0) == 0x80; n--) {}
  memcpy(z, q, n);
  z[n] = 0;
}
// Teilt an `|`; fehlende Felder sind leer.
static void felder(char *z, char **f, int n) {
  for (int i = 0; i < n; i++) {
    f[i] = z ? z : "";
    if (z && (z = strchr(z, '|'))) *z++ = 0;
  }
}

bool einst_befehl(char *z, Ein *e, Aus *a) {
  char *w = strchr(z, ' ');
  if (w) *w++ = 0;
  else w = "";
  char *f[4];
  int i;
  float x, y;
  double d, d2, d3;
#define IST(b) (!strcmp(z, b))
  // Was Bluetooth liefern wird
  if (IST("reifen")) {
    if (sscanf(w, "%d %f %f", &i, &x, &y) != 3 || i < 0 || i > 3) return false;
    if (!(x >= 0 && x <= 9 && y >= -60 && y <= 200)) return false;
    e->druck[i] = x; e->rtemp[i] = y; e->reifen_ok[i] = true;
    return true;
  }
  // Was man am Handy einstellt
  if (IST("seite")) { if ((i = suche(w, SEITE, S_ZAHL + 1)) < 0) return false; einst.seite = i; }
  else if (IST("tag")) { if ((i = design(w)) < 0) return false; einst.tag = i; }
  else if (IST("nacht")) { if ((i = design(w)) < 0) return false; einst.nacht = i; }
  else if (IST("blatt")) { if ((i = suche(w, BLATT, BL_ZAHL)) < 0) return false; einst.blatt = i; }
  else if (IST("buch")) { if (!ganz(w, 0, 1, &i)) return false; einst.buch = i; }
  else if (IST("ort")) {  // ort Zuhause|48.1|11.5, ohne Namen: löschen
    felder(w, f, 3);
    if (!komma(f[1], -90, 90, &d) || !komma(f[2], -180, 180, &d2)) return false;
    return fahrt_ort_setze(f[0], d, d2);
  } else if (IST("fahrten")) { if (strcmp(w, "loeschen")) return false; fahrt_loesche(); }
  else if (IST("blitz")) { if (!ganz(w, 2500, 6500, &i)) return false; einst.blitz = i; }
  else if (IST("tempo")) { if (!ganz(w, 30, 250, &i)) return false; einst.tempo = i; }
  else if (IST("hell")) { if (!ganz(w, 10, 100, &i)) return false; einst.hell = i; }
  else if (IST("selbst")) {  // selbst sport 0
    char n[12];
    int an;
    if (sscanf(w, "%11s %d", n, &an) != 2 || (i = suche(n, SEITE, S_ZAHL)) < 0) return false;
    einst.autos = an ? einst.autos | 1 << i : einst.autos & ~(1 << i);
  } else if (IST("tanken")) {  // vollgetankte Liter
    if (!komma(w, 1, 100, &d)) return false;
    if (merk.km > 50) einst.liter_100 = d / merk.km * 100;
    merk.km = merk.zeit = 0;
  } else if (IST("fahrt")) {  // fahrt KM|SEKUNDEN|LITER_100
    felder(w, f, 3);
    if (!komma(f[0], 0, 99999, &d) || !komma(f[1], 0, 1e8, &d2) || !komma(f[2], 0, 99, &d3)) return false;
    merk.km = d; merk.zeit = d2; einst.liter_100 = d3;
  } else if (IST("werkstatt")) {  // werkstatt 0|Ölwechsel|km|1850 oder 1|Hauptuntersuchung|am|Mai 2027
    felder(w, f, 4);
    bool km = !strcmp(f[2], "km");
    if (!ganz(f[0], 0, 2, &i) || (km && !komma(f[3], -99999, 999999, &d))) return false;
    Termin *t = &einst.heft[i];
    *t = (Termin){0};
    text(t->name, f[1], sizeof t->name);
    if (km) t->km = d;
    else text(t->termin, f[3], sizeof t->termin);
  } else if (IST("getriebe")) {  // fünf Gänge, Achse, Reifenumfang in m
    float g[7];
    if (sscanf(w, "%f %f %f %f %f %f %f", g, g + 1, g + 2, g + 3, g + 4, g + 5, g + 6) != 7) return false;
    for (i = 0; i < 7; i++) if (!(g[i] >= 0.3f && g[i] <= 9)) return false;
    memcpy(einst.ue, g, sizeof einst.ue);
    einst.achse = g[5]; einst.umfang = g[6];
  } else if (IST("wlan")) {  // gilt nach dem nächsten Einschalten
    if (strlen(w) < 8 || strlen(w) >= sizeof einst.wlan) return false;
    strcpy(einst.wlan, w);
  } else if (IST("eichen")) merk.geeicht = false;
  else return false;
  return true;
}
