# Stecker und Signale am Kombi

Zusammengetragen aus Schaltplänen und Foren, **elektrisch ist nichts davon an einem eigenen Auto gemessen**. Vor dem Anschließen immer nachmessen. Der W124 wurde lange gebaut, die Belegung kann bei dir abweichen.

## 3-poliger Stecker hinter dem Drehzahlmesser (X4)

| Pin | Belegung | Farbe laut Schaltplan |
|---|---|---|
| 1 | TD, das Drehzahlsignal | grün-gelb |
| 2 | frei | |
| 3 | 12 V bei Zündung an (Klemme 15) | schwarz-rot-violett |

Am ausgebauten Instrument (124 542 01 16) ist neben dem einen äußeren Stift „TD“ eingeprägt, neben dem anderen „+“, der mittlere Platz hat keinen langen Stift. Das passt zur Tabelle. Dazu drei Quellen: ein US-Schaltplan von 1987, ein [Beitrag bei PeachParts](http://www.peachparts.com/shopforum/diesel-discussion/292498-how-do-i-test-tach-w124.html) und einer im [W124-Board](https://www.w124-board.de/sonstiges-technik-f150/uhr-gegen-drehzahlmesser-tauschen-t87784/p1.html). Die beiden Beiträge kennen wir nur aus Suchauszügen.

- **Masse kommt nicht über diesen Stecker.** Nimm ein braunes Kabel.
- **Gegenstück gesucht.** Eine Teilenummer haben wir nicht gefunden. A 013 545 12 28 ist wahrscheinlich dieselbe Seite wie am Auto, nicht das Gegenstück.

## Drehzahlsignal TD

- Erzeugt vom Zündsteuergerät, geht auch an Einspritzung, Pumpenrelais und Klimaanlage. Eine Störung auf dieser Leitung kann den Motor treffen. Deshalb nur über einen Optokoppler abgreifen.
- **Pegel unklar.** In Foren steht 5 V und 12 V. Wer ein Oszilloskop hat: bitte melden.
- **Impulse:** beim Sechszylinder 3 je Umdrehung, beim Vierzylinder vermutlich 2, beim V8 4. Beleg für 3: Auf dem Drehzahlmesser 124 542 01 16 steht „12V 350HZ 6ZYL/4TA“, und 350 Hz bei 3 Impulsen sind genau 7000/min, das Skalenende.
- **Andere Abgriffe:** Diagnosedose X11 Pin 1. Am Sicherungskasten X26 Pin 6, die [Angabe](https://www.db-forum.de/threads/w124-m111-td-signal.71650/) gilt für einen M111.

## Uhr

Die Uhr hängt an einem eigenen Kabel mit dauerhaft 12 V. DialSwap braucht es nicht und holt die Zeit vom GPS. Das Kabel gut isolieren.

## Warnlampen

Unten auf demselben Blech sitzen sechs Fassungen für Warnlampen. Der gedruckte Halter hat dafür Hülsen an denselben Stellen. Offen ist, ob eine Lampe ihre Masse über das Metallblech bekommt. Das vor dem Einbau prüfen, denn Kunststoff leitet nicht.
