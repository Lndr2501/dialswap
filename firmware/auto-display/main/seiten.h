#pragma once
#include "denke.h"

typedef struct { const char *id; uint32_t grund, schrift, matt, akzent, rot, gut, linie; } Design;
extern const Design DESIGN[];
extern const int DESIGNS;

// Malt das ganze Bild zum Stand `a`; `seit_start` in Sekunden für die Startanimation.
void seiten_male(const Ein *e, const Aus *a, float seit_start);
