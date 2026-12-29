#include "fahrt.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "esp_partition.h"
#include "esp_rom_crc.h"

#define KENNUNG 0x46414852
#define SEKTOR 4096
typedef struct { uint32_t kennung; Fahrt f; uint32_t pruef; uint8_t frei[64 - 8 - sizeof(Fahrt)]; } Satz;
_Static_assert(sizeof(Satz) == 64, "ein Satz muss genau in den Sektor passen");

static const esp_partition_t *teil;
static int plaetze, naechster, anzahl;
static uint32_t letzte_nr, letzter_start;
static Fahrt wartet[4];
static int wartend;
static volatile bool alles_weg;

static bool lies(int platz, Satz *s) {
  if (!teil || esp_partition_read(teil, platz * sizeof *s, s, sizeof *s) != ESP_OK) return false;
  return s->kennung == KENNUNG && s->pruef == esp_rom_crc32_le(0, (void *)&s->f, sizeof s->f);
}

void fahrt_lade(void) {
  teil = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, 0x40, "fahrten");
  if (!teil) { printf("FAHRTEN kein Speicher\n"); return; }
  plaetze = teil->size / sizeof(Satz);
  int letzter = -1;
  Satz s;
  for (int i = 0; i < plaetze; i++) if (lies(i, &s)) {
    anzahl++;
    if (s.f.nr > letzte_nr) { letzte_nr = s.f.nr; letzter_start = s.f.start; letzter = i; }
  }
  naechster = (letzter + 1) % plaetze;
  printf("FAHRTEN %d gespeichert\n", anzahl);
}

static void beende(void) {
  Fahrt *f = &merk.fahrt;
  // Umparken ist keine Fahrt.
  if (f->km >= 0.3f && wartend < 4) {
    wartet[wartend++] = *f;
    printf("FAHRT fertig %.2f km %lu s\n", f->km, (unsigned long)f->sek);
  }
  *f = (Fahrt){0};
}

bool fahrt_takt(const Ein *e, const Aus *a, float dt) {
  static float rest, km;  // km: Zehn Meter sammeln, sonst rundet der float einer langen Fahrt jeden Takt weg.
  static bool dabei;      // Fahrt lief schon, seit das Display an ist
  Fahrt *f = &merk.fahrt;
  if (f->start && dabei && a->nachtrag > 0) f->ende = e->utc;  // langer Tunnel
  // Ohne Empfang und mit laufendem Motor weiß niemand, ob er steht.
  bool weiss = e->gps_ok || e->rpm < 1;
  if (f->start && e->utc && ((weiss && e->utc > (int64_t)f->ende + PAUSE) || !einst.buch)) beende();
  if (einst.buch && a->v_ok && (a->v > 1 || a->nachtrag > 0) && e->gps_ok && e->utc) {
    dabei = true;
    if (!f->start) {
      *f = (Fahrt){.start = e->utc, .la1 = e->lat, .lo1 = e->lon};
      // Losgefahren, bevor das GPS so weit war: Die Fahrt begann am Parkplatz.
      if (a->nachtrag > 0) { f->la1 = a->von_la; f->lo1 = a->von_lo; }
      rest = km = 0;
      printf("FAHRT beginnt\n");
    }
    f->ende = e->utc;
    if (f->start > f->ende) f->start = f->ende - f->sek;  // die Uhr wurde zurückgestellt
    km += a->nachtrag + a->v / 3600 * dt;
    if (km > 0.01f) { f->km += km; km = 0; }
    for (rest += dt; rest >= 1; rest--) f->sek++;
    f->la2 = e->lat; f->lo2 = e->lon;
  }
  return wartend || alles_weg;
}

static void schreibe(Fahrt f) {
  if (!teil || f.start == letzter_start) return;
  // Ein halb geschriebener Satz nach einem Stromausfall: weiter zum nächsten freien Platz
  uint8_t alt[64];
  for (; naechster % (SEKTOR / 64); naechster = (naechster + 1) % plaetze) {
    int i = 0;
    if (esp_partition_read(teil, naechster * 64, alt, 64) != ESP_OK) return;
    while (i < 64 && alt[i] == 0xFF) i++;
    if (i == 64) break;
  }
  if (naechster % (SEKTOR / 64) == 0) {  // Der Ring ist rund: Hier lagen die ältesten Fahrten.
    Satz s;
    for (int i = 0; i < SEKTOR / 64; i++) if (lies(naechster + i, &s)) anzahl--;
    if (esp_partition_erase_range(teil, naechster * 64, SEKTOR) != ESP_OK) return;
  }
  f.nr = letzte_nr + 1;
  Satz s = {.kennung = KENNUNG, .f = f, .pruef = esp_rom_crc32_le(0, (void *)&f, sizeof f)};
  if (esp_partition_write(teil, naechster * 64, &s, sizeof s) != ESP_OK) return;
  naechster = (naechster + 1) % plaetze;
  letzte_nr = f.nr;
  letzter_start = f.start;
  anzahl++;
  printf("FAHRT %lu gespeichert\n", (unsigned long)f.nr);
}

void fahrt_loesche(void) { alles_weg = true; merk.fahrt = (Fahrt){0}; }

void fahrt_sichere(void) {
  if (alles_weg && teil) {
    wartend = 0;
    esp_partition_erase_range(teil, 0, teil->size);
    naechster = anzahl = letzte_nr = letzter_start = 0;
    alles_weg = false;
    printf("FAHRTEN geloescht\n");
  }
  for (int i = 0; i < wartend; i++) schreibe(wartet[i]);
  wartend = 0;
}

int fahrt_zahl(void) { return alles_weg ? 0 : anzahl; }

bool fahrt_lies(int i, Fahrt *f) {
  Satz s;
  if (!teil || alles_weg || i >= plaetze) return false;
  *f = (Fahrt){0};
  if (lies((naechster - 1 - i + 2 * plaetze) % plaetze, &s)) *f = s.f;
  return true;
}

static float meter(const Ort *o, float la, float lo) {
  return hypotf((o->la - la) * 111320, (o->lo - lo) * 111320 * cosf(la * (float)M_PI / 180));
}
static Ort *finde(float la, float lo) {
  Ort *b = NULL;
  float weit = 250;
  for (int i = 0; i < ORTE; i++) if (einst.ort[i].name[0]) {
    float m = meter(&einst.ort[i], la, lo);
    if (m < weit) { weit = m; b = &einst.ort[i]; }
  }
  return b;
}
const Ort *fahrt_ort(float la, float lo) { return finde(la, lo); }

bool fahrt_ort_setze(const char *name, float la, float lo) {
  Ort *o = finde(la, lo);
  if (!name[0]) { if (o) o->name[0] = 0; return true; }
  if (strlen(name) >= sizeof o->name) return false;
  // Umbenennen lässt die Mitte, wo sie war.
  if (o) { strcpy(o->name, name); return true; }
  for (int i = 0; i < ORTE; i++) if (!einst.ort[i].name[0]) {
    einst.ort[i].la = la; einst.ort[i].lo = lo;
    strcpy(einst.ort[i].name, name);
    return true;
  }
  return false;
}
