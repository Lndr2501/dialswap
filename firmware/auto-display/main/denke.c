#include "denke.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

const char *const SEITE[] = {"uebersicht", "sport", "reise", "reifen", "temp", "werkstatt", "kompass", "handy", "auto"};

#define G 9.81f
#define KLEMME(v, a, b) ((v) < (a) ? (a) : (v) > (b) ? (b) : (v))
// So alt ist ein GPS-Tempo, wenn es ankommt (Schritte zu 20 ms).
#define GPS_ALT 5

static float v_alt[8];
static int v_i;
static uint32_t gps_nr;
static float gps_still, ohne, ohne_war, seit_ort, kabel_still, gang_still, stand_t, seite_t, volt_t;
static float hS, hR;        // so lange bleiben Sport und Reifen noch stehen
static float zeig100, zeig80, zeigB, t80, bv;
static struct { char id[8]; bool rot; float weg; } gemeldet[12];  // weg: so lange schon vorbei

void denke_start(void) {
  memset(v_alt, 0, sizeof v_alt);
  gps_nr = 0;
  gps_still = 99;
  ohne = seit_ort = 0;
}

float denke_drehzahl(float v, int g) { return v / 3.6f / einst.umfang * 60 * einst.ue[g - 1] * einst.achse; }

// Tempo aus GPS (10-mal je Sekunde, leicht verspätet) und Lagesensor (sofort).
// Was der Lagesensor mehr misst, als das Tempo zunimmt, ist die Steigung.
static void tempo(const Ein *e, Aus *a, float dt) {
  bool neu = e->gps_ok && e->gps_nr != gps_nr;
  bool zurueck = neu && gps_still >= 2;  // Empfang kommt wieder, vielleicht mitten in der Fahrt
  gps_still = neu ? 0 : gps_still + dt;
  a->v_ok = gps_still < 2;
  static float steig, gps_steht, ax_ruhig;
  if (e->lage_ok && a->v_ok) a->v += (e->ax - steig) * G * 3.6f * dt;
  ohne += dt;
  a->nachtrag = 0;
  ohne_war = ohne;
  if (zurueck) {  // einfach übernehmen, der Sprung ist keine Steigung
    a->v = e->gps_v;
    for (int i = 0; i < 8; i++) v_alt[i] = a->v;
    if (merk.la || merk.lo) {
      float km = hypotf(e->lat - merk.la, (e->lon - merk.lo) * cosf(merk.la * (float)M_PI / 180)) * 111.32f;
      // Schneller als 250 km/h war er nicht: Dann wurde das Auto versetzt.
      if (km < ohne * 0.07f && km - seit_ort > 0.03f) { a->nachtrag = km - seit_ort; a->von_la = merk.la; a->von_lo = merk.lo; }
    }
  }
  if (neu) {
    gps_nr = e->gps_nr;
    float d = (e->gps_v - v_alt[(v_i + 8 - GPS_ALT) % 8]) / 3.6f;
    // So schnell ändert sich kein Tempo. Erst glauben, wenn das GPS dabei bleibt.
    static int weit;
    weit = e->lage_ok && fabsf(d) > 6 ? weit + 1 : 0;
    if (weit && weit < 5) {
    } else if (!e->lage_ok || weit) {
      a->v += d * 3.6f;
      for (int i = 0; i < 8; i++) v_alt[i] += d * 3.6f;
    } else {
      a->v += 0.3f * d * 3.6f;
      for (int i = 0; i < 8; i++) v_alt[i] += 0.3f * d * 3.6f;
      steig = KLEMME(steig - 0.022f * d, -0.25f, 0.25f);
    }
    if (e->gps_v < 0.8f && fabsf(e->ax - steig) < 0.04f) a->v = 0;
    gps_steht = e->gps_v < 0.8f ? gps_steht + 0.1f : 0;
    merk.la = e->lat; merk.lo = e->lon;
    ohne = seit_ort = 0;
  }
  // Steht das Auto und ruckt nichts, misst der Lagesensor nur den Hang.
  ax_ruhig += (e->ax - ax_ruhig) * fminf(1, dt * 4);
  if (e->lage_ok && a->v_ok && gps_steht > 0.4f && fabsf(e->ax - ax_ruhig) < 0.03f) { steig = KLEMME(ax_ruhig, -0.25f, 0.25f); a->v = 0; }
  if (a->v < 0 || !a->v_ok) a->v = 0;
  v_alt[v_i = (v_i + 1) % 8] = a->v;
  a->steig += (steig - a->steig) * fminf(1, dt * 0.8f);
  float f = fminf(1, dt * 8);
  a->laengs += ((e->lage_ok ? e->ax - steig : 0) - a->laengs) * f;
  a->quer += ((e->lage_ok ? e->ay : 0) - a->quer) * f;
  stand_t = a->v < 1.5f ? stand_t + dt : 0;
}

static void gang(const Ein *e, Aus *a, float dt) {
  int g = 0;
  if (a->v_ok && e->kabel_ok && a->v > 7 && e->rpm > 500) {
    float beste = 0.08f;
    for (int i = 1; i <= 5; i++) {
      float d = fabsf(e->rpm / denke_drehzahl(a->v, i) - 1);
      if (d < beste) { beste = d; g = i; }
    }
  }
  // Einen neuen Gang erst glauben, wenn er kurz stehen bleibt: Beim Schalten
  // läuft die Drehzahl an den anderen Gängen vorbei.
  static int kandidat;
  static float kt;
  kt = g == kandidat ? kt + dt : 0;
  kandidat = g;
  if (g && kt > 0.16f) { a->gang = g; gang_still = 0; }
  else gang_still = g == a->gang && g ? 0 : gang_still + dt;
  if (a->v < 7 || gang_still > 1.2f) a->gang = 0;
  a->hochschalten = a->gang && a->gang < 5 && a->laengs < 0.14f && a->laengs > -0.06f &&
                    e->rpm > 2300 && denke_drehzahl(a->v, a->gang + 1) > 1300;
}

static void messen(const Ein *e, Aus *a, float dt) {
  zeig100 = fmaxf(0, zeig100 - dt); zeig80 = fmaxf(0, zeig80 - dt); zeigB = fmaxf(0, zeigB - dt);
  if (!a->v_ok || !e->lage_ok) { a->mess = a->mess == 3 ? 3 : 0; bv = t80 = 0; return; }
  if (stand_t > 0.4f && a->mess != 3) { a->mess = 2; a->t100 = 0; }
  if ((a->mess == 2 || a->mess == 3) && stand_t > 0 && a->laengs > 0.05f && a->v > 0.3f) { a->mess = 1; a->t100 = 0; }
  if (a->mess == 1) {
    a->t100 += dt;
    if (a->v >= 100) { a->mess = 3; zeig100 = 5; printf("0-100 %.1f s\n", a->t100); }
    else if (a->laengs < -0.08f || a->t100 > 60) a->mess = 0;
  }
  // Schalten unterbricht nicht, nur Bremsen oder Bummeln.
  if (a->v >= 80 && a->v < 120 && a->laengs > -0.1f && t80 < 30) { if (t80 || a->v < 83) a->t80_120 = t80 += dt; }
  else if (a->v >= 120 && t80) { t80 = 0; zeig80 = 5; printf("80-120 %.1f s\n", a->t80_120); }
  else t80 = 0;
  if (!bv && a->laengs < -0.22f && a->v > 30) { a->brems_von = bv = a->v; a->brems_m = 0; }
  if (bv) {
    a->brems_m += a->v / 3.6f * dt;
    if (stand_t > 0.3f) {  // steht wirklich
      bv = 0; zeigB = 5;
      printf("BREMSWEG %.0f m aus %.0f\n", a->brems_m, a->brems_von);
    } else if (a->laengs > -0.05f) bv = 0;
  }
  static float st;
  if ((st += dt) >= 0.04f) {
    st = 0;
    memmove(a->spur, a->spur + 1, sizeof a->spur - sizeof a->spur[0]);
    a->spur[59][0] = a->quer;
    a->spur[59][1] = a->laengs;
    if (a->spur_n < 60) a->spur_n++;
  }
}

static const char *zahl(char *b, float v, int n) {
  snprintf(b, 12, "%.*f", n, v);
  for (char *c = b; *c; c++) if (*c == '.') *c = ',';
  return b;
}

// Alles, was gerade nicht stimmt, das Wichtigste zuerst.
static int warnungen(const Ein *e, const Aus *a, float dt, Warnung *w) {
  static const char *const WO[] = {"vorn links", "vorn rechts", "hinten links", "hinten rechts"};
  int n = 0;
  char b[12];
#define W(i, r, x, h, ...) do { Warnung *q = &w[n++]; snprintf(q->id, 8, "%s", i); q->rot = r; \
    snprintf(q->was, sizeof q->was, "%s", x); snprintf(q->hilfe, 32, "%s", h); snprintf(q->wert, 16, __VA_ARGS__); } while (0)
  for (int i = 0; i < 4; i++) if (e->reifen_ok[i] && e->druck[i] < 1.9f) {
    char id[8];
    snprintf(id, sizeof id, "reif%d", i);
    W(id, true, "Reifen verliert Luft", WO[i], "%s bar", zahl(b, e->druck[i], 1));
  }
  volt_t = e->kabel_ok && e->rpm > 500 && (e->volt < 12.2f || e->volt > 15.2f) ? volt_t + dt : 0;
  if (volt_t > 2) W("volt", true, e->volt < 13 ? "Batterie schwach" : "Spannung zu hoch", "Lichtmaschine prüfen", "%s V", zahl(b, e->volt, 1));
  kabel_still = e->kabel_ok ? 0 : kabel_still + dt;
  if (kabel_still > 4) W("kabel", true, "Sensorbox fehlt", "Kabel prüfen", "–");
  if (e->temp_ok[OEL] && e->temp[OEL] < 60 && e->rpm > 3200) W("kalt", false, "Motor noch kalt", "sanft fahren", "Öl %.0f °C", e->temp[OEL]);
  if (e->temp_ok[AUSSEN] && a->grad[AUSSEN] <= 3) W("glatt", false, "Glättegefahr", "Straße kann glatt sein", "%.0f °C", a->grad[AUSSEN]);
  if (a->v_ok && a->v > einst.tempo + 2) {
    char h[32];
    snprintf(h, sizeof h, "deine Grenze: %d", einst.tempo);
    W("tempo", false, "Zu schnell", h, "%.0f km/h", a->v);
  }
  for (int i = 0; i < 3; i++) if (einst.heft[i].name[0] && !einst.heft[i].termin[0] && einst.heft[i].km <= 0) {
    char id[8], t[40];
    snprintf(id, sizeof id, "heft%d", i);
    snprintf(t, sizeof t, "%s fällig", einst.heft[i].name);
    W(id, false, t, "Termin machen", "jetzt");
  }
#undef W
  return n;
}

static bool war_gemeldet(const Warnung *w, bool merken) {
  int frei = -1;
  for (int i = 0; i < 12; i++) {
    if (!strcmp(gemeldet[i].id, w->id)) return true;
    if (!gemeldet[i].id[0]) frei = i;
  }
  if (merken && frei >= 0) { strcpy(gemeldet[frei].id, w->id); gemeldet[frei].rot = w->rot; gemeldet[frei].weg = 0; }
  return false;
}

static void warne(const Ein *e, Aus *a, float dt) {
  Warnung w[14];
  int n = warnungen(e, a, dt, w);
  // Erledigtes vergessen, damit es beim nächsten Mal wieder kommt. Aber nicht
  // sofort: Ein Wert, der um die Grenze pendelt, soll nicht dauernd melden.
  for (int i = 0; i < 12; i++) if (gemeldet[i].id[0]) {
    gemeldet[i].weg += dt;
    for (int k = 0; k < n; k++) if (!strcmp(w[k].id, gemeldet[i].id)) gemeldet[i].weg = 0;
    if (gemeldet[i].weg > (gemeldet[i].rot ? 20 : 120)) gemeldet[i].id[0] = 0;
  }
  a->offen = 0;
  snprintf(a->offen_was, sizeof a->offen_was, "%s", n ? w[0].was : "");
  for (int k = 0; k < n; k++) a->offen = w[k].rot ? 2 : a->offen ? a->offen : 1;
  if (a->warn_t > 0) {
    a->warn_t -= dt;
    bool noch = false;
    for (int k = 0; k < n; k++) if (!strcmp(w[k].id, a->warn.id)) { a->warn = w[k]; noch = true; }
    if (!noch) a->warn_t = 0;
    if (a->warn_t <= 0 && !strncmp(a->warn.id, "reif", 4) && noch) hR = 6;
  }
  for (int k = 0; k < n; k++) {
    if (war_gemeldet(&w[k], false)) continue;
    if (a->warn_t > 0 && !(w[k].rot && !a->warn.rot)) continue;
    war_gemeldet(&w[k], true);
    a->warn = w[k];
    a->warn_t = 5;
    printf("WARNUNG %s %s\n", w[k].id, w[k].wert);
    break;
  }
  if (a->warn_t < 0) a->warn_t = 0;
}

// Sonnenauf- und -untergang auf wenige Minuten genau.
static void sonne(double lat, double lon, int tag, int versatz_min, int *auf, int *unter) {
  double g = 2 * M_PI / 365 * (tag - 1 + 0.5), r = M_PI / 180;
  double gl = 229.18 * (0.000075 + 0.001868 * cos(g) - 0.032077 * sin(g) - 0.014615 * cos(2 * g) - 0.040849 * sin(2 * g));
  double d = 0.006918 - 0.399912 * cos(g) + 0.070257 * sin(g) - 0.006758 * cos(2 * g) + 0.000907 * sin(2 * g) -
             0.002697 * cos(3 * g) + 0.00148 * sin(3 * g);
  double c = cos(90.833 * r) / (cos(lat * r) * cos(d)) - tan(lat * r) * tan(d);
  if (c > 1 || c < -1) { *auf = *unter = -1; return; }
  double h = acos(c) / r;
  *auf = (int)(720 - 4 * (lon + h) - gl) + versatz_min;
  *unter = (int)(720 - 4 * (lon - h) - gl) + versatz_min;
}

static void uhrzeit(const Ein *e, Aus *a) {
  if (!e->utc) { a->uhr_ok = false; return; }
  static int64_t zuletzt;
  if (e->utc == zuletzt && a->uhr_ok) return;
  zuletzt = e->utc;
  time_t t = e->utc;
  struct tm l, u;
  localtime_r(&t, &l);
  gmtime_r(&t, &u);
  a->uhr_ok = true;
  a->stunde = l.tm_hour; a->minute = l.tm_min; a->tag = l.tm_mday; a->monat = l.tm_mon; a->wtag = l.tm_wday;
  int versatz = (l.tm_hour - u.tm_hour + 24) % 24 * 60;
  if (e->gps_ok) sonne(e->lat, e->lon, l.tm_yday + 1, versatz, &a->sonne_auf, &a->sonne_unter);
  else if (!a->sonne_unter) a->sonne_auf = a->sonne_unter = -1;
  int m = l.tm_hour * 60 + l.tm_min;
  bool nacht = a->sonne_unter > 0 ? m < a->sonne_auf || m >= a->sonne_unter : m < 7 * 60 || m >= 20 * 60;
  if (nacht != a->nacht) printf("NACHT %d\n", nacht);
  a->nacht = nacht;
}

// Fürs Auge ganze Grad. Außen steigt nur in Fahrt: Im Stand misst der Fühler
// die Wärme des Motors mit.
static void temperaturen(const Ein *e, Aus *a, float dt) {
  static bool da[3];
  static float fahrt_t;
  fahrt_t = a->v > 25 ? fahrt_t + dt : 0;
  for (int i = 0; i < 3; i++) {
    float d = e->temp[i] - a->grad[i];
    if (e->temp_ok[i] && (!da[i] || (fabsf(d) > 0.6f && (i != AUSSEN || d < 0 || fahrt_t > 15)))) a->grad[i] = roundf(e->temp[i]);
    da[i] = e->temp_ok[i];
  }
}

static float seit(float *t, bool ja, float dt) { return *t = ja ? *t + dt : 0; }

// Die Übersicht ist immer da. Nur wenn gerade etwas anderes zählt, geht sie weg.
static int waehle(const Ein *e, Aus *a, float dt) {
#define DARF(s) (einst.autos >> (s) & 1)
  static float gas_t, kurve_t, brems_t, schnell_t, langsam_t;
  static bool reise;
  float kraft = hypotf(a->laengs, a->quer);
  hS = fmaxf(0, hS - dt); hR = fmaxf(0, hR - dt);
  // Je schneller, desto weniger schiebt er selbst bei Vollgas.
  bool los = seit(&gas_t, a->v > 3 && a->laengs > fmaxf(0.14f, 0.24f - a->v * 0.001f), dt) > 0.25f;
  los |= seit(&kurve_t, fabsf(a->quer) > 0.32f, dt) > 0.3f;
  los |= seit(&brems_t, a->v > 20 && a->laengs < -0.35f, dt) > 0.2f;
  if (los && hS <= 0) a->spitze = 0;
  if (los || (hS > 0 && (a->laengs > 0.12f || kraft > 0.24f))) hS = fmaxf(hS, 3);
  if (hS > 0) hS = fmaxf(hS, fmaxf(zeig100, fmaxf(zeig80, zeigB)));
  a->spitze = fmaxf(a->spitze, kraft);
  // 0 auf 100 nur, wenn es wirklich danach aussieht: im Schnitt über 0,15 g.
  a->sport = zeigB > 0 ? SP_STEHT : bv ? SP_BREMST : zeig80 > 0 ? SP_80_FERTIG : zeig100 > 0 ? SP_100_FERTIG : a->mess == 1 && a->v >= a->t100 * 5.3f ? SP_100 :
             t80 && a->v - 80 > (t80 - 1.5f) * 2.5f ? SP_80 : SP_SPITZE;
  if (seit(&schnell_t, a->v > 95, dt) > 5) reise = true;
  if (seit(&langsam_t, a->v < 80, dt) > 2 || a->v < 60) reise = false;

  if (einst.seite != S_AUTO) return einst.seite;
  if (hS > 0 && DARF(S_SPORT)) return S_SPORT;
  // Zündung an, Motor aus: Zeit, ein Handy zu verbinden. War schon eins da, erst
  // nach einer Minute, dann ist es wohl ein neues.
  static float aus_t;
  if (e->handy == 2) merk.handy = true;
  seit(&aus_t, e->kabel_ok && e->rpm < 1 && a->v < 1 && e->handy < 2, dt);
  if (aus_t > (merk.handy ? 60 : 3)) return S_HANDY;
  int s = hR > 0 ? S_REIFEN : reise && DARF(S_REISE) ? S_REISE : S_INFO;
  return s != a->seite && seite_t < 1.5f ? a->seite : s;
}

void denke(const Ein *e, Aus *a, float dt) {
  tempo(e, a, dt);
  gang(e, a, dt);
  messen(e, a, dt);
  uhrzeit(e, a);
  temperaturen(e, a, dt);
  warne(e, a, dt);
  float km = a->nachtrag;
  if (km) merk.zeit += fminf(ohne_war, km * 360);
  if (a->v_ok && a->v > 1) {
    km += a->v / 3600 * dt;
    seit_ort += a->v / 3600 * dt;
    merk.zeit += dt;
  }
  if (km) {
    merk.km += km;
    for (int i = 0; i < 3; i++) einst.heft[i].km -= km;
  }
  seite_t += dt;
  int s = waehle(e, a, dt);
  if (s != a->seite) {
    a->seite = s;
    seite_t = 0;
    printf("SEITE %s\n", SEITE[s]);
  }
}
