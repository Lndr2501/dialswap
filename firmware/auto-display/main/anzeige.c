// Waveshare ESP32-S3-LCD-2.8C: Reset und Chip-Select des ST7701 hängen am
// Portbaustein TCA9554 (EXIO1 und EXIO3), nicht am ESP32.
#include "anzeige.h"
#include "driver/i2c_master.h"
#include "driver/ledc.h"
#include "driver/spi_master.h"
#include "esp_attr.h"
#include "esp_lcd_panel_rgb.h"
#include "freertos/FreeRTOS.h"
#include "freertos/semphr.h"
#include "freertos/task.h"
#include "st7701_start.h"

#define EXIO_RESET (1 << 0)
#define EXIO_CS (1 << 2)
#define EXIO_SUMMER (1 << 7)

static i2c_master_bus_handle_t bus;
static i2c_master_dev_handle_t port;
static uint8_t port_aus = EXIO_RESET | EXIO_CS;  // Summer aus
static SemaphoreHandle_t bildwechsel;

static void port_schreibe(uint8_t reg, uint8_t wert) {
  uint8_t b[] = {reg, wert};
  ESP_ERROR_CHECK(i2c_master_transmit(port, b, sizeof b, 100));
}

static void exio(uint8_t maske, bool hoch) {
  port_aus = hoch ? port_aus | maske : port_aus & ~maske;
  port_schreibe(0x01, port_aus);
}

static void pause(int ms) { vTaskDelay(pdMS_TO_TICKS(ms)); }

static void port_start(void) {
  i2c_master_bus_config_t bc = {.i2c_port = 0, .sda_io_num = 15, .scl_io_num = 7,
                                .clk_source = I2C_CLK_SRC_DEFAULT, .glitch_ignore_cnt = 7,
                                .flags.enable_internal_pullup = true};
  ESP_ERROR_CHECK(i2c_new_master_bus(&bc, &bus));
  i2c_device_config_t dc = {.device_address = 0x20, .scl_speed_hz = 400000};
  ESP_ERROR_CHECK(i2c_master_bus_add_device(bus, &dc, &port));
  port_schreibe(0x01, port_aus);  // erst die Pegel, dann auf Ausgang
  port_schreibe(0x03, (uint8_t)~(EXIO_RESET | EXIO_CS | EXIO_SUMMER));
}

static void panel_befehle(void) {
  spi_bus_config_t bc = {.mosi_io_num = 1, .sclk_io_num = 2, .miso_io_num = -1,
                         .quadwp_io_num = -1, .quadhd_io_num = -1};
  ESP_ERROR_CHECK(spi_bus_initialize(SPI2_HOST, &bc, SPI_DMA_DISABLED));
  // 9-Bit-SPI: ein Bit Befehl/Daten, dann das Byte
  spi_device_interface_config_t dc = {.command_bits = 1, .address_bits = 8, .clock_speed_hz = 4000000,
                                      .spics_io_num = -1, .queue_size = 1};
  spi_device_handle_t spi;
  ESP_ERROR_CHECK(spi_bus_add_device(SPI2_HOST, &dc, &spi));
  exio(EXIO_CS, false);
  for (int i = 0; i < sizeof ST7701_START / sizeof *ST7701_START; i++) {
    spi_transaction_t t = {.cmd = 0, .addr = ST7701_START[i].befehl};
    ESP_ERROR_CHECK(spi_device_polling_transmit(spi, &t));
    for (int k = 0; k < ST7701_START[i].n; k++) {
      spi_transaction_t d = {.cmd = 1, .addr = ST7701_START[i].daten[k]};
      ESP_ERROR_CHECK(spi_device_polling_transmit(spi, &d));
    }
    if (ST7701_START[i].befehl == 0x11) pause(120);
  }
  exio(EXIO_CS, true);
}

static bool IRAM_ATTR bei_vsync(esp_lcd_panel_handle_t p, const esp_lcd_rgb_panel_event_data_t *e, void *x) {
  BaseType_t wechsel = pdFALSE;
  xSemaphoreGiveFromISR(bildwechsel, &wechsel);
  return wechsel == pdTRUE;
}

esp_lcd_panel_handle_t anzeige_start(void) {
  ledc_timer_config_t tc = {.speed_mode = LEDC_LOW_SPEED_MODE, .duty_resolution = LEDC_TIMER_13_BIT,
                            .timer_num = LEDC_TIMER_0, .freq_hz = 5000, .clk_cfg = LEDC_AUTO_CLK};
  ESP_ERROR_CHECK(ledc_timer_config(&tc));
  ledc_channel_config_t lc = {.gpio_num = 6, .speed_mode = LEDC_LOW_SPEED_MODE, .channel = LEDC_CHANNEL_0,
                              .timer_sel = LEDC_TIMER_0};
  ESP_ERROR_CHECK(ledc_channel_config(&lc));

  port_start();
  exio(EXIO_RESET, false);
  pause(10);
  exio(EXIO_RESET, true);
  pause(120);
  panel_befehle();

  bildwechsel = xSemaphoreCreateBinary();
  esp_lcd_rgb_panel_config_t c = {
      .data_width = 16, .psram_trans_align = 64, .num_fbs = 2, .clk_src = LCD_CLK_SRC_DEFAULT,
      .disp_gpio_num = -1, .pclk_gpio_num = 41, .vsync_gpio_num = 39, .hsync_gpio_num = 38, .de_gpio_num = 40,
      .data_gpio_nums = {5, 45, 48, 47, 21, 14, 13, 12, 11, 10, 9, 46, 3, 8, 18, 17},
      .timings = {.pclk_hz = 18000000, .h_res = BREITE, .v_res = HOEHE,
                  .hsync_back_porch = 10, .hsync_front_porch = 50, .hsync_pulse_width = 8,
                  .vsync_back_porch = 18, .vsync_front_porch = 8, .vsync_pulse_width = 2},
      .flags.fb_in_psram = true,
  };
  esp_lcd_panel_handle_t panel;
  ESP_ERROR_CHECK(esp_lcd_new_rgb_panel(&c, &panel));
  esp_lcd_rgb_panel_event_callbacks_t cb = {.on_vsync = bei_vsync};
  ESP_ERROR_CHECK(esp_lcd_rgb_panel_register_event_callbacks(panel, &cb, NULL));
  ESP_ERROR_CHECK(esp_lcd_panel_reset(panel));
  ESP_ERROR_CHECK(esp_lcd_panel_init(panel));
  return panel;
}

i2c_master_bus_handle_t anzeige_i2c(void) { return bus; }

void anzeige_warte_bildwechsel(void) {
  xSemaphoreTake(bildwechsel, 0);
  xSemaphoreTake(bildwechsel, pdMS_TO_TICKS(100));
}

void anzeige_licht(int prozent) {
  ledc_set_duty(LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0, 8191 * prozent / 100);
  ledc_update_duty(LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0);
}
