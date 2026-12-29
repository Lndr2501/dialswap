// Sensorbox im Auto: ESP32-C3 SuperMini. Misst und schickt Zeilen zum Display.
#pragma once
#include <stdbool.h>
#include <stdint.h>

// Pins wie in docs/hardware.md
#define PIN_GPS_TX 21     // zum RX des GPS
#define PIN_GPS_RX 20     // vom TX des GPS
#define PIN_EINWIRE 10    // DS18B20, 4,7 kOhm nach 3,3 V
#define PIN_KABEL_TX 3    // zum Display RXD (44)
#define PIN_KABEL_RX 4    // vom Display TXD (43)
#define PIN_ZUENDUNG 5    // PC817 am Drehzahlsignal TD
#define PIN_BATTERIE 0    // Spannungsteiler 100 kOhm / 15 kOhm

// Sechszylinder: 3 Zündungen je Umdrehung
#define IMPULSE_JE_UMDREHUNG 3
#define TEILER ((100.0f + 15.0f) / 15.0f)

// Schickt "INHALT*PRUEFSUMME\n" zum Display. Aus jedem Task erlaubt.
void sende(const char *fmt, ...) __attribute__((format(printf, 1, 2)));

void gps_start(void);
void zuendung_start(void);
float zuendung_drehzahl(void);
void fuehler_start(void);
void akku_start(void);
float akku_volt(void);
