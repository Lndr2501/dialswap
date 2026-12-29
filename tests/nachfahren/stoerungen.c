// Störungen, die im Auto vorkommen, gegen den Rechenkern der Firmware. Jeder Fall läuft als eigener Prozess.
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>
#include "../../firmware/auto-display/main/denke.c"
#undef G
#include "esp_partition.h"
Einst einst; Merk merk;
#define lies satz_lies
#include "../../firmware/auto-display/main/fahrt.c"
#undef lies
static uint8_t flash[8192];
static const esp_partition_t TEIL = {sizeof flash};
const esp_partition_t *esp_partition_find_first(int a, int b, const char *n) { return &TEIL; }
int esp_partition_read(const esp_partition_t *t, size_t o, void *z, size_t n) { memcpy(z, flash + o, n); return 0; }
int esp_partition_write(const esp_partition_t *t, size_t o, const void *q, size_t n) { memcpy(flash + o, q, n); return 0; }
int esp_partition_erase_range(const esp_partition_t *t, size_t o, size_t n) { memset(flash + o, 0xFF, n); return 0; }
uint32_t esp_rom_crc32_le(uint32_t c, const uint8_t *b, uint32_t n) { while (n--) c = c * 31 + *b++; return c; }

static Ein e; static Aus a;
static double t, v, m, gps_da = -9, naechste;
static bool empfang = true;
static int warnungen_n, k_takt;
#define DT 0.02
// Fährt s Sekunden mit der Beschleunigung b (m/s²) nach Norden.
static void fahre(double s, double b) {
  for (double ende = t + s; t < ende - DT / 2; t += DT) {
    v = fmax(0, v + b * DT);
    m += v * DT;
    e.ax = b / 9.81;
    e.utc = 1798000000 + (int64_t)t;
    if (t >= naechste) {
      naechste = t + 0.1;
      if (empfang) { e.gps_v = v * 3.6; e.gps_nr++; gps_da = t; e.lat = 51.3 + m / 111320; e.lon = 9.5; }
    }
    e.gps_ok = t - gps_da < 1.5;
    char war[8]; float wt = a.warn_t; strcpy(war, a.warn.id);
    denke(&e, &a, DT); fahrt_takt(&e, &a, DT);
    if (a.warn_t > wt + 1 || (a.warn_t > 0 && strcmp(war, a.warn.id))) warnungen_n++;
    k_takt++;
  }
}
#define SOLL(x, ...) do { if (!(x)) { printf("  FEHLER: " __VA_ARGS__); puts(""); return 1; } } while (0)

static int tunnel(void) {
  fahre(10, 2); fahre(60, 0); empfang = false; fahre(120, 0); empfang = true; fahre(30, 0);
  SOLL(fabs(merk.km / (m / 1000) - 1) < 0.02, "Tunnel: %.2f statt %.2f km", merk.km, m / 1000);
  SOLL(fabs(merk.fahrt.km / (m / 1000) - 1) < 0.02, "Fahrtenbuch: %.2f statt %.2f km", merk.fahrt.km, m / 1000);
  return 0;
}
static int ausreisser(void) {
  fahre(10, 1.5); fahre(20, 0);
  float hoch = 0;
  e.gps_v = 190; e.gps_nr++;
  for (int i = 0; i < 25; i++) { fahre(DT, 0); hoch = fmaxf(hoch, a.v); }
  SOLL(hoch < 65, "Ein falscher GPS-Wert zeigt %.0f statt 54 km/h", hoch);
  return 0;
}
static int glatt(void) {
  e.temp_ok[AUSSEN] = true; e.temp[AUSSEN] = 5;
  fahre(10, 1.5);
  for (int i = 0; i < 60; i++) { e.temp[AUSSEN] = i % 2 ? 3.7 : 3.3; fahre(10, 0); }
  SOLL(warnungen_n <= 1, "Glätte in 10 min %d-mal gemeldet", warnungen_n);
  return 0;
}
static int kalt(void) {
  e.temp_ok[OEL] = true; e.temp[OEL] = 30;
  fahre(10, 1.5);
  for (int i = 0; i < 10; i++) { e.rpm = 3400; fahre(4, 0); e.rpm = 2200; fahre(4, 0); }
  SOLL(warnungen_n <= 1, "Motor kalt in 80 s %d-mal gemeldet", warnungen_n);
  return 0;
}
static int tempo_grenze(void) {
  einst.tempo = 100; fahre(14, 2); v = 102 / 3.6;
  for (int i = 0; i < 20; i++) { fahre(2, 0.3); fahre(2, -0.3); }
  SOLL(warnungen_n <= 1, "Zu schnell in 80 s %d-mal gemeldet", warnungen_n);
  v = 80 / 3.6; fahre(300, 0); fahre(5, 2); fahre(5, 0);
  SOLL(warnungen_n == 2, "Nach 5 min wieder zu schnell: %d statt 2 Meldungen", warnungen_n);
  return 0;
}
static int lang(void) {
  fahre(10, 100 / 36.0); fahre(8 * 3600, 0);
  SOLL(fabs(merk.fahrt.km / (m / 1000) - 1) < 0.002, "Lange Fahrt: %.1f statt %.1f km", merk.fahrt.km, m / 1000);
  return 0;
}
static int lange_luecke(void) {
  fahre(10, 2); fahre(300, 0); uint32_t ab = merk.fahrt.start;
  empfang = false; fahre(900, 0); empfang = true; fahre(30, 0);
  SOLL(merk.fahrt.start == ab, "15 min ohne Empfang teilen die Fahrt");
  return 0;
}
static int parken(void) {
  fahre(10, 2); fahre(100, 0); v = 0; e.rpm = 800; fahre(700, 0);
  SOLL(!merk.fahrt.start && wartend == 1, "Nach 11 min Stand mit Empfang ist die Fahrt nicht zu Ende");
  return 0;
}
static int kaltstart(void) {  // losgefahren, bevor das GPS so weit war
  fahre(10, 2); fahre(100, 0); v = 0; fahre(700, 0); fahrt_sichere();
  double wo = 51.3 + m / 111320, ab = m;
  denke_start(); a = (Aus){0};
  empfang = false; fahre(5, 0); fahre(10, 1.5); fahre(20, 0); empfang = true; fahre(60, 0);
  double weg = fabs(merk.fahrt.la1 - wo) * 111320;
  SOLL(weg < 50, "Start der Fahrt %.0f m neben dem Parkplatz", weg);
  SOLL(fabs(merk.fahrt.km - (m - ab) / 1000) < 0.03, "Anfang fehlt: %.2f statt %.2f km", merk.fahrt.km, (m - ab) / 1000);
  return 0;
}
static int weit_weg(void) {  // mit dem Hänger 300 km versetzt: das ist keine Fahrt
  fahre(10, 2); fahre(100, 0); v = 0; fahre(700, 0); fahrt_sichere();
  double vorher = merk.km;
  empfang = false; fahre(5, 0); m += 300000; empfang = true; fahre(10, 1); fahre(20, 0);
  SOLL(merk.km - vorher < 1 && merk.fahrt.km < 1, "Versetzt zählt als gefahren: %.0f km", merk.km - vorher);
  return 0;
}

int main(void) {
  static const struct { const char *n; int (*f)(void); } F[] = {{"Tunnel", tunnel}, {"GPS-Ausreißer", ausreisser}, {"Glätte pendelt", glatt},
    {"Motor kalt, schalten", kalt}, {"Tempogrenze pendelt", tempo_grenze}, {"800 km am Stück", lang}, {"15 min ohne GPS", lange_luecke},
    {"Parken mit Motor", parken}, {"Kaltstart ohne GPS", kaltstart}, {"Auto versetzt", weit_weg}};
  int schlecht = 0;
  for (int i = 0; i < sizeof F / sizeof *F; i++) {
    fflush(stdout);
    if (!fork()) {
      memset(flash, 0xFF, sizeof flash);
      einst = (Einst){.seite = S_AUTO, .hell = 100, .buch = 1, .autos = 0xFF, .blitz = 5600, .tempo = 140, .ue = {3.86, 2.18, 1.38, 1, 0.8}, .achse = 3.07, .umfang = 1.96, .tank_l = 70};
      fahrt_lade(); denke_start();
      e.kabel_ok = e.lage_ok = true; e.rpm = 2000; e.volt = 13.9;
      int r = F[i].f();
      fflush(stdout); _exit(r);
    }
    int s; wait(&s);
    printf("%s %s\n", s ? "SCHLECHT" : "ok      ", F[i].n);
    schlecht += s != 0;
  }
  return schlecht;
}
