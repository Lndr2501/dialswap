#!/usr/bin/env bash
# Eigene Aufzeichnung: lauf.sh AUFZEICHNUNG.txt [VERZUG ABSTAND RAUSCHEN]. Ohne Datei läuft der Selbsttest.
set -euo pipefail
o=$(pwd); cd "$(dirname "$0")"; t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
cc -O2 -Wall -Wno-unused-result -fsanitize=address,undefined -D_GNU_SOURCE -I../fahrt -I../../firmware/auto-display/main nachfahren.c -lm -o "$t/n"
if [ $# -gt 0 ]; then cd "$o"; "$t/n" "$1" "${2:-0}" "${3:-0.1}" "${4:-0}"; exit; fi
# strecke QUER: 15 s Stand, mit 1 m/s² bis 40 km/h, ab Sekunde 40 für 2 s eine Kurve
strecke() { awk -v q="$1" 'BEGIN{for(i=0;i<600;i++){t=i/10;a=(t>=15&&v<40)?1:0;v+=a*.36;print t,v,a,(t>=40&&t<42)?q:0,0.3}}'; }
sport() { "$t/n" "$t/r" 0 0.1 0.6 | grep -c "SEITE sport" || true; }
strecke 1.5 > "$t/r"
[ "$(sport)" = 0 ] || { echo "Normale Fahrt zeigt Sport"; exit 1; }
for b in 1 2 3 4 5; do  # Empfang kommt beim Anfahren wieder
  [ "$(LUECKE=0,$((15 + b)) sport)" = 0 ] || { echo "Empfang nach $b s Fahrt zeigt Sport"; exit 1; }
done
strecke 4.5 > "$t/r"
[ "$(sport)" = 1 ] || { echo "Schnelle Kurve zeigt kein Sport"; exit 1; }
cc -g -Wall -Wno-unused-result -Wno-format-truncation -fsanitize=address,undefined -D_GNU_SOURCE -I../fahrt -I../../firmware/auto-display/main stoerungen.c -lm -o "$t/s"
"$t/s" | grep -E "^(ok|SCHLECHT|  FEHLER)"
echo "nachfahren ok"
