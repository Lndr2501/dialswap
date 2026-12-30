# Technik

Läuft im [Prüfstand](../emulator/README.md). Auf einem echten ESP32-C3 läuft das Programm der Sensorbox mit zwei Temperaturfühlern (30.12.2026). Alles andere ist auf echten Boards noch nicht getestet.

## Zwei Rechner

| | Display | Sensorbox |
|---|---|---|
| Board | Waveshare ESP32-S3-LCD-2.8C, ohne Touch | ESP32-C3 SuperMini |
| Firmware | [firmware/auto-display](../firmware/auto-display) | [firmware/auto-sensor](../firmware/auto-sensor) |
| Aufgabe | rechnen, zeichnen, speichern, Handy-Seite, Lagesensor QMI8658 | GPS, Drehzahl, Temperaturen, Batterie einlesen |

Das Display hat kaum freie Pins, und so geht nur ein Kabel nach vorne.

## Pins der Sensorbox

| Anschluss | GPIO |
|---|---|
| GPS: Senden zum GPS / Empfangen vom GPS | 21 / 20 |
| Temperaturfühler, alle an einer Leitung, 4,7 kΩ nach 3,3 V | 10 |
| Zum Display (dort 44) / vom Display (dort 43) | 3 / 4 |
| Drehzahl, fallende Flanken, 3 je Umdrehung | 5, **nur über Optokoppler** |
| Batterie über Teiler 100 kΩ / 15 kΩ | 0, Schutz gegen Spannungsspitzen nötig |

Frei lassen: 2, 8 und 9, die entscheiden beim Start.

**Am Display:** Strom über die Buchse „USB“ oder den 12-poligen Stecker. Steckt etwas in der Buchse „UART“, ist die Datenleitung 43/44 gesperrt.

## Datenleitung

115200 Baud, eine Zeile je Meldung, `INHALT*PRÜFSUMME`.

| Zeile | Bedeutung |
|---|---|
| `R,drehzahl` | 25-mal je Sekunde |
| `U,volt` | Batteriespannung |
| `T,nummer,grad` | 0 innen, 1 außen, 2 Öl. `-` heißt: Fühler fehlt |
| `G,…` | je GPS-Meldung |

## Wie gerechnet wird

- **Tempo:** GPS mit 10 Hz, der Lagesensor füllt die Lücken dazwischen.
- **Gang:** aus Drehzahl und Tempo. Angenommen sind 3,86 / 2,18 / 1,38 / 1 / 0,8, Achse 3,07, Umfang 1,96 m. Für andere Getriebe einstellbar.
- **Einbaulage:** misst das Display beim ersten Start im Stand.
- **Außentemperatur:** steigt nur in Fahrt, denn im Stand misst der Fühler Motorwärme mit.
- **Geschrieben wird nur im Stand.** Beim Schreiben in den Flash steht das Bild sonst kurz still. „Zündung aus“ nimmt den Strom weg, darum wird schon 0,6 s nach dem Anhalten gesichert.

## Bauen

```bash
cd emulator
./einrichten.sh                             # einmalig
bin/labor bauen --brett bretter/auto.toml   # baut beide Programme in Docker, ESP-IDF 5.3.2
```

Die fertigen Dateien liegen danach in `emulator/bau/auto-display/build/merged.bin` und `emulator/bau/auto-sensor/build/merged.bin`.

## Aufspielen

Board per USB anstecken, dann mit [esptool](https://github.com/espressif/esptool) ab Version 5:

```bash
esptool --chip esp32s3 write-flash 0x0 emulator/bau/auto-display/build/merged.bin
esptool --chip esp32c3 write-flash 0x0 emulator/bau/auto-sensor/build/merged.bin
```

Das überschreibt auch gespeicherte Einstellungen und Fahrten. Meldet sich das Board nicht: BOOT halten, USB neu einstecken, BOOT loslassen.

Zum Ausprobieren am Tisch gibt es mit `firmware/tischtest-c3` und `firmware/tischtest-s3` zwei kleinere Programme: zwei Temperaturfühler, ein Kabel, Werte auf dem Display.
