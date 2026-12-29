"""Animierter Film vom Umbau, eine Szene je Aufruf: blender -b ../W124-Halter.blend -P umbau_film.py -- a|b|c|d|e|f|g [probe] [hd]
Baut auf umbau.py auf. Displaybilder kommen aus anzeige/ (Aufnahme der echten Firmware im Prüfstand), Tempo dazu aus anzeige/v.json. Zusammenschnitt: umbau_schnitt.py"""
import sys, os, json, math, time
D = os.path.dirname(os.path.abspath(__file__)); ARG = sys.argv[sys.argv.index("--") + 1:]
sys.argv = sys.argv[:sys.argv.index("--")] + ["--", "99"]           # umbau.py nur als Werkzeugkasten laden, nichts rendern
exec(compile(open(os.path.join(D, "umbau.py")).read(), "umbau.py", "exec"), globals())
from mathutils.geometry import interpolate_bezier
szene = ARG[0]; probe = "probe" in ARG; FPS = 25; k = smlg("Film " + szene); V = json.load(open(os.path.join(D, "anzeige", "v.json")))
def e(t, a, b):
    x = min(max((t - a) / (b - a), 0), 1); return x * x * x * (x * (6 * x - 15) + 10)
mix = lambda a, b, x: a + (b - a) * x
def trenne(ob):
    """ein Netz mit mehreren Schrauben -> einzelne Schrauben mit eigenem Drehpunkt"""
    bpy.ops.object.select_all(action='DESELECT'); ob.select_set(True); bpy.context.view_layer.objects.active = ob; bpy.ops.mesh.separate(type='LOOSE'); l = list(bpy.context.selected_objects); bpy.ops.object.origin_set(type='ORIGIN_GEOMETRY', center='BOUNDS'); return [(o, o.location.copy()) for o in l]
bpy.context.view_layer.update(); alt, dis, rin, bxs = [trenne(o) for o in (s_alt, s_disp, s_ring, s_box)]
def schraube(l, t, a, dauer, weg, rein=True, versatz=.18):
    """dreht Schrauben nacheinander rein oder raus; weg = Strecke in z (Bauteil), Vorzeichen = Richtung nach außen"""
    for i, (o, g) in enumerate(l):
        x = e(t, a + i * versatz, a + i * versatz + dauer); x = 1 - x if rein else x
        o.location = g + W(0, 0, weg * x); o.rotation_euler = (0, -math.copysign(1, weg) * 14 * min(x * 3, 1.6), 0); o.hide_render = x > .985
# Display: Bildfolge
img = bpy.data.images.load(os.path.join(D, "anzeige", "a0001.jpg")); img.source = 'SEQUENCE'
for n in ms.node_tree.nodes:
    if n.type == 'TEX_IMAGE': n.image = img; iu = n.image_user; iu.frame_duration = 5000; iu.frame_start = 1; iu.use_auto_refresh = True
def zeige(n, an=1.0): iu.frame_offset = int(min(max(n, 1), 1300)) - sc.frame_current; leucht.default_value = an
# Tachonadel
nadel = O["Zeiger Tacho"]; p0 = W(MX, 2.0, 0)
def tempo(v): nadel.matrix_basis = Matrix.Translation(p0) @ Matrix.Rotation(math.radians(v * 256 / 260), 4, 'Y') @ Matrix.Translation(-p0)
# Kamera: Stützpunkte (Zeit, Ort, Ziel, Brennweite), weich verbunden
FK = kam((0, 0, 500), (0, 0, 0), 40); sc.camera = FK
def fahrt(t, P):
    def wert(i): return P[i][1] + P[i][2] + (P[i][3],)
    j = max(0, max([i for i in range(len(P)) if P[i][0] <= t], default=0)); j = min(j, len(P) - 2); a, b = P[j], P[j + 1]; h = b[0] - a[0]; x = min(max((t - a[0]) / h, 0), 1)
    def tang(i): return [0] * 7 if i in (0, len(P) - 1) else [(q - p) / (P[i + 1][0] - P[i - 1][0]) for p, q in zip(wert(i - 1), wert(i + 1))]
    A_, B_, ta, tb = wert(j), wert(j + 1), tang(j), tang(j + 1); c = (2 * x**3 - 3 * x**2 + 1, x**3 - 2 * x**2 + x, -2 * x**3 + 3 * x**2, x**3 - x**2)
    w = [c[0] * p + c[1] * h * m + c[2] * q + c[3] * h * n for p, m, q, n in zip(A_, ta, B_, tb)]
    FK.location = W(*w[:3]); FK.rotation_euler = (W(*w[3:6]) - W(*w[:3])).to_track_quat('-Z', 'Y').to_euler(); FK.data.lens = w[6]
# Kabel, die am Kombi hängen und im Auto fest sind
class Mit:
    def __init__(s):
        bpy.context.view_layer.update(); s.l = []
        for o in k.objects:
            if o.type == 'CURVE':
                p = o.data.splines[0].bezier_points; n = len(p); s.l.append((p, [q.co.copy() for q in p], [1 if i < min(2, n - 1) else 0 if i == n - 1 else .45 for i in range(n)]))
    def zu(s):
        m = Matrix.LocRotScale(gk.location, gk.rotation_euler, None)
        for p, co, g in s.l:
            for q, c, x in zip(p, co, g): q.co = c.lerp(m @ c, x)
GRUPPE = (("Lampen", 0), ("Stecker Uhr", 1), ("Kabel Uhr", 1), ("Stecker X4", 2), ("Kabel X4", 2), ("X4 ", 2), ("Tachowelle", 3), ("Überwurf", 3), ("Rundst", 4), ("Kabelbaum rund", 4))
class Stecken:
    """alles in k fährt gruppenweise nach hinten weg (raus) oder kommt von dort"""
    def __init__(s): s.l = [(o, o.location.copy(), next((g for n, g in GRUPPE if o.name.startswith(n)), 5)) for o in k.objects if o is not FK]
    def zu(s, t, a, rein, weg=-260, dauer=1.0, versatz=.32):
        for o, g, n in s.l:
            x = e(t, a + n * versatz, a + n * versatz + dauer); x = 1 - x if rein else x; o.location = g + W(-60 * x, -20 * x, weg * x); o.hide_render = x > .97
# leuchtende Punkte auf Kabeln
def leucht_mat(n, f):
    m = MA.new(n); m.use_nodes = True; b = m.node_tree.nodes["Principled BSDF"]; b.inputs["Base Color"].default_value = (*f, 1); b.inputs["Emission Color"].default_value = (*f, 1); b.inputs["Emission Strength"].default_value = 1.1; return m
F.update(p_rot=leucht_mat("Punkt 12 V", (1, .12, .05)), p_or=leucht_mat("Punkt 5 V", (1, .55, .08)), p_gr=leucht_mat("Punkt Drehzahl", (.2, 1, .25)), p_bl=leucht_mat("Punkt Daten", (.25, .6, 1)))
class Puls:
    def __init__(s, ob, farbe, start, ende=99, tempo=150, abstand=26, zurueck=False, r=None):
        p = ob.data.splines[0].bezier_points; q = []
        for a, b in zip(p, p[1:]): q += interpolate_bezier(a.co, a.handle_right, b.handle_left, b.co, 24)
        q = [ob.matrix_world @ v for v in (q[::-1] if zurueck else q)]; s.q = q; s.s = [0]
        for a, b in zip(q, q[1:]): s.s.append(s.s[-1] + (b - a).length)
        s.a, s.e, s.v, s.g = start, ende, tempo, abstand; s.k = []
        for i in range(int(s.s[-1] / abstand) + 1):
            bpy.ops.mesh.primitive_uv_sphere_add(radius=r or ob.data.bevel_depth + 1.5, segments=20, ring_count=12); o = bpy.context.object; o.data.materials.append(F[farbe]); glatt(o, 3); link(o, k); s.k.append(o)
        s.dauer = s.s[-1] / tempo
    def zu(s, t):
        n = len(s.k) * s.g
        for i, o in enumerate(s.k):
            w = (t - s.a) * s.v - i * s.g; an = w >= 0 and t < s.e; o.hide_render = not an
            if not an: continue
            w %= n
            if w > s.s[-1]: o.hide_render = True; continue
            j = next(j for j in range(len(s.s) - 1) if s.s[j + 1] >= w); x = (w - s.s[j]) / max(s.s[j + 1] - s.s[j], 1e-6); o.location = s.q[j].lerp(s.q[j + 1], x)
def ka(name): bpy.context.view_layer.update(); return [o for o in k.objects if o.type == 'CURVE' and o.name.split(".")[0] == name]
K["bild"] = k
def start(zeigen):
    gk.location = (0, 0, 0); gk.rotation_euler = (0, 0, 0)
    for g in (g_orig, g_neu, g_box, g_disp): g.location = (0, 0, 0); g.rotation_euler = (0, 0, 0)
    for a, c in K.items():
        if a != "licht": c.hide_render = a not in zeigen + ["bild"]
    for c in bpy.data.collections:
        if c.name.startswith("Kabel ") and c is not k: c.hide_render = True
def ohne(*l):
    for o in l:
        for q in (o if isinstance(o, list) else [o]): (q[0] if isinstance(q, tuple) else q).hide_render = True
def raus_lage(x): gk.location = W(0, 26 * e(x, .3, 1), 215 * x); gk.rotation_euler = (math.radians(-8 * e(x, .3, 1)), 0, math.radians(10 * e(x, .3, 1)))
LEN0 = g_lenk.location.copy()
def lenkrad(x): g_lenk.location = LEN0 + W(0, -520 * x, 260 * x); K["lenk"].hide_render = x > .98
FAHR = ((MX + 26, 215, 760), (MX + 36, -30, 40)); SCHRAEG = ((360, 330, 680), (-62, 2, 90))
if szene == "a":      # Fahrersicht, Lenkrad weg, Kombi raus
    start(ALT + ["brett", "lenk"]); ohne(stopfen, dis, rin); autokabel(k, ende=-190); M_ = Mit(); DAUER = 9
    def f(t):
        lenkrad(e(t, 2.6, 4.4)); raus_lage(e(t, 4.6, 7.2)); M_.zu(); fahrt(t, [(0, (MX + 60, 235, 860), FAHR[1], 35), (2.6, *FAHR, 38), (5.2, (300, 330, 700), (-70, 0, 60), 38), (9, *SCHRAEG, 43)])
if szene == "b":      # Kabel ab, Schrauben raus, alte Einheit raus
    start(ALT); ohne(stopfen, dis, rin); autokabel(k, ende=-150); S_ = Stecken(); DAUER = 10
    def f(t):
        S_.zu(t, .9, False); schraube(alt, t, 3.4, 1.3, -190, rein=False, versatz=.22); x, y = e(t, 5.3, 6.7), e(t, 6.4, 8.4)
        g_orig.location = W(20 * x + 35 * y, 8 * x + 20 * y, -120 * x - 80 * y); g_orig.rotation_euler = (0, 0, 2.75 * y)
        fahrt(t, [(0, (120, 170, -560), (-80, -5, -10), 47), (3.2, (250, 190, -470), (-50, -8, -20), 47), (6, (320, 205, -440), (-50, 0, -50), 46), (10, (330, 175, -500), (-15, 6, -110), 45)])
if szene == "c":      # neue Einheit zusammenbauen
    start(["druck", "disp", "tech", "schr"]); ohne(alt, stopfen); DAUER = 13.5
    stk = kasten("Stecker 12-polig", k, "weiss", 0, 0, 0, 15, 6, 4.5, .4); stk.rotation_euler = (0, math.radians(45), 0)
    dk = [kabel("Kabel Display", k, m, [(15.5 + dx * .7, 16 - dx * .7, 17), (10 + dx, 9 - dx * .5, 9), (6 + dx, 0, 3), (4 + dx, -8, -3)], .8) for m, dx in (("orange", -3), ("braun", -1), ("blau", 1), ("gelb", 3))]
    basis = {o.name: o.location.copy() for o in inhalt + [ring, box, deckel]}; esp = [o for o in inhalt if o.name.startswith("ESP32")]; opt = [o for o in inhalt if o.name.startswith("Opto")]; kle = [o for o in inhalt if o.name.startswith("Klemm")]
    def f(t):
        zeige(1, 0.0); g_disp.location = W(0, 0, 120 * (1 - e(t, .8, 2.2))); schraube(dis, t, 2.0, .9, -60, versatz=.12); x = 1 - e(t, 2.8, 4.0); ring.location = basis[ring.name] + W(0, 0, 150 * x); ring.rotation_euler = (0, .8 * x, 0); ring.hide_render = t < 1.2 and x > .99
        schraube(rin, t, 3.8, .9, 90, versatz=.15); y = 1 - e(t, 5.0, 5.8); stk.location = W(17, 17.6, 18.2 - 30 * y); stk.hide_render = t < 5.0
        for o in dk: o.data.bevel_factor_end = e(t, 5.4, 6.3); o.hide_render = t < 5.4
        z = 1 - e(t, 10.1, 11.1); g_box.location = W(30 * z, 4 * z, -75 * z - 170 * (1 - e(t, 5.6, 6.8))); da = t > 5.6
        for l, a in ((esp, 6.7), (opt, 7.3), (kle, 7.9)):
            w = 1 - e(t, a, a + .9)
            for o in l: o.location = basis[o.name] + W(0, 0, -95 * w); o.hide_render = t < a + .05
        for o in draht: o.data.bevel_factor_end = e(t, 8.8, 9.9); o.hide_render = t < 8.8
        box.hide_render = not da; schraube(bxs, t, 11.0, .8, -60); w = 1 - e(t, 11.6, 12.6); deckel.location = basis[deckel.name] + W(70 * w, 0, -70 * w); deckel.hide_render = t < 11.6
        fahrt(t, [(0, (230, 120, 400), (0, 0, 25), 50), (3.0, (300, 130, 300), (0, 0, 20), 52), (4.6, (330, 110, 60), (0, 0, 0), 50), (6.4, (170, 110, -330), (8, 0, -40), 50), (8.0, (100, 100, -330), (14, 0, -70), 62), (10.2, (110, 100, -330), (12, 0, -45), 58), (13.5, (230, 130, -350), (0, 0, -5), 50)])
if szene == "d":      # einsetzen, verschrauben, verkabeln
    start(NEU); ohne(stopfen); fertig_hinten(k); S_ = Stecken(); DAUER = 8.5
    def f(t):
        x = 1 - e(t, .3, 2.0); g_neu.location = W(20 * x, 12 * x, -190 * x); schraube(alt, t, 1.8, 1.2, -170, versatz=.2); S_.zu(t, 3.7, True, dauer=1.1, versatz=.34)
        fahrt(t, [(0, (330, 200, -450), (-40, 0, -60), 44), (2.4, (310, 200, -440), (-50, 0, -40), 46), (5, (250, 190, -470), (-62, -8, -20), 47), (8.5, (170, 180, -500), (-62, -4, -20), 49)])
if szene == "e":      # Strom und Daten auf dem Tisch
    start([]); tisch(True)(k); bpy.context.view_layer.update(); DAUER = 12.5; P_ = []; t0 = 1.2
    for n, fa in (("12 V", "p_rot"), ("12 V 2", "p_rot"), ("5 V", "p_or")): q = Puls(ka(n)[0], fa, t0); P_.append(q); t0 += q.dauer + .35
    d_ = ka("Displaykabel"); q = Puls(d_[0], "p_or", t0); P_.append(q); an = t0 + q.dauer
    for n, fa, a in (("Drehzahl", "p_gr", 6.9), ("GPS", "p_bl", 7.5), ("Fühler innen", "p_bl", 8.0), ("Fühler aussen", "p_bl", 8.2)): P_.append(Puls(ka(n)[0], fa, a))
    P_.append(Puls(d_[2], "p_bl", 9.0)); print("Display an bei", round(an, 2))
    # Tischkoordinaten: x rechts, y nach hinten, h hoch -> Bauteil (x, h, -(3000+y))
    TT = lambda x, y, h: (x, h, -3000 - y)
    def f(t):
        for p in P_: p.zu(t)
        zeige(6 + (t - an) * 25, 1.0 if t > an else 0.0)
        fahrt(t, [(0, TT(-200, -260, 250), TT(-190, 6, 0), 38), (2.2, TT(-160, -260, 250), TT(-140, 2, 0), 38), (5.2, TT(100, -230, 230), TT(110, -4, 0), 38), (6.6, TT(100, -230, 230), TT(115, -10, 0), 38), (9.0, TT(-46, -400, 480), TT(-46, -52, 0), 37), (12.5, TT(-44, -392, 468), TT(-44, -52, 0), 37)])
if szene == "f":      # Durchsicht im Auto
    start(NEU + ["brett"]); roentgen(k); bpy.context.view_layer.update(); DAUER = 7.5
    P_ = [Puls(o, fa, 0, tempo=130, zurueck=z, abstand=30) for n, fa, z in (("Kabel GPS", "p_bl", True), ("Fühler innen", "p_bl", True), ("Fühler außen", "p_bl", True), ("12 V zur Sicherung", "p_rot", False), ("12 V zum Wandler", "p_rot", False), ("5 V zur Box", "p_or", False), ("Drehzahl zur Box", "p_gr", False)) for o in ka(n)[:1]]
    def f(t):
        for p in P_: p.zu(t + 6)
        zeige(170 + t * 6); fahrt(t, [(0, (250, 200, 760), (-60, -10, -60), 42), (3.4, (560, 300, 520), (0, -10, -90), 46), (7.5, (610, 320, 330), (10, -10, -100), 47)])
if szene == "g":      # Kombi rein, Lenkrad dran, losfahren
    start(NEU + ["brett", "lenk"]); autokabel(k, x4=False, ende=-190); M_ = Mit(); DAUER = 16
    def f(t):
        raus_lage(1 - e(t, .5, 2.6)); M_.zu(); lenkrad(1 - e(t, 2.5, 4.1)); n = 750 + t * 25; zeige(n); tempo(V[int(min(n, len(V) - 1))])
        fahrt(t, [(0, *SCHRAEG, 43), (2.2, (300, 320, 720), (-65, 0, 60), 40), (4.4, *FAHR, 37), (7.0, (-45, 62, 330), (-50, 0, 28), 34), (16, (-22, 48, 292), (-32, 1, 28), 36)])
def bei_bild(scene, *a): f((scene.frame_current - 1) / FPS)
bpy.app.handlers.frame_change_pre.clear(); bpy.app.handlers.frame_change_pre.append(bei_bild)
sc.render.engine = 'BLENDER_EEVEE' if 'BLENDER_EEVEE' in [i.identifier for i in bpy.types.RenderSettings.bl_rna.properties['engine'].enum_items] else 'BLENDER_EEVEE_NEXT'
ee = sc.eevee; ee.taa_render_samples = next((int(a[1:]) for a in ARG if a[0] == "s" and a[1:].isdigit()), 16); ee.use_raytracing = "strahlen" in ARG
sc.render.resolution_x, sc.render.resolution_y = (1920, 1080) if "hd" in ARG else (1280, 720); sc.render.resolution_percentage = 50 if probe else 100
sc.render.fps = FPS; sc.frame_start = 1; sc.frame_end = int(DAUER * FPS); sc.frame_step = 25 if probe else 1; mess = "mess" in ARG; sc.frame_start, sc.frame_end = (100, 119) if mess else (sc.frame_start, sc.frame_end); sc.render.image_settings.file_format = 'JPEG'; sc.render.image_settings.quality = 93
sc.render.filepath = os.path.join(D, "filmbilder", ("m_" if mess else "p_" if probe else "") + szene + "_"); t0_ = time.time(); bpy.ops.render.render(animation=True); print("SZENE", szene, sc.frame_end, "Bilder", round(time.time() - t0_), "s", flush=True)
