"""Zeichnet die Zifferblätter fürs Blender-Modell (nur Ansicht, nichts Gedrucktes). Aufruf: python texturen.py SCHRIFT.ttf"""
import sys, math, os
from PIL import Image, ImageDraw, ImageFont
S = 2; N = 2048; os.makedirs("texturen", exist_ok=True)
def font(px, w=500):
    f = ImageFont.truetype(sys.argv[1], int(px * S)); f.set_variation_by_axes([w]); return f
class Blatt:
    def __init__(s, r): s.r = r; s.i = Image.new("RGB", (N * S, N * S), (17, 17, 18)); s.d = ImageDraw.Draw(s.i); s.k = N * S / 2 / r
    def p(s, x, y): return (N * S / 2 + x * s.k, N * S / 2 - y * s.k)
    def strich(s, cx, cy, w, r0, r1, b, c="#eeeae0"):
        a = math.radians(w); u, v = math.sin(a), math.cos(a); n = (v * b / 2, -u * b / 2)
        s.d.polygon([s.p(cx + u * r + t * n[0], cy + v * r + t * n[1]) for r, t in ((r0, 1), (r1, 1), (r1, -1), (r0, -1))], fill=c)
    def text(s, x, y, t, h, w=500, c="#eeeae0"): s.d.text(s.p(x, y), t, font=font(h * s.k / S / .7, w), fill=c, anchor="mm")
    def bogen(s, cx, cy, r0, r1, w0, w1, c):
        q = [w0 + (w1 - w0) * i / 40 for i in range(41)]; P = lambda r, w: s.p(cx + r * math.sin(math.radians(w)), cy + r * math.cos(math.radians(w)))
        s.d.polygon([P(r1, w) for w in q] + [P(r0, w) for w in reversed(q)], fill=c)
    def raus(s, n): s.i.resize((N, N), Image.LANCZOS).save(f"texturen/{n}.png")
# Drehzahlmesser (Original, wird ausgebaut), Drehpunkt wie auf dem Foto 11,5 mm ueber der Mitte
b = Blatt(45); WI = [(0, -118), (5, -111), (10, -94.5), (20, -60), (30, -28), (40, 12.6), (50, 52), (60, 89), (70, 124)]
def w(n):
    for (a, x), (c, y) in zip(WI, WI[1:]):
        if a <= n <= c: return x + (y - x) * (n - a) / (c - a)
for n in range(0, 75, 5):
    if n > 70 or n == 65: continue
    a = math.radians(w(n)); 
    for r in [None]:
        # Striche enden auf dem Rand r=38 um die Mitte
        ox, oy = 0, 11.5; ux, uy = math.sin(a), math.cos(a); B = ox * ux + oy * uy; t = -B + math.sqrt(B * B - (oy * oy - 39 ** 2))
    gross = n % 10 == 0; b.strich(0, 11.5, w(n), t - (7 if gross else 5.5), t, 1.6 if gross else 1.0)
    if gross and n: b.text(ux * (t - 12), 11.5 + uy * (t - 12), str(n), 4.2)
    if n == 5: b.text(ux * (t - 9), 11.5 + uy * (t - 9), "5", 4.2)
b.bogen(0, 11.5, 31.5, 38.5, w(62), w(69), "#d8352a"); b.text(0, 23.6, "x100", 2.4); b.text(0, 19.8, "1/min", 2.4)
for h in range(12): b.strich(0, -20.5, h * 30, 16.5, 20.8, .9 if h % 3 else 1.1)
for x, y, t in ((0, -7.5, "12"), (13, -20.5, "3"), (0, -33.5, "6"), (-13, -20.5, "9")): b.text(x, y, t, 4)
b.raus("drehzahl")
# Tacho
b = Blatt(56); w = lambda v: -128 + v * 256 / 260
for v in range(20, 250, 10):
    g = v % 20 == 0; b.strich(0, 0, w(v), 43 if g else 45, 52, 1.7 if g else 1.0)
    if g: a = math.radians(w(v)); b.text(math.sin(a) * 36.5, math.cos(a) * 37, str(v), 4)
b.text(0, -26.5, "km/h", 4.2); b.text(0, 21, "km", 2.6)
for i, z in enumerate("124300"):
    x = -16.5 + i * 6.6; q = b.p(x - 3, 15.5) + b.p(x + 3, 9.5); b.d.rectangle(q, fill="#050505"); b.text(x, 12.5, z, 4)
for i, z in enumerate("0587"):
    x = -7 + i * 6.6; q = b.p(x - 3, -9) + b.p(x + 3, -15); b.d.rectangle(q, fill="#050505" if i < 3 else "#e8e2cf"); b.text(x, -12, z, 4, c="#eeeae0" if i < 3 else "#111")
b.raus("tacho")
# Tank, Wasser, Öl, Economy
b = Blatt(45)
for a, g in ((-38, 1), (-25, 0), (0, 1), (25, 0), (38, 1)): b.strich(0, 9, a, 24 if g else 26, 30, 1.6 if g else 1)
b.text(-11, 26, "R", 3.6); b.text(0, 29, "1/2", 3.2); b.text(11, 26, "1/1", 3.2)
for t, y in (("120", 9), ("80", -5), ("40", -15)): b.strich(-42 + (3 if t != "80" else 0), y, 90, 0, 5, 1.4); b.text(-29, y, t, 3.8)
b.bogen(0, 0, 38, 42, -76, -70, "#d8352a"); b.text(-19, 10, "°C", 2.6)
for t, y in (("3", 13), ("2", 5), ("1", -3), ("0", -11)): b.strich(36.5, y, 90, 0, 5, 1.4); b.text(33, y, t, 3.8)
b.text(0, -29.5, "ECONOMY", 2.7, 600); b.bogen(0, -62, 27, 31, -32, 32, "#eeeae0"); b.bogen(0, -62, 27.8, 30.2, -31, 2, "#111112"); b.bogen(0, -62, 27.8, 30.2, 2, 31, "#d8352a")
b.raus("anzeigen")
# Warnlampen rechts und links, 122 x 10 mm
def leiste(n, zeichen, hell):
    i = Image.new("RGB", (2440, 200), (26, 27, 24)); d = ImageDraw.Draw(i)
    for k, z in enumerate(zeichen):
        x = 2440 / 2 + (k - 2.5) * 407; d.rectangle((x - 190, 8, x + 190, 192), fill=(58, 60, 46) if z else (30, 31, 29))
        f = ImageFont.truetype(sys.argv[1], 84); f.set_variation_by_axes([600]); d.text((x, 100), z, font=f, fill=(196, 194, 178), anchor="mm")
    i.save(f"texturen/{n}.png")
leiste("lampen_r", ["WASSER", "LAMPE", "ABS", "", "ASD", ""], 0); leiste("lampen_l", ["LICHT", "BATT", "BREMSE", "BELAG", "ÖL", "KÜHLM"], 0)
Image.open("../../emulator/lauf/auto/uebersicht.png").convert("RGB").resize((1440, 1440), Image.LANCZOS).save("texturen/display_uebersicht.png")
Image.open("../../emulator/lauf/auto/kurve_sport.png").convert("RGB").resize((1440, 1440), Image.LANCZOS).save("texturen/display_sport.png")
