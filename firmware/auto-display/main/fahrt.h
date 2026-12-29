// Fahrtenbuch: Eine Fahrt beginnt mit dem Losfahren und endet, wenn das Auto
// länger als PAUSE steht. Fertige Fahrten liegen in einem eigenen Flash-Bereich.
#pragma once
#include "denke.h"

#define PAUSE 600  // Sekunden: Tanken gehört noch zur Fahrt

void fahrt_lade(void);
// Zählt mit. Wahr, wenn eine fertige Fahrt aufs Sichern wartet.
bool fahrt_takt(const Ein *e, const Aus *a, float dt);
// Schreibt fertige Fahrten. Nur im Stand und immer vor einst_speichere():
// Fällt dazwischen der Strom aus, fehlt nichts und nichts steht doppelt da.
void fahrt_sichere(void);
void fahrt_loesche(void);  // alle, beim nächsten Sichern
int fahrt_zahl(void);
// Von der neuesten Fahrt rückwärts, falsch am Ende. `i` beginnt bei 0.
// Leere Plätze (nach einem Stromausfall) kommen mit start 0.
bool fahrt_lies(int i, Fahrt *f);
// Name eines Ortes in der Nähe oder NULL
const Ort *fahrt_ort(float la, float lo);
// Leerer Name löscht. Falsch, wenn alle Plätze belegt sind.
bool fahrt_ort_setze(const char *name, float la, float lo);
