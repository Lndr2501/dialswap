// Fährt eine echte Aufzeichnung durch den Rechenkern der Firmware (denke.c, fahrt.c), ohne Emulator, in Millisekunden.
// Aufruf: nachfahren AUFZEICHNUNG.txt VERZUG_S ABSTAND_S RAUSCHEN [spur]
// Umgebung: LUECKE=Beginn,Dauer nimmt das GPS weg. KRAFT=1.5 verstärkt den Lagesensor.
// Zeilen: Zeit s, GPS km/h (-1 fehlt), längs m/s² (+ Anfahren), quer m/s² (+ rechts), Rütteln m/s²
// VERZUG zieht so viel vom GPS-Verzug ab, ABSTAND ist der Takt der GPS-Meldungen.
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../../firmware/auto-display/main/denke.c"
#undef G
#include "esp_partition.h"
Einst einst; Merk merk;
#define lies satz_lies
#include "../../firmware/auto-display/main/fahrt.c"
const esp_partition_t *esp_partition_find_first(int a, int b, const char *n) { return NULL; }
int esp_partition_read(const esp_partition_t *t, size_t o, void *z, size_t n) { return 1; }
int esp_partition_write(const esp_partition_t *t, size_t o, const void *q, size_t n) { return 1; }
int esp_partition_erase_range(const esp_partition_t *t, size_t o, size_t n) { return 1; }
uint32_t esp_rom_crc32_le(uint32_t c, const uint8_t *b, uint32_t n) { return 0; }

static double z[20000][5]; static int n;
static double bei(double t, int s) {
  if (t <= z[0][0]) return z[0][s];
  int i = 0, k = n - 1;
  while (k - i > 1) { int m = (i + k) / 2; if (z[m][0] <= t) i = m; else k = m; }
  if (t >= z[k][0]) return z[k][s];
  if (s == 1 && (z[i][1] < 0 || z[k][1] < 0)) return -1;
  return z[i][s] + (z[k][s] - z[i][s]) * (t - z[i][0]) / (z[k][0] - z[i][0]);
}
static double gauss(void) { double u = (rand() + 1.0) / (RAND_MAX + 2.0), v = rand() / (double)RAND_MAX; return sqrt(-2 * log(u)) * cos(2 * M_PI * v); }

int main(int c, char **v) {
  FILE *f = fopen(v[1], "r");
  double verzug = atof(v[2]), abstand = atof(v[3]), rausch = atof(v[4]);
  bool spur = c > 5;
  double weg = -1, dauer = 0, kraft = 1;
  if (getenv("LUECKE")) sscanf(getenv("LUECKE"), "%lf,%lf", &weg, &dauer);
  if (getenv("KRAFT")) kraft = atof(getenv("KRAFT"));
  while (fscanf(f, "%lf %lf %lf %lf %lf", z[n], z[n] + 1, z[n] + 2, z[n] + 3, z[n] + 4) == 5) n++;
  einst = (Einst){.tag = 1, .nacht = 2, .blatt = BL_ZEIGER, .seite = S_AUTO, .hell = 100, .buch = 1, .autos = 0xFF, .blitz = 5600, .tempo = 140,
                  .ue = {3.86, 2.18, 1.38, 1, 0.8}, .achse = 3.07, .umfang = 1.96, .tank_l = 70};
  denke_start();
  static Ein e; static Aus a;
  e.kabel_ok = e.lage_ok = true; e.rpm = 800; e.volt = 13.9; e.temp[OEL] = 80; e.temp[AUSSEN] = 8; e.temp_ok[OEL] = e.temp_ok[AUSSEN] = true;
  double dt = 0.02, gps = 0, gps_da = -9, fehl = 0, m2 = 0, max = 0, sport = 0; int nf = 0, war = -1, falsch0 = 0, steht = 0;
  float rx = 0, ry = 0;
  for (double t = 0; t < z[n - 1][0] - verzug; t += dt) {
    if (t >= gps) {
      gps += abstand;
      double g = bei(t + verzug, 1);
      if (g >= 0 && !(t >= weg && t < weg + dauer)) { e.gps_v = g; e.gps_nr++; gps_da = t; e.sats = 12; e.utc = 1798000000 + (int64_t)t; e.lat = 51.3; e.lon = 9.5; }
    }
    e.gps_ok = t - gps_da < 1.5;
    double r = bei(t, 4) * rausch;
    // Tiefpass 17 Hz wie im Lagesensor
    rx += (r * gauss() - rx) * 0.85f; ry += (r * gauss() - ry) * 0.85f;
    e.ax = (bei(t, 2) * kraft + rx) / 9.81; e.ay = (bei(t, 3) * kraft + ry) / 9.81;
    denke(&e, &a, dt); fahrt_takt(&e, &a, dt);
    double soll = bei(t + 1.5, 1);  // bestes Tempo, das es gibt: GPS ohne Verzug
    if (soll >= 0 && t > 10) { double d = a.v - soll; fehl += d; m2 += d * d; nf++; if (fabs(d) > max) max = fabs(d); if (soll < 0.5) { steht++; if (a.v > 1.5) falsch0++; } }
    if (a.seite == S_SPORT) sport += dt;
    if (a.seite != war) { printf("t=%.1f %s laengs=%.2f quer=%.2f v=%.0f\n", t, SEITE[a.seite], a.laengs, a.quer, a.v); war = a.seite; }
    if (spur) fprintf(stderr, "%.2f %.2f %.2f %.3f %.3f %.3f %d\n", t, a.v, soll, a.laengs, a.quer, a.steig, a.seite);
  }
  printf("ERGEBNIS km=%.3f sport=%.0f%% v_fehler_mittel=%.1f rms=%.1f max=%.1f im_stand_falsch=%.0f%% fahrt_km=%.3f fahrt_s=%lu\n", merk.km, sport / z[n - 1][0] * 100,
         fehl / nf, sqrt(m2 / nf), max, 100.0 * falsch0 / (steht ? steht : 1), merk.fahrt.km, (unsigned long)merk.fahrt.sek);
}
