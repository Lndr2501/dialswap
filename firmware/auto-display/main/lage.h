// Lagesensor QMI8658 und Uhr PCF85063 auf der Display-Platine.
#pragma once
#include <stdbool.h>
#include <stdint.h>
bool lage_start(void);
bool lage_lies(float g[3]);
int64_t uhr_lies(void);   // UTC in Sekunden, 0: nie gestellt
void uhr_stelle(int64_t utc);
