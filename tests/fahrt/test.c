// Der Speicher des Fahrtenbuchs am PC, mit nachgebautem Flash und Stromausfällen.
// Aufruf: tests/fahrt/lauf.sh
#include <assert.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../../firmware/auto-display/main/fahrt.c"
Einst einst; Merk merk;
static uint8_t flash[256 * 1024];
static esp_partition_t p = {sizeof flash};
static jmp_buf aus_;
static int noch = -1;  // so viele Bytes, dann fällt der Strom aus
const esp_partition_t *esp_partition_find_first(int a, int b, const char *n) { return &p; }
int esp_partition_read(const esp_partition_t *t, size_t o, void *z, size_t n) { assert(o + n <= sizeof flash); memcpy(z, flash + o, n); return 0; }
int esp_partition_write(const esp_partition_t *t, size_t o, const void *q, size_t n) {
  assert(o + n <= sizeof flash);
  for (size_t i = 0; i < n; i++) { if (noch == 0) longjmp(aus_, 1); if (noch > 0) noch--; assert(flash[o + i] == 0xFF); flash[o + i] = ((uint8_t *)q)[i]; }
  return 0;
}
int esp_partition_erase_range(const esp_partition_t *t, size_t o, size_t n) { assert(o % 4096 == 0 && n % 4096 == 0 && o + n <= sizeof flash); memset(flash + o, 0xFF, n); return 0; }
uint32_t esp_rom_crc32_le(uint32_t c, const uint8_t *b, uint32_t n) { c = ~c; while (n--) { c ^= *b++; for (int i = 0; i < 8; i++) c = c >> 1 ^ (0xEDB88320 & -(c & 1)); } return ~c; }

static void start(void) { naechster = anzahl = wartend = 0; letzte_nr = letzter_start = 0; alles_weg = false; fahrt_lade(); }
static Ein e; static Aus a;
static void fahre(uint32_t um, int s, float v) {
  e.gps_ok = a.v_ok = true; a.v = v;
  for (int i = 0; i < s; i++) { e.utc = um + i; fahrt_takt(&e, &a, 1); }
  a.v = 0;
}
int main(void) {
  freopen("/dev/null", "w", stdout);
  memset(flash, 0xFF, sizeof flash);
  einst.buch = 1;
  start();
  uint32_t t = 1800000000;
  int soll = 0;
  for (int k = 0; k < 9000; k++) {
    fahre(t, 60, 60);
    Merk nvs = merk;  // beim Anhalten gesichert
    if (k % 7 == 0) { start(); merk = nvs; }          // Zündung aus
    t += 60 + PAUSE + 5;
    e.utc = t;
    assert(fahrt_takt(&e, &a, 1));
    if (k % 5 == 0) {                                 // Strom weg, während der Satz entsteht
      noch = k % 64;
      if (!setjmp(aus_)) fahrt_sichere();
      noch = -1;
      start(); merk = nvs;
      e.utc = t; assert(fahrt_takt(&e, &a, 1));
    }
    if (k % 11 == 0) { fahrt_sichere(); start(); merk = nvs; e.utc = t; fahrt_takt(&e, &a, 1); }  // Strom weg vor dem NVS: nicht doppelt
    fahrt_sichere();
    soll++;
    Fahrt f;
    assert(fahrt_lies(0, &f) && f.nr == soll && f.start == t - 665 && f.km > 0.95f && f.km < 1.05f && f.sek >= 59 && f.sek <= 60);
  }
  // Rückwärts ohne Lücke und ohne Doppelte
  Fahrt f; uint32_t nr = soll, da = 0;
  for (int i = 0; fahrt_lies(i, &f); i++) if (f.start) { assert(f.nr == nr--); da++; }
  fprintf(stderr, "behalten %u, gezaehlt %d\n", da, anzahl);
  assert(da > 3000 && da == anzahl);
  start(); assert(da == anzahl && letzte_nr == soll);
  // Umparken zählt nicht, ein Tankstopp trennt nicht
  fahre(t, 10, 20); e.utc = t + 2000; assert(!fahrt_takt(&e, &a, 1));
  t += 3000; fahre(t, 60, 60); fahre(t + 400, 60, 60); e.utc = t + 2000; fahrt_takt(&e, &a, 1); fahrt_sichere();
  assert(fahrt_lies(0, &f) && f.nr == soll + 1 && f.km > 1.9f && f.ende - f.start == 459);
  // Uhr springt zurück
  t += 9000; fahre(t, 30, 60); fahre(t - 7200, 60, 60); assert(merk.fahrt.start <= merk.fahrt.ende);
  // Orte
  assert(fahrt_ort_setze("Zuhause", 48.1f, 11.5f) && fahrt_ort(48.1015f, 11.5f) && !fahrt_ort(48.104f, 11.5f));
  assert(fahrt_ort_setze("Daheim", 48.1005f, 11.5f) && !strcmp(fahrt_ort(48.1f, 11.5f)->name, "Daheim"));
  assert(fahrt_ort_setze("", 48.1f, 11.5f) && !fahrt_ort(48.1f, 11.5f));
  for (int i = 0; i < ORTE; i++) assert(fahrt_ort_setze("x", 40 + i, 9));
  assert(!fahrt_ort_setze("zu viel", 70, 9));
  // Ausschalten beendet die laufende Fahrt, Löschen leert alles
  fahre(t + 20000, 60, 60); einst.buch = 0; assert(fahrt_takt(&e, &a, 1));
  fahrt_loesche(); assert(!fahrt_lies(0, &f)); fahrt_sichere(); start(); assert(anzahl == 0);
  fprintf(stderr, "Fahrtenbuch-Speicher in Ordnung: %d Fahrten, davon %u behalten\n", soll, da);
}
