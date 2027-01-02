# Halter fürs Display (statt Drehzahlmesser und Uhr)

Stand 2.1.2027. **Bitte nur die Passprobe V3 drucken, Halter und Ring noch nicht.** Am ausgebauten Kombi (300E, Einheit 124 542 01 16) war die erste Passprobe zu groß. Danach wurden Löcher, Blechkante, Nasen und Tiefe aus Fotos mit Zollstock neu bestimmt und alle Teile neu gebaut. Mit dem Messschieber ist noch nichts bestätigt.

**Passprobe V3** (54 min, 19 g, drei Teile):

1. **Platte:** von hinten ins leere Gehäuse legen, „V3“ muss lesbar sein. Sitzen die Nasen oben und unten, treffen alle Löcher? In welche der sechs Hülsen passt die Lampenfassung (innen 9,4 / 9,8 / 10,2 / 10,6 / 10,2 / 9,8 mm)?
2. **Treppe:** hochkant aufs Originalblech neben das Zifferblatt stellen. Die Stufe, die mit dem Blatt fluchtet, ist `H` (1 = 25,6 mm, dann je 0,5 mehr).
3. **Keil:** ins Loch vom Uhrknopf und in ein Lampenloch am Originalblech stecken, jeweils die Zahl am Rand ablesen. Das Lampenloch gibt die Hülsenweite auch dann, wenn keine Lampenfassung zur Hand ist (erwartet etwa 10).

## Dateien

| Was | Wo |
|---|---|
| Blender-Modell mit Einbau-Ablauf | [blender/W124-Halter.blend](blender/W124-Halter.blend) |
| **Bilderstrecke vom Umbau (16 Bilder)** | [bilder/umbau/](bilder/umbau/), Modell dazu [blender/W124-Umbau.blend](blender/W124-Umbau.blend) |
| **Animierter Film vom ganzen Umbau** (1:18, ohne Ton) | auf der [Webseite](https://lndr2501.github.io/dialswap/#einbau), in Full HD bei den [Veröffentlichungen](https://github.com/Lndr2501/dialswap/releases) |
| Zum Drucken (PETG) | [druck/](druck/): `halter` 28 g, `ring` 4 g schwarz, `stopfen` 0,5 g schwarz, `passprobe`, `treppe` und `keil` zusammen 19 g, dazu als Vorschlag `technikbox` 9 g und `technikdeckel` 5 g |
| Alles in einer Datei für Bambu Studio | [druck/W124-Halter_P2S_eSUN-PETG.3mf](druck/W124-Halter_P2S_eSUN-PETG.3mf): alle acht Teile auf vier Platten, P2S 0,4 mm und eSUN PETG schwarz eingestellt ([Bild](bilder/bambu_studio.png)) |
| **Nur die Passprobe V3 für Bambu Studio** | [druck/W124-Passprobe-V3_P2S_eSUN-PETG.3mf](druck/W124-Passprobe-V3_P2S_eSUN-PETG.3mf) |
| Papierschablone 1:1 (neuer Maßstab) | [druck/schablone_1zu1.pdf](druck/schablone_1zu1.pdf) |
| Konstruktion, alle Maße oben | [halter.py](halter.py) |

## Woher die Maße kommen

- **Fotos:** acht Bilder von drei baugleichen Einheiten (124 542 00/01/06 16, eine mit Stempel 5.87) mit Kameramodell ausgeglichen: `blender/masse_aus_fotos.py`. Restfehler der Lochlagen etwa ±0,5 mm untereinander.
- **Maßstab:** zuerst an der Öffnung festgemacht, das war zu groß. Seit 2.1.2027 aus dem Zollstock auf den Fotos des Originalblechs: Lampenabstand 20,0 mm, Reihe Loch 1 bis 6 100,0 ±0,5 mm.
- **Blender-Modell, Bilder und Film** zeigen noch die erste Fassung. Die Prüfung auf Anstoßen lief für die neue Fassung getrennt, gegen ein nachgebautes Gehäuse.
- **Gegenproben (erste Fassung):** Die Lampenfenster auf dem Foto eines eingebauten Kombis liegen auf etwa 1 mm gleich, die Stützen des Zifferblatts treffen von vorne die Nieten von hinten auf 1 mm.
- **Display:** Zeichnung und STEP von [Waveshare](https://www.waveshare.com/wiki/ESP32-S3-LCD-2.8C). Beide liegen nicht im Repo. Im Blender-Modell steckt eine vereinfachte eigene Form.
- **Geraten:** Loch vom Uhrknopf (9 mm). **Nachempfunden:** ganzes Kombi-Gehäuse, weißer Träger, Uhrwerk. Die Prüfung „stößt nirgends an“ gilt deshalb nur gegen dieses nachgebaute Gehäuse.

## Technikbox (Vorschlag, noch nicht entschieden)

- **Was:** Box 52 × 50 × 14 mm hinten auf dem Halter, zwei Schrauben M2×6 an (0; 29,5) und (0; −27,5). Drin: ESP32-C3, Optokoppler, Klemmen. USB-C bleibt von der Seite erreichbar. Das Kabel zum Display geht durch einen Durchbruch direkt nach vorne, also zuerst das Display anstecken, dann die Box aufschrauben.
- **Geprüft (nur am Rechner):** stößt nicht an Halter, Originalschrauben und Display-Schrauben, Gegenprobe schlägt an.
- **Offen:** Sie steht samt Platte 15,2 mm nach hinten, das Original mit Steckern weiter (aus Fotos). Empfohlen höchstens 20 mm. Der ESP32-C3 passt nur mit gekürzten Stiften. **Platz im Auto prüfen.** Passt es nicht, bleibt die Box weg, der Halter geht auch ohne.
- **Angenommen:** Größe von Optokoppler-Modul und Wandler. Deckel klemmt nur, Halt nicht erprobt.
- **Stromweg:** 3-poliger Stecker X4 vom alten Drehzahlmesser (12 V Zündung und Drehzahl) → Sicherung → Wandler → 5 V in die Box → über den 12-poligen Stecker ins Display. Masse kommt **nicht** über X4, sondern von einem braunen Kabel. Belegung stammt aus einer Quelle, vor dem Anschließen messen. Ein Gegenstück zu X4 ist noch nicht gefunden.
- **Kabelfarben in den Bildern sind Zeichenfarben.** Im Auto laut Schaltplan: 12 V schwarz-rot-violett, Drehzahl grün-gelb, Masse braun.
- **Armaturenbrett, Lenkrad und Kabelwege** in den Bildern sind nach Augenmaß gebaut, nicht vermessen.

## Nach dem Ausbau messen

1. Schablone auflegen, Abweichung der Löcher G1–G3 und K1–K2 notieren.
2. Blech bis Vorderseite Zifferblatt (`H`).
3. Durchmesser der Öffnung und Loch vom Uhrknopf.
4. Werte in `halter.py`, Block MASSE, eintragen.

## Druck

- PETG, 0,2 mm, 4 Wände, 40 % Füllung, Halter mit der glatten Seite aufs Bett, **ohne Stützen**. Größe 131 × 119 × 27 mm.
- **3MF für Bambu Lab P2S + eSUN PETG schwarz** (29.12.2026, gebaut mit [bau_3mf.py](bau_3mf.py) und Bambu Studio 02.09.02.65):
  - Platten: 1 Passprobe V3 (54 min, 19 g, zuerst drucken), 2 Halter + Stopfen (1:22 h, 28 g), 3 Ring (16 min, 4 g), 4 Technikbox (38 min, 14 g, nur wenn Platz ist).
  - Düse 260 °C, Bett 80 °C (Textured PEI), Fluss 0,98, höchstens 15 mm³/s, Lüfter 40–70 %, 80 mm/s außen, 140 mm/s innen, Gyroid.
  - Herkunft: Für den P2S gibt es in Bambu Studio kein eSUN-PETG-Profil. Grundlage ist `Generic PETG @BBL P2S`, Temperaturen aus eSUNs Datenblatt V2.0 (Juli 2025, dort Testdruck auf P1S mit 260/80), Fluss und Kühlung aus eSUNs Profil für andere Bambu-Drucker (Zweitquelle 3dhaber.com). Tempo selbst gewählt, unter eSUNs 150 mm/s.
  - Geprüft: im echten Programm geöffnet, alle Platten ohne Warnung gesliced. Erste Passprobe am 31.12.2026 gedruckt, am 2.1.2027 am Kombi zu groß. V3 noch nicht gedruckt. Halter und Ring noch nicht gedruckt. Filament vorher über 8 h bei 60 °C trocknen.
- Schrauben: 4× M2×6 (Display, von hinten), 3× M2×8 Senkkopf (Ring, schneiden sich selbst ins PETG), dazu die Originalschrauben.
- PETG wird ab etwa 75–80 °C weich. Verzieht sich der Halter im Sommer: gleiche Datei in ASA.
- Die Warnlampen stecken in PETG-Hülsen statt in Blech. Sie dürfen nicht dauernd brennen. Masse übers Blech brauchen sie sehr wahrscheinlich nicht: An den sichtbaren Fassungen eines 300E von 1987 gehen je zwei Kabel. Vor dem Einbau trotzdem jede Lampe prüfen.

## Neu bauen

Braucht build123d, scipy, Pillow, Blender 4 und das STEP-Modell des Displays von Waveshare (hier `DISPLAY.stp`).

1. Teile und Schablone: `python halter.py`, dann `python schablone.py`
2. Prüfen, ob nichts anstößt (etwa 85 s): `python blender/umgebung.py DISPLAY.stp`
3. Texturen, im Ordner `blender`: `python texturen.py schrift/Jost.ttf`
4. Einbau-Modell, im Ordner `blender`: `blender -b --factory-startup -P szene.py -- bilder film`
5. Bilderstrecke: `python blender/umbau_teile.py DISPLAY.stp`, dann `blender -b W124-Halter.blend -P umbau.py` (Vorschau mit `-- probe`, einzelne Bilder mit `-- 08 13`), Beschriftung mit `python3 blender/beschriften.py umbau bilder/umbau`

Der Film entsteht aus sieben Szenen: `blender -b W124-Halter.blend -P umbau_film.py -- a hd s12` (a bis g), geschnitten mit `python3 blender/umbau_schnitt.py filmbilder umbau.mp4`. Das Bild auf dem Display kommt aus dem [Prüfstand](../emulator/README.md): einzelne Bilder nach `blender/anzeige/a0001.jpg` und so weiter, das Tempo je Bild als Liste in `blender/anzeige/v.json`.

Schrift Jost: SIL OFL.
