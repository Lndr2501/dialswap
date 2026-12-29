// Eigenes WLAN mit einer Webseite fürs Handy. Ein Zusatz: Das Display braucht
// es nicht und läuft ohne Handy genauso.
#pragma once
#include "denke.h"

#define HANDY_NAME "W124"
#define HANDY_ADRESSE "http://192.168.4.1"

// Startet drei Sekunden nach dem Einschalten, dann ist das Bild längst da.
void handy_start(void);
int handy_da(void);  // 0 niemand, 1 im WLAN, 2 Seite offen

// Stellt main.c: Kopie der Werte, und ein Befehl wie über USB.
void stand_hole(Ein *e, Aus *a);
bool stand_befehl(char *zeile);
