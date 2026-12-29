// Einstellungen und alles, was gespeichert bleibt. Ein Befehl ist eine Zeile
// Text; heute kommt sie über USB, später genauso vom Handy.
#pragma once
#include "denke.h"

void einst_lade(void);
void einst_speichere(void);
// Falsch, wenn es den Befehl nicht gibt oder der Wert nicht passt.
bool einst_befehl(char *zeile, Ein *e, Aus *a);
