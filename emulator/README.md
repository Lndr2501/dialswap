# Virtueller Prüfstand für ESP32-C3 und ESP32-S3

Führt die **unveränderte Firmware** (dasselbe `merged.bin`, das später aufs Board kommt) auf dem Rechner aus: C3 SuperMini, das Waveshare ESP32-S3-LCD-2.8C und das Kabel dazwischen. Es gibt zwei Aufbauten (`bretter/`):

| Brett | Firmware | Was dranhängt | Tests |
|---|---|---|---|
| `auto.toml` | `firmware/auto-sensor`, `firmware/auto-display` | ein **virtueller W124**, der fährt | `szenarien-auto/` |
| `w124.toml` (Vorgabe) | `firmware/tischtest-c3`, `firmware/tischtest-s3` | zwei DS18B20, für den ersten Test auf dem Tisch | `szenarien/` |

Steuerprogramm und Bauteile sind in Rust. Den Chip selbst rechnet Espressifs `esp-emu` 1.6.0.

## Loslegen

Braucht Linux auf x86, Docker und Rust. Den Rest holt `einrichten.sh`.

```bash
cd emulator
./einrichten.sh                        # einmalig
bin/labor bauen                        # nach jeder Code-Änderung, 7–10 s
bin/labor test szenarien/*.toml        # alle Tests gleichzeitig

bin/labor bauen --brett bretter/auto.toml
bin/labor test --brett bretter/auto.toml szenarien-auto/*.toml   # 1 bis 2 min
```

Den Speicher des Fahrtenbuchs prüft `../tests/fahrt/lauf.sh` direkt auf dem PC (9.000 Fahrten, Stromausfälle mitten im Schreiben).

Eine echte Fahrt, aufgezeichnet mit GPS und Bewegungssensor, spielt `../tests/nachfahren/lauf.sh fahrt.txt` in unter einer Sekunde durch den Rechenkern. Eine Zeile je Messung: Zeit in s, Tempo in km/h (-1 ohne Empfang), längs in m/s² (+ beim Anfahren), quer in m/s² (+ in der Rechtskurve), Rütteln in m/s². Ohne Datei läuft ein Selbsttest.

`../tests/muell/lauf.sh` wirft zufälligen Unsinn auf alle Eingänge (Kabel, GPS, Befehle vom Handy, Lagesensor) und prüft auf dem PC mit Speicherprüfung, dass nichts abstürzt und nichts Unsinniges aufs Bild oder ans Handy geht.

Rückgabewert 0 = alles bestanden, 1 = Fehler. Jeder Befehl gibt eine Zeile JSON aus.

## Webseite

`bin/labor web 127.0.0.1:8791` starten und http://127.0.0.1:8791 öffnen.

- **/** zeigt das Auto: das Display live im Kombi und in groß, daneben die Handy-Seite. Knöpfe gibt es vorne keine. Gas, Bremse und Störungen stehen unter `#pruefen`.
- **/handy/** ist die Webseite aus dem Display. `esp-emu` geht wie ein Handy in dessen WLAN, `src/web.rs` reicht sie durch. Nach einer Pause dauert die Antwort 10 bis 20 s, bis dahin steht dort „Das Display startet“.
- **/tisch/** ist der Tischtest mit den zwei Fühlern.
- **Eigenes Foto:** Das Bild vom Kombi ist gerendert. Liegt beim Bauen ein `emulator/eigenes-foto.jpg` mit 1500 × 600 Pixeln da, nimmt der Prüfstand das. Git lässt es aus.
- Neue Firmware zeigt die Seite nach `labor bauen` von selbst. Ohne Zuschauer steht die Zeit nach 10 s, nach 10 min enden die Emulatoren.
- Prüfen: `node ../tests/auto.mjs` und `node ../tests/pruefstand.mjs` klicken alles echt durch, je etwa 1 min. Nicht gleichzeitig mit anderer Last, sie messen auch das Tempo.

Die Seite hat kein Passwort. Im Netz freigeben nur, wo du allen vertraust.

## Das virtuelle Auto

`src/auto.rs` rechnet jede Millisekunde einen W124 mit 5 Gängen und legt seine Messwerte als echte Signale an die Chips. Die Firmware erfährt die Wahrheit nie, Tests vergleichen beides.

| Fühler | Wie er im Prüfstand ankommt |
|---|---|
| GPS | wie ein u-blox M10 am UART: startet mit NMEA und 38400 Baud, versteht UBX-CFG-VALSET, meldet dann 10-mal je Sekunde, hängt etwas nach und rauscht |
| Drehzahl | drei Impulse je Umdrehung an GPIO 5 |
| Batterie | Spannung am ADC hinter dem Teiler 100k/15k, bricht beim Anlassen ein |
| Öl, innen, außen | drei DS18B20 am 1-Wire. Start wie nach kurzem Parken im Winter: Öl 64 °C, innen 14 °C, außen 5 °C. Öl und Innenraum werden langsam warm, der Außenfühler heizt sich im Stand etwas auf |
| Beschleunigung | QMI8658 am I2C, 18° geneigt, mit Schwerkraft, Hang, Rauschen und Motorvibration |
| Reifen | **Ersatz:** Textzeilen über USB, denn Bluetooth fehlt in der Firmware noch |

Erfunden sind Fahrverhalten, Rauschen und Strecke. Die Probefahrt dauert 136 s und beginnt dann von vorn.

Zusätzliche Schritte: `auto = "gas=1"` (auch `bremse`, `probefahrt`, `runde=SEKUNDE`, `reifen`, `glatt`, `kalt`, `volt`, `nacht`, `gps`, `gps_neu=1` (Modul startet neu und überhört einen Befehl), `oelwechsel`, `motor`, `parken=SEKUNDEN`: stellt nur die GPS-Uhr vor), `handy = "seite kompass"` (Textbefehl ans Display, Liste in `firmware/auto-display/main/einst.c`), `hole = "/w"` mit `enthaelt` (Anfrage übers WLAN, mit `schicke` ein POST), `stimmt = "v"` mit `toleranz` (Display gegen Wahrheit), `pruefe = "display.werte"`, `film = "x.mkv"` mit `ms` (alle 40 ms Autozeit ein Bild). Video daraus: `python3 ../tools/film_emulator.py x.mkv ziel.mp4 ORDNER-MIT-BARLOW-TTF`.

## Von Hand

Die Chips stehen zwischen den Befehlen still. Es vergeht nur Zeit, wenn du `laufe` oder `warte` aufrufst.

```bash
bin/labor start
bin/labor warte display ZEIGT 5000            # laufen, bis der Text kommt (höchstens 5000 ms)
bin/labor setze sensor.t1 temperatur=-3.5
bin/labor laufe 4000
bin/labor bild /tmp/display.png               # was man auf dem Display sieht
bin/labor log sensor 20
bin/labor status
bin/labor stopp
```

Alle Befehle: `bin/labor` ohne Angaben.

| Bauteil | Eingaben |
|---|---|
| `sensor.t1`, `sensor.t2` | `temperatur=-55..125`, `abziehen`, `stecken`, `kurzschluss` |
| `sensor.board` | `boot:druecken`, `boot:loslassen` |
| `display.board` | `akku=3.7`, `kippen:10,5` (Grad), `ax=`/`ay=`/`az=` (g), `gx=`/`gy=`/`gz=` (°/s), `innentemperatur=`, `uhr:2026-12-25T18:00:00` |
| Kabel | `labor leitung trennen` oder `verbinden` |

## Tests schreiben

Vorlagen liegen in `szenarien/`. Schritte: `laufe`, `warte_auf`, `nicht`, `setze`, `pruefe`, `bild`, `neustart`, `tippe`, `sende`, `leitung`, `log`, `status`.
- `bild` mit `sichtbar = true` verlangt, dass Panel, Reset, Licht und Bilddaten stimmen. `vergleiche = "soll.png"` vergleicht Pixel für Pixel.
- Ein Absturz, ein Neustart von selbst oder eine falsche Baudrate lässt den Test durchfallen, auch wenn alle Schritte liefen. Absicht? Dann `warnungen_erlaubt = true`.
- Abstürze nennen die Codezeile, z. B. `Ort: main/main.c:112`.

## Regeln für die Firmware

- **Display-Konsole über USB:** `CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG=y`. An GPIO 43/44 hängt der C3.
- **Kabel über UART0 oder UART1.** UART2 kennt der Emulator nicht.
- **`bounce_buffer_size_px` auf 0** lassen, sonst bleibt das Bild im Prüfstand schwarz (mit Hinweis).
- **Display mit Bluetooth:** Nach `labor bild` kann die Bluetooth-Nachbildung hängen. Bluetooth und Bild getrennt testen.

## Was er nicht beweist

- **Zeitverhalten:** Der Emulator ist nicht taktgenau. Bildrate und Rechenlast am Board messen.
- **Elektrik:** Pegel, Wackelkontakte, Pull-up, Strom, Störungen.
- **Funk:** WLAN und Bluetooth sind nur nachgebildet.
- **Panel:** Farben, Helligkeit, Lesbarkeit in der Sonne, Bildfehler durch zu langsames PSRAM.
- **BOOT-Taste beim Einschalten:** führt hier nicht in den Lademodus.

Darum: Ein grüner Test ersetzt nicht den ersten Lauf auf dem echten Board.

## Innenleben

- `src/`: Steuerprogramm `labor`. Es hält die Uhr beider Chips und lässt sie in 1-ms-Schritten gemeinsam laufen, während eines Fühler-Gesprächs in 1-µs-Schritten.
- `src/ds18b20.rs`, `src/einwire.rs`: Fühler und Leitung. Der RMT-Empfänger des Emulators sieht den eigenen Chip nicht, sobald ein Bauteil die Leitung getrieben hat, darum spiegelt der Bus Startpulse und Resets zurück.
- `src/bild.rs`: liest das Bild aus dem Speicher, dem DMA-Verweis nach. Einmal geprüft, reicht danach eine einzige GDB-Anfrage je Bild (rund 20 ms statt 120).
- `teile/`: die Boards als `.wasm`. Beim Display hängt das Chip-Select des Panels am Portbaustein. Der Emulator braucht dafür einen Chip-Pin, `labor` nimmt den freien GPIO 16 und setzt ihn beim SPI-Start.
- `fremd/`: Schnittstelle zu `esp-emu`, unverändert von Espressif (Lizenz liegt bei).
- `bau/`: je Firmware-Ordner ein eigener Bau.
- `bretter/`: welche Chips, welche Pins, welches Kabel. Andere Firmware: `--firmware sensor=PFAD`.
- **Wiederholbar:** Gleicher Test, gleiche Ausgabe und gleiches Bild. Nur die Ankunftszeit im Protokoll schwankt um wenige ms.
- Meldet er „1-Wire-Antwort(en) kamen zu spät“, den Lauf mit `--fein` wiederholen.
