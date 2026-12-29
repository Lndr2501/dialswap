// Alle Seiten des Bordcomputers. Vorlage: bordcomputer/index.html
#include "seiten.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "handy.h"
#include "malen.h"

// Hintergründe so gewählt, dass sie mit 16 Bit Farbe nicht ins Grüne kippen.
const Design DESIGN[] = {
    {"tabak", 0x201410, 0xf4e8cc, 0xab9a7a, 0xff8c1a, 0xff5140, 0x9ccf6a, 0x46362a},
    {"werk", 0x0b0a09, 0xf5eddf, 0xaba192, 0xff9d1e, 0xff5140, 0x8fd06a, 0x3a342c},
    {"bernstein", 0x080400, 0xffb02e, 0xb5791c, 0xff7a2a, 0xff4d33, 0xffe2a8, 0x3a260a},
    {"digital80", 0x020a08, 0x4df3c6, 0x2ea586, 0xffc04a, 0xff5a4a, 0x4df3c6, 0x0d352b},
    {"hell", 0xece7dc, 0x1b1917, 0x645d53, 0xc24a00, 0xc81e10, 0x2f7a1c, 0xc9c1b2}};
const int DESIGNS = sizeof DESIGN / sizeof *DESIGN;
static const Design *D;

#define PI 3.14159265f

// Zahlen deutsch: 1.234,5. Vier Puffer, damit mehrere in eine Zeile passen.
static const char *Z(double v, int stellen) {
  static char puffer[4][32];
  static int i;
  v = LV_CLAMP(-9999999, v, 9999999);
  char roh[20], *b = puffer[i = (i + 1) % 4], *z = b;
  snprintf(roh, sizeof roh, "%.*f", stellen, fabs(v));
  int vor = strcspn(roh, ".");
  if (v < 0 && strpbrk(roh, "123456789")) z += sprintf(z, "−");
  for (int k = 0; roh[k]; k++) {
    if (k && k < vor && (vor - k) % 3 == 0) *z++ = '.';
    *z++ = roh[k] == '.' ? ',' : roh[k];
  }
  *z = 0;
  return b;
}

static void klein(const char *t, int x, int y) { T(t, x, y, 24, D->matt, MITTE, 200); }
static void titel(const char *t, int y) { T(t, 0, y, 28, D->matt, MITTE, 330); }
static void balken(int x, int y, int b, int h, uint32_t f, float a) {
  R(x, y, b, h, 0, D->linie);
  R(x, y, lroundf(b * LV_CLAMP(0, a, 1)), h, 0, f);
}
static void grad(const Ein *e, const Aus *a, int i, int x, int y, int g, uint32_t f, int aus) {
  char t[16];
  snprintf(t, sizeof t, e->temp_ok[i] ? "%s °C" : "–", Z(a->grad[i], 0));
  T(t, x, y, g, e->temp_ok[i] ? f : D->matt, aus, 220);
}

// Der Drehzahlmesser. Er bleibt auf allen Fahrseiten stehen, denn das Display
// sitzt dort, wo vorher der echte war.
static float skala(float rpm) { return (150 + LV_CLAMP(0, rpm / 7000, 1) * 240) * PI / 180; }

static void ring(const Ein *e, bool zahlen) {
  bool schnell = e->rpm > einst.blitz;
  uint32_t an = schnell ? D->rot : D->akzent;
  float jetzt = skala(e->kabel_ok ? e->rpm : 0);
  if (einst.blatt == BL_RUHE) {
    // Nur eine feine Linie und ein Strich, wo der Motor gerade dreht
    B(0, 0, 232, 150, 356, 4, D->linie);
    B(0, 0, 232, 356, 390, 4, D->rot);
    if (e->kabel_ok) L(cosf(jetzt) * 204, sinf(jetzt) * 204, cosf(jetzt) * 238, sinf(jetzt) * 238, 10, an);
    return;
  }
  if (einst.blatt == BL_BALKEN) {
    // 30 Felder wie bei den Digitaltachos der Achtziger
    int voll = e->kabel_ok ? lroundf(LV_CLAMP(0, e->rpm / 7000, 1) * 30) : 0;
    for (int n = 0; n < 30; n++) {
      bool rot = n >= 26;
      B(0, 0, 238, 151 + n * 8, 157 + n * 8, 30, n < voll ? rot || schnell ? D->rot : D->akzent : D->linie);
    }
    for (int n = 1; n <= 7 && zahlen; n++) {
      float w = skala(n * 1000);
      Tf(lroundf(cosf(w) * 186), lroundf(sinf(w) * 186) + 9, 24, n >= 6 ? D->rot : D->matt, "%d", n);
    }
    return;
  }
  bool zeiger = einst.blatt == BL_ZEIGER;
  if (zeiger) B(0, 0, 238, 356, 390, 14, D->rot);
  else {
    B(0, 0, 236, 150, 390, 16, D->linie);
    B(0, 0, 236, 356, 390, 5, D->rot);
  }
  for (int n = 0; n <= 14; n++) {
    float w = skala(n * 500), c = cosf(w), s = sinf(w);
    bool gross = n % 2 == 0;
    uint32_t f = n >= 12 ? D->rot : gross || zeiger ? D->schrift : D->matt;
    if (zeiger) L(c * (gross ? 206 : 220), s * (gross ? 206 : 220), c * 238, s * 238, gross ? 7 : 4, n >= 12 ? D->schrift : f);
    else L(c * (gross ? 202 : 208), s * (gross ? 202 : 208), c * 215, s * 215, gross ? 5 : 3, f);
    if (!gross || !zahlen) continue;
    // Beschriftung wie beim Original daneben: 10, 20 … mal 100
    if (zeiger) { if (n) Tf(lroundf(c * 176), lroundf(s * 176) + 12, 36, f, "%d", n * 5); }
    else Tf(lroundf(c * 184), lroundf(s * 184) + 9, 28, f, "%d", n / 2);
  }
  if (zeiger) {
    // Auf Sport und Reise steht die Mitte voll, dort reicht die Spitze.
    if (e->kabel_ok) {
      float ab = zahlen ? 40 : 200;
      L(cosf(jetzt) * ab, sinf(jetzt) * ab, cosf(jetzt) * 230, sinf(jetzt) * 230, 8, an);
    }
    return;
  }
  // In Stücken, damit nur das letzte neu gemalt wird
  int bis = e->kabel_ok ? 150 + lroundf(LV_CLAMP(0, e->rpm / 7000, 1) * 240) : 150;
  for (int w = 150; w < bis; w += 24) B(0, 0, 236, w, LV_MIN(w + 24, bis), 16, an);
}

static void uhr(const Aus *a, int y, int g) {
  if (a->uhr_ok) Tf(0, y, g, D->schrift, "%02d:%02d", a->stunde, a->minute);
  else T("–:–", 0, y, g, D->matt, MITTE, 200);
}

static void wert(const char *t, const char *name, int x, int y, int g, uint32_t f) {
  T(t, x, y, g, f, MITTE, 130);
  klein(name, x, y + 28);
}
static const char *gradwert(const Ein *e, const Aus *a, int i) {
  static char p[3][16];
  snprintf(p[i], sizeof p[i], e->temp_ok[i] ? "%s°" : "–", Z(a->grad[i], 0));
  return p[i];
}

static const char *const RICHTUNG[] = {"Nord", "Nordost", "Ost", "Südost", "Süd", "Südwest", "West", "Nordwest"};
static const char *richtung(const Ein *e) { return RICHTUNG[((int)lroundf(e->kurs) + 22) / 45 % 8]; }

// Eine Zeile ganz unten: das, was gerade am ehesten hilft.
static void hinweis(const Ein *e, const Aus *a) {
  char t[48] = "";
  uint32_t f = D->matt;
  const Termin *h = &einst.heft[0];
  if (a->offen) { snprintf(t, sizeof t, "%s", a->offen_was); f = a->offen == 2 ? D->rot : D->akzent; }
  else if (!e->kabel_ok) snprintf(t, sizeof t, "warte auf Sensorbox");
  else if (!a->v_ok) snprintf(t, sizeof t, "sucht GPS-Empfang");
  else if (e->temp_ok[OEL] && a->grad[OEL] < 60) { snprintf(t, sizeof t, "Öl noch kalt"); f = D->akzent; }
  else if (a->v > 1) snprintf(t, sizeof t, "%s  ·  %s m", richtung(e), Z(roundf(e->hoehe / 5) * 5, 0));
  else if (h->name[0] && !h->termin[0]) snprintf(t, sizeof t, "%s in %s km", h->name, Z(ceil(h->km), 0));
  T(t, 0, 200, 28, f, MITTE, 250);
}

static void pfeil(int x, int y) {
  for (int i = 0; i < 12; i++) R(x - 1 - i, y + 2 * i, 2 * i + 2, 2, 0, D->gut);
  R(x - 5, y + 24, 10, 14, 0, D->gut);
}
static void gangzahl(const Ein *e, const Aus *a, int x, int y, int g) {
  uint32_t f = e->rpm > einst.blitz ? D->rot : D->schrift;
  if (a->gang) Tf(x, y, g, f, "%d", a->gang);
  else T(a->v_ok && a->v < 7 ? "N" : "–", x, y, g, a->v_ok ? D->schrift : D->matt, MITTE, 200);
}
static uint32_t aussenfarbe(const Ein *e, const Aus *a) { return e->temp_ok[AUSSEN] && a->grad[AUSSEN] <= 3 ? D->akzent : D->schrift; }
static uint32_t oelfarbe(const Ein *e, const Aus *a) { return e->temp_ok[OEL] && a->grad[OEL] < 60 ? D->akzent : D->schrift; }

// Wie das Original: Zeiger oben, kleine Uhr unten, der Gang in der Nabe.
static void blatt_zeiger(const Ein *e, const Aus *a) {
  T("x 100 / min", 0, -92, 24, D->matt, MITTE, 160);
  const int ux = 0, uy = 142, ur = 58;
  for (int i = 0; i < 12; i++) {
    float w = i * PI / 6, c = cosf(w), s = sinf(w);
    int l = i % 3 ? 5 : 11;
    L(ux + c * (ur - l), uy + s * (ur - l), ux + c * ur, uy + s * ur, i % 3 ? 3 : 5, i % 3 ? D->matt : D->schrift);
  }
  if (a->uhr_ok) {
    float m = a->minute * PI / 30 - PI / 2, h = (a->stunde % 12 + a->minute / 60.f) * PI / 6 - PI / 2;
    L(ux, uy, ux + cosf(h) * 29, uy + sinf(h) * 29, 7, D->schrift);
    L(ux, uy, ux + cosf(m) * 45, uy + sinf(m) * 45, 5, D->schrift);
    K(ux, uy, 6, D->schrift);
  } else T("–", ux, uy + 12, 36, D->matt, MITTE, 60);
  wert(gradwert(e, a, AUSSEN), "Außen", -112, 156, 42, aussenfarbe(e, a));
  wert(gradwert(e, a, OEL), "Öl", 112, 156, 42, oelfarbe(e, a));
  ring(e, true);
  K(0, 0, 50, D->linie);
  gangzahl(e, a, 0, 26, 72);
  if (a->hochschalten) pfeil(0, -84);
  if (a->offen) K(0, 222, 9, a->offen == 2 ? D->rot : D->akzent);
}

// Digitaltacho der Achtziger: Felder außen, links der Gang, rechts das Tempo.
static void blatt_balken(const Ein *e, const Aus *a) {
  uhr(a, -106, 42);
  gangzahl(e, a, -80, 50, 190);
  T(a->v_ok ? Z(a->v, 0) : "–", 74, 6, 88, D->schrift, MITTE, 150);
  T("km/h", 74, 42, 28, D->matt, MITTE, 120);
  R(-150, 72, 300, 3, 0, D->linie);
  wert(gradwert(e, a, INNEN), "Innen", -104, 122, 42, D->schrift);
  wert(gradwert(e, a, AUSSEN), "Außen", 0, 122, 42, aussenfarbe(e, a));
  wert(gradwert(e, a, OEL), "Öl", 104, 122, 42, oelfarbe(e, a));
  hinweis(e, a);
  ring(e, true);
  if (a->hochschalten) pfeil(-4, -50);
}

// So wenig wie möglich: der Gang, die Uhr, die Außentemperatur. Eine Zeile
// kommt nur dazu, wenn etwas nicht stimmt oder das Öl kalt ist.
static void blatt_ruhe(const Ein *e, const Aus *a) {
  uhr(a, -120, 50);
  gangzahl(e, a, 0, 66, 190);
  T(gradwert(e, a, AUSSEN), 0, 146, 50, aussenfarbe(e, a), MITTE, 130);
  if (a->offen || !e->kabel_ok || !a->v_ok || (e->temp_ok[OEL] && a->grad[OEL] < 60)) hinweis(e, a);
  ring(e, false);
  if (a->hochschalten) pfeil(96, -20);
}

static void blatt_klassik(const Ein *e, const Aus *a) {
  uhr(a, -104, 50);
  gangzahl(e, a, 0, 52, 190);
  wert(gradwert(e, a, INNEN), "Innen", -112, 0, 50, D->schrift);
  wert(gradwert(e, a, AUSSEN), "Außen", 112, 0, 50, aussenfarbe(e, a));
  char v[12];
  snprintf(v, sizeof v, e->kabel_ok ? "%s V" : "–", Z(e->volt, 1));
  wert(gradwert(e, a, OEL), "Öl", -84, 126, 42, oelfarbe(e, a));
  wert(v, "Batterie", 84, 126, 42, D->schrift);
  hinweis(e, a);
  ring(e, true);
  if (a->hochschalten) pfeil(0, 74);
}

const char *const BLATT[] = {"klassik", "zeiger", "balken", "ruhe"};
static void uebersicht(const Ein *e, const Aus *a) {
  static void (*const MALE[])(const Ein *, const Aus *) = {blatt_klassik, blatt_zeiger, blatt_balken, blatt_ruhe};
  MALE[einst.blatt](e, a);
}

// Vollgas, schnelle Kurve, harte Bremsung: Kräfte und die passende Messung.
static void sport(const Ein *e, const Aus *a) {
  const int s = 92, my = -72;
  const float voll = 0.8f;
  B(0, my, s, 0, 360, 3, D->linie);
  B(0, my, s / 2, 0, 360, 2, D->linie);
  L(-s, my, s, my, 2, D->linie);
  L(0, my - s, 0, my + s, 2, D->linie);
#define PX(q) (LV_CLAMP(-1, (q) / voll, 1) * s)
  // Gas drückt nach hinten, also wandert der Punkt nach unten.
  for (int i = 61 - a->spur_n; i < 60; i += 3) {
    int j = i + 3 < 60 ? i + 3 : 59;
    L(PX(a->spur[i][0]), my + PX(a->spur[i][1]), PX(a->spur[j][0]), my + PX(a->spur[j][1]), 4, i < 30 ? D->linie : D->matt);
  }
  K(PX(a->quer), my + PX(a->laengs), 14, D->akzent);
#undef PX
  Tf(0, 58, 36, D->schrift, "%s g", Z(hypotf(a->laengs, a->quer), 2));
  char t[32], g[4];
  snprintf(g, sizeof g, a->gang ? "%d" : "–", a->gang);
  wert(g, "Gang", -144, -52, 72, D->schrift);
  wert(a->v_ok ? Z(a->v, 0) : "–", "km/h", 144, -52, 60, D->schrift);

  uint32_t f = D->schrift;
  const char *n = "höchste Kraft";
  snprintf(t, sizeof t, "%s g", Z(a->spitze, 2));
  switch (a->sport) {
    case SP_100: case SP_100_FERTIG: snprintf(t, sizeof t, "%s s", Z(a->t100, 1)); n = "0 auf 100"; break;
    case SP_80: case SP_80_FERTIG: snprintf(t, sizeof t, "%s s", Z(a->t80_120, 1)); n = "80 auf 120"; break;
    case SP_BREMST: case SP_STEHT: snprintf(t, sizeof t, "%s m", Z(a->brems_m, 0)); break;
  }
  if (a->sport == SP_100_FERTIG || a->sport == SP_80_FERTIG || a->sport == SP_STEHT) f = D->gut;
  T(t, 0, 138, 88, f, MITTE, 300);
  char b[32];
  if (a->sport == SP_BREMST || a->sport == SP_STEHT) { snprintf(b, sizeof b, "Bremsweg aus %s", Z(a->brems_von, 0)); n = b; }
  T(n, 0, 186, 28, D->matt, MITTE, 260);
  ring(e, false);
}

// Lange schnell unterwegs
static void reise(const Ein *e, const Aus *a) {
  uhr(a, -128, 42);
  T(a->v_ok ? Z(a->v, 0) : "–", 0, 24, 190, D->schrift, MITTE, 400);
  T("km/h", 0, 58, 28, D->matt, MITTE, 120);
  bool v = einst.liter_100 > 0;
  wert(merk.zeit > 30 ? Z(merk.km / merk.zeit * 3600, 0) : "–", "Ø km/h", -116, 118, 42, D->schrift);
  wert(Z(v ? fmax(0, einst.tank_l / einst.liter_100 * 100 - merk.km) : merk.km, 0), v ? "km Rest" : "km", 0, 118, 42, D->schrift);
  wert(gradwert(e, a, AUSSEN), "Außen", 116, 118, 42, e->temp_ok[AUSSEN] && a->grad[AUSSEN] <= 3 ? D->akzent : D->schrift);
  hinweis(e, a);
  ring(e, false);
}

static void reifen(const Ein *e, const Aus *a) {
  titel("Reifen in bar", -166);
  R(-46, -112, 92, 224, 26, D->linie);
  R(-34, -56, 68, 32, 8, D->grund);
  R(-34, 58, 68, 24, 8, D->grund);
  bool rot = false, da = false;
  for (int i = 0; i < 4; i++) {
    int x = i & 1 ? 1 : -1, y = i > 1 ? 1 : -1;
    bool ok = e->reifen_ok[i], schlecht = ok && e->druck[i] < 1.9f;
    rot |= schlecht;
    da |= ok;
    uint32_t f = schlecht ? D->rot : ok ? D->schrift : D->matt;
    R(x * 60 - 9, y * 70 - 26, 18, 52, 3, f);
    T(ok ? Z(e->druck[i], 1) : "–", x * 144, y * 70 + 8, 60, f, MITTE, 130);
    if (ok) Tf(x * 144, y * 70 + 42, 24, D->matt, "%s °C", Z(e->rtemp[i], 0));
  }
  T(rot ? "Bitte prüfen" : da ? "Alles in Ordnung" : "keine Sensoren", 0, 176, 28, rot ? D->rot : da ? D->gut : D->matt, MITTE, 260);
}

static void temperaturen(const Ein *e, const Aus *a) {
  titel("Temperaturen", -150);
  static const struct { const char *n; int i, max; } Q[] = {{"Motoröl", OEL, 130}, {"Innen", INNEN, 40}, {"Außen", AUSSEN, 40}};
  bool kalt = a->grad[OEL] < 60;
  for (int k = 0; k < 3; k++) {
    int y = -76 + k * 88, i = Q[k].i;
    uint32_t f = (i == OEL && kalt) || (i == AUSSEN && a->grad[i] <= 3) ? D->akzent : D->schrift;
    T(Q[k].n, -160, y, 32, D->matt, LINKS, 160);
    grad(e, a, i, 160, y, 50, f, RECHTS);
    balken(-160, y + 18, 320, 10, f, e->temp_ok[i] ? e->temp[i] / Q[k].max : 0);
  }
  if (e->temp_ok[OEL]) T(kalt ? "Motor wird noch warm" : "Motor ist warm", 0, 182, 28, kalt ? D->akzent : D->gut, MITTE, 270);
}

static void werkstatt(const Ein *e, const Aus *a) {
  T("Werkstatt", 0, -156, 32, D->schrift, MITTE, 260);
  for (int i = 0; i < 3; i++) {
    const Termin *h = &einst.heft[i];
    if (!h->name[0]) continue;
    int y = -88 + i * 88;
    titel(h->name, y);
    if (h->termin[0]) T(h->termin, 0, y + 38, 42, D->schrift, MITTE, 330);
    else if (h->km <= 0) T("jetzt fällig", 0, y + 38, 42, D->akzent, MITTE, 330);
    else Tf(0, y + 38, 42, D->schrift, "in %s km", Z(ceil(h->km), 0));
  }
}

static void kompass(const Ein *e, const Aus *a) {
  static const char *const W[] = {"N", "O", "S", "W"};
  int kurs = lroundf(e->kurs) % 360;
  for (int i = 0; i < 72; i++) {
    float w = (i * 5 - kurs - 90) * PI / 180, c = cosf(w), s = sinf(w);
    bool h = i % 18 == 0;
    L(c * (h ? 200 : 214), s * (h ? 200 : 214), c * 230, s * 230, h ? 6 : 2, h ? D->schrift : D->matt);
    if (h) T(W[i / 18], lroundf(c * 172), lroundf(s * 172) + 14, 42, i ? D->schrift : D->akzent, MITTE, 60);
  }
  if (!a->v_ok) { titel("sucht GPS-Empfang", 0); return; }
  Tf(0, -16, 88, D->schrift, "%d°", kurs);
  titel(richtung(e), 22);
  char t[48];
  float p = a->steig * 100;
  snprintf(t, sizeof t, "%s m  ·  %s%s %%", Z(e->hoehe, 0), p >= 0 ? "+" : "", Z(p, 0));
  T(t, 0, 72, 32, D->schrift, MITTE, 270);
  if (a->sonne_unter > 0) {
    int m = a->nacht ? a->sonne_auf : a->sonne_unter;
    Tf(0, 108, 24, D->matt, a->nacht ? "Sonne ab %d:%02d" : "Sonne bis %d:%02d", m / 60, m % 60);
  }
}

static void handy(const Ein *e, const Aus *a) {
  char t[48];
  titel(e->handy ? "2. Seite öffnen" : "1. Handy ins WLAN", -148);
  if (e->handy) snprintf(t, sizeof t, "%s", HANDY_ADRESSE);
  else snprintf(t, sizeof t, "WIFI:T:WPA;S:%s;P:%s;;", HANDY_NAME, einst.wlan);
  Q(t, 0, -4, 256);
  T("mit der Kamera scannen", 0, 154, 24, D->matt, MITTE, 300);
  if (e->handy) T(HANDY_ADRESSE + 7, 0, 188, 28, D->schrift, MITTE, 260);
  else { snprintf(t, sizeof t, "%s  ·  %s", HANDY_NAME, einst.wlan); T(t, 0, 188, 28, D->schrift, MITTE, 260); }
}

static void rahmen(uint32_t f) { B(0, 0, 238, 0, 360, 16, f); }

void seiten_male(const Ein *e, const Aus *a, float t) {
  static void (*const MALE[])(const Ein *, const Aus *) = {uebersicht, sport, reise, reifen, temperaturen, werkstatt, kompass, handy};
  D = &DESIGN[a->nacht ? einst.nacht : einst.tag];
  malen_neu(D->grund);
  if (t < 2.4f) {
    float p = LV_MIN(t / 1.6f, 1), w = 1 - powf(1 - p, 3);
    B(0, 0, 226, 270, 270 + lroundf(360 * w), 10, D->akzent);
    if (t > 0.35f) T("W124", 0, 22, 120, D->schrift, MITTE, 400);
    if (t > 0.7f) T("300 E", 0, 72, 36, D->matt, MITTE, 200);
  } else if (a->warn_t > 0) {
    const Warnung *w = &a->warn;
    uint32_t f = w->rot ? D->rot : D->akzent;
    rahmen(f);
    T(w->was, 0, -84, 50, f, MITTE, 350);
    T(w->wert, 0, 24, 88, D->schrift, MITTE, 400);
    T(w->hilfe, 0, 84, 32, D->matt, MITTE, 360);
  } else {
    MALE[a->seite](e, a);
    if (a->offen && a->seite != S_INFO && a->seite != S_REISE && a->seite != S_HANDY) {
      K(0, 216, 13, a->offen == 2 ? D->rot : D->akzent);
      T("!", 0, 224, 24, D->grund, MITTE, 20);
    }
    if (e->rpm > einst.blitz && (int)(t * 12) % 2) B(0, 0, 240, 0, 360, 14, D->rot);
  }
  malen_fertig();
}
