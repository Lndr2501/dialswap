# Mitmachen

Du musst nicht programmieren können. Ein Foto von der Rückseite deines Kombis hilft gerade mehr als hundert Zeilen Code.

## Du hast einen W124

1. Schau in die [offenen Punkte](README.md#was-noch-fehlt).
2. Schreib ein [Issue](https://github.com/Lndr2501/dialswap/issues/new/choose) mit Baujahr, Motor und dem, was du gesehen oder gemessen hast.
3. Schreib dazu, wie sicher du bist: selbst gemessen, abgelesen oder gehört.

Bitte schneide Kennzeichen, Fahrgestellnummer und Kilometerstand aus Fotos raus, wenn du sie nicht zeigen willst. Alles hier ist öffentlich.

## Du programmierst

1. Prüfstand einrichten: [emulator/README.md](emulator/README.md). Du brauchst Linux (x86_64), Docker und Rust, aber keine Hardware.
2. Ändern, dann alles laufen lassen:

   ```bash
   cd emulator
   bin/labor bauen --brett bretter/auto.toml
   bin/labor test --brett bretter/auto.toml szenarien-auto/*.toml
   ../tests/fahrt/lauf.sh
   ../tests/nachfahren/lauf.sh
   ../tests/muell/lauf.sh
   ```

3. Neues Verhalten bekommt ein eigenes Szenario in `emulator/szenarien-auto/`. Schau dir die Bilder an, die dabei entstehen.
4. Pull Request aufmachen. Die gleichen Tests laufen dort noch einmal.

**Zwei Regeln, die nicht verhandelbar sind:** Der Fahrer bedient nichts während der Fahrt. Und alles muss auch ohne Handy gehen.

Namen und Kommentare im Code sind deutsch. Englische Beiträge sind trotzdem willkommen.

## Du konstruierst oder druckst

Alle Maße stehen oben in [halter/halter.py](halter/halter.py). Trag deine ein, lass es laufen und schick die Änderung zusammen mit einem Foto vom gedruckten Teil.

## In English

You do not need to write code. Measurements and photos of the back of your cluster help most right now. Open an [issue](https://github.com/Lndr2501/dialswap/issues/new/choose) with year, engine and what you saw or measured, and say how sure you are. For code, set up the [test bench](emulator/README.md), run the scenarios above, add one for new behaviour and open a pull request. Two rules are fixed: the driver never operates anything while driving, and everything must work without a phone.
