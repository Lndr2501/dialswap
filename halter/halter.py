"""W124 300E: Halter fürs runde Display (Waveshare ESP32-S3-LCD-2.8C) statt Drehzahlmesser und Uhr.
Ersetzt das Blech der Einheit 124 542 xx 16. Von vorne gesehen: x rechts, y oben, z zum Fahrer.
Null = Mitte der rechten Öffnung, z=0 = Vorderseite des Originalblechs (liegt an den Schraubdomen an).

HERKUNFT: Umriss, Stützen, Höhe: aus 8 Fotos gerechnet (blender/masse_aus_fotos.py). Die erste Passprobe lag am 2.1.2027 am
ausgebauten Kombi und war 3 % zu groß, daher FOTO = 0,970 (±0,003). Löcher und Lampenreihe: aus 9 Fotos mit aufgelegter
Passprobe neu gerechnet, schon in echten mm. Noch nicht mit dem Messschieber bestätigt. Display: Zeichnung und STEP von Waveshare.
Aufruf: python halter.py [AUSGABEORDNER [TEIL ...]]   -> STL + STEP zum Drucken, dazu Prüfung auf Überschneidungen
"""
import sys, os, math
from build123d import *

# ---------------- MASSE ----------------
FOTO = 0.970        # Maßstab der alten Fotomaße, siehe oben
mm = lambda *w: tuple(round(v * FOTO, 2) for v in w)
H = mm(28.5)[0]     # Zifferblatt über Blech (Fotos, ±1)  <- wichtigstes Maß, mit dem Messschieber prüfen
LAMPEN = [(48.60 - 19.79 * i, -52.89 - 0.107 * i) for i in range(6)]         # Fotos 2.1.2027, Reihe steht 0,3 Grad schräg
GROSS = [(51.77, 12.04), (61.85, -42.04), (-40.21, -43.97)]                  # Fotos 2.1.2027, original etwa 4,8 mm
KLEIN = [(-47.01, 26.25), (-9.25, 47.70)]                                    # Fotos 2.1.2027, original etwa 3,6 mm
STUETZEN = [mm(0.0, 48.4), mm(44.3, -19.7), mm(-44.3, -19.7)]                # Fotos, halten den Ring (dritte frei gewählt)
DISPLAY = [(-18.0, -27.49), (18.0, -27.49), (-29.5, 13.18), (29.5, 13.18)]   # Waveshare
DISPLAY_T = 8.25    # Waveshare, Glas bis Gewindebuchse
HUELSE_INNEN, HUELSE_H = mm(10.4, 9.7)                                         # Fotos
UMRISS = [(-61.6, -64.2), (-61.6, -35.8), (-58.8, -31.9), (-55, -25), (-52, -16.9), (-50.4, -8.8), (-50, 0), (-50.5, 10), (-52, 18.8),
          (-55.2, 27.6), (-53.8, 28.6), (-35, 34.4), (-20.6, 38.5), (-16.9, 41.2), (-14.4, 45), (-13, 50), (-12.8, 56.4), (-11.6, 57.4), (-6.2, 57.3),
          (-2.8, 56.2), (2.2, 54.5), (10, 50.2), (22.5, 43.8), (30.2, 43.7), (39, 36), (39.8, 32.2), (63.2, 13.6), (66, 8.8),
          (68.8, -5), (71, -20), (71.7, -31.2), (71, -42.5), (68.8, -56.2), (67.5, -61.2), (63, -64.2)]
UMRISS = [mm(*p) for p in UMRISS]
KERBE = mm(0.0, -64.2, 5.2, 4.6)  # Nase am Gehäuse unten: Mitte x, y, Breite, Gesamthöhe
KNOPF = mm(-50.0, -35.0)         # Uhrknopf in der Scheibe, Fotos ±3
KNOPF_LOCH = 9.0                 # geraten, nachmessen
TECHNIK = [(0.0, 29.5), (0.0, -27.5)]   # zwei Schrauben M2x6 für die Technikbox hinten auf dem Halter
# ---------------- DRUCK (PETG) ----------------
PLATTE = 2.5        # nach hinten, da ist Platz
SPIEL = 0.7         # Lochzugabe, solange nicht nachgemessen ist
RING_T = 1.6
LUFT = 0.3          # Ring zu Glas
M2 = 2.4
# ---------------------------------------
GLAS = H - RING_T - LUFT           # Vorderseite Display
AUFLAGE = GLAS - DISPLAY_T         # hier liegen die Gewindebuchsen auf
RINGFUSS = H - RING_T              # hier liegt der Ring auf


def loch(orte, r, z0, z1):
    return [Pos(x, y, z0) * Cylinder(r, z1 - z0, align=(Align.CENTER, Align.CENTER, Align.MIN)) for x, y in orte]


def saeule(x, y, r, fuss, h):
    k = Pos(x, y, 0) * Cylinder(r, h, align=(Align.CENTER, Align.CENTER, Align.MIN))
    return k + Pos(x, y, 0) * Cone(fuss, r, 5, align=(Align.CENTER, Align.CENTER, Align.MIN))


def platte_flach():
    f = make_face(Polyline(*UMRISS, close=True))
    f -= Pos(KERBE[0], KERBE[1]) * Rectangle(KERBE[2], KERBE[3])
    return f


FENSTER = [(-13, -23), (13, -23), (24.5, 13), (21.5, 25), (-21.5, 25), (-24.5, 13)]
RAHMEN = [(-18, -27.5), (18, -27.5), (29.5, 13.2), (25.5, 29.5), (-25.5, 29.5), (-29.5, 13.2)]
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
    for p in LAMPEN:
        k += Pos(*p, 0) * Cylinder(HUELSE_INNEN / 2 + 0.9, HUELSE_H, align=(Align.CENTER, Align.CENTER, Align.MIN))
    for p in DISPLAY:
        k += saeule(*p, 3.9, 5.5, AUFLAGE)
    for i, p in enumerate(STUETZEN):
        k += saeule(*p, 3.2, 4.4, RINGFUSS)
    k += loch(TECHNIK, 3.2, 0, 8)[0] + loch(TECHNIK, 3.2, 0, 8)[1]
    k -= loch(TECHNIK, 0.85, -PLATTE, 6.5)
    k -= loch(LAMPEN, HUELSE_INNEN / 2, -PLATTE, HUELSE_H)
    k -= loch(GROSS, 2.4 + SPIEL / 2, -PLATTE, 1)
    k -= loch(KLEIN, 1.8 + SPIEL / 2, -PLATTE, 1)
    k -= loch(DISPLAY, M2 / 2, -PLATTE, AUFLAGE)
    k -= loch(DISPLAY, 2.3, -PLATTE, AUFLAGE - 3)       # Kopf sitzt 3 mm unter der Auflage: M2 x 6
    k -= loch(STUETZEN, 0.85, RINGFUSS - 9, RINGFUSS)   # M2 schneidet sich selbst ins PETG
    return k


def bau_ring():
    """Schwarzer Ring, sitzt genau da, wo vorher das Zifferblatt saß."""
    f = Circle(45)
    for x, y in STUETZEN:
        a = math.degrees(math.atan2(y, x)); f += Pos(x, y) * Circle(4); f += Rot(0, 0, a) * Pos(42, 0) * Rectangle(12, 8)
    k = Pos(0, 0, RINGFUSS) * extrude(f, RING_T)
    k -= Pos(0, 0, RINGFUSS) * Cylinder(35.4, RING_T, align=(Align.CENTER, Align.CENTER, Align.MIN))
    k -= Pos(0, 0, H - 1.1) * Cone(35.4, 36.5, 1.1, align=(Align.CENTER, Align.CENTER, Align.MIN))
    k -= loch(STUETZEN, M2 / 2, RINGFUSS, H)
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


def bau_probe():
    """Dünne Passprobe: nur Umriss und Löcher, dazu Kreis der Öffnung als Fenster. Rund 20 g gespart, vorher drucken."""
    k = extrude(platte_flach(), -0.8)
    k -= loch(LAMPEN, HUELSE_INNEN / 2, -1, 1); k -= loch(GROSS, 2.4 + SPIEL / 2, -1, 1); k -= loch(KLEIN, 1.8 + SPIEL / 2, -1, 1)
    k -= loch(STUETZEN, 1.2, -1, 1)
    w = make_face(Polyline(*FENSTER, close=True)); k -= Pos(0, 0, -1) * extrude(fillet(w.vertices(), 4), 2)
    k -= Pos(-38, -5, -1) * extrude(mirror(Text("V2", 12, font_style=FontStyle.BOLD), about=Plane.YZ), 2)   # lesbar von hinten = liegt richtig herum
    return k


def glatt(pfad):
    """Rundet die STL-Punkte auf 0,0001 mm, sonst melden manche Slicer nach dem Drehen offene Kanten."""
    import numpy as np
    b = bytearray(open(pfad, "rb").read()); a = np.frombuffer(b, dtype=np.dtype([("f", "<12f4"), ("a", "<u2")]), offset=84); a["f"][:] = np.round(a["f"], 4) + 0.0
    open(pfad, "wb").write(b)


if __name__ == "__main__":
    aus = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "druck")
    os.makedirs(aus, exist_ok=True)
    teile = dict(halter=bau_halter(), ring=bau_ring(), stopfen=bau_stopfen(), passprobe=bau_probe(), technikbox=bau_box(), technikdeckel=bau_deckel())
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
