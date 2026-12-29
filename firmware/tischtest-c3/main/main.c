#include <stdio.h>
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "driver/uart.h"
#include "onewire_bus.h"
#include "ds18b20.h"
void app_main(void){
  onewire_bus_handle_t bus; onewire_bus_config_t bc={.bus_gpio_num=10};
  onewire_bus_rmt_config_t rc={.max_rx_bytes=10};
  ESP_ERROR_CHECK(onewire_new_bus_rmt(&bc,&rc,&bus));
  uart_config_t uc={.baud_rate=115200,.data_bits=UART_DATA_8_BITS,.parity=UART_PARITY_DISABLE,.stop_bits=UART_STOP_BITS_1,.source_clk=UART_SCLK_DEFAULT};
  uart_driver_install(UART_NUM_1,512,0,0,NULL,0); uart_param_config(UART_NUM_1,&uc);
  uart_set_pin(UART_NUM_1,3,4,-1,-1);
  ds18b20_device_handle_t s[2]; int n=0; onewire_device_iter_handle_t it; onewire_device_t d;
  ESP_ERROR_CHECK(onewire_new_device_iter(bus,&it));
  while(n<2 && onewire_device_iter_get_next(it,&d)==ESP_OK){ ds18b20_config_t c={}; if(ds18b20_new_device(&d,&c,&s[n])==ESP_OK) n++; }
  onewire_del_device_iter(it);
  for(;;){ for(int i=0;i<n;i++){ float t=0; ds18b20_trigger_temperature_conversion(s[i]); vTaskDelay(pdMS_TO_TICKS(800)); if(ds18b20_get_temperature(s[i],&t)!=ESP_OK) continue; /* sonst käme 0,0 °C an */ char b[40]; int l=snprintf(b,sizeof b,"T%d,%.1f\n",i,t); printf("%s",b); uart_write_bytes(UART_NUM_1,b,l);} vTaskDelay(pdMS_TO_TICKS(500)); }
}
