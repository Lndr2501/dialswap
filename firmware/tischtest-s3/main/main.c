// Tischtest Display: zeigt die beiden Temperaturen, die der C3 als Zeilen
// "T0,20.5" über UART (GPIO 43/44, 115200 Baud) schickt.
#include <stdio.h>
#include "anzeige.h"
#include "driver/uart.h"
#include "esp_lcd_panel_rgb.h"
#include "esp_log.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "lvgl.h"

#define KABEL UART_NUM_1
#define VERALTET_MS 5000

static const char *TAG = "tisch";
static lv_obj_t *wert[2], *fuss;
static int64_t zuletzt[2] = {-1, -1};

static uint32_t uhr_ms(void) { return esp_timer_get_time() / 1000; }

static void zeichne(lv_display_t *d, const lv_area_t *a, uint8_t *bild) {
  if (lv_display_flush_is_last(d)) {
    esp_lcd_panel_draw_bitmap(lv_display_get_user_data(d), 0, 0, BREITE, HOEHE, bild);
    anzeige_warte_bildwechsel();
  }
  lv_display_flush_ready(d);
}

static lv_obj_t *text(const lv_font_t *f, uint32_t farbe, int y, const char *t) {
  lv_obj_t *l = lv_label_create(lv_screen_active());
  lv_obj_set_style_text_font(l, f, 0);
  lv_obj_set_style_text_color(l, lv_color_hex(farbe), 0);
  lv_obj_align(l, LV_ALIGN_CENTER, 0, y);
  lv_label_set_text(l, t);
  return l;
}

static void oberflaeche(esp_lcd_panel_handle_t panel) {
  void *a, *b;
  ESP_ERROR_CHECK(esp_lcd_rgb_panel_get_frame_buffer(panel, 2, &a, &b));
  lv_init();
  lv_tick_set_cb(uhr_ms);
  lv_display_t *d = lv_display_create(BREITE, HOEHE);
  lv_display_set_user_data(d, panel);
  lv_display_set_flush_cb(d, zeichne);
  // Erst in das Bild zeichnen, das gerade nicht gezeigt wird.
  lv_display_set_buffers(d, b, a, BREITE * HOEHE * 2, LV_DISPLAY_RENDER_MODE_DIRECT);
  lv_obj_set_style_bg_color(lv_screen_active(), lv_color_hex(0x000000), 0);

  // Die eingebauten Schriften kennen keine Umlaute.
  text(&lv_font_montserrat_24, 0x9AA0A6, -130, "Sensor 1");
  wert[0] = text(&lv_font_montserrat_48, 0xFFFFFF, -80, "--");
  text(&lv_font_montserrat_24, 0x9AA0A6, 20, "Sensor 2");
  wert[1] = text(&lv_font_montserrat_48, 0xFFFFFF, 70, "--");
  fuss = text(&lv_font_montserrat_24, 0xFF9500, 160, "warte auf Daten");
}

static void zeile(const char *z) {
  int i;
  float t;
  if (sscanf(z, "T%d,%f", &i, &t) != 2 || i < 0 || i > 1 || t < -55 || t > 125) {
    ESP_LOGW(TAG, "unlesbar: %s", z);
    return;
  }
  zuletzt[i] = uhr_ms();
  char b[16];
  snprintf(b, sizeof b, "%.1f °C", t);
  lv_label_set_text(wert[i], b);
  printf("ZEIGT %d %s\n", i, b);
}

static void lies_kabel(void) {
  static char z[40];
  static int n;
  uint8_t c;
  while (uart_read_bytes(KABEL, &c, 1, 0) == 1) {
    if (c == '\n') {
      z[n] = 0;
      n = 0;
      zeile(z);
    } else if (n < sizeof z - 1) {
      z[n++] = c;
    }
  }
}

static void pruefe_alter(void) {
  static int vorher = -1;
  int frisch = 0;
  for (int i = 0; i < 2; i++) {
    if (zuletzt[i] >= 0 && uhr_ms() - zuletzt[i] < VERALTET_MS) {
      frisch++;
    } else if (zuletzt[i] >= 0) {
      zuletzt[i] = -1;
      lv_label_set_text(wert[i], "--");  // lieber nichts als einen alten Wert
      printf("VERALTET %d\n", i);
    }
  }
  if (frisch != vorher) lv_label_set_text(fuss, frisch == 2 ? "" : frisch ? "ein Sensor fehlt" : "warte auf Daten");
  vorher = frisch;
}

void app_main(void) {
  uart_config_t uc = {.baud_rate = 115200, .data_bits = UART_DATA_8_BITS, .parity = UART_PARITY_DISABLE,
                      .stop_bits = UART_STOP_BITS_1, .source_clk = UART_SCLK_DEFAULT};
  ESP_ERROR_CHECK(uart_driver_install(KABEL, 512, 0, 0, NULL, 0));
  ESP_ERROR_CHECK(uart_param_config(KABEL, &uc));
  ESP_ERROR_CHECK(uart_set_pin(KABEL, 43, 44, -1, -1));

  oberflaeche(anzeige_start());
  lv_refr_now(NULL);  // erst das Bild, dann das Licht: sonst blitzt Bildmüll auf
  anzeige_licht(70);
  printf("BEREIT nach %lu ms\n", (unsigned long)uhr_ms());
  for (;;) {
    lies_kabel();
    pruefe_alter();
    uint32_t ms = lv_timer_handler();
    vTaskDelay(pdMS_TO_TICKS(ms < 5 ? 5 : ms > 20 ? 20 : ms));
  }
}
