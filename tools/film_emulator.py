#!/usr/bin/env python3
"""Macht aus einem Mitschnitt des Prüfstands (Schritt `film`: .mkv und .jsonl)
ein Video: das Kombi mit dem Display darin, darunter das Display in groß.
Aufruf: python3 tools/film_emulator.py MITSCHNITT.mkv ZIEL.mp4 SCHRIFT_ORDNER"""
import json, subprocess, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont

ein, aus, schrift = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
W, H = 1500, 1160
HG, INK, DIM = (22, 23, 24), (240, 240, 236), (169, 173, 176)
# Sekunde der Probefahrt, was gerade passiert
TEXT = [(-9, "Zündung an"), (.5, "Motor läuft, Auto steht"), (6, "Losfahren"), (22, "Bremsen bis zum Stand"), (31, "Vollgas, 0 auf 100"), (43, "Weiter auf 130"),
        (51, "Autobahn"), (67, "Runter von der Autobahn"), (75.5, "Schnelle Kurve"), (83, "Landstraße"), (84, "Reifen verliert Luft"), (98, "Vollbremsung"), (103, "Auto steht"),
        (109, "Es wird dunkel"), (112, "Losfahren bei Nacht"), (119, "Draußen wird es glatt"), (126, "Anhalten")]
f = lambda n, g: ImageFont.truetype(str(next(schrift.rglob(f"Barlow-{n}.ttf"))), g)
gross, klein = f("SemiBold", 54), f("Medium", 32)

def rund(d):
    y, x = np.mgrid[:d, :d] - (d - 1) / 2
    return Image.fromarray((np.clip(d / 2 - np.hypot(x, y) + .5, 0, 1) * 255).astype("uint8"))

emu = Path(__file__).parent.parent / "emulator"
foto = Image.open(emu / "eigenes-foto.jpg" if (emu / "eigenes-foto.jpg").exists() else emu / "src/kombi.jpg").convert("RGB").resize((1500, 600))
ImageDraw.Draw(foto).ellipse((1191 - 172, 285 - 184, 1191 + 172, 285 + 184), fill=(11, 10, 9))
grund = Image.new("RGB", (W, H), HG)
grund.paste(foto, (0, 0))
D1, D2 = (310, 331), 500
m1, m2 = rund(480).resize(D1), rund(D2)
neben = [json.loads(z) for z in open(ein.with_suffix(".jsonl"))]
lies = subprocess.Popen(["ffmpeg", "-v", "error", "-i", ein, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], stdout=subprocess.PIPE)
schreib = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", "25", "-i", "-", "-c:v", "libx264", "-crf", "21",
                            "-preset", "veryfast", "-pix_fmt", "yuv420p", "-movflags", "+faststart", aus], stdin=subprocess.PIPE)
licht = 100.0
for n in neben:
    roh = lies.stdout.read(480 * 480 * 3)
    if len(roh) < 480 * 480 * 3:
        break
    licht += (n["licht"] - licht) * .1
    # Wie auf der Webseite: Dimmen nur angedeutet, das Foto ist bei Tag gemacht.
    hell = .45 + .55 * licht / 100
    b = Image.frombytes("RGB", (480, 480), roh).point([int(i * hell) for i in range(256)] * 3)
    a, s = n["auto"], grund.copy()
    s.paste(b.resize(D1, Image.BILINEAR), (1036, 119), m1)
    s.paste(b.resize((D2, D2), Image.BICUBIC), (90, 630), m2)
    d = ImageDraw.Draw(s)
    # Erst wenn der Motor läuft, zählt die Runde.
    r = a["runde"] if a["runde"] > 0 else -1
    d.text((680, 770), [t for ab, t in TEXT if r >= ab][-1], INK, gross)
    d.text((680, 860), f"Im Auto wirklich: {a['v']:.0f} km/h, {round(a['rpm'], -1):,.0f} 1/min".replace(',', '.').replace('h.', 'h,') + (f", {a['gang']}. Gang" if a["gang"] else ""), DIM, klein)
    d.text((680, 905), "Bild aus dem Speicher des virtuellen Display-ESP", DIM, klein)
    schreib.stdin.write(s.tobytes())
schreib.stdin.close()
sys.exit(schreib.wait())
