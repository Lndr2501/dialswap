#pragma once
#include "driver/i2c_master.h"
#include "esp_lcd_panel_ops.h"

#define BREITE 480
#define HOEHE 480

// Startet Portbaustein, Panel und Bildausgabe. Die Beleuchtung bleibt aus.
esp_lcd_panel_handle_t anzeige_start(void);
// Wartet, bis das Panel ein neues Bild beginnt.
void anzeige_warte_bildwechsel(void);
void anzeige_licht(int prozent);
// Der I2C-Bus der Platine: Portbaustein, Uhr und Lagesensor hängen daran.
i2c_master_bus_handle_t anzeige_i2c(void);
