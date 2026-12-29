// Bordspannung über einen Spannungsteiler am ADC.
#include <stdio.h>
#include "box.h"
#include "esp_adc/adc_cali.h"
#include "esp_adc/adc_cali_scheme.h"
#include "esp_adc/adc_oneshot.h"
#include "esp_check.h"

static adc_oneshot_unit_handle_t adc;
static adc_cali_handle_t eichung;
static float volt = -1;

void akku_start(void) {
  adc_oneshot_unit_init_cfg_t u = {.unit_id = ADC_UNIT_1};
  ESP_ERROR_CHECK(adc_oneshot_new_unit(&u, &adc));
  adc_oneshot_chan_cfg_t c = {.atten = ADC_ATTEN_DB_12, .bitwidth = ADC_BITWIDTH_12};
  ESP_ERROR_CHECK(adc_oneshot_config_channel(adc, ADC_CHANNEL_0, &c));
  adc_cali_curve_fitting_config_t k = {.unit_id = ADC_UNIT_1, .atten = ADC_ATTEN_DB_12, .bitwidth = ADC_BITWIDTH_12};
  if (adc_cali_create_scheme_curve_fitting(&k, &eichung) != ESP_OK) {
    eichung = NULL;
    printf("AKKU ohne Eichwerte im Chip, Spannung nur ungefaehr\n");
  }
}

float akku_volt(void) {
  int summe = 0, n = 0;
  for (int i = 0; i < 16; i++) {
    int roh, mv;
    if (adc_oneshot_read(adc, ADC_CHANNEL_0, &roh) != ESP_OK) continue;
    if (!eichung) mv = roh * 2500 / 4095;
    else if (adc_cali_raw_to_voltage(eichung, roh, &mv) != ESP_OK) continue;
    summe += mv;
    n++;
  }
  if (!n) return volt < 0 ? 0 : volt;
  float v = summe / (float)n / 1000 * TEILER;
  volt = volt < 0 ? v : volt + (v - volt) * 0.4f;
  return volt;
}
