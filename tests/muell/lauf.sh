#!/usr/bin/env bash
# Unsinn auf allen Eingängen, auf dem PC mit Speicherprüfung. lauf.sh [ANZAHL SAAT] [RUNDEN]
set -euo pipefail
cd "$(dirname "$0")"; t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
D=../../firmware/auto-display/main
for h in driver/uart driver/i2c_master driver/gpio esp_timer freertos/FreeRTOS freertos/semphr freertos/task esp_heap_caps esp_lcd_panel_rgb esp_lcd_panel_ops lvgl \
  nvs nvs_flash bootloader_random esp_random esp_event esp_http_server esp_mac esp_netif esp_wifi; do mkdir -p "$t/i/$(dirname $h)"; echo '#include "esp.h"' > "$t/i/$h.h"; done
F="-g -O1 -fsanitize=address,undefined -fno-sanitize-recover=undefined -fsanitize=float-cast-overflow -D_GNU_SOURCE -DESP_OK=0 -w -I. -I$t/i -I../fahrt -I$D"
sed 's/^static esp_err_t \(werte\|fahrten\|tabelle\|befehl\)(/esp_err_t probe_\1(/; s/\.handler = \(werte\|fahrten\|tabelle\|befehl\)}/.handler = probe_\1}/' $D/handy.c > "$t/handy.c"
for q in $D/denke.c $D/fahrt.c $D/einst.c $D/seiten.c "$t/handy.c" display.c; do cc $F -I$D -c "$q" -o "$t/$(basename "$q" .c).o" & done; wait
cc $F "$t"/{denke,fahrt,einst,seiten,handy,display}.o -lm -o "$t/display"
cc $F -I../../firmware/auto-sensor/main box.c -lm -o "$t/box"
export UBSAN_OPTIONS=print_stacktrace=1
schlecht=0
for s in $(seq 1 "${1:-12}"); do
  ( "$t/display" "$s" "${2:-20000}" "$t/j$s" > "$t/d$s" 2>&1 || { echo "SCHLECHT Display, Saat $s"; grep -E "UNSINN|ERROR|runtime error|^    #[0-6]" "$t/d$s" | head -9; }
    "$t/box" "$s" > "$t/b$s" 2>&1 || { echo "SCHLECHT Box, Saat $s"; tail -12 "$t/b$s"; } ) > "$t/e$s" &
  [ $((s % 6)) = 0 ] && wait
done; wait
for s in $(seq 1 "${1:-12}"); do [ -s "$t/e$s" ] && { cat "$t/e$s"; schlecht=1; }; done
python3 -I - "$t"/j* <<'P' || schlecht=1
import json, sys
n = 0
def nein(x): raise ValueError(x)
for d in sys.argv[1:]:
    for z in open(d, "rb"):
        if len(z) < 3: continue
        try: json.loads(z.decode("utf-8", "replace"), parse_constant=nein)
        except Exception as e: print("SCHLECHT JSON fürs Handy:", e, z[:0] or z[max(0, getattr(e, "start", getattr(e, "pos", 0)) - 60):][:120]); sys.exit(1)
        n += 1
print(n, "Antworten fürs Handy gültig")
P
[ $schlecht = 0 ] && echo "muell ok"
exit $schlecht
