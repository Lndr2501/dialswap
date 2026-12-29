// Drehzahl aus den Zündimpulsen: Zeit zwischen den letzten Flanken.
#include "box.h"
#include "driver/gpio.h"
#include "esp_attr.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"

#define N 16
#define PRELLT_US 1500    // kürzer wären über 13000/min: Störung vom Zündfunken
#define STEHT_US 250000   // länger wären unter 80/min: Motor steht

static volatile int64_t zeit[N];
static volatile uint32_t anzahl;
static portMUX_TYPE sperre = portMUX_INITIALIZER_UNLOCKED;

static void IRAM_ATTR impuls(void *x) {
  int64_t t = esp_timer_get_time();
  portENTER_CRITICAL_ISR(&sperre);
  if (!anzahl || t - zeit[(anzahl - 1) % N] >= PRELLT_US) zeit[anzahl++ % N] = t;
  portEXIT_CRITICAL_ISR(&sperre);
}

void zuendung_start(void) {
  gpio_config_t c = {.pin_bit_mask = 1ULL << PIN_ZUENDUNG, .mode = GPIO_MODE_INPUT,
                     .pull_up_en = GPIO_PULLUP_ENABLE, .intr_type = GPIO_INTR_NEGEDGE};
  ESP_ERROR_CHECK(gpio_config(&c));
  ESP_ERROR_CHECK(gpio_install_isr_service(ESP_INTR_FLAG_IRAM));
  ESP_ERROR_CHECK(gpio_isr_handler_add(PIN_ZUENDUNG, impuls, NULL));
}

float zuendung_drehzahl(void) {
  int64_t z[N];
  portENTER_CRITICAL(&sperre);
  uint32_t n = anzahl;
  for (int i = 0; i < N; i++) z[i] = zeit[i];
  portEXIT_CRITICAL(&sperre);
  if (n < 3) return 0;
  int64_t jetzt = esp_timer_get_time(), neu = z[(n - 1) % N];
  if (jetzt - neu > STEHT_US) return 0;
  // Über die letzten rund 100 ms mitteln, mindestens zwei Abstände.
  int k = 1;
  while (k < N - 1 && k + 1 < n && (k < 2 || neu - z[(n - 1 - k) % N] < 90000)) k++;
  int64_t d = neu - z[(n - 1 - k) % N];
  // Kommt der nächste Impuls schon zu spät, fällt die Drehzahl gerade.
  if (jetzt - neu > 2 * d / k) return 60e6f / IMPULSE_JE_UMDREHUNG / (jetzt - neu);
  return 60e6f * k / IMPULSE_JE_UMDREHUNG / d;
}
