# Stecker und Signale am Kombi

Zusammengetragen aus Schaltplänen, Foren und dem ausgebauten Kombi eines 300E von 1987. **Elektrisch ist nichts davon gemessen**, Farben und Teilenummern sind abgelesen. Vor dem Anschließen immer nachmessen. Der W124 wurde lange gebaut, die Belegung kann bei dir abweichen.

## 3-poliger Stecker hinter dem Drehzahlmesser (X4)

| Pin | Belegung | Farbe (Schaltplan und 300E von 1987) |
|---|---|---|
| 1 | TD, das Drehzahlsignal | grün mit dünnem gelbem Streifen |
| 2 | frei | |
| 3 | 12 V bei Zündung an (Klemme 15) | schwarz mit rotem Streifen und violetten Ringen |

Am ausgebauten Instrument (124 542 01 16) ist neben dem einen äußeren Stift „TD“ eingeprägt, neben dem anderen „+“, der mittlere Platz hat keinen langen Stift. Das passt zur Tabelle. Dazu drei Quellen: ein US-Schaltplan von 1987, ein [Beitrag bei PeachParts](http://www.peachparts.com/shopforum/diesel-discussion/292498-how-do-i-test-tach-w124.html) und einer im [W124-Board](https://www.w124-board.de/sonstiges-technik-f150/uhr-gegen-drehzahlmesser-tauschen-t87784/p1.html). Die beiden Beiträge kennen wir nur aus Suchauszügen.

- **Masse kommt nicht über diesen Stecker.** Nimm ein braunes Kabel.
- **Stecker am Kabelbaum:** Teilenummer 012 545 83 28, daneben LK 33155. Er hat runde Buchsen, zwei sind bestückt, die mittlere ist leer.
- **Gegenstück sehr wahrscheinlich gefunden, Steckprobe fehlt:** Gehäuse A 012 545 82 28 (Kostal 10400331540, Herth+Buss 50290652, [Händler](https://www.autoelektrik24.de/Steckverbinder/steckverbinder-stecker-connector-3-polig-mercedes-a-012-545-82-28-a0125458228.html)), dazu zwei Rundstifte 2,5 mm (Kostal RK 2,5). Am Originalsockel liegen die äußeren Stifte 10,9 mm auseinander (aus Fotos). 012 545 83 28 ist die Seite, die schon im Auto steckt, also nicht bestellen. A 013 545 12 28 ist wahrscheinlich ebenfalls ein Gehäuse für Buchsen.

## Drehzahlsignal TD

- Erzeugt vom Zündsteuergerät, geht auch an Einspritzung, Pumpenrelais und Klimaanlage. Eine Störung auf dieser Leitung kann den Motor treffen. Deshalb nur über einen Optokoppler abgreifen.
- **Pegel unklar.** In Foren steht 5 V und 12 V. Wer ein Oszilloskop hat: bitte melden.
- **Impulse:** beim Sechszylinder 3 je Umdrehung, beim Vierzylinder vermutlich 2, beim V8 4. Beleg für 3: Auf dem Drehzahlmesser 124 542 01 16 steht „12V 350HZ 6ZYL/4TA“, und 350 Hz bei 3 Impulsen sind genau 7000/min, das Skalenende.
- **Andere Abgriffe:** Diagnosedose X11 Pin 1. Am Sicherungskasten X26 Pin 6, die [Angabe](https://www.db-forum.de/threads/w124-m111-td-signal.71650/) gilt für einen M111.

## Uhr

Die Uhr hängt an einem eigenen Kabel mit einem einzelnen Flachstecker, am Blech steht „+12V“. Darauf liegen laut Schaltplan dauerhaft 12 V. DialSwap braucht es nicht und holt die Zeit vom GPS. Das Kabel gut isolieren.

## Warnlampen

Unten auf demselben Blech sitzen sechs Fassungen für Warnlampen. Der gedruckte Halter hat dafür Hülsen an denselben Stellen. Kunststoff leitet nicht, eine Lampe mit Masse über das Blech bliebe also dunkel. Am 300E von 1987 gehen an den sichtbaren Fassungen je zwei Kabel, die Masse kommt dort also sehr wahrscheinlich über das Kabel. Vor dem Einbau trotzdem jede Lampe prüfen. Die Kabel tragen Nummern, beim Abziehen mitfotografieren.
