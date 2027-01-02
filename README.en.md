![W124 instrument cluster with the round display to the right of the speedometer](docs/bilder/kopf.jpg)

# DialSwap

**A round trip computer for the Mercedes W124. It sits in the original cluster, where the rev counter and clock used to be.**

[Website with the display running](https://lndr2501.github.io/dialswap/) (German) · [Deutsch](README.md) · [Contributing](CONTRIBUTING.md#in-english)

Like an engine swap, just for the instrument: the rev counter and clock come out, a round display goes in. The rest of the cluster stays original. Speedometer, odometer, fuel, oil pressure, coolant and warning lamps keep working as they did in 1987. The old unit goes into a drawer in one piece and fits back at any time.

## Where it stands

As of 2 January 2027. **None of this has been in a car yet.**

| | |
|---|---|
| Software | done except for the tyre sensors, runs unmodified on the [virtual test bench](emulator/README.md) |
| Real boards | sensor box runs on an ESP32-C3 with two temperature sensors, the display has not arrived yet |
| Printed bracket | the first test plate was about 3 % too large on a removed cluster. All parts have been rebuilt, [test plate V3](halter/README.md) is waiting to be printed. **Please do not print the bracket yet** |
| In the car | open |

## What it does

![The four dials: Klassik, Zeiger, Balken and Ruhe](halter/bilder/zifferblaetter/auswahl.jpg)

- **Revs and gear.** The gear is worked out from revs and speed, so it also works with a manual gearbox.
- **Clock, inside, outside, oil, battery.** GPS sets the clock.
- **Runs itself.** No buttons, no touch. Accelerate and you get g-force and 0 to 100 km/h. On the motorway you get average speed and range.
- **Speaks up only when something is wrong.** Low battery, ice, cold engine, a tyre losing air.
- **Trip log.** Writes itself, stays in the display, downloads as a table.
- **Phone page without an app.** The display opens its own Wi-Fi. Dial, colours and service dates are set there, only while parked.

## How it fits together

A small sensor box (ESP32-C3) behind the cluster collects revs, GPS, temperatures and voltage and sends them over one serial cable to the round display (Waveshare ESP32-S3-LCD-2.8C). Power and the rev signal come from the 3-pin plug of the old rev counter. Parts cost about €110 plus roughly 60 g of PETG.

The code comments and the detailed docs are in German. Ask in English and you will get an English answer.

- Pins, protocol, flashing: [docs/technik.md](docs/technik.md)
- Views and when they appear: [docs/funktionen.md](docs/funktionen.md)
- Installation: [docs/einbau.md](docs/einbau.md), connectors: [docs/stecker.md](docs/stecker.md)
- 3D parts (STL, STEP, 3MF, Blender): [halter/](halter/README.md)
- Run the real firmware without hardware: [emulator/](emulator/README.md)

## Help wanted

- **Measurements of the metal plate** behind the rev counter. The bracket was computed from photos.
- **The part number of the mating connector** for the 3-pin plug.
- **The level of the rev signal (TD)**: 5 or 12 volts?
- **Other W124s**: four-cylinder, diesel, automatic, later years. What differs?
- **Bluetooth tyre sensors**: the display side is done, the receiver is missing.

Open an [issue](https://github.com/Lndr2501/dialswap/issues/new/choose) or start a [discussion](https://github.com/Lndr2501/dialswap/discussions).

## Good to know

The speed shown comes from GPS and does not replace the original speedometer. You work on your car at your own risk. This is an independent hobby project, not affiliated with or endorsed by Mercedes-Benz.

[MIT licence](LICENSE) for everything made here. `emulator/fremd/` is by Espressif (Apache 2.0), the fonts Barlow and Jost are SIL OFL.
