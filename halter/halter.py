"""W124 300E: Halter fürs runde Display (Waveshare ESP32-S3-LCD-2.8C) statt Drehzahlmesser und Uhr.
Ersetzt das Blech der Einheit 124 542 xx 16. Von vorne gesehen: x rechts, y oben, z zum Fahrer.
Null = Mitte der rechten Öffnung, z=0 = Vorderseite des Originalblechs (liegt an den Schraubdomen an).

HERKUNFT (2.1.2027, nach dem Ausbau): Löcher, Lampenreihe und Blechkante aus 6 Fotos des Originalblechs, Maßstab aus dem Zollstock
(±0,5 mm über die ganze Breite). Zwei getrennte Auswertungen liegen höchstens 0,35 mm auseinander. Ältere Fotomaße: mal FOTO.
Noch nichts davon mit dem Messschieber bestätigt. Display: Zeichnung und STEP von Waveshare.
Aufruf: python halter.py [AUSGABEORDNER [TEIL ...]]   -> STL + STEP zum Drucken, dazu Prüfung auf Überschneidungen
"""
import sys, os, math
from build123d import *

# ---------------- MASSE ----------------
FOTO = 0.975        # Maßstab der älteren Fotomaße
mm = lambda *w: tuple(round(v * FOTO, 2) for v in w)
H = mm(28.5)[0]     # Zifferblatt über Blech (Fotos 27,4 ±0,8)  <- wichtigstes Maß, mit der Treppe der Passprobe ablesen
TIEFER = 0.5        # so viel bleibt der Ring hinter dem alten Zifferblatt. Zu tief ist harmlos, zu hoch stößt ans Gehäuse
LAMPEN = [(49.17 - 20.0 * i, -53.10 - 0.115 * i) for i in range(6)]          # Fotos
GROSS = [(51.91, 11.93), (62.17, -42.04), (-40.76, -44.08)]                  # Fotos, original etwa 4,2 mm, Schraubenkopf 6,7
KLEIN = [(-47.19, 26.47), (-9.21, 47.52)]                                    # Fotos, original 2,8 mm, ohne Schrauben
STIFT = (-51.8, -34.6)                                                       # Fotos, Stift am Gehäuse, original 2,5 mm
STUETZEN = [(0.0, 46.0), (42.03, -18.69), (-39.64, -23.35)]                  # halten den Ring, in Richtung der drei Originalstützen
DISPLAY = [(-17.89, -27.49), (18.11, -27.49), (-29.39, 13.18), (29.61, 13.18)]   # Waveshare
DISPLAY_T = 8.25    # Waveshare, Glas bis Gewindebuchse
HUELSE_INNEN, HUELSE_H = 10.1, 9.2                                           # Fotos ±0,4, Passprobe zeigt es
UMRISS = [   # Blechkante, Fotos ±0,3
          (-60.7, -63.2), (-61.2, -61.8), (-61.3, -58.3), (-61.3, -40.2), (-61.1, -34.7), (-59.4, -32.3), (-56.4, -27.5), (-54.5, -24.0), (-52.9, -20.3), (-51.6, -16.6), (-50.4, -12.2), (-49.5, -8.2),
          (-49.0, -4.2), (-48.7, 1.8), (-49.7, 9.7), (-50.6, 13.7), (-51.7, 18.1), (-54.2, 24.6), (-54.2, 25.6), (-54.0, 26.6), (-52.6, 27.9), (-51.7, 28.3), (-34.2, 33.0), (-18.2, 37.6),
          (-16.9, 38.4), (-15.7, 39.3), (-14.4, 40.8), (-13.6, 42.0), (-13.0, 43.4), (-12.6, 44.9), (-12.5, 48.9), (-12.7, 51.4), (-12.6, 53.4), (-12.1, 54.8), (-11.4, 55.5), (-9.3, 56.0),
          (-5.9, 55.6), (-2.9, 55.0), (2.3, 53.3), (11.2, 48.5), (22.0, 42.2), (23.5, 42.0), (29.5, 42.1), (31.0, 41.6), (38.0, 35.2), (38.7, 33.9), (38.8, 31.4), (39.4, 30.6),
          (47.4, 24.6), (56.1, 17.7), (61.4, 13.1), (63.2, 10.7), (64.3, 8.4), (65.9, 3.1), (67.2, -2.2), (68.3, -7.6), (69.5, -17.1), (70.1, -25.6), (69.8, -28.1), (70.5, -30.6),
          (69.7, -41.6), (68.9, -48.0), (67.6, -55.0), (66.8, -57.9), (66.2, -59.2), (65.6, -60.0), (64.0, -61.2), (61.6, -62.0), (58.1, -62.2), (3.8, -62.6), (-0.1, -62.4), (-2.6, -62.6),
          (-26.2, -63.0)]
RAND = 0.3          # so viel kleiner als das Original, rundum
KERBEN = [(0.25, -62.3, 5.4, 5.4), (-0.15, 54.9, 5.5, 9.0)]   # Nasen am Gehäuse unten und oben: Mitte x, y, Breite, Höhe
KNOPF = mm(-50.0, -35.0)         # Uhrknopf in der Scheibe, Fotos ±3
KNOPF_LOCH = 8.3                 # Fotos ±0,6, mit dem Keil der Passprobe messen
TECHNIK = [(0.0, 29.5), (0.0, -27.5)]   # zwei Schrauben M2x6 für die Technikbox hinten auf dem Halter
# ---------------- DRUCK (PETG) ----------------
PLATTE = 1.2        # wie das Blech (etwa 1 mm): bei GROSS[2] klemmt die Lasche vom Tacho mit auf dem Blech, dicker hebt sie an
LOCH_G, LOCH_K, LOCH_S = 5.2, 3.6, 3.4   # Durchgang, PETG druckt Löcher etwa 0,2 enger
RING_T = 1.6
LUFT = 0.5          # Ring zu Glas
M2, KERN = 2.7, 1.9 # Durchgang und Kernloch, gedruckt etwa 0,3 enger
# ---------------------------------------
VORNE = H - TIEFER
GLAS = VORNE - RING_T - LUFT           # Vorderseite Display
AUFLAGE = GLAS - DISPLAY_T         # hier liegen die Gewindebuchsen auf
RINGFUSS = VORNE - RING_T              # hier liegt der Ring auf


def loch(orte, r, z0, z1):
    return [Pos(x, y, z0) * Cylinder(r, z1 - z0, align=(Align.CENTER, Align.CENTER, Align.MIN)) for x, y in orte]


def saeule(x, y, r, fuss, h):
    k = Pos(x, y, 0) * Cylinder(r, h, align=(Align.CENTER, Align.CENTER, Align.MIN))
    return k + Pos(x, y, 0) * Cone(fuss, r, 5, align=(Align.CENTER, Align.CENTER, Align.MIN))


def nach_innen(P, d):
    """Vieleck (im Uhrzeigersinn) um d verkleinern, jede Ecke auf ihrer Winkelhalbierenden."""
    aus = []
    for (ax, ay), (x, y), (bx, by) in zip(P[-1:] + P[:-1], P, P[1:] + P[:1]):
        l, m = math.hypot(x - ax, y - ay), math.hypot(bx - x, by - y)
        n1, n2 = ((y - ay) / l, (ax - x) / l), ((by - y) / m, (x - bx) / m)
        c = 1 + n1[0] * n2[0] + n1[1] * n2[1]; aus.append((x + d * (n1[0] + n2[0]) / c, y + d * (n1[1] + n2[1]) / c))
    return aus


def platte_flach():
    f = make_face(Polyline(*nach_innen(UMRISS, RAND), close=True))
    for x, y, b, h in KERBEN: f -= Pos(x, y) * Rectangle(b, h)
    return f


FENSTER = [(-13, -23), (13, -23), (24.5, 13), (21.5, 25), (-21.5, 25), (-24.5, 13)]
RAHMEN = [(-18, -27.5), (18, -27.5), (29.5, 13.2), (25.5, 29.5), (-25.5, 29.5), (-29.5, 13.2)]
RIPPEN = [((29.5, 13.2), (46, 12)), ((19, -27.5), (52, -38)), ((-19, -27.5), (-33.5, -40)), ((-29.5, 13.2), (-41, 23)), ((0, 29.5), (0, 44)), ((29, 10), (42, -18.7)), ((-27, 5), (-39.6, -23.3))]   # versteifen die dünne Platte
BINDER = [(-43.5, 3), (-36.5, 3), (36.5, 3), (43.5, 3)]


def bau_halter():
    f = platte_flach()
    w = make_face(Polyline(*FENSTER, close=True))
    f -= fillet(w.vertices(), 4)
    for x, y in BINDER:
        f -= Pos(x, y) * Rectangle(1.8, 5)
    k = extrude(f, -PLATTE)
    r = make_face(Polyline(*RAHMEN, close=True))
    k += extrude(offset(r, 1.2, kind=Kind.INTERSECTION) - offset(r, -1.2, kind=Kind.INTERSECTION), 8)
    for (x, y), (u, v) in RIPPEN:
        k += Pos((x + u) / 2, (y + v) / 2, 0) * Rot(0, 0, math.degrees(math.atan2(v - y, u - x))) * Box(math.hypot(u - x, v - y), 2, 5, align=(Align.CENTER, Align.CENTER, Align.MIN))
    for p in LAMPEN:
        k += Pos(*p, 0) * Cylinder(HUELSE_INNEN / 2 + 0.9, HUELSE_H, align=(Align.CENTER, Align.CENTER, Align.MIN))
    for p in DISPLAY:
        k += saeule(*p, 3.9, 5.5, AUFLAGE)
    for i, p in enumerate(STUETZEN):
        k += saeule(*p, 3.0, 4.0, RINGFUSS)
    k += loch(TECHNIK, 3.2, 0, 8)[0] + loch(TECHNIK, 3.2, 0, 8)[1]
    k -= loch(TECHNIK, KERN / 2, -PLATTE, 7)
    k -= loch(LAMPEN, HUELSE_INNEN / 2, -PLATTE, HUELSE_H)
    k -= loch(GROSS, LOCH_G / 2, -PLATTE, 1); k -= loch(KLEIN, LOCH_K / 2, -PLATTE, 1); k -= loch([STIFT], LOCH_S / 2, -PLATTE, 1)
    k -= loch(DISPLAY, M2 / 2, AUFLAGE - 2.8, AUFLAGE)  # darunter bleibt 0,2 mm Haut als Brücke beim Drucken, die Schraube drückt sie durch
    k -= loch(DISPLAY, 2.6, -PLATTE, AUFLAGE - 3)       # Kopf sitzt 3 mm unter der Auflage: M2 x 6
    k -= loch(STUETZEN, KERN / 2, RINGFUSS - 9, RINGFUSS)   # M2 schneidet sich selbst ins PETG
    return k


def bau_ring():
    """Schwarzer Ring, sitzt genau da, wo vorher das Zifferblatt saß."""
    f = Circle(43.5)                                    # altes Zifferblatt etwa 43,7
    for x, y in STUETZEN:
        a = math.degrees(math.atan2(y, x)); f += Pos(x, y) * Circle(3); f += Rot(0, 0, a) * Pos(41, 0) * Rectangle(10, 5.2)
    U = (Align.CENTER, Align.CENTER, Align.MIN)
    k = Pos(0, 0, RINGFUSS) * extrude(f, RING_T)
    k -= Pos(0, 0, RINGFUSS) * Cylinder(35.8, RING_T, align=U)
    k -= Pos(0, 0, VORNE - 1.1) * Cone(35.75, 36.9, 1.1, align=U)
    k -= loch(STUETZEN, M2 / 2, RINGFUSS, VORNE)
    for x, y in STUETZEN: k -= Pos(x, y, VORNE - 1.0) * Cone(M2 / 2 - .05, 2.2, 1.0, align=U)   # Senkkopf M2 x 8, nichts steht über
    return k


def bau_stopfen():
    """Verschließt das Loch vom Uhrknopf in der Scheibe, von außen gesteckt. Liegend auf dem Kopf gedruckt."""
    r = KNOPF_LOCH / 2
    k = Cylinder(r + 2, 1.4, align=(Align.CENTER, Align.CENTER, Align.MIN))
    k += Pos(0, 0, 1.4) * Cylinder(r - .1, 6, align=(Align.CENTER, Align.CENTER, Align.MIN))
    k += Pos(0, 0, 5.4) * Cone(r + .25, r - .5, 2, align=(Align.CENTER, Align.CENTER, Align.MIN))
    k -= Pos(0, 0, 1.4) * Cylinder(r - 1.4, 7, align=(Align.CENTER, Align.CENTER, Align.MIN))
    k -= Pos(0, 0, 5.4) * Box(1.2, 30, 8)
    return k


BOX = (26.0, -24.5, 26.0, 14.0)   # halbe Breite, unten, oben, Tiefe (VORSCHLAG, Platz am Auto prüfen)


def bau_box():
    """Technikbox: ESP32-C3, Optokoppler, Klemmen. Sitzt hinten auf dem Halter, wo beim Original der Blechdeckel war."""
    b, u, o, t = BOX; h = o - u; m = (u + o) / 2; z = -PLATTE; U = (Align.CENTER, Align.CENTER, Align.MIN)
    a = Pos(0, m, z - t + 1.6) * extrude(RectangleRounded(2 * b, h, 3), t - 1.6)
    a -= Pos(0, m, z - t) * extrude(RectangleRounded(2 * b - 3.2, h - 3.2, 1.6), t - 1.5)
    a -= Pos(0, -9, z - 3) * Box(24, 12, 6, align=U)                             # Durchgang zum Display, unter ESP und Optokoppler
    for x, y in TECHNIK:
        a += Pos(x, y, z - 2.5) * Cylinder(4, 2.5, align=U); a += Pos(x, (y + (o if y > 0 else u)) / 2, z - 2.5) * Box(8, abs(y - (o if y > 0 else u)) + .4, 2.5, align=U)
    for x, y in [(4.5, 4.5), (4.5, 20), (24, 4.5), (24, 20), (-22, 5.5), (-22, 18.5), (-4, 5.5), (-4, 18.5)]:
        a += Pos(x, y, z - 3.6) * Box(2.4, 2.4, 2.4, align=U)
    a -= loch(TECHNIK, 1.2, z - 4, z)
    a -= Pos(b, 12.2, z - 6.5) * Box(6, 10, 4.6)                                 # USB-C, zum Aufspielen
    for x in (-14, 0, 14): a -= Pos(x, u, z - 10.1) * Box(6, 6, 5)                # Kabel nach unten
    return a


def bau_deckel():
    b, u, o, t = BOX; m = (u + o) / 2; z = -PLATTE - t
    d = Pos(0, m, z) * extrude(RectangleRounded(2 * b, o - u, 3), 1.6)
    r = extrude(RectangleRounded(2 * b - 3.5, o - u - 3.5, 1.4) - RectangleRounded(2 * b - 6, o - u - 6, 1), 2)
    d += Pos(0, m, z + 1.6) * r
    for x in (-14, 0, 14): d -= Pos(x, u, z + 3) * Box(7, 8, 2.9)
    for i in range(5): d -= Pos(-14 + 7 * i, m, z) * Box(2, 22, 4)
    return d


PROBE_D = [9.4, 9.8, 10.2, 10.6, 10.2, 9.8]   # Hülsen innen an Lampe 1 bis 6
STUFEN = [25.6 + .5 * i for i in range(9)]


def bau_probe():
    """Passprobe V3: 1 mm wie das Blech, alle Löcher und Nasen, sechs Lampenhülsen in vier Weiten. Schrift von hinten lesbar = liegt richtig."""
    T = 1.0; U = (Align.CENTER, Align.CENTER, Align.MIN)
    w = make_face(Polyline(*FENSTER, close=True)); k = extrude(platte_flach() - fillet(w.vertices(), 4), -T)
    for p, d in zip(LAMPEN, PROBE_D): k += Pos(*p, 0) * Cylinder(d / 2 + .9, HUELSE_H, align=U)
    for p, d in zip(LAMPEN, PROBE_D): k -= loch([p], d / 2, -T, HUELSE_H)
    k -= loch(GROSS, LOCH_G / 2, -T, 1); k -= loch(KLEIN, LOCH_K / 2, -T, 1); k -= loch([STIFT], LOCH_S / 2, -T, 1); k -= loch(DISPLAY, M2 / 2, -T, 1); k -= loch(STUETZEN, KERN / 2, -T, 1)
    for i, (x, y) in enumerate(LAMPEN): k -= Pos(x + (4 if i == 4 else 0), y + 9.2, -T) * extrude(mirror(Text(str(i + 1), 4.5, font_style=FontStyle.BOLD), about=Plane.YZ), .4)
    k -= Pos(-37, -6, -T) * extrude(mirror(Text("V3", 9, font_style=FontStyle.BOLD), about=Plane.YZ), .4)
    return k


def bau_treppe():
    """Hochkant auf das Originalblech neben das Zifferblatt stellen: Die Stufe, die mit dem Blatt fluchtet, ist H. 1 = 25,6, dann je 0,5 mehr, 9 = 29,6."""
    k = None; U = (Align.CENTER, Align.CENTER, Align.MIN)
    for i, h in enumerate(STUFEN):
        q = Pos(i * 5, 0, 0) * Box(5, h, 4, align=(Align.MIN,) * 3); k = q if k is None else k + q
    k -= Pos(6, 5, 0) * Box(33, 11, 4, align=(Align.MIN,) * 3)
    for i, h in enumerate(STUFEN): k -= Pos(i * 5 + 2.5, h - 4, 3.5) * extrude(Text(str(i + 1), 4.2, font_style=FontStyle.BOLD), .5)
    return k


def bau_keil():
    """Lochkeil 5 bis 12 mm: ins Loch vom Uhrknopf stecken, Strich am Rand ablesen. Die Dicke des Keils ist eingerechnet."""
    L, d = 75, 1.6; b = lambda s: 4.5 + 7.7 * s / L; U = (Align.CENTER, Align.CENTER, Align.MIN)
    k = extrude(make_face(Polyline((0, -b(0) / 2), (L, -b(L) / 2), (L + 10, -b(L) / 2), (L + 10, b(L) / 2), (L, b(L) / 2), (0, b(0) / 2), close=True)), d)
    for n in range(10, 25):
        D = n / 2; br = math.sqrt(D * D - d * d); s = (br - 4.5) * L / 7.7
        if not 1 < s < L: continue
        k -= Pos(s, 0, d - .4) * Box(.6, br if n % 2 == 0 else br * .5, .4, align=U)
        if n % 2 == 0: k -= Pos(s - 2.6, 0, d - .4) * extrude(Rot(0, 0, 90) * Text(str(n // 2), 3.2, font_style=FontStyle.BOLD), .4)
    return k


def glatt(pfad):
    """Rundet die STL-Punkte auf 0,0001 mm, sonst melden manche Slicer nach dem Drehen offene Kanten."""
    import numpy as np
    b = bytearray(open(pfad, "rb").read()); a = np.frombuffer(b, dtype=np.dtype([("f", "<12f4"), ("a", "<u2")]), offset=84); a["f"][:] = np.round(a["f"], 4) + 0.0
    open(pfad, "wb").write(b)


if __name__ == "__main__":
    aus = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "druck")
    os.makedirs(aus, exist_ok=True)
    teile = dict(halter=bau_halter(), ring=bau_ring(), stopfen=bau_stopfen(), passprobe=bau_probe(), treppe=bau_treppe(), keil=bau_keil(), technikbox=bau_box(), technikdeckel=bau_deckel())
    nur = sys.argv[2:] or list(teile)
    for n, t in teile.items():
        if n not in nur: continue
        so = t.solids(); b = t.bounding_box().size
        print(f"{n:10} {b.X:6.1f} x {b.Y:6.1f} x {b.Z:5.1f} mm  {t.volume/1000:5.1f} cm3 = {t.volume/1000*1.27:4.1f} g PETG  Körper {len(so)}  gültig {all(s.is_valid for s in so)}")
        assert len(so) == 1
        # druckfertig legen: Halter mit der Rückseite aufs Bett, Ring mit der Vorderseite
        d = Rot(180, 0, 0) * t if n in ("ring", "technikbox") else t
        d = Pos(0, 0, -d.bounding_box().min.Z) * d
        export_stl(d, f"{aus}/{n}.stl", tolerance=0.03, angular_tolerance=0.2); glatt(f"{aus}/{n}.stl"); export_step(d, f"{aus}/{n}.step")
    u = (teile["halter"] & teile["ring"]); print("Überschneidung Halter/Ring:", round(u.volume, 3) if u else 0, "mm3")
    print(f"Glas bei z={GLAS:.2f}, Auflage Display {AUFLAGE:.2f}, Ringfuß {RINGFUSS:.2f}")
