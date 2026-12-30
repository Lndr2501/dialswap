// Temperaturfühler DS18B20 an einer Leitung. Jeder bekommt beim ersten Mal
// einen festen Platz (0 innen, 1 außen, 2 Öl) und behält ihn, auch wenn er
// abgezogen war: Der Platz hängt an der Adresse des Fühlers.
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "box.h"
#include "ds18b20.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "nvs.h"
#include "nvs_flash.h"
#include "onewire_bus.h"

#define PLAETZE 3
#define RUNDE_MS 5000

static uint64_t adresse[PLAETZE];
static ds18b20_device_handle_t geraet[PLAETZE];

static int platz(uint64_t a) {
  for (int i = 0; i < PLAETZE; i++) if (adresse[i] == a) return i;
  for (int i = 0; i < PLAETZE; i++) if (!adresse[i]) {
    adresse[i] = a;
    nvs_handle_t h;
    if (nvs_open("box", NVS_READWRITE, &h) == ESP_OK) {
      nvs_set_blob(h, "fuehler", adresse, sizeof adresse);
      nvs_commit(h);
      nvs_close(h);
    }
    return i;
  }
  return -1;
}

static void suche(onewire_bus_handle_t bus) {
  onewire_device_iter_handle_t it;
  onewire_device_t d;
  if (onewire_new_device_iter(bus, &it) != ESP_OK) return;
  while (onewire_device_iter_get_next(it, &d) == ESP_OK) {
    int i = platz(d.address);
    ds18b20_config_t c = {};
    if (i >= 0 && !geraet[i] && ds18b20_new_device(&d, &c, &geraet[i]) == ESP_OK)
      printf("FUEHLER %d gefunden %016llX\n", i, d.address);
  }
  onewire_del_device_iter(it);
}

static onewire_bus_handle_t neuer_bus(void) {
  onewire_bus_handle_t bus;
  // Innerer Pull-up nur, damit die Leitung ohne Fühler nicht in der Luft hängt. Die 4,7 kΩ braucht es trotzdem.
  onewire_bus_config_t bc = {.bus_gpio_num = PIN_EINWIRE, .flags.en_pull_up = true};
  onewire_bus_rmt_config_t rc = {.max_rx_bytes = 10};
  ESP_ERROR_CHECK(onewire_new_bus_rmt(&bc, &rc, &bus));
  return bus;
}

static void aufgabe(void *x) {
  onewire_bus_handle_t bus = neuer_bus();
  suche(bus);
  for (;;) {
    bool fehlt = false;
    // Alle messen zugleich (0xCC = alle, 0x44 = messen).
    esp_err_t r = onewire_bus_reset(bus);
    if (r == ESP_OK) onewire_bus_write_bytes(bus, (uint8_t[]){0xCC, 0x44}, 2);
    else if (r == ESP_ERR_NOT_FOUND) printf("FUEHLER keiner an der Leitung\n");
    else {
      // Kurzschluss auf der Leitung: Danach hängt der Empfänger der Bibliothek fest, bis man ihn neu anlegt.
      printf("FUEHLER Leitung gestoert\n");
      for (int i = 0; i < PLAETZE; i++) if (geraet[i]) {
        sende("T,%d,-", i);
        ds18b20_del_device(geraet[i]);
        geraet[i] = NULL;
      }
      onewire_bus_del(bus);
      bus = neuer_bus();
    }
    vTaskDelay(pdMS_TO_TICKS(800));
    for (int i = 0; i < PLAETZE; i++) {
      float t;
      if (!geraet[i]) {
        fehlt = true;  // auch ein leerer Platz: Die erste Suche kann gestört gewesen sein
      } else if (ds18b20_get_temperature(geraet[i], &t) == ESP_OK) {
        // Genau 85 meldet ein Fühler, der kurz keinen Strom hatte und noch nicht gemessen hat.
        static float war[PLAETZE];
        bool falsch = t == 85 && fabsf(war[i] - 85) > 5;
        war[i] = t;
        if (falsch) continue;
        sende("T,%d,%.1f", i, t);
        printf("TEMP %d %.1f\n", i, t);  // am USB lesbar, auch ohne Display
      } else {
        sende("T,%d,-", i);
        printf("FUEHLER %d antwortet nicht\n", i);
        ds18b20_del_device(geraet[i]);
        geraet[i] = NULL;
        fehlt = true;
      }
    }
    vTaskDelay(pdMS_TO_TICKS(RUNDE_MS - 800));
    if (fehlt) suche(bus);
  }
}

void fuehler_start(void) {
  if (nvs_flash_init() != ESP_OK) {
    ESP_ERROR_CHECK(nvs_flash_erase());
    ESP_ERROR_CHECK(nvs_flash_init());
  }
  nvs_handle_t h;
  size_t n = sizeof adresse;
  if (nvs_open("box", NVS_READONLY, &h) == ESP_OK) {
    if (nvs_get_blob(h, "fuehler", adresse, &n) != ESP_OK) memset(adresse, 0, sizeof adresse);
    nvs_close(h);
  }
  xTaskCreate(aufgabe, "fuehler", 4096, NULL, 4, NULL);
}
