"""Zusatzteile für die Bilderstrecke vom Umbau: Technikbox, Armaturenbrett (nachempfunden), Schnitt durch die Mitte.
Aufruf: python umbau_teile.py DISPLAY.stp   -> teile/*.stl, dazu Stoßprüfung der Technikbox. Das Armaturenbrett NICHT drucken, Form nur nach Augenmaß."""
import sys, os, math
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from halter import *
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), "teile")
UN = (Align.CENTER, Align.CENTER, Align.MIN)
MX = -103.4
def raus(n, k, t=0.05): export_stl(k, f"{A}/{n}.stl", tolerance=t, angular_tolerance=0.2); return k
kasten = lambda x0, x1, y0, y1, z0, z1: Pos((x0 + x1) / 2, (y0 + y1) / 2, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=UN)
box, deckel, halt = raus("technikbox", bau_box(), .03), raus("technikdeckel", bau_deckel(), .03), raus("halter", bau_halter(), .03)
# ---- Bauteile in der Box (Maße: ESP32-C3 SuperMini 22,5 x 18; Optokoppler-Modul angenommen 18 x 14)
z = -PLATTE - 3.6
raus("esp_platine", kasten(1.6, 24.1, 3.3, 21.3, z - 1.2, z)); raus("esp_usb", kasten(17.2, 25.6, 7.8, 16.8, z - 4.4, z - 1.2))
esp = kasten(1.6, 24.1, 3.3, 21.3, z - 1.2, z) + kasten(17.2, 25.6, 7.8, 16.8, z - 4.4, z - 1.2)
raus("esp_chip", kasten(7, 12, 9.8, 14.8, z - 2.1, z - 1.2) + kasten(14, 15.6, 5.6, 8.6, z - 2.2, z - 1.2) + kasten(14, 15.6, 16, 19, z - 2.2, z - 1.2))
raus("esp_antenne", kasten(2.4, 4.4, 8.5, 16, z - 2.4, z - 1.2))
stift = None
for r in (4.6, 20.0):
    for i in range(8): q = kasten(3.3 + 2.54 * i - .8, 3.3 + 2.54 * i + .8, r - .8, r + .8, z - 1.9, z + .8); stift = q if stift is None else stift + q
raus("esp_loet", stift)
raus("opto_platine", kasten(-22.5, -4, 5, 19, z - 1.2, z)); raus("opto_chip", kasten(-15.6, -10.8, 8.6, 15.4, z - 4.4, z - 1.2))
raus("opto_klemme", kasten(-22.4, -19.4, 6.5, 17.5, z - 6, z - 1.2) + kasten(-7, -4.2, 6.5, 17.5, z - 6, z - 1.2))
raus("klemmleiste", kasten(-21, 21, -20.6, -15.2, z - 6.5, z + 2.1))
sch = None
for x, y in TECHNIK:
    q = Pos(x, y, -PLATTE - 2.5) * Rot(180, 0, 0) * (Cylinder(1.9, 1.5, align=UN) - Pos(0, 0, .8) * Box(6, .5, 2, align=UN)) + Pos(x, y, -PLATTE - 2.5) * Cylinder(1, 6, align=UN); sch = q if sch is None else sch + q
raus("schraube_box", sch)
def pruef(n, a, b, soll=0):
    u = a & b; v = 0 if not u else sum(s.volume for s in (u if isinstance(u, (list, ShapeList)) else [u]))
    print("frei   " if v < .01 else "STÖSST ", n, round(v, 2), "mm3"); return v
assert pruef("Gegenprobe Box 1 mm nach vorn", Pos(0, 0, 1) * box, halt) > 10
assert pruef("Gegenprobe ESP 3 mm nach rechts", Pos(3, 0, 0) * esp, box) > 1
pruef("Box / Halter", box, halt); pruef("Box / Deckel", box, deckel); pruef("ESP / Box", esp, box); pruef("ESP / Deckel", esp, deckel)
innen = Compound(children=[kasten(-22.5, -4, 5, 19, z - 6, z), kasten(-21, 21, -20.6, -15.2, z - 6.5, z + 2.1)]); pruef("Optokoppler, Klemmen / Box", innen, box); pruef("Optokoppler, Klemmen / Deckel", innen, deckel)
kopf = [Pos(x, y, -PLATTE - 6) * Cylinder(4.4, 6, align=UN) for x, y in GROSS + KLEIN]; pruef("Box / Originalschrauben", box, Compound(children=kopf))
kopf = [Pos(x, y, -PLATTE - 40) * Cylinder(2.3, 40, align=UN) for x, y in DISPLAY]; print("Display-Schrauben mit Box noch erreichbar:", [bool((c & box) is None or not (c & box) or sum(s.volume for s in [c & box] if s) < .01) for c in kopf])
# ---- Armaturenbrett
re = [(73, -66), (73, 1), (64, 17), (36, 40), (6, 58), (-20, 63), (-60, 66)]
umr = make_face(Polyline(*(re + [(2 * MX - x, y) for x, y in reversed(re)]), close=True))
umr = fillet(umr.vertices().filter_by(lambda v: v.Y < -50), 5); umr = fillet(umr.vertices().filter_by(lambda v: v.Y > 0), 24)
def profil(p, x0, x1, r=None):
    f = make_face(Polyline(*[(x0, y, zz) for zz, y in p], close=True)); k = extrude(f, amount=x1 - x0, dir=(1, 0, 0))
    if r:
        kan = [e for e in k.edges().filter_by(Axis.X) if any(abs(e.center().Z - a) < .1 and abs(e.center().Y - b) < .1 for a, b in r)]
        k = fillet(kan, 14)
    return k
brett = profil([(-420, 30), (-60, 62), (20, 52), (34, 30), (26, -78), (46, -92), (30, -460), (-420, -460)], -690, 900, [(20, 52), (34, 30), (-60, 62), (46, -92)])
hut = extrude(Pos(0, 0, -300) * offset(umr, 15), 326)                                      # Buckel über dem Kombi
brett += fillet(hut.faces().sort_by(Axis.Z)[-1].edges(), 7)
brett -= extrude(Pos(0, 0, -200) * offset(umr, 1.2), 300)                                  # Loch fürs Kombi, hinten hohl
brett -= kasten(-262, 58, -64, 44, -201, -40)
for x0, x1 in ((112, 214), (226, 328), (-505, -330)): brett -= kasten(x0, x1, -66, -4, -10, 60)      # Lüftung
brett -= kasten(118, 322, -240, -112, 10, 80)                                              # Radio, Schalter
raus("dash_brett", brett, .3)
g = None
for x0, x1 in ((112, 214), (226, 328), (-505, -330)):
    for i in range(6): q = Pos((x0 + x1) / 2, -11 - 10 * i, 17) * Rot(24, 0, 0) * Box(x1 - x0 - 1, 1.6, 16); g = q if g is None else g + q
    for i in range(3): g += kasten(x0 + (x1 - x0) * (i + 1) / 4 - .8, x0 + (x1 - x0) * (i + 1) / 4 + .8, -65, -5, -8, 8)
raus("dash_gitter", g, .3)
raus("dash_holz", extrude(make_face(Pos(220, -176) * RectangleRounded(204, 128, 6)), 6).moved(Pos(0, 0, 36)) - kasten(130, 310, -166, -118, 0, 90), .3)
raus("dash_radio", kasten(131, 309, -165, -119, 20, 45), .3)
kn = None
for i in range(5): q = kasten(136 + 35 * i, 164 + 35 * i, -200, -180, 40, 47); kn = q if kn is None else kn + q
for x in (165, 275): kn += Pos(x, -221, 40) * Cylinder(11, 16, align=UN)
raus("dash_knoepfe", kn, .3)
# Lenkrad: eigener Nullpunkt in der Nabe, wird in Blender gestellt
kr = Torus(193, 13); nab = extrude(RectangleRounded(150, 96, 26), 26); nab = Pos(0, -8, -40) * fillet(nab.faces().sort_by(Axis.Z)[-1].edges(), 9)
sp = None
for sx in (-1, 1):
    for (x0, y0), (x1, y1) in (((60, 14), (187, 34)), ((52, -40), (128, -140))):
        l = math.hypot(x1 - x0, y1 - y0); w = math.degrees(math.atan2(y1 - y0, sx * (x1 - x0)))
        q = Pos(sx * (x0 + x1) / 2, (y0 + y1) / 2, -14) * Rot(0, 0, w) * Box(l + 10, 26, 12); sp = q if sp is None else sp + q
raus("lenkrad_kranz", kr, .3); raus("lenkrad_nabe", nab + sp, .3); raus("lenksaeule", Pos(0, 0, -230) * Cylinder(38, 190, align=UN), .3)
# ---- Schnitt genau in der Mitte: linke Hälfte bleibt stehen
def halb(k): return split(k, bisect_by=Plane.YZ, keep=Keep.BOTTOM)
def halbe(n, k, t=.05):
    a = [halb(s) for s in k.solids() if s.bounding_box().min.X < -.01]; a = [s for s in a if s]
    export_stl(Compound(children=[q for s in a for q in s.solids()]), f"{A}/schnitt_{n}.stl", tolerance=t, angular_tolerance=.25)
bbx = halb(halt).bounding_box(); assert bbx.max.X < .01 and bbx.min.X < -50, bbx
halbe("halter", halt); halbe("ring", bau_ring()); halbe("box", box); halbe("deckel", deckel)
wand = split(extrude(umr - offset(umr, -2.2), 78), bisect_by=Plane((0, -66, 42), x_dir=(1, 0, 0), z_dir=(0, -0.27, 1)), keep=Keep.BOTTOM)
stueck = kasten(-75, 90, -90, 90, -1, 90); halbe("wand", wand & stueck, .1)
mas = extrude(Pos(0, 0, 29.3) * (offset(umr, -1) - Circle(42) - Pos(-.7, -54.8) * Rectangle(122, 10) - Pos(*KNOPF) * Circle(KNOPF_LOCH / 2)), 2) & stueck; halbe("maske", mas, .1)
halbe("glas", extrude(Pos(0, 0, 37) * offset(umr, -2.4), 1.6) & stueck, .1)
d = import_step(sys.argv[1]); g = dict(glas=[], platine=[], rest=[])
for s in d.solids():
    s = Pos(0, 0, GLAS) * Rot(0, 180, 0) * Pos(-17.996, -27.43, 4.25) * s; b = s.bounding_box()
    if b.min.X > -.01: continue
    v = max(b.size.X, b.size.Y); n = "glas" if v > 70 else "platine" if v > 60 else "rest"
    if b.max.X > .01: s = halb(s)
    if s: g[n] += s.solids()
for n, l in g.items(): export_stl(Compound(children=l), f"{A}/schnitt_display_{n}.stl", tolerance=.08, angular_tolerance=.35); print("Schnitt Display", n, len(l))
