#include "malen.h"
#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include "anzeige.h"
#include "src/libs/qrcode/qrcodegen.h"

LV_FONT_DECLARE(s190) LV_FONT_DECLARE(s120) LV_FONT_DECLARE(s88) LV_FONT_DECLARE(s72) LV_FONT_DECLARE(s60)
LV_FONT_DECLARE(s50) LV_FONT_DECLARE(s42) LV_FONT_DECLARE(s36) LV_FONT_DECLARE(s32) LV_FONT_DECLARE(s28) LV_FONT_DECLARE(s24)
static const struct { int g; const lv_font_t *f; } SCHRIFT[] = {
    {190, &s190}, {120, &s120}, {88, &s88}, {72, &s72}, {60, &s60}, {50, &s50},
    {42, &s42}, {36, &s36}, {32, &s32}, {28, &s28}, {24, &s24}};
#define SCHRIFTEN (sizeof SCHRIFT / sizeof *SCHRIFT)

enum { TEXTE, LINIE, BOGEN, FLAECHE, CODE };
typedef struct {
  uint8_t art, rund, breite;
  uint32_t farbe;
  const lv_font_t *f;
  int16_t x, y, u, v;       // Fläche oder Linienenden, Bogen: Mitte, von, bis
  int16_t radius;
  char t[48];
} Teil;

#define TEILE 160
static Teil liste[2][TEILE];
static int anzahl[2], jetzt;
static uint32_t grund_jetzt, grund_alt = 1;
static lv_obj_t *flaeche;

static Teil *neu(int art, uint32_t farbe) {
  static Teil weg;
  if (anzahl[jetzt] >= TEILE) return &weg;
  Teil *t = &liste[jetzt][anzahl[jetzt]++];
  memset(t, 0, sizeof *t);
  t->art = art;
  t->farbe = farbe;
  return t;
}

static int breite_von(const char *t, const lv_font_t *f) {
  lv_point_t p;
  lv_text_get_size(&p, t, f, 0, 0, LV_COORD_MAX, LV_TEXT_FLAG_NONE);
  return p.x;
}

void T(const char *t, int x, int y, int g, uint32_t farbe, int aus, int max) {
  int i = 0, b;
  while (i < SCHRIFTEN - 1 && SCHRIFT[i].g > g) i++;
  while ((b = breite_von(t, SCHRIFT[i].f)) > max && i < SCHRIFTEN - 1) i++;
  Teil *e = neu(TEXTE, farbe);
  e->f = SCHRIFT[i].f;
  snprintf(e->t, sizeof e->t, "%s", t);
  // Beim Abschneiden kein halbes Zeichen stehen lassen
  for (int n = strlen(e->t); n && strlen(t) > n && (t[n] & 0xC0) == 0x80; e->t[--n] = 0) {}
  e->x = aus == LINKS ? x : aus == RECHTS ? x - b : x - b / 2;
  e->y = y - (e->f->line_height - e->f->base_line);
  e->u = e->x + b;
  e->v = e->y + e->f->line_height;
}

void Tf(int x, int y, int g, uint32_t farbe, const char *fmt, ...) {
  char t[48];
  va_list a;
  va_start(a, fmt);
  vsnprintf(t, sizeof t, fmt, a);
  va_end(a);
  T(t, x, y, g, farbe, MITTE, 430);
}

void L(float x1, float y1, float x2, float y2, int b, uint32_t farbe) {
  Teil *e = neu(LINIE, farbe);
  e->breite = b;
  e->x = lroundf(x1); e->y = lroundf(y1); e->u = lroundf(x2); e->v = lroundf(y2);
}

void B(int x, int y, int r, int von, int bis, int b, uint32_t farbe) {
  if (bis <= von) return;
  Teil *e = neu(BOGEN, farbe);
  e->x = x; e->y = y; e->u = von; e->v = bis; e->radius = r; e->breite = b;
}

void R(int x, int y, int b, int h, int rund, uint32_t farbe) {
  if (b <= 0 || h <= 0) return;
  Teil *e = neu(FLAECHE, farbe);
  e->x = x; e->y = y; e->u = x + b; e->v = y + h; e->rund = rund;
}

#define QV 6
static uint8_t qr[qrcodegen_BUFFER_LEN_FOR_VERSION(QV)];
void Q(const char *t, int x, int y, int g) {
  static char alt[48];
  if (strcmp(alt, t)) {
    static uint8_t zwischen[sizeof qr];
    snprintf(alt, sizeof alt, "%s", t);
    if (!qrcodegen_encodeText(t, zwischen, qr, qrcodegen_Ecc_LOW, 1, QV, qrcodegen_Mask_AUTO, true)) return;
  }
  int n = qrcodegen_getSize(qr), p = g / (n + 6);
  Teil *e = neu(CODE, 0);
  snprintf(e->t, sizeof e->t, "%s", t);
  e->breite = p;
  e->x = x - (n + 6) * p / 2; e->y = y - (n + 6) * p / 2;
  e->u = e->x + (n + 6) * p; e->v = e->y + (n + 6) * p;
}

void K(int x, int y, int r, uint32_t farbe) { R(x - r, y - r, 2 * r, 2 * r, r, farbe); }

#define MX (BREITE / 2)
#define MY (HOEHE / 2)

static lv_area_t huelle(const Teil *e) {
  if (e->art == LINIE) {
    int r = e->breite / 2 + 2;
    return (lv_area_t){MX + LV_MIN(e->x, e->u) - r, MY + LV_MIN(e->y, e->v) - r, MX + LV_MAX(e->x, e->u) + r, MY + LV_MAX(e->y, e->v) + r};
  }
  if (e->art == BOGEN) {
    int r = e->radius + 2;
    return (lv_area_t){MX + e->x - r, MY + e->y - r, MX + e->x + r, MY + e->y + r};
  }
  return (lv_area_t){MX + e->x - 1, MY + e->y - 1, MX + e->u + 1, MY + e->v + 1};
}

static void erneuere(const Teil *e) {
  if (e->art != BOGEN || e->radius < 80) {
    lv_area_t a = huelle(e);
    lv_obj_invalidate_area(flaeche, &a);
    return;
  }
  // Große Ringe stückweise, sonst würde jedes Mal das ganze Bild neu gemalt.
  for (int w = e->u; w < e->v; w += 24) {
    float a = w * M_PI / 180, b = LV_MIN(w + 24, e->v) * M_PI / 180;
    float r1 = e->radius + 3, r2 = e->radius - e->breite - 3;
    float x[] = {cosf(a) * r1, cosf(b) * r1, cosf(a) * r2, cosf(b) * r2, cosf((a + b) / 2) * r1};
    float y[] = {sinf(a) * r1, sinf(b) * r1, sinf(a) * r2, sinf(b) * r2, sinf((a + b) / 2) * r1};
    lv_area_t s = {9999, 9999, -9999, -9999};
    for (int i = 0; i < 5; i++) {
      s.x1 = LV_MIN(s.x1, MX + e->x + (int)floorf(x[i])); s.x2 = LV_MAX(s.x2, MX + e->x + (int)ceilf(x[i]));
      s.y1 = LV_MIN(s.y1, MY + e->y + (int)floorf(y[i])); s.y2 = LV_MAX(s.y2, MY + e->y + (int)ceilf(y[i]));
    }
    lv_obj_invalidate_area(flaeche, &s);
  }
}

static void bei_zeichnen(lv_event_t *ev) {
  lv_layer_t *l = lv_event_get_layer(ev);
  for (int i = 0; i < anzahl[jetzt]; i++) {
    Teil *e = &liste[jetzt][i];
    lv_area_t a = huelle(e);
    if (a.x2 < l->_clip_area.x1 || a.x1 > l->_clip_area.x2 || a.y2 < l->_clip_area.y1 || a.y1 > l->_clip_area.y2) continue;
    lv_color_t farbe = lv_color_hex(e->farbe);
    if (e->art == TEXTE) {
      lv_draw_label_dsc_t d;
      lv_draw_label_dsc_init(&d);
      d.font = e->f;
      d.color = farbe;
      d.text = e->t;
      lv_area_t o = {MX + e->x, MY + e->y, MX + e->u + 2, MY + e->v};
      lv_draw_label(l, &d, &o);
    } else if (e->art == LINIE) {
      lv_draw_line_dsc_t d;
      lv_draw_line_dsc_init(&d);
      d.color = farbe;
      d.width = e->breite;
      d.p1.x = MX + e->x; d.p1.y = MY + e->y; d.p2.x = MX + e->u; d.p2.y = MY + e->v;
      lv_draw_line(l, &d);
    } else if (e->art == BOGEN) {
      lv_draw_arc_dsc_t d;
      lv_draw_arc_dsc_init(&d);
      d.color = farbe;
      d.width = e->breite;
      d.center.x = MX + e->x; d.center.y = MY + e->y;
      d.radius = e->radius;
      d.start_angle = e->u; d.end_angle = e->v;
      lv_draw_arc(l, &d);
    } else if (e->art == CODE) {
      lv_draw_rect_dsc_t d;
      lv_draw_rect_dsc_init(&d);
      d.bg_color = lv_color_white();
      lv_area_t o = {MX + e->x, MY + e->y, MX + e->u - 1, MY + e->v - 1};
      lv_draw_rect(l, &d, &o);
      d.bg_color = lv_color_black();
      int n = qrcodegen_getSize(qr), p = e->breite;
      for (int y = 0; y < n; y++) for (int x = 0, ab; x < n; x++) {
        if (!qrcodegen_getModule(qr, ab = x, y)) continue;
        while (x + 1 < n && qrcodegen_getModule(qr, x + 1, y)) x++;
        o = (lv_area_t){MX + e->x + (ab + 3) * p, MY + e->y + (y + 3) * p, MX + e->x + (x + 4) * p - 1, MY + e->y + (y + 4) * p - 1};
        lv_draw_rect(l, &d, &o);
      }
    } else {
      lv_draw_rect_dsc_t d;
      lv_draw_rect_dsc_init(&d);
      d.bg_color = farbe;
      d.radius = e->rund;
      lv_area_t o = {MX + e->x, MY + e->y, MX + e->u - 1, MY + e->v - 1};
      lv_draw_rect(l, &d, &o);
    }
  }
}

void malen_start(void) {
  flaeche = lv_obj_create(lv_screen_active());
  lv_obj_remove_style_all(flaeche);
  lv_obj_set_size(flaeche, BREITE, HOEHE);
  lv_obj_add_event_cb(flaeche, bei_zeichnen, LV_EVENT_DRAW_MAIN, NULL);
}

void malen_neu(uint32_t grund) {
  jetzt ^= 1;
  anzahl[jetzt] = 0;
  grund_jetzt = grund;
}

void malen_fertig(void) {
  const Teil *n = liste[jetzt], *a = liste[jetzt ^ 1];
  int nn = anzahl[jetzt], na = anzahl[jetzt ^ 1];
  if (grund_jetzt != grund_alt) {
    grund_alt = grund_jetzt;
    lv_obj_set_style_bg_color(lv_screen_active(), lv_color_hex(grund_jetzt), 0);
    lv_obj_invalidate(flaeche);
    return;
  }
  for (int i = 0; i < nn || i < na; i++) {
    if (i < nn && i < na && !memcmp(&n[i], &a[i], sizeof *n)) continue;
    if (i < na) erneuere(&a[i]);
    if (i < nn) erneuere(&n[i]);
  }
}
