// Zeichnen wie auf einem Canvas: Jede Seite beschreibt in jedem Durchgang das
// ganze Bild. malen_fertig() vergleicht mit dem vorigen und erneuert auf dem
// Display nur, was sich geändert hat. Ursprung ist die Bildmitte.
#pragma once
#include <stdint.h>
#include "lvgl.h"

enum { MITTE, LINKS, RECHTS };

void malen_start(void);
void malen_neu(uint32_t grund);
void malen_fertig(void);

// Text auf der Grundlinie y, höchstens `breite` breit (sonst kleinere Schrift)
void T(const char *t, int x, int y, int groesse, uint32_t farbe, int ausrichtung, int breite);
void Tf(int x, int y, int groesse, uint32_t farbe, const char *fmt, ...) __attribute__((format(printf, 5, 6)));
void L(float x1, float y1, float x2, float y2, int breite, uint32_t farbe);
// Bogen in Grad, 0 = rechts, im Uhrzeigersinn
void B(int x, int y, int radius, int von, int bis, int breite, uint32_t farbe);
void R(int x, int y, int b, int h, int rund, uint32_t farbe);
// QR-Code mit weißem Rand, Kantenlänge höchstens g
void Q(const char *t, int x, int y, int g);
void K(int x, int y, int radius, uint32_t farbe);
