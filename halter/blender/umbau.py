"""Bilderstrecke vom Umbau. Öffnet W124-Halter.blend, stellt Armaturenbrett, Technikbox und Kabel dazu, rendert nach umbau/ und speichert W124-Umbau.blend.
blender -b W124-Halter.blend -P umbau.py -- [probe] [01 02 ...]     Koordinaten: x rechts, y oben, z zum Fahrer (mm), wie in halter.py"""
import bpy, bmesh, os, sys, math, json, time
from mathutils import Vector, Matrix
from bpy_extras.object_utils import world_to_camera_view as w2c
D = os.path.dirname(os.path.abspath(__file__)); arg = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
sc = bpy.context.scene; sc.frame_set(425); O = bpy.data.objects; MA = bpy.data.materials; MX = -103.4
W = lambda x, y, z: Vector((x, -z, y)); DREH = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
for o in list(O):
    o.animation_data_clear() if o.animation_data else None; o.hide_render = o.hide_viewport = False
ms = MA["Bild Übersicht"]; ms.node_tree.animation_data_clear(); leucht = ms.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"]
def smlg(n):
    c = bpy.data.collections.new(n); sc.collection.children.link(c); return c
K = {k: next(c for c in bpy.data.collections if c.name.startswith(str(i + 1) + " ")) for i, k in enumerate("kombi druck disp schr orig licht".split())}
for k, n in dict(brett="7 Armaturenbrett (nach Augenmaß)", lenk="7b Lenkrad", tech="8 Technikbox (Vorschlag)", boden="9 Boden").items(): K[k] = smlg(n)
def mat(n, farbe, rau=.5, metall=0, noise=None):
    m = MA.new(n); m.use_nodes = True; t = m.node_tree; b = t.nodes["Principled BSDF"]; b.inputs["Base Color"].default_value = (*farbe, 1); b.inputs["Roughness"].default_value = rau; b.inputs["Metallic"].default_value = metall; m.diffuse_color = (*farbe, 1)
    if noise:
        g, s = noise; c = t.nodes.new("ShaderNodeTexCoord"); u = t.nodes.new("ShaderNodeBump"); u.inputs["Strength"].default_value = s; u.inputs["Distance"].default_value = .2; w = t.nodes.new("ShaderNodeTexNoise"); w.inputs["Scale"].default_value = g
        t.links.new(c.outputs["Object"], w.inputs["Vector"]); t.links.new(w.outputs[0], u.inputs["Height"]); t.links.new(u.outputs["Normal"], b.inputs["Normal"])
    return m
F = dict(brett=mat("Armaturenbrett", (.05, .055, .065), .62, 0, (1.2, .35)), leder=mat("Lenkrad", (.02, .02, .022), .45, 0, (.9, .3)), gummi=mat("Kabelmantel", (.012, .012, .014), .5), rot=mat("Kabel 12 V", (.7, .012, .01), .4), orange=mat("Kabel 5 V", (.95, .3, .01), .4),
         braun=mat("Kabel Masse", (.16, .06, .02), .45), gruen=mat("Kabel Drehzahl", (.05, .45, .06), .4), blau=mat("Kabel Daten 1", (.02, .12, .75), .4), gelb=mat("Kabel Daten 2", (.9, .65, .02), .4), weiss=mat("Kabel weiß", (.8, .8, .78), .4), lila=mat("Kabel Temperatur", (.35, .05, .5), .4),
         esp=mat("Platine ESP", (.012, .014, .02), .35), opto=mat("Platine Optokoppler", (.02, .1, .35), .4), gps=mat("Platine GPS", (.02, .16, .06), .4), keramik=mat("Keramikantenne", (.62, .5, .34), .5), zinn=mat("Lötzinn", (.75, .75, .77), .25, 1), klemme=mat("Klemme grün", (.03, .35, .1), .4),
         schwarz=mat("Gehäuse schwarz", (.015, .015, .017), .4), boden=mat("Boden", (.3, .31, .33), .95), tisch=mat("Tisch", (.7, .7, .7), .75), schnitt=MA["PETG orange (Halter)"], petg=MA["PETG orange (Halter)"], petgs=MA["PETG schwarz (Ring, Stopfen)"], stahl=MA["Stahl"], natur=MA["Stecker natur"], messing=MA["Messing"], platine=MA["Platine"], glasd=MA["Displayrahmen"], scheibe=MA["Scheibe"], maske=MA["Blende matt"], kunst=MA["Kunststoff schwarz"], chip=MA["Bauteile"])
def holz():
    m = mat("Holz", (.2, .09, .03), .25); t = m.node_tree; b = t.nodes["Principled BSDF"]; c = t.nodes.new("ShaderNodeTexCoord"); p = t.nodes.new("ShaderNodeMapping"); p.inputs["Scale"].default_value = (.008, .03, .09); w = t.nodes.new("ShaderNodeTexNoise"); w.inputs["Scale"].default_value = 3; w.inputs["Detail"].default_value = 8; r = t.nodes.new("ShaderNodeValToRGB")
    r.color_ramp.elements[0].position = .35; r.color_ramp.elements[0].color = (.045, .015, .006, 1); r.color_ramp.elements[1].position = .68; r.color_ramp.elements[1].color = (.24, .1, .035, 1)
    t.links.new(c.outputs["Object"], p.inputs[0]); t.links.new(p.outputs[0], w.inputs["Vector"]); t.links.new(w.outputs[0], r.inputs[0]); t.links.new(r.outputs[0], b.inputs["Base Color"]); return m
F["holz"] = holz()
rx = MA.new("Durchsicht"); rx.use_nodes = True; t = rx.node_tree; t.nodes.clear(); a = t.nodes.new("ShaderNodeOutputMaterial"); x = t.nodes.new("ShaderNodeMixShader"); tr = t.nodes.new("ShaderNodeBsdfTransparent"); e = t.nodes.new("ShaderNodeEmission"); e.inputs[0].default_value = (.12, .2, .32, 1); l = t.nodes.new("ShaderNodeLayerWeight"); l.inputs[0].default_value = .25; q = t.nodes.new("ShaderNodeMath"); q.operation = 'MULTIPLY_ADD'; q.inputs[1].default_value = .55; q.inputs[2].default_value = .07
t.links.new(l.outputs["Facing"], q.inputs[0]); t.links.new(q.outputs[0], x.inputs[0]); t.links.new(tr.outputs[0], x.inputs[1]); t.links.new(e.outputs[0], x.inputs[2]); t.links.new(x.outputs[0], a.inputs[0])
if hasattr(rx, "surface_render_method"): rx.surface_render_method = 'BLENDED'
def link(ob, k):
    for q in list(ob.users_collection): q.objects.unlink(ob)
    (K[k] if isinstance(k, str) else k).objects.link(ob); return ob
def rein(datei, name, k, m):
    bpy.ops.wm.stl_import(filepath=os.path.join(D, "teile", datei + ".stl")); ob = bpy.context.selected_objects[0]; ob.name = ob.data.name = name; me = ob.data; me.transform(DREH @ ob.matrix_world); ob.matrix_world = Matrix()
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-3); bm.to_mesh(me); bm.free()
    me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.set_sharp_from_angle(angle=math.radians(28)); me.materials.clear(); me.materials.append(F[m]); return link(ob, k)
def glatt(ob, w=.5):
    me = ob.data; me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.set_sharp_from_angle(angle=w); return ob
def kasten(n, k, m, x, y, z, bx, by, bz, fase=.6, eltern=None):
    """Mitte x,y,z, Größe bx,by,bz in Bauteil-Koordinaten"""
    bpy.ops.mesh.primitive_cube_add(size=1, location=W(x, y, z)); o = bpy.context.object; o.name = n; o.data.transform(Matrix.Diagonal((bx, bz, by, 1))); o.data.materials.append(F[m])
    f = o.modifiers.new("Fase", "BEVEL"); f.width = fase; f.segments = 3; link(o, k); glatt(o, .7); o.parent = eltern; return o
def zyl(n, k, m, a, b, r, eltern=None):
    a, b = W(*a), W(*b); bpy.ops.mesh.primitive_cylinder_add(vertices=48, radius=r, depth=(b - a).length, location=(a + b) / 2); o = bpy.context.object; o.name = n; o.rotation_euler = (b - a).to_track_quat('Z', 'Y').to_euler(); o.data.materials.append(F[m]); link(o, k); glatt(o); o.parent = eltern; return o
def kabel(n, k, m, punkte, r=1.0, roh=False):
    c = bpy.data.curves.new(n, 'CURVE'); c.dimensions = '3D'; c.bevel_depth = r; c.bevel_resolution = 4; c.resolution_u = 16; c.use_fill_caps = True; s = c.splines.new('BEZIER'); s.bezier_points.add(len(punkte) - 1)
    for p, q in zip(s.bezier_points, punkte): p.co = Vector(q) if roh else W(*q); p.handle_left_type = p.handle_right_type = 'AUTO'
    c.materials.append(F[m]); o = O.new(n, c); return link(o, k)
# ---- Griffe
gk = O.new("GRIFF Kombi ganz", None); K["kombi"].objects.link(gk)
g_orig, g_disp, g_neu = O["GRIFF Original"], O["GRIFF Display"], O["GRIFF Neue Einheit"]
s_alt = O["Originalschrauben"]; stopfen = O["STOPFEN Uhrknopf (PETG)"]; halter = O["HALTER (PETG)"]; ring = O["RING schwarz (PETG)"]; s_disp = O["4x M2x6 Display"]; s_ring = O["3x M2x8 Ring"]
kombi_teile = [o for o in K["kombi"].objects if o is not gk]
for o in kombi_teile + [s_alt, stopfen, g_orig, g_neu]: o.parent = gk
g_orig.location = g_neu.location = (0, 0, 0); g_orig.rotation_euler = (0, 0, 0)
# Halter neu laden (hat jetzt die zwei Schraubpunkte für die Box)
n = rein("halter", "HALTER neu", "druck", "petg"); halter.data = n.data; halter.location = (0, 0, 0); bpy.data.objects.remove(n)
# ---- Technikbox
g_box = O.new("GRIFF Technikbox", None); K["tech"].objects.link(g_box); g_box.parent = g_neu
box = rein("technikbox", "TECHNIKBOX (PETG)", "tech", "petg"); deckel = rein("technikdeckel", "DECKEL Technikbox (PETG)", "tech", "petg"); s_box = rein("schraube_box", "2x M2x6 Box", "tech", "stahl")
inhalt = [rein(d, n, "tech", m) for d, n, m in (("esp_platine", "ESP32-C3 Platine", "esp"), ("esp_usb", "ESP32-C3 USB-C", "stahl"), ("esp_chip", "ESP32-C3 Chip", "chip"), ("esp_antenne", "ESP32-C3 Antenne", "weiss"), ("esp_loet", "ESP32-C3 Stifte", "zinn"), ("opto_platine", "Optokoppler Platine", "opto"), ("opto_chip", "Optokoppler PC817", "chip"), ("opto_klemme", "Optokoppler Klemmen", "klemme"), ("klemmleiste", "Klemmleiste", "schwarz"))]
for i in range(8): inhalt.append(zyl(f"Klemmschraube {i}", "tech", "zinn", (-18 + 5.15 * i, -17.9, -12.4), (-18 + 5.15 * i, -17.9, -12.8), 1.7))
KB = [("rot", 1), ("braun", 2)]
def innenkabel(k):
    a = []
    kz = lambda i: (-18 + 5.15 * i, -14.6, -10.5)
    for m, p in (("orange", [kz(1), (-10, -8, -13), (0, -3, -13), (3.4, 4.6, -8.4)]), ("braun", [kz(2), (-5, -8, -13.5), (3, -3, -13), (6, 4.6, -8.4)]), ("gruen", [(-4.6, 15, -11), (0, 18, -13.5), (5, 22.4, -12), (13.6, 20, -8.4)]), ("blau", [(11, 4.6, -8.4), (11, -1, -12), (7, -6, -9), (4, -9, -3)]), ("gelb", [(13.6, 4.6, -8.4), (14, -2, -12), (9, -8, -9), (6, -10, -3)]),
                 ("orange", [kz(4), (3, -11, -12), (0, -9, -7), (-1, -8, -3)]), ("braun", [kz(3), (-2, -11, -12), (-4, -9, -7), (-4, -8, -3)]), ("weiss", [(16, 4.6, -8.4), (17, -3, -13), (16, -10, -12), kz(6)]), ("lila", [(18.7, 4.6, -8.4), (20, -3, -13), (20, -10, -12), kz(7)])): a.append(kabel("Draht in der Box", k, m, p, .55))
    return a
draht = innenkabel("tech")
for o in [box, deckel, s_box] + inhalt + draht: o.parent = g_box
# ---- Armaturenbrett
brett = [rein(d, n, "brett", m) for d, n, m in (("dash_brett", "Armaturenbrett", "brett"), ("dash_gitter", "Lüftungsgitter", "kunst"), ("dash_holz", "Holzblende", "holz"), ("dash_radio", "Radioschacht", "schwarz"), ("dash_knoepfe", "Schalter", "kunst"))]
g_lenk = O.new("GRIFF Lenkrad", None); K["lenk"].objects.link(g_lenk)
for d, n in (("lenkrad_kranz", "Lenkradkranz"), ("lenkrad_nabe", "Lenkradnabe"), ("lenksaeule", "Lenksäule")): rein(d, n, "lenk", "leder").parent = g_lenk
g_lenk.location = W(MX, -62, 300); g_lenk.rotation_euler = (math.radians(-24), 0, 0)
bod = kasten("Boden", "boden", "boden", 0, -69.3, 0, 6000, 10, 6000, .1)
# ---- Kabelsätze
def fassungen(k, orte, ziel, eltern, tiefe=0):
    for i, (x, y) in enumerate(orte):
        zyl("Lampenfassung", k, "weiss", (x, y, -1), (x, y, -13), 4.9, eltern); zyl("Lampenfassung", k, "weiss", (x, y, -2.6), (x, y, -4.4), 6.6, eltern)
        for s in (-1, 1): kabel("Lampenkabel", k, "gummi" if s < 0 else "weiss", [eltern.matrix_world @ W(x + 1.6 * s, y, -12), eltern.matrix_world @ W(x + 1.6 * s, y - 6, -26), Vector(W(*ziel)) + Vector((8 * s + (x - ziel[0]) * .25, 0, 3 * i % 7))], .8, True)
LR = [(50.1 - 20.35 * i, -54.8) for i in range(6)]
def autokabel(k, x4=True, ende=-190, lampen=True, welle=True):
    """Kabel vom Auto an die Rückseite des Kombis; folgt der Lage des Kombis"""
    P = lambda *p: gk.matrix_world @ W(*p); E = lambda *p: W(*p); bpy.context.view_layer.update()
    if welle:
        kabel("Tachowelle", k, "gummi", [P(MX, 2, -40), P(MX, 2, -62), E(MX + 5, 0, ende * .72), E(MX + 20, -8, ende)], 5.5, True); q = zyl("Überwurfmutter Tachowelle", k, "messing", (MX, 2, -24), (MX, 2, -42), 9.5, gk)
    q = zyl("Rundstecker Auto", k, "schwarz", (-198.8, 14, -20), (-198.8, 14, -38), 12.6, gk); kabel("Kabelbaum rund", k, "gummi", [P(-198.8, 14, -36), P(-196, 10, -60), E(-170, -10, ende * .75), E(-140, -20, ende)], 5, True)
    if x4:
        kasten("Stecker X4 vom Auto", k, "natur", -36, 5, -17, 8.5, 18.5, 15, .6, gk)
        for m, y in (("gruen", 10), ("rot", 0)): kabel("Kabel X4", k, m, [P(-36, y, -24), P(-36, y - 2, -42), E(-52, -12 + y / 3, ende * .7), E(-80, -20 + y / 3, ende)], 1.2, True)
        kasten("Stecker Uhr", k, "natur", -4, -28, -16, 8, 5, 12, .5, gk); kabel("Kabel Uhr", k, "weiss", [P(-4, -28, -21), P(-6, -30, -40), E(-50, -25, ende * .7), E(-85, -28, ende)], 1.1, True)
    if lampen: fassungen(k, LR + [(LINKS_X - (x - 0) , y) for x, y in LR], (-90, -50, ende), gk)
LINKS_X = -206.8
def dup(obs, M, k):
    a = []
    bpy.context.view_layer.update()
    for o in obs: c = o.copy(); c.parent = None; c.matrix_world = M @ o.matrix_world; K[k].objects.link(c); a.append(c)
    return a
def gps(k, M):
    a = [kasten("GPS Platine", k, "gps", 0, 0, 0, 28, 1.6, 28, .3), kasten("GPS Antenne", k, "keramik", 0, 3.2, 0, 25, 4.4, 25, .5), kasten("GPS Silberfläche", k, "zinn", 0, 5.5, 0, 18, .3, 18, .1), kasten("GPS Stecker", k, "natur", 0, -2, 12, 9, 2.8, 5, .3)]
    bpy.context.view_layer.update()
    for o in a: o.matrix_world = M @ o.matrix_world
def fuehler(k, ort, richt, r=3):
    v = Vector(richt).normalized(); p = Vector(ort); q = p + v * 48; zyl("Fühler Metallhülse", k, "stahl", p, q, r); zyl("Fühler Tülle", k, "gummi", p - v * 6, p + v * 2, r * .9)
# ---- Bilder
A = {}
def kam(ort, ziel, brenn=50, ortho=None):
    q = bpy.data.cameras.new("Bild"); o = O.new("Bild", q); o.location = W(*ort); o.rotation_euler = (W(*ziel) - W(*ort)).to_track_quat('-Z', 'Y').to_euler(); q.lens = brenn; q.clip_start = 1; q.clip_end = 9000
    if ortho: q.type = 'ORTHO'; q.ortho_scale = ortho
    K["licht"].objects.link(o); return o
def bild(nr, name, zeigen, kamera, marken, vorher=None, hintergrund=None):
    if wahl and nr not in wahl: return
    t0 = time.time()
    # Grundstellung
    gk.location = (0, 0, 0); gk.rotation_euler = (0, 0, 0); g_orig.location = g_neu.location = g_box.location = g_disp.location = (0, 0, 0); g_orig.rotation_euler = g_neu.rotation_euler = (0, 0, 0)
    for o, p in grund.items(): O[o].location = p
    for o in [ring, s_ring, s_disp, halter, deckel, s_box, box, stopfen, s_alt] + inhalt + draht: o.hide_render = False
    leucht.default_value = 1.0; O["Licht hinten links"].hide_render = False
    k = smlg("Kabel " + nr); K["bild"] = k
    if vorher: vorher(k)
    for a, c in K.items():
        if a != "licht": c.hide_render = a not in zeigen + ["bild"]
    for c in bpy.data.collections:
        if c.name.startswith("Kabel ") and c is not k: c.hide_render = True
    kamera.name = f"Bild {nr}"; kamera.data.name = kamera.name; sc.camera = kamera; bpy.context.view_layer.update()
    out = []
    for text, p, seite in marken:
        v = Vector(p) if isinstance(p, Vector) else W(*p); c = w2c(sc, kamera, v); out.append(dict(text=text, x=c.x, y=1 - c.y, seite=seite))
    A[nr] = dict(name=name, marken=out); json.dump(A[nr], open(os.path.join(D, "umbau", nr + ".json"), "w"), ensure_ascii=False)
    sc.render.filepath = os.path.join(D, "umbau", nr + ".png"); bpy.ops.render.render(write_still=True); print("BILD", nr, name, round(time.time() - t0, 1), "s", flush=True)
grund = {o.name: o.location.copy() for o in (ring, s_ring, s_disp, deckel, s_box, box, stopfen, s_alt)}
wahl = [a for a in arg if a[:2].isdigit()]; os.makedirs(os.path.join(D, "umbau"), exist_ok=True)
sc.render.engine = 'CYCLES'; cy = sc.cycles; cy.samples = 24 if "probe" in arg else 128; cy.use_denoising = True; sc.render.resolution_x, sc.render.resolution_y = 1600, 1000; sc.render.resolution_percentage = 50 if "probe" in arg else 100
try:
    p = bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type = 'METAL'; p.get_devices()
    for d in p.devices: d.use = d.type == 'METAL'
    cy.device = 'GPU'
except Exception as ex: print("GPU", ex)
l = bpy.data.lights.new("Licht Tisch", "AREA"); l.energy = 5e6; l.size = 500; lt = O.new("Licht Tisch", l); lt.location = (-250, 3350, 700); lt.rotation_euler = (Vector((-40, 3000, 0)) - lt.location).to_track_quat("-Z", "Y").to_euler(); K["licht"].objects.link(lt)
cy.transparent_max_bounces = 24
def sicht(o, an): o.hide_render = not an
ALT = ["kombi", "schr", "orig"]; NEU = ["kombi", "schr", "druck", "disp", "tech"]
def nur_alt(k=None):
    for o in (stopfen, s_disp, s_ring): sicht(o, False)
FAHRER = lambda: kam((MX + 26, 215, 760), (MX + 36, -30, 40), 37)
bild("01", "Vorher: alles original", ALT + ["brett", "lenk"], FAHRER(), [("Drehzahlmesser und Uhr:\ndas kommt raus", (12, 34, 30), "r"), ("Tacho mit echtem\nKilometerstand bleibt", (MX - 20, 38, 30), "o"), ("Tank, Wasser, Öl bleibt", (-222, 22, 30), "l")], nur_alt)
def raus2(k): nur_alt(); gk.location = W(0, 26, 215); gk.rotation_euler = (math.radians(-8), 0, math.radians(10)); autokabel(k, ende=-120)
bild("02", "Kombi aus dem Armaturenbrett ziehen", ALT + ["brett"], kam((360, 330, 680), (-62, 2, 90), 41), [("Kombi kommt nach vorne raus,\nLenkrad hier ausgeblendet", (-90, 92, 232), "o"), ("Kabel hinten abstecken", (0, 0, 60), "r")], raus2)
def hint3(k): nur_alt(); autokabel(k, ende=-150)
HI = lambda b=50: kam((250, 190, -470), (-62, -8, -20), b)
bild("03", "Original von hinten", ALT, HI(), [("3-poliger Stecker:\n12 Volt und Drehzahl", (-36, 5, -20), "o"), ("Stecker für die Uhr", (-4, -28, -20), "u"), ("Tachowelle", (MX, 2, -34), "o"), ("Rundstecker:\nLampen, Masse", (-198, 14, -34), "r"), ("Lampenfassungen", (50.1, -54.8, -10), "l"), ("5 Schrauben\nhalten die Einheit", (53.4, 12.6, -5), "l")], hint3)
def raus4(k): nur_alt(); g_orig.location = W(20, 12, -125); s_alt.location = grund[s_alt.name] + W(0, 0, -215)
bild("04", "Alte Einheit nach hinten rausnehmen", ALT, kam((330, 210, -430), (-60, 0, -50), 44), [("5 Schrauben raus", (53.4, 12.6, -222), "u"), ("Drehzahlmesser und Uhr\nam Stück, nichts zerlegen", (30, 40, -120), "o"), ("Tacho und Kilometerstand\nbleiben unberührt", (MX, 30, -18), "r")], raus4)
def neben(k): O["Licht hinten links"].hide_render = True; g_orig.location = W(-82, 0, 0); g_neu.location = W(82, 0, 0); g_orig.rotation_euler = (0, 0, .16); g_neu.rotation_euler = (0, 0, -.16); sicht(s_alt, False); sicht(stopfen, False)
bild("05", "Alt und neu", ["orig", "druck", "disp", "tech", "schr", "boden"], kam((30, 95, 480), (0, 2, 0), 47), [("Alt: Drehzahlmesser + Uhr\n→ Schublade", (-82, 44, 28), "o"), ("Neu: rundes Display", (82, 40, 29), "o"), ("die gleichen 6 Löcher\nfür die Warnlampen", (62, -54.8, 9), "u")], neben)
def explo(k):
    ring.location = grund[ring.name] + W(0, 0, 105); s_ring.location = grund[s_ring.name] + W(0, 0, 128); g_disp.location = W(0, 0, 62); s_disp.location = grund[s_disp.name] + W(0, 0, -34); g_box.location = W(0, 0, -72)
    for o in inhalt + draht: o.location = W(0, 0, -34)
    deckel.location = grund[deckel.name] + W(0, 0, -72); sicht(s_alt, False); sicht(stopfen, False)
def wieder():
    for o in inhalt + draht: o.location = (0, 0, 0)
bild("06", "Die neue Einheit in Einzelteilen", ["druck", "disp", "tech", "schr"], kam((400, 170, 300), (0, 0, -2), 45), [("Ring", (0, 47, 133), "o"), ("Display", (0, 36, 88), "o"), ("Halter", (0, 54, 0), "o"), ("Technikbox", (10, 24, -80), "o"), ("ESP32-C3 und\nOptokoppler", (20, 5, -118), "u"), ("Deckel", (15, 24, -160), "o")], explo); wieder()
def rein7(k): g_neu.location = W(20, 12, -125); s_alt.location = grund[s_alt.name] + W(0, 0, -215)
bild("07", "Neue Einheit von hinten einsetzen", NEU, kam((330, 210, -430), (-60, 0, -50), 44), [("die 5 alten Schrauben\nwieder rein", (53.4, 12.6, -222), "u"), ("Halter mit Display\nund Technikbox", (30, 40, -128), "o"), ("Tacho bleibt, wie er war", (MX, 30, -18), "r")], rein7)
def fertig_hinten(k, ende=-150):
    autokabel(k, x4=False, ende=ende)
    kasten("Wandler 12 auf 5 V (Größe angenommen)", k, "schwarz", 78, -4, -62, 46, 27, 14, 1.5); 
    kasten("Stecker X4 vom Auto", k, "natur", -44, 44, -46, 18, 8.5, 15, .6)
    kabel("X4 Rot", k, "rot", [(-48, 44, -52), (-52, 44, -80), (-70, 20, -120), (-95, 5, ende)], 1.2); kabel("X4 Grün", k, "gruen", [(-41, 44, -52), (-44, 43, -80), (-62, 16, -120), (-88, 0, ende)], 1.2)
    kabel("Drehzahl zur Box", k, "gruen", [(-41, 44, -40), (-40, 40, -30), (-35, 0, -24), (-26, -30, -22), (-15, -30, -14), (-14, -22, -13)], 1.0)
    kabel("12 V zur Sicherung", k, "rot", [(-48, 44, -40), (-44, 58, -34), (-10, 56, -36), (14, 50, -40)], 1.2); zyl("Sicherungshalter", k, "rot", (12, 50.5, -40), (44, 42, -48), 5); kabel("12 V zum Wandler", k, "rot", [(43, 42, -48), (70, 36, -54), (112, 20, -62), (101, -2, -62)], 1.2)
    kabel("Masse vom Auto", k, "braun", [(101, -9, -62), (118, -20, -74), (60, -36, -110), (-60, -20, ende)], 1.2)
    for m, dy, dz in (("orange", 1, 0), ("braun", -3, 1)): kabel("5 V zur Box", k, m, [(56, -4 + dy, -62 + dz), (44, -8 + dy, -58), (22, -38 + dy, -36), (2, -36, -18 + dz), (1.5 * (1 if m == "orange" else -1), -22, -13)], 1.1)
    kabel("Kabel GPS", k, "gummi", [(14, -21, -12), (16, -34, -17), (44, -33, -30), (70, 28, -40), (62, 62, -80), (30, 75, ende)], 1.9); kabel("Kabel Fühler", k, "gummi", [(15.5, -21, -14), (18, -37, -20), (20, -44, -60), (10, -60, ende)], 1.9)
bild("08", "Neu verkabelt, von hinten", NEU, HI(47), [("Technikbox mit ESP32", (8, 24, -17), "o"), ("Stecker vom Auto:\n12 Volt und Drehzahl", (-44, 48, -46), "o"), ("Sicherung", (28, 46, -44), "o"), ("Wandler:\naus 12 V werden 5 V", (84, -16, -66), "u"), ("zu den\nTemperaturfühlern", (19, -44, -50), "u"), ("zum GPS", (60, 55, -66), "o"), ("Tachowelle wieder dran", (MX, 2, -34), "r")], fertig_hinten)
def rein9(k): gk.location = W(0, 26, 215); gk.rotation_euler = (math.radians(-8), 0, math.radians(10)); sicht(stopfen, True); autokabel(k, x4=False, ende=-120); P = lambda *p: gk.matrix_world @ W(*p); [kabel("Kabel neu", k, m, [P(x, -14, -14), P(x, -18, -40), W(-40 + x, -10, -20), W(-70, -10, -120)], 1.2, True) for m, x in (("rot", 14), ("gruen", 0), ("gummi", -14))]
bild("09", "Kombi wieder einstecken und reinschieben", NEU + ["brett"], kam((360, 330, 680), (-62, 2, 90), 41), [("Display ist schon\nim Kombi verschraubt", (0, 47, 232), "o"), ("Kabel wieder dran", (0, 0, 60), "r")], rein9)
bild("10", "Nachher: Display im Armaturenbrett", NEU + ["brett", "lenk"], FAHRER(), [("dein Display", (14, 30, 28), "r"), ("Tacho und Kilometerstand\nwie vorher", (MX - 20, 38, 30), "o")], lambda k: sicht(s_ring, True))
def offen(k): deckel.location = grund[deckel.name] + W(62, 6, -20); sicht(s_alt, False); sicht(stopfen, False)
bild("11", "In der Technikbox", ["druck", "disp", "tech"], kam((62, 66, -250), (20, 1, -10), 50), [("ESP32-C3:\nder kleine Rechner", (9.5, 12, -9), "o"), ("USB-C zum\nAufspielen", (25.5, 12, -11), "o"), ("Optokoppler: schützt den\nESP vor dem Zündsignal", (-13, 12, -11), "r"), ("Klemmen für die Kabel", (-10, -18, -13), "r"), ("Durchgang zum Display", (4, -9, -5), "u"), ("Deckel", (70, -6, -37), "u")], offen)
def st12(k):
    sicht(s_alt, False); sicht(stopfen, False); q = kasten("Stecker 12-polig", k, "weiss", 0, 0, 0, 15, 6, 4.5, .4); q.location = W(17, 17.6, 18.2); q.rotation_euler = (0, math.radians(45), 0)
    for i, (m, dx) in enumerate((("orange", -3), ("braun", -1), ("blau", 1), ("gelb", 3))): kabel("Kabel Display", k, m, [(15.5 + dx * .7, 16 - dx * .7, 17), (10 + dx, 9 - dx * .5, 9), (6 + dx, 0, 1), (4 + dx, -6, -14), (5 + dx * 1.3, -16, -36), (12 + dx * 1.4, -30, -56)], .8)
bild("12", "Kabel zum Display", ["druck", "disp"], kam((95, 60, -215), (3, 1, 5), 62), [("12-poliger Stecker\nam Display", (16, 18, 18), "l"), ("5 Volt (orange)\nund Masse (braun)", (0.5, -6, -14), "r"), ("2 Datenkabel\nvom ESP", (6.5, -16, -36), "l"), ("4 kleine Schrauben M2\nhalten das Display", (-29.5, 13.18, 0), "r")], st12)
# Tischbild: alles ausgebreitet
T = Matrix.Translation((0, 3000, 0)); TP = lambda x, y, h=1.2: Vector((x, 3000 + y, h))
def tisch(alles):
    def f(k):
        kb = lambda n, m, p, r=1.3: kabel(n, k, m, [TP(*q) for q in p], r, True)
        def ks(n, m, x, y, h, bx, by, bh, fase=1): o = kasten(n, k, m, 0, 0, 0, bx, bh, by, fase); o.location = TP(x, y, h + bh / 2); return o
        ks("Tisch", "tisch", 0, 0, -10, 5000, 5000, 10, .1)
        U = T @ Matrix.Translation((62, 0, 0)) @ Matrix.Rotation(math.pi, 4, 'Z') @ Matrix.Rotation(math.pi / 2, 4, 'X') @ Matrix.Translation((0, -2.5, 0)); dup([box, s_box] + inhalt + draht, U, "bild")
        V = T @ Matrix.Translation((185, 6, 0)) @ Matrix.Rotation(-math.pi / 2, 4, 'X') @ Matrix.Translation((0, 26.6, 0)); V = Matrix.Translation((0, 0, 8.6)) @ V; dup(list(K["disp"].objects)[:], V, "bild")
        # Autostecker, Sicherung, Wandler
        ks("Stecker X4 vom Auto", "natur", -262, 30, 0, 22, 20, 9); kb("Kabelbaum Auto", "gummi", [(-340, 44, 5), (-300, 36, 5), (-272, 30, 5)], 5)
        kb("12 V", "rot", [(-251, 34, 4), (-225, 38, 2), (-205, 30, 5)]); o = zyl("Sicherungshalter", k, "rot", (0, 0, 0), (0, 0, 1), 1); bpy.data.objects.remove(o)
        ks("Sicherungshalter", "rot", -186, 26, 0, 40, 13, 12, 4); kb("12 V 2", "rot", [(-166, 26, 5), (-140, 16, 2), (-112, 8, 6)])
        ks("Wandler", "schwarz", -84, 2, 0, 56, 32, 16, 2)
        kb("Masse", "braun", [(-300, -34, 2), (-240, -40, 2), (-160, -20, 2), (-112, -4, 6)]); o = ks("Kabelöse Masse", "messing", -306, -34, 0, 14, 12, 1.5, .5)
        kb("5 V", "orange", [(-56, 6, 6), (-30, -10, 2), (20, -38, 2), (58, -40, 3), (62, -24, 5)], 1.3); kb("Masse 5 V", "braun", [(-56, -3, 6), (-30, -20, 2), (22, -44, 2), (62, -46, 3), (65, -24, 5)], 1.3)
        for i, m in enumerate(("orange", "braun") if not alles else ("orange", "braun", "blau", "gelb")): kb("Displaykabel", m, [(80, 6 - i * 2.4, 4), (100, 22 - 3 * i, 2), (125, 24 - 3 * i, 2), (152, 12 - 3 * i, 5)], 1.1)
        if alles:
            kb("Drehzahl", "gruen", [(-251, 26, 4), (-232, 4, 2), (-190, -58, 2), (-60, -70, 2), (20, -62, 2), (48, -44, 3), (48, -24, 5)])
            gps("bild", T @ Matrix.Translation((10, -150, 6)) @ Matrix.Rotation(math.pi, 4, 'Z')); kb("GPS", "gummi", [(10, -136, 3), (14, -110, 2), (60, -80, 2), (75, -50, 3), (75, -24, 5)], 2)
            for x, n in ((90, "innen"), (130, "aussen")):
                o = zyl("Fühler Hülse", k, "stahl", (0, 0, 0), (0, 0, 48), 3); o.location = TP(x, -150, 3.2); o.rotation_euler = (math.pi / 2, 0, 0); kb("Fühler " + n, "gummi", [(x, -127, 3), (x - 2, -100, 2), (90 + (x - 90) * .3, -66, 2), (78, -44, 3), (77.5, -24, 5)], 1.8)
    return f
TK = lambda: (lambda o: (setattr(o, "location", TP(-62, -400, 480)), setattr(o, "rotation_euler", (TP(-62, -20, 0) - TP(-62, -400, 480)).to_track_quat('-Z', 'Y').to_euler()), o)[2])(kam((0, 0, 0), (0, 0, 1), 37))
bild("13", "Woher der Strom kommt", [], TK(), [("1. Stecker vom alten\nDrehzahlmesser: 12 Volt", TP(-262, 34, 9), "o"), ("2. Sicherung", TP(-186, 30, 12), "o"), ("3. Wandler macht\naus 12 V → 5 V", TP(-84, 8, 16), "o"), ("4. Technikbox\nmit ESP32", TP(62, 24, 12), "o"), ("5. Display bekommt\nseine 5 V aus der Box", TP(190, 30, 10), "o"), ("Masse vom Auto\n(braunes Kabel)", TP(-240, -40, 3), "u"), ("5 Volt", TP(20, -38, 3), "u")], tisch(False))
bild("14", "Alles zusammengesteckt", [], TK(), [("12 V und Drehzahl\nvom Auto", TP(-262, 34, 9), "o"), ("GPS: Tempo\nund Uhrzeit", TP(6, -152, 12), "u"), ("Fühler innen", TP(90, -166, 6), "u"), ("Fühler außen", TP(130, -166, 6), "u"), ("Drehzahl (grün)", TP(-150, -67, 3), "u"), ("Strom rein:\n12 V → 5 V", TP(-84, 8, 16), "o"), ("ESP32 rechnet", TP(50, 14, 10), "o"), ("Display zeigt an", TP(188, 32, 10), "o")], tisch(True))
def roentgen(k):
    fertig_hinten(k, -190); gps("bild", Matrix.Translation(W(30, 74, -205)))
    for o in brett: o.data.materials[0] = rx
    for o in kombi_teile:
        if o.name in ("Gehäuse und Haube", "Blende"): o["alt"] = o.data.materials[0].name; o.data.materials[0] = rx
    kabel("Fühler innen", k, "lila", [(10, -60, -190), (60, -100, -150), (105, -120, -60), (106, -104, 30)], 2.2); fuehler("bild", (106, -100, 34), (0, 1, .1)); kabel("Fühler außen", k, "blau", [(10, -60, -190), (0, -90, -260), (-60, -120, -420), (-120, -130, -640)], 2.2); fuehler("bild", (-120, -130, -646), (-.3, -.1, -1))
bild("15", "Wo was im Auto sitzt", NEU + ["brett"], kam((520, 330, 640), (-10, -14, -90), 45), [("GPS oben unter\ndem Armaturenbrett", (30, 80, -205), "o"), ("Technikbox mit ESP32\nhinter dem Display", (22, 22, -12), "u"), ("Wandler und Sicherung", (101, -4, -62), "r"), ("Fühler innen", (106, -70, 38), "r"), ("Kabel zum Fühler außen,\nvorne an der Stoßstange", (-120, -130, -640), "o")], roentgen)
for o in brett: o.data.materials[0] = {"Armaturenbrett": F["brett"], "Holzblende": F["holz"], "Radioschacht": F["schwarz"]}.get(o.name, F["kunst"])
for o in kombi_teile:
    if "alt" in o: o.data.materials[0] = MA[o["alt"]]
def schnitt(k):
    for d, m in (("wand", "kunst"), ("maske", "maske"), ("glas", "scheibe"), ("halter", "petg"), ("ring", "petgs"), ("box", "petg"), ("deckel", "petg"), ("display_glas", "glasd"), ("display_platine", "platine"), ("display_rest", "chip")): rein("schnitt_" + d, "Schnitt " + d, k, m)
    dup([o for o in inhalt if "Opto" in o.name or "leiste" in o.name], Matrix(), "bild")
bild("16", "Schnitt von der Seite", [], kam((600, 0, 14), (0, 0, 14), 50, 232), [("Scheibe", (0, 20, 38), "l"), ("Ring", (0, 41, 27.8), "l"), ("Display", (0, -10, 25), "l"), ("Halter", (0, -40, -1.2), "u"), ("Technikbox", (0, 24, -10), "r"), ("diese Seite schaut\nzum Fahrer", (0, -44, 38), "l"), ("steht 16,5 mm nach hinten:\nPlatz im Auto noch prüfen", (0, -8, -16.5), "r")], schnitt)
bpy.context.preferences.filepaths.save_version = 0
if not wahl:
    for k, c in K.items(): c.hide_render = False
    gk.location = (0, 0, 0); gk.rotation_euler = (0, 0, 0); g_orig.location = W(0, 0, 0); g_neu.location = W(0, 0, 0)
    bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(D, "W124-Umbau.blend"), compress=True)
