#include <stdarg.h>
#include <stdio.h>
#include "box.h"
#include "driver/uart.h"
#include "freertos/FreeRTOS.h"
#include "freertos/semphr.h"
#include "freertos/task.h"

#define KABEL UART_NUM_1
static SemaphoreHandle_t schloss;

void sende(const char *fmt, ...) {
  char z[120];
  va_list a;
  va_start(a, fmt);
  int n = vsnprintf(z, sizeof z - 5, fmt, a);
  va_end(a);
  if (n < 0 || n >= sizeof z - 5) return;
  uint8_t p = 0;
  for (int i = 0; i < n; i++) p ^= z[i];
  n += sprintf(z + n, "*%02X\n", p);
  xSemaphoreTake(schloss, portMAX_DELAY);
  uart_write_bytes(KABEL, z, n);
  xSemaphoreGive(schloss);
}

void app_main(void) {
  schloss = xSemaphoreCreateMutex();
  uart_config_t uc = {.baud_rate = 115200, .data_bits = UART_DATA_8_BITS, .parity = UART_PARITY_DISABLE,
                      .stop_bits = UART_STOP_BITS_1, .source_clk = UART_SCLK_DEFAULT};
  ESP_ERROR_CHECK(uart_driver_install(KABEL, 512, 1024, 0, NULL, 0));
  ESP_ERROR_CHECK(uart_param_config(KABEL, &uc));
  ESP_ERROR_CHECK(uart_set_pin(KABEL, PIN_KABEL_TX, PIN_KABEL_RX, -1, -1));
  zuendung_start();
  akku_start();
  gps_start();
  fuehler_start();
  printf("BOX BEREIT\n");
  TickType_t t = xTaskGetTickCount();
  for (int i = 0;; i++) {
    sende("R,%.0f", zuendung_drehzahl());
    if (i % 12 == 0) sende("U,%.2f", akku_volt());
    vTaskDelayUntil(&t, pdMS_TO_TICKS(40));
  }
}
