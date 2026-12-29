#!/usr/bin/env bash
# Erzeugt die Schriften fürs Display aus Barlow (Google Fonts, Lizenz OFL.txt).
# Aufruf: ./erzeugen.sh ORDNER-MIT-BARLOW-TTF
set -euo pipefail
Q=$1
ALLES="0x20-0x7E,0xA0-0xFF,0x2013,0x2014,0x2018,0x2019,0x201C,0x201E,0x2026,0x20AC,0x2212"
KURZ="0x20-0x7E,0xB0,0xC4,0xD6,0xDC,0xDF,0xE4,0xF6,0xFC,0x2013,0x2212"
mache() { npx --yes lv_font_conv@1.5.3 --bpp 4 --size "$2" --font "$Q/Barlow-$1.ttf" $3 --format lvgl --no-compress --no-prefilter --lv-include lvgl.h --lv-font-name "s$2" -o "s$2.c"; }
mache Bold 190 "--symbols 0123456789N–" & mache Bold 120 "--symbols 0123456789:,.–-+W" &
mache Bold 88 "-r $KURZ" & mache Bold 72 "-r $ALLES" & wait
mache Bold 60 "-r $KURZ" & mache SemiBold 50 "-r $ALLES" & mache SemiBold 42 "-r $ALLES" & mache SemiBold 36 "-r $ALLES" & wait
mache Medium 32 "-r $ALLES" & mache Medium 28 "-r $ALLES" & mache Medium 24 "-r $ALLES" & wait
