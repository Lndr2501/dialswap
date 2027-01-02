![Kombiinstrument eines W124 mit dem runden Display rechts neben dem Tacho](docs/bilder/kopf.jpg)

# DialSwap

**Ein runder Bordcomputer für den Mercedes W124. Er sitzt im Original-Kombi, dort, wo sonst Drehzahlmesser und Uhr sind.**

[Webseite mit laufendem Display](https://lndr2501.github.io/dialswap/) · [Read this in English](README.en.md) · [Mitmachen](CONTRIBUTING.md)

Wie ein Engine Swap, nur mit dem Instrument: Drehzahlmesser und Uhr raus, rundes Display rein. Der Rest vom Kombi bleibt original. Tacho, Kilometerzähler, Tank, Öldruck, Wasser und Kontrollleuchten arbeiten weiter wie 1987. Die alte Einheit kommt am Stück in die Schublade und passt jederzeit wieder rein.

## Wie weit es ist

Stand 2.1.2027. **Im Auto war noch nichts davon.**

| | |
|---|---|
| Software | fertig bis auf die Reifensensoren, läuft unverändert im [virtuellen Prüfstand](emulator/README.md) |
| Echte Boards | Sensorbox läuft auf einem ESP32-C3 mit zwei Temperaturfühlern, das Display fehlt noch |
| Halter zum Drucken | Erste Passprobe am ausgebauten Kombi war rund 3 % zu groß. Alle Teile sind neu gebaut, die [Passprobe V3](halter/README.md) wartet auf den Druck. **Halter bitte noch nicht drucken** |
| Einbau im Auto | offen |

Wer jetzt nachbaut, baut mit. Die [offenen Punkte](#was-noch-fehlt) stehen unten.

## Was es kann

![Vier Zifferblätter im Vergleich: Klassik, Zeiger, Balken und Ruhe](halter/bilder/zifferblaetter/auswahl.jpg)

- **Drehzahl und Gang.** Der Gang wird aus Drehzahl und Tempo gerechnet, auch beim Schaltgetriebe.
- **Uhr, innen, außen, Öl, Batterie.** Die Uhr stellt sich per GPS selbst.
- **Bedient sich allein.** Kein Knopf, kein Touch. Beim Beschleunigen kommt die Sport-Ansicht mit G-Kraft und 0 auf 100, auf der Autobahn die Reise-Ansicht mit Schnitt und Reichweite.
- **Meldet sich nur, wenn etwas ist.** Batterie schwach, Glätte, Motor noch kalt, Reifen verliert Luft.
- **Fahrtenbuch.** Schreibt von selbst mit, bleibt im Display, lässt sich als Tabelle laden.
- **Handy-Seite ohne App.** Das Display macht ein eigenes WLAN auf. Zifferblatt, Farben und Werkstatt-Termine stellst du dort ein, nur im Stand.

Alle Ansichten und wann sie kommen: [docs/funktionen.md](docs/funktionen.md)

## So hängt es zusammen

```mermaid
flowchart LR
  X4["Stecker vom alten Drehzahlmesser<br>12 V Zündung, Drehzahl"] --> BOX
  GPS["GPS<br>Tempo, Uhrzeit, Ort"] --> BOX
  T["Fühler<br>innen, außen, Öl"] --> BOX
  BOX["Sensorbox<br>ESP32-C3"] -- "ein Datenkabel" --> D["Rundes Display<br>ESP32-S3, 2,8 Zoll"]
  D -- "eigenes WLAN" --> H["Handy-Seite"]
```

Zwei kleine Rechner, damit hinter dem Kombi nur ein Kabel zum Display geht. Pins, Protokoll und Begründungen: [docs/technik.md](docs/technik.md)

## Nachbauen

![Die neue Einheit in Einzelteilen: Ring, Display, Halter, Technikbox und Deckel](halter/bilder/umbau/06_einzelteile.jpg)

| Teil | etwa |
|---|---|
| Waveshare ESP32-S3-LCD-2.8C, ohne Touch | 51 € |
| 2 × ESP32-C3 SuperMini (einer als Reserve) | 10 € |
| 2 × Temperaturfühler DS18B20, innen und außen | 10 € |
| GPS-Modul mit u-blox-Protokoll, z. B. G10A-F30 | 20 € |
| Wandler 12 V auf 5 V, Optokoppler PC817 | 5 € |
| Steckbrett und Kabel für den Tisch | 11 € |

Zusammen rund 110 €, Preise vom Dezember 2026. Dazu kommen Sicherung, Kleinteile und etwa 60 g PETG. Der Fühler fürs Öl ist noch nicht ausgesucht.

1. **Ohne Hardware anfangen:** Der [Prüfstand](emulator/README.md) führt die echte Firmware auf deinem Rechner aus, samt erfundenem W124, der fährt.
2. **Am Tisch:** Boards zusammenstecken und aufspielen, siehe [docs/technik.md](docs/technik.md#aufspielen).
3. **Drucken:** STL, STEP und eine fertige Datei für Bambu Studio liegen in [halter/](halter/README.md). Zuerst die Passprobe.
4. **Einbauen:** [docs/einbau.md](docs/einbau.md), Belegung der Stecker in [docs/stecker.md](docs/stecker.md).

## Was noch fehlt

Bei diesen Punkten hilft jede Antwort, auch ohne Programmieren:

- **Maße vom Blech.** Hast du die rechte Einheit ausgebaut? Der Halter ist aus Fotos gerechnet und braucht echte Maße. Die [Schablone](halter/druck/schablone_1zu1.pdf) macht das in zehn Minuten.
- **Gegenstück zum 3-poligen Stecker** hinter dem Drehzahlmesser. Wir suchen die Teilenummer.
- **Pegel vom Drehzahlsignal.** 5 oder 12 Volt? Dazu findet sich nur Hörensagen.
- **Andere W124.** Vierzylinder, Diesel, Automatik, spätere Baujahre: Was ist anders?
- **Reifensensoren über Bluetooth.** Die Anzeige ist fertig, der Empfang fehlt.

Schreib einfach ein [Issue](https://github.com/Lndr2501/dialswap/issues/new/choose) oder komm in die [Diskussionen](https://github.com/Lndr2501/dialswap/discussions). Deutsch und Englisch sind beide gut.

## Was wo liegt

| Ordner | Inhalt |
|---|---|
| [firmware/](firmware) | Programme für Display und Sensorbox (C, ESP-IDF 5.3, LVGL), dazu ein einfacher Tischtest |
| [emulator/](emulator/README.md) | virtueller Prüfstand mit fahrendem Auto (Rust, auf Espressifs `esp-emu`) |
| [halter/](halter/README.md) | Halter, Ring, Technikbox: STL, STEP, 3MF, Konstruktion und Blender-Modell |
| [docs/](docs) | Funktionen, Technik, Einbau, Stecker |
| [tests/](tests) | Klicktests für die Handy-Seite, Speichertest fürs Fahrtenbuch |
| [website/](website) | die Info-Webseite |

## Gut zu wissen

- **Kein Ersatz für den Tacho.** Das Tempo im Display kommt vom GPS. Der originale Tacho bleibt drin und bleibt maßgeblich.
- **Basteln am Auto auf eigene Verantwortung.** Batterie ab, Sicherung rein, vorher messen. Ob der Umbau bei der Hauptuntersuchung in Ordnung ist, klärst du mit deiner Prüfstelle.
- **Unabhängiges Hobbyprojekt.** Es gehört nicht zu Mercedes-Benz und ist nicht von dort unterstützt. Marken- und Typnamen beschreiben nur, wo es passt.

## Lizenz

Eigener Code, Modelle, Bilder und Texte stehen unter der [MIT-Lizenz](LICENSE). Fremde Teile behalten ihre: `emulator/fremd/` von Espressif (Apache 2.0), die Schriften Barlow und Jost (SIL OFL). Die Startsequenz des Displays folgt Waveshares Beispielcode. Zeichnung und 3D-Modell des Displays gibt es [bei Waveshare](https://www.waveshare.com/wiki/ESP32-S3-LCD-2.8C), im Blender-Modell steckt nur eine vereinfachte Form.
