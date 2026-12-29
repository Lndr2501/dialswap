# Was DialSwap zeigt und wann

Zu bedienen gibt es nichts. Die Ansicht folgt der Fahrt.

## Ansichten

| Ansicht | Zeigt | Kommt, wenn | Geht, wenn |
|---|---|---|---|
| Übersicht | Drehzahl, Gang, Uhr, Temperaturen, Batterie, eine Hinweiszeile | sonst nichts los ist | |
| Sport | G-Kraft, Gang, Tempo, dazu 0–100, 80–120, Bremsweg oder höchste Kraft | über 0,24 g Gas (bei höherem Tempo weniger, mindestens 0,14 g), 0,32 g in der Kurve oder 0,35 g beim Bremsen, jeweils 0,2 bis 0,3 s lang | 3 s danach, ein Messergebnis bleibt 5 s stehen |
| Reise | Tempo groß, Schnitt, Reichweite, außen | 5 s über 95 km/h | 2 s unter 80 km/h |
| Reifen | Druck und Temperatur aller vier Räder | nach einer Reifenwarnung | nach 6 s |
| Handy verbinden | QR-Code fürs WLAN | Zündung an und Motor aus: nach 3 s, war schon ein Handy verbunden, nach 60 s | Motor läuft oder die Handy-Seite ist offen |

Der Drehzahlring bleibt auf Übersicht, Sport und Reise stehen, denn das Display ersetzt den Drehzahlmesser. Die Schwellen sind geschätzt und bisher nur mit einem erfundenen Auto geprüft.

## Zifferblätter

![Vier Zifferblätter](../halter/bilder/zifferblaetter/auswahl.jpg)

| Blatt | Zeigt | Lässt weg |
|---|---|---|
| Klassik | Ring, Gang, Uhr, innen, außen, Öl, Batterie | |
| Zeiger | Nadel wie der originale Drehzahlmesser, Gang in der Nabe, kleine Zeigeruhr, außen, Öl | innen, Batterie |
| Balken | 30 Segmente, Gang, GPS-Tempo, Uhr, innen, außen, Öl | Batterie |
| Ruhe | Uhr, Gang, außen, eine Zeile nur bei Störung oder kaltem Öl | den Rest |

Ab Werk läuft Zeiger, Weiß auf Schwarz wie der originale Tacho. Umstellen geht am Handy.

Dazu fünf Farbwelten, für Tag und Nacht getrennt wählbar. Umgeschaltet wird nach dem Sonnenstand, den das Display aus Ort und Uhrzeit rechnet.

## Warnungen

Eine Warnung steht 5 Sekunden groß im Bild. Danach bleibt eine Zeile, bis die Ursache weg ist. Rot geht vor Gelb.

- **Rot:** Reifen verliert Luft, Batterie schwach oder Spannung zu hoch, Kabel zur Sensorbox ab.
- **Gelb:** Motor noch kalt und trotzdem über 3.200/min, Glättegefahr ab 3 °C, eigene Tempogrenze überschritten, Werkstatt-Termin fällig.

Fällt ein Fühler aus, verschwindet sein Wert. Es bleibt nie eine alte Zahl stehen.

## Fahrtenbuch

- **Eine Fahrt** beginnt beim Losfahren und endet nach mehr als 10 Minuten Stand. Tanken gehört also dazu. Unter 300 m zählt nicht.
- **Speicher:** 4.096 Plätze im Display. Ist er voll, fallen die ältesten Fahrten raus.
- **Am Handy:** Summe des Monats, Orte benennen, als Tabelle laden, ausschalten, alles löschen.
- **Privat:** Die Daten bleiben im Display. Nur ein Tipp auf den Kartenlink öffnet OpenStreetMap.
- **Nicht fürs Finanzamt:** Die Kilometer kommen vom GPS, Einträge lassen sich löschen.

## Handy-Seite

![Handy-Seite hochkant und quer](bilder/handy-seite.png)

Das Display macht das WLAN „W124“ auf, das Passwort würfelt es beim ersten Start. QR-Code scannen, dann `http://192.168.4.1` öffnen. Es gibt keine App und keinen Weg ins Internet. Während der Fahrt zeigt die Seite nur Werte, Einstellungen gehen erst im Stand.
