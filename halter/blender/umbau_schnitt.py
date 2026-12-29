"""Schneidet die Szenen aus filmbilder/ zusammen: Titel, Untertitel, weiche Übergänge. Aufruf: python3 umbau_schnitt.py BILDORDNER AUSGABE.mp4"""
import sys, glob, subprocess
from PIL import Image, ImageDraw, ImageFont
T = '/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf'; ft = lambda n: ImageFont.truetype(T, n); B, H, FPS, UE = 1920, 1080, 25, 12
# je Szene: Bildzahl, dann (Sekunde, Text)
SZ = [("a", 225, [(2.4, "1. Lenkrad ist nur ausgeblendet"), (4.6, "2. Kombi aus dem Armaturenbrett ziehen")]),
      ("b", 250, [(0, "3. Alle Kabel hinten abstecken"), (3.3, "4. Fünf Schrauben raus"), (5.3, "5. Drehzahlmesser mit Uhr am Stück raus")]),
      ("c", 337, [(0, "6. Display an den gedruckten Halter"), (2.8, "7. Schwarzer Ring drauf"), (5.0, "8. Kabel ins Display stecken"), (6.5, "9. ESP32 und Klemmen in die Technikbox"), (10.1, "10. Box auf den Halter, Deckel drauf")]),
      ("d", 212, [(0, "11. Neue Einheit rein, alte Schrauben wieder rein"), (3.7, "12. Alles wieder anstecken")]),
      ("e", 312, [(0, "Strom: 12 Volt aus dem alten Stecker"), (2.4, "Der Wandler macht daraus 5 Volt"), (4.3, "Display geht an"), (6.9, "Drehzahl, GPS und Temperatur gehen in den ESP32"), (9.4, "Der ESP32 schickt alles ans Display")]),
      ("f", 187, [(0, "Hier sitzt alles im Auto")]),
      ("g", 400, [(0, "13. Kombi wieder rein"), (2.7, "Fertig"), (4.8, "Anzeige: echte Software, Fahrt erfunden")])]
o = sys.argv[1]; lauf = []
for s, n, tx in SZ:
    l = sorted(glob.glob(f"{o}/{s}_*.jpg")); assert len(l) == n, (s, len(l), n); lauf.append((l, tx))
def laden(i, n): return Image.open(lauf[i][0][n]).convert("RGB")
def feld(im, text, a, y=H - 118, gr=50):
    if a <= 0: return im
    e = Image.new("RGBA", im.size, (0, 0, 0, 0)); d = ImageDraw.Draw(e); w = d.textlength(text, font=ft(gr)); d.rounded_rectangle((B / 2 - w / 2 - 36, y - 46, B / 2 + w / 2 + 36, y + 46), 20, fill=(18, 19, 21, int(235 * a))); d.text((B / 2, y), text, font=ft(gr), fill=(255, 255, 255, int(255 * a)), anchor="mm")
    im = im.convert("RGBA"); im.alpha_composite(e); return im.convert("RGB")
def text(im, i, n):
    t = n / FPS; tx = lauf[i][1]; ende = len(lauf[i][0]) / FPS
    for (a, s), b in zip(tx, [q[0] for q in tx[1:]] + [ende]):
        if a <= t < b: return feld(im, s, min((t - a) / .25, (b - t) / .2, 1) if b - t < .2 or t - a < .25 else 1)
    return im
def mitte(im, a, gross, klein):
    if a <= 0: return im
    e = Image.new("RGBA", im.size, (12, 13, 15, int(200 * a))); d = ImageDraw.Draw(e); d.text((B / 2, H / 2 - 40), gross, font=ft(112), fill=(255, 255, 255, int(255 * a)), anchor="mm")
    for j, z in enumerate(klein.split("\n")): d.text((B / 2, H / 2 + 62 + 58 * j), z, font=ft(44), fill=(255, 176, 60, int(255 * a)), anchor="mm")
    im = im.convert("RGBA"); im.alpha_composite(e); return im.convert("RGB")
p = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{B}x{H}", "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "medium", "-crf", "20", "-pix_fmt", "yuv420p", "-movflags", "+faststart", sys.argv[2]], stdin=subprocess.PIPE); z = 0
def raus(im, n=1):
    global z
    for _ in range(n): p.stdin.write(im.tobytes()); z += 1
for i, (l, tx) in enumerate(lauf):
    for n in range(0 if i == 0 else UE, len(l)):
        im = text(laden(i, n), i, n)
        if i == 0: im = mitte(im, min(1, (1.9 - n / FPS) / .5), "W124 Umbau", "Rundes Display statt Drehzahlmesser und Uhr")
        if i + 1 < len(lauf) and n >= len(l) - UE: m = n - (len(l) - UE); im = Image.blend(im, text(laden(i + 1, m), i + 1, m), (m + 1) / (UE + 1))
        raus(im)
letzt = laden(len(lauf) - 1, -1)
for n in range(95): raus(mitte(letzt, min(1, n / 14), "So soll es werden", "Modell am Rechner. Am Auto ist noch nichts gemessen.\nTechnikbox ist ein Vorschlag."))
p.stdin.close(); assert p.wait() == 0; print("fertig", z, "Bilder", z / FPS, "s")
