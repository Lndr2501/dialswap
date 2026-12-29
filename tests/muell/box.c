// Dasselbe für die Sensorbox: zufällige, abgeschnittene und verdrehte GPS-Daten.
#include <stdlib.h>
#include "esp.h"
int64_t jetzt_us = 1000000;
#include "../../firmware/auto-sensor/main/gps.c"
static uint32_t rnd(uint32_t n) { return (uint32_t)rand() % n; }
int uart_read_bytes(int u, void *z, uint32_t n, uint32_t w) { return 0; }
int uart_write_bytes(int u, const void *q, size_t n) { return n; }
static long raus;
void sende(const char *fmt, ...) {
  char z[200];
  va_list a; va_start(a, fmt);
  int n = vsnprintf(z, sizeof z, fmt, a);
  va_end(a);
  raus++;
  if (n >= 115) { printf("ZU LANG (%d): %s\n", n, z); exit(3); }
  if (strstr(z, "nan") || strstr(z, "inf")) { printf("UNSINN: %s\n", z); exit(3); }
}
static void schick(const uint8_t *b, int n) { for (int i = 0; i < n; i++) byte(b[i]); }
int main(int c, char **v) {
  srand(c > 1 ? atoi(v[1]) : 1);
  int runden = c > 2 ? atoi(v[2]) : 200000;
  for (int r = 0; r < runden; r++) {
    jetzt_us += rnd(3000000);
    uint8_t p[300]; int n = 0;
    if (rnd(2)) {
      int l = rnd(5) ? 92 : rnd(260);
      p[0] = 0xB5; p[1] = 0x62; p[2] = 1; p[3] = 7; p[4] = l; p[5] = l >> 8;
      for (int i = 0; i < l; i++) p[6 + i] = rand();
      if (rnd(2)) { p[6 + 20] = 3; p[6 + 21] = 1; }
      uint8_t a = 0, k = 0;
      for (int i = 2; i < l + 6; i++) k += a += p[i];
      p[l + 6] = a; p[l + 7] = k; n = l + 8;
    } else {
      static const char *const X[] = {"", "A", "V", "1", "-1", "1e30", "nan", "5123.456", "N", "W", "291226", "143000.00", "99999999999", "010180", "inf"};
      char *z = (char *)p; n = sprintf(z, "$%s", rnd(2) ? "GNRMC" : "GPGGA");
      for (int i = rnd(22); i > 0 && n < 200; i--) n += sprintf(z + n, ",%s", X[rnd(15)]);
      uint8_t s = 0;
      for (int i = 1; i < n; i++) s ^= p[i];
      n += sprintf(z + n, "*%02X\r\n", s);
    }
    if (!rnd(4)) p[rnd(n)] ^= 1 << rnd(8);
    if (!rnd(6)) n = rnd(n);
    schick(p, n);
  }
  printf("%d Runden, %ld Meldungen\n", runden, raus);
}
