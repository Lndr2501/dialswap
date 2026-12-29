"""Baut alles rund um den Halter fürs Blender-Modell: Gehäuse, andere Instrumente, Original-Einheit, Display, Schrauben.
Gehäuse und Originaltechnik sind NACHEMPFUNDEN aus Fotos (Lage stimmt etwa, Innenleben vereinfacht). Nichts davon drucken.
Aufruf: python umgebung.py DISPLAY.stp   -> teile/*.stl"""
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from halter import *
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), "teile"); os.makedirs(A, exist_ok=True)
MITTE = (-103.4, 2.0); LINKS = (-206.8, 0.0)          # Abstand aus Öffnungen 84 und 107,7 mm plus 7,5 mm Steg
UN = (Align.CENTER, Align.CENTER, Align.MIN)
zyl = lambda x, y, r, z0, z1: Pos(x, y, z0) * Cylinder(r, z1 - z0, align=UN)
kasten = lambda x0, x1, y0, y1, z0, z1: Pos((x0 + x1) / 2, (y0 + y1) / 2, z0) * Box(x1 - x0, y1 - y0, z1 - z0, align=UN)
def raus(n, k, t=0.05):
    export_stl(k, f"{A}/{n}.stl", tolerance=t, angular_tolerance=0.15); return k

rechts = [(73, -66), (73, 1), (64, 17), (36, 40), (6, 58), (-20, 63), (-60, 66)]
aussen = rechts + [(2 * MITTE[0] - x, y) for x, y in reversed(rechts)]
umr = make_face(Polyline(*aussen, close=True)); umr = fillet(umr.vertices().filter_by(lambda v: v.Y < -50), 5); umr = fillet(umr.vertices().filter_by(lambda v: v.Y > 0), 24)
def mittenkreis(r, unten):
    return (Pos(*MITTE) * Circle(r)) & (Pos(MITTE[0], MITTE[1] + 50 - unten) * Rectangle(200, 100))
Z0, Z1 = 29.3, 31.3
# Maske (Blende)
m = umr - Circle(42) - Pos(*LINKS) * Circle(42) - mittenkreis(53.85, 46.3)
m -= Pos((LAMPEN[0][0] + LAMPEN[5][0]) / 2, -54.8) * Rectangle(122, 10)
m -= Pos(LINKS[0] - (LAMPEN[0][0] + LAMPEN[5][0]) / 2, -54.8) * Rectangle(122, 10)
knopf_l = (2 * MITTE[0] - KNOPF[0], KNOPF[1])
for q in (KNOPF, knopf_l): m -= Pos(*q) * Circle(KNOPF_LOCH / 2)
def pfeil(x, y, s): return make_face(Polyline(*[(x + s * a, y + b) for a, b in [(7, 0), (0, 7), (0, 3.2), (-8, 3.2), (-8, -3.2), (0, -3.2), (0, -7)]], close=True))
bl_r, bl_l = (-48, 42), (2 * MITTE[0] + 48, 42)
m -= pfeil(*bl_r, 1); m -= pfeil(*bl_l, -1)
maske = extrude(Pos(0, 0, Z0) * (m & offset(umr, -1)), Z1 - Z0)
maske = raus("geh_maske", maske)
# Außenwand mit Haube, Schraubdome, Lampenkasten, Blinkerschacht
schale = extrude(umr - offset(umr, -2.2), 78)
schraeg = Plane((0, -66, 42), x_dir=(1, 0, 0), z_dir=(0, -0.27, 1))
schale = split(schale, bisect_by=schraeg, keep=Keep.BOTTOM)
schale = raus("geh_wand", schale)
dome = None
for x, y in GROSS + KLEIN:
    d = zyl(x, y, 4.2 if (x, y) in GROSS else 3.2, 0, Z0) - zyl(x, y, 1.6 if (x, y) in GROSS else 1.2, 0, 14); dome = d if dome is None else dome + d
kiste = kasten(-61.8, 60.4, -61.2, -48.4, 11, Z0)
for x, y in LAMPEN: kiste -= kasten(x - 9.4, x + 9.4, -60, -49.6, 10, Z0 + 1)
ok = RegularPolygon(12, 8); sch = Pos(*bl_r, 8) * extrude(ok - RegularPolygon(10.8, 8), Z0 - 8)
raus("geh_dome", dome); raus("geh_lampenkasten", kiste); raus("geh_blinker", sch)
fenster = extrude(Pos((LAMPEN[0][0] + LAMPEN[5][0]) / 2, -54.8, Z0 + .3) * Rectangle(122, 10), .8)
raus("lampenscheibe_r", fenster); raus("lampenscheibe_l", Pos(LINKS[0] - (LAMPEN[0][0] + LAMPEN[5][0]), 0, 0) * fenster)
raus("blinkerscheibe", extrude(Pos(0, 0, Z0 + .3) * (pfeil(*bl_r, 1) + pfeil(*bl_l, -1)), .8))
glas = extrude(Pos(0, 0, 37) * (offset(umr, -2.4) - Pos(*KNOPF) * Circle(KNOPF_LOCH / 2) - Pos(*knopf_l) * Circle(KNOPF_LOCH / 2)), 1.6)
raus("glas", glas)
# weißer Träger links und Mitte mit den beiden anderen Instrumenten
tr = offset(umr, -3.2) - Pos(0, 0) * Rectangle(1, 1)
tr -= offset(platte_flach(), 1.2); tr -= Pos(20, 0) * Rectangle(150, 200); tr += Pos(*GROSS[2]) * Circle(5.5) + Pos(-55, -45.4) * Rectangle(22, 8)
traeger = extrude(Pos(0, 0, -PLATTE - 2) * tr, 2) + zyl(*LINKS, 43, -14, 18) + zyl(*MITTE, 50.5, -16, 16)
traeger += kasten(LINKS[0] - 40, LINKS[0] + 40, -62, -46, -2, 11)
traeger -= loch([GROSS[2]], 2.6, -10, 5); traeger += zyl(*MITTE, 7, -34, -16)
raus("traeger", traeger); raus("tachoanschluss", zyl(*MITTE, 9, -31, -21))
raus("rundstecker", zyl(LINKS[0] + 8, 14, 12, -22, -14))
raus("blatt_links", zyl(*LINKS, 45, H - .8, H)); raus("blatt_mitte", extrude(Pos(0, 0, H - .8) * mittenkreis(56, 48), .8))
raus("knopf_links", zyl(*knopf_l, 3.6, 20, 44) + zyl(*knopf_l, 5.4, 44, 56))
# Original-Einheit
f = platte_flach(); blech = extrude(f, -1)
blech -= loch(LAMPEN, 5.2, -2, 1); blech -= loch(GROSS, 2.4, -2, 1); blech -= loch(KLEIN, 1.8, -2, 1)
raus("orig_blech", blech)
h = None
for x, y in LAMPEN:
    q = zyl(x, y, 5.7, 0, HUELSE_H) + zyl(x, y, 6.5, 0, 1.2) - zyl(x, y, 5.2, 0, HUELSE_H); h = q if h is None else h + q
raus("orig_huelsen", h)
dk = make_face(Polyline(*[(-x, y) for x, y in [(-39, 3), (-24, 32), (0, 38), (16, 33), (26, 12), (28, -7), (5, -9), (0, -13), (-38, -13)]], close=True))
du = make_face(Polyline(*[(-x, y) for x, y in [(-39, -14), (28, -14), (30, -17), (44, -18), (45, -34), (5, -46), (-30, -45), (-39, -38)]], close=True))
deckel = Pos(0, 0, -1) * extrude(fillet(dk.vertices(), 4), -11) + Pos(0, 0, -1) * extrude(fillet(du.vertices(), 3), -7)
deckel = fillet(deckel.faces().sort_by(Axis.Z)[0].edges(), 2)
raus("orig_deckel", deckel)
raus("orig_stecker", kasten(-41, -31, -16, 20, -5, -1) + kasten(-41, -31, -7, 15, -15, -5) - kasten(-39.2, -32.8, -5, 13, -15.1, -6))
raus("orig_stifte", loch([(-36, 10), (-36, -2)], 1.2, -14, -4)[0] + loch([(-36, -2)], 1.2, -14, -4)[0])
st = [saeule(*p, 2, 2.1, H - .8) for p in STUETZEN[:2]]; raus("orig_stuetzen", st[0] + st[1])
raus("orig_uhrwerk", zyl(2, -17, 26, 1, 12) + zyl(0, -21, 14, 12, 24) + kasten(-58, -22, -36, -20, 2, 25))
ob = Circle(45) + Pos(-40, -21) * Rectangle(12, 10)
for x, y in STUETZEN[:2]:
    a = math.degrees(math.atan2(y, x)); ob += Pos(x, y) * Circle(3.8) + Rot(0, 0, a) * Pos(42, 0) * Rectangle(12, 7.6)
blatt = raus("orig_blatt", extrude(Pos(0, 0, H - .8) * ob, .8))
raus("orig_knopf", zyl(*KNOPF, 3.6, 25, 44) + zyl(*KNOPF, 5.4, 44, 56))
# Schrauben: Originalschrauben von hinten, M2 fürs Display, M2 für den Ring
def sk(orte, z, kopf_r, kopf_h, r, l, sechs=False, vorne=False, schlitz=True):
    g = None; s = 1 if vorne else -1
    for x, y in orte:
        k = extrude(RegularPolygon(kopf_r, 6), kopf_h) if sechs else Cylinder(kopf_r, kopf_h, align=UN)
        if schlitz: k -= Pos(0, 0, kopf_h) * Box(3 * kopf_r, .5 if kopf_r < 3 else 1, kopf_h)
        k += Pos(0, 0, -l) * Cylinder(r, l, align=UN)
        k = Pos(x, y, z) * (k if vorne else Rot(180, 0, 0) * k); g = k if g is None else g + k
    return g
sc1 = sk(GROSS + KLEIN, -PLATTE, 4.2, 3.5, 1.5, 12, sechs=True)
# die Schraube am weißen Halter sitzt auf dessen Lasche
sc1 = sk([GROSS[0], GROSS[1]], -PLATTE, 4.2, 3.5, 1.5, 12, True) + sk([GROSS[2]], -PLATTE - 2, 4.2, 3.5, 1.5, 12, True) + sk(KLEIN, -PLATTE, 2.9, 2.4, 1.1, 10)
raus("schraube_alt", sc1)
raus("schraube_m2_display", sk(DISPLAY, AUFLAGE - 3, 1.9, 1.6, 1.0, 5.6)); raus("schraube_m2_ring", sk(STUETZEN, H, 1.9, 1.3, 1.0, 8, vorne=True))
raus("stopfen_eingebaut", Pos(*KNOPF, 38.6 + 1.4) * Rot(180, 0, 0) * bau_stopfen())
# Druckteile in Einbaulage
teil = dict(halter=raus("halter", bau_halter(), .03), ring=raus("ring", bau_ring(), .02))
# Display in Einbaulage
disp = None
if len(sys.argv) > 1:
    d = import_step(sys.argv[1]); g = dict(glas=[], platine=[], metall=[], stecker=[], bauteile=[])
    lage = lambda s: Pos(0, 0, GLAS) * Rot(0, 180, 0) * Pos(-17.996, -27.43, 4.25) * s
    for s in d.solids():
        b = s.bounding_box().size; v = sorted((b.X, b.Y), reverse=True)
        n = "glas" if v[0] > 70 else "platine" if v[0] > 60 else "metall" if (round(v[0], 1) in (11.7, 11.6, 9.8, 20.1, 21.1) or (3 < v[0] < 4.6 and b.Z > 3)) else "stecker" if b.Z > 1.9 and v[0] > 4.5 else "bauteile"
        g[n].append(s)
    disp = []
    for n, l in g.items():
        l = [lage(s) for s in l]; disp += l; export_stl(Compound(children=l), f"{A}/display_{n}.stl", tolerance=.08, angular_tolerance=.35); print("display", n, len(l))
# ---- Prüfung ---- (Boxtest selbst gerechnet, bounding_box().overlaps() liefert bei Teilüberdeckung False)
def nah(a, b): return all(getattr(a.min, c) < getattr(b.max, c) and getattr(b.min, c) < getattr(a.max, c) for c in "XYZ")
def pruef(n, a, b, leise=False):
    v = 0; m = 0; ba = a.bounding_box()
    for q in (b if isinstance(b, list) else [b]):
        if not nah(ba, q.bounding_box()): continue
        m += 1; u = a & q
        if u: v += sum(s.volume for s in (u if isinstance(u, (list, ShapeList)) else [u]))
    if not leise: print(("frei   " if v < .01 else "STÖSST ") + n, round(v, 2), "mm3, geprüfte Paare", m)
    return v
geh = dict(maske=maske, wand=schale, dome=dome, lampenkasten=kiste, blinker=sch, traeger=traeger, glas=glas)
# Gegenprobe: ein absichtlich verschobener Ring MUSS anstoßen
assert pruef("", teil["halter"], Pos(0, 0, -1) * teil["ring"], True) > 10 and pruef("", teil["halter"], Pos(0, 0, -18) * dome, True) > 10
pruef("halter / ring", teil["halter"], teil["ring"])
for tn, t in teil.items():
    for gn, k in geh.items(): pruef(f"{tn} / {gn}", t, k)
    if disp: pruef(f"{tn} / display", t, disp)
if disp:
    assert pruef("", Pos(0, 0, 2) * teil["halter"], disp, True) > 10
    for gn, k in geh.items(): pruef(f"display / {gn}", k, disp)
for gn, k in geh.items(): pruef(f"Original-Zifferblatt / {gn}", blatt, k)
