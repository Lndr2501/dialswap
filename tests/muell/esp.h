// Attrappen: gerade genug ESP-IDF und LVGL, um die Firmware auf dem PC zu übersetzen.
#pragma once
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/types.h>
#include <time.h>
typedef int esp_err_t, uart_port_t, esp_event_base_t;
#define ESP_OK 0
#define ESP_FAIL -1
#define ESP_ERROR_CHECK(x) ((void)(x))
#define IRAM_ATTR
extern int64_t jetzt_us;
static inline int64_t esp_timer_get_time(void) { return jetzt_us; }
// FreeRTOS
typedef void *SemaphoreHandle_t, *TaskHandle_t;
typedef uint32_t TickType_t;
#define portMAX_DELAY 0
#define pdMS_TO_TICKS(x) (x)
#define xSemaphoreCreateMutex() ((void *)1)
#define xSemaphoreTake(a, b) ((void)(a))
#define xSemaphoreGive(a) ((void)(a))
#define xTaskGetTickCount() 0
#define vTaskDelayUntil(a, b) ((void)(a))
#define vTaskDelay(a) ((void)(a))
#define vTaskDelete(a) ((void)(a))
#define xTaskCreate(f, ...) ((void)(f))
#define xTaskCreatePinnedToCore(f, ...) ((void)(f))
// UART
typedef struct { int baud_rate, data_bits, parity, stop_bits, source_clk; } uart_config_t;
enum { UART_NUM_0, UART_NUM_1, UART_DATA_8_BITS, UART_PARITY_DISABLE, UART_STOP_BITS_1, UART_SCLK_DEFAULT };
int uart_read_bytes(int u, void *z, uint32_t n, uint32_t w);
int uart_write_bytes(int u, const void *q, size_t n);
#define uart_driver_install(...) 0
#define uart_param_config(a, b) ((void)(b), 0)
#define uart_set_pin(...) 0
#define uart_set_baudrate(a, b) ((void)(b), 0)
#define uart_flush_input(a) 0
#define uart_wait_tx_done(a, b) 0
// Bild
typedef void *esp_lcd_panel_handle_t, *i2c_master_bus_handle_t;
#define esp_lcd_panel_draw_bitmap(...) 0
#define esp_lcd_rgb_panel_get_frame_buffer(p, n, a, b) (*(a) = *(b) = NULL, 0)
#define heap_caps_get_free_size(x) 0
#define uxTaskGetStackHighWaterMark(x) 0
typedef struct { int x; } lv_display_t, lv_area_t, lv_font_t, lv_obj_t, lv_event_t;
#define LV_MIN(a, b) ((a) < (b) ? (a) : (b))
#define LV_MAX(a, b) ((a) > (b) ? (a) : (b))
#define LV_CLAMP(a, v, b) LV_MAX(a, LV_MIN(v, b))
#define LV_DISPLAY_RENDER_MODE_DIRECT 0
#define lv_display_flush_is_last(d) 1
#define lv_display_get_user_data(d) NULL
#define lv_display_flush_ready(d) ((void)(d))
#define lv_init() ((void)0)
#define lv_tick_set_cb(x) ((void)(x))
#define lv_display_create(a, b) NULL
#define lv_display_set_user_data(a, b) ((void)(b))
#define lv_display_set_flush_cb(a, b) ((void)(b))
#define lv_display_set_buffers(...) ((void)0)
#define lv_refr_now(d) ((void)(d))
// Speicher und Zufall
typedef int nvs_handle_t;
enum { NVS_READONLY, NVS_READWRITE };
#define nvs_flash_init() 0
#define nvs_flash_erase() 0
#define nvs_open(...) ESP_FAIL
#define nvs_get_u8(...) 0
#define nvs_get_blob(...) ESP_FAIL
#define nvs_set_u8(...) 0
#define nvs_set_blob(...) 0
#define nvs_commit(h) 0
#define nvs_close(h) ((void)(h))
#define bootloader_random_enable() ((void)0)
#define bootloader_random_disable() ((void)0)
#define esp_random() 12345u
// Webserver
typedef struct { size_t content_len; const void *user_ctx; const char *rein; } httpd_req_t;
typedef void *httpd_handle_t;
typedef struct { const char *uri; int method; esp_err_t (*handler)(httpd_req_t *); void *user_ctx; } httpd_uri_t;
typedef struct { int core_id, task_priority, stack_size, max_uri_handlers; bool lru_purge_enable; } httpd_config_t;
#define HTTPD_DEFAULT_CONFIG() {0}
enum { HTTP_GET, HTTP_POST, HTTPD_403_FORBIDDEN, HTTPD_400_BAD_REQUEST };
esp_err_t httpd_resp_send(httpd_req_t *r, const char *b, ssize_t n);
esp_err_t httpd_resp_send_chunk(httpd_req_t *r, const char *b, ssize_t n);
int httpd_req_recv(httpd_req_t *r, char *b, size_t n);
#define httpd_resp_sendstr(r, s) httpd_resp_send(r, s, strlen(s))
#define httpd_resp_send_err(r, c, s) ((void)(s), ESP_FAIL)
#define httpd_resp_set_type(r, s) 0
#define httpd_resp_set_hdr(r, a, b) 0
#define httpd_req_get_hdr_value_len(r, s) 1
#define httpd_start(a, b) ((void)(b), 0)
#define httpd_register_uri_handler(a, ...) ((void)(__VA_ARGS__), 0)
// WLAN
typedef int esp_netif_t;
typedef struct { int x; } wifi_init_config_t;
typedef struct { struct { uint8_t ssid[32], password[64]; int ssid_len, channel, max_connection, authmode; } ap; } wifi_config_t;
enum { WIFI_EVENT, ESP_EVENT_ANY_ID, WIFI_EVENT_AP_STACONNECTED, WIFI_EVENT_AP_STADISCONNECTED, WIFI_AUTH_WPA2_PSK, WIFI_STORAGE_RAM, WIFI_MODE_AP, WIFI_IF_AP, ESP_NETIF_OP_SET, ESP_NETIF_ROUTER_SOLICITATION_ADDRESS, MALLOC_CAP_INTERNAL };
#define WIFI_INIT_CONFIG_DEFAULT() {0}
#define esp_netif_init() 0
#define esp_event_loop_create_default() 0
#define esp_netif_create_default_wifi_ap() NULL
#define esp_netif_dhcps_stop(x) 0
#define esp_netif_dhcps_start(x) 0
#define esp_netif_dhcps_option(...) 0
#define esp_wifi_init(x) ((void)(x), 0)
#define esp_wifi_set_storage(x) 0
#define esp_event_handler_register(a, b, c, d) ((void)(c), 0)
#define esp_wifi_set_mode(x) 0
#define esp_wifi_set_config(a, b) ((void)(b), 0)
#define esp_wifi_start() 0
#define esp_wifi_set_max_tx_power(x) 0
size_t strlcpy(char *z, const char *q, size_t n);
