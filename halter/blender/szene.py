"""Baut W124-Halter.blend aus teile/ und texturen/. Aufruf:
blender -b --factory-startup -P szene.py -- [bilder] [film]    1 Blender-Einheit = 1 mm, Vorderansicht (Ziffernblock 1) = Blick des Fahrers"""
import bpy, os, sys, math, json
from mathutils import Vector, Matrix
D = os.path.dirname(os.path.abspath(__file__)); arg = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
H, GLAS, KNOPF = 28.5, 26.6, (-50, -35)
MITTE, LINKS = (-103.4, 2.0), (-206.8, 0.0)
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
sc.unit_settings.system = 'METRIC'; sc.unit_settings.scale_length = 0.001; sc.unit_settings.length_unit = 'MILLIMETERS'
W = lambda x, y, z: Vector((x, -z, y))            # Bauteil-Koordinaten -> Blender
DREH = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
def sammlung(n):
    c = bpy.data.collections.new(n); sc.collection.children.link(c); return c
K = {k: sammlung(n) for k, n in dict(kombi="1 Kombi (nachempfunden)", druck="2 DRUCKEN", disp="3 Display", schr="4 Schrauben", orig="5 Original, kommt raus", licht="6 Licht und Kamera").items()}

def mat(n, farbe, rau=.5, metall=0, **k):
    m = bpy.data.materials.new(n); m.use_nodes = True; b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*farbe, 1); b.inputs["Roughness"].default_value = rau; b.inputs["Metallic"].default_value = metall
    for a, v in k.items(): b.inputs[a].default_value = v
    m.diffuse_color = (*farbe, 1); m.roughness = rau; m.metallic = metall; return m
def rauh(m, groesse, staerke, wand=False):
    t = m.node_tree; b = t.nodes["Principled BSDF"]; c = t.nodes.new("ShaderNodeTexCoord"); u = t.nodes.new("ShaderNodeBump"); u.inputs["Strength"].default_value = staerke; u.inputs["Distance"].default_value = .2
    if wand:   # Druckschichten, quer zur Druckrichtung (Y)
        w = t.nodes.new("ShaderNodeTexWave"); w.bands_direction = 'Y'; w.inputs["Scale"].default_value = groesse; t.links.new(c.outputs["Object"], w.inputs["Vector"]); t.links.new(w.outputs["Fac"], u.inputs["Height"])
    else:
        w = t.nodes.new("ShaderNodeTexNoise"); w.inputs["Scale"].default_value = groesse; t.links.new(c.outputs["Object"], w.inputs["Vector"]); t.links.new(w.outputs[0], u.inputs["Height"])
    t.links.new(u.outputs["Normal"], b.inputs["Normal"]); return m
def bild(n, datei, leucht=0, rau=.6):
    m = mat(n, (1, 1, 1), rau); t = m.node_tree; b = t.nodes["Principled BSDF"]; i = t.nodes.new("ShaderNodeTexImage")
    i.image = bpy.data.images.load(os.path.join(D, "texturen", datei)); t.links.new(i.outputs[0], b.inputs["Base Color"])
    if leucht: t.links.new(i.outputs[0], b.inputs["Emission Color"]); b.inputs["Emission Strength"].default_value = leucht
    return m
M = dict(
    kunst=rauh(mat("Kunststoff schwarz", (.018, .018, .02), .55), 3, .25), maske=rauh(mat("Blende matt", (.028, .028, .03), .6), 4, .15), weiss=mat("Kunststoff weiss", (.72, .71, .66), .45),
    petg=rauh(mat("PETG orange (Halter)", (.9, .25, .03), .38), 1.6, .12, True), petgs=rauh(mat("PETG schwarz (Ring, Stopfen)", (.012, .012, .013), .7), 1.6, .1, True),
    blech=mat("Blech verzinkt", (.62, .63, .6), .28, 1), messing=mat("Messing", (.72, .5, .2), .3, 1), stahl=mat("Stahl", (.6, .6, .62), .25, 1), huelse=mat("Hülse gelb verzinkt", (.66, .55, .3), .25, 1),
    platine=mat("Platine", (.01, .025, .06), .45), glas_d=mat("Displayrahmen", (.01, .01, .012), .15), chip=mat("Bauteile", (.03, .03, .032), .5), natur=mat("Stecker natur", (.78, .74, .6), .4),
    nadel=mat("Zeiger", (.95, .5, .02), .5), knopf=mat("Zeigerkappe", (.02, .02, .022), .6), blinker=mat("Blinkerpfeil", (.03, .07, .05), .3))
g = bpy.data.materials.new("Scheibe"); g.use_nodes = True; t = g.node_tree; t.nodes.clear(); o = t.nodes.new("ShaderNodeOutputMaterial"); x = t.nodes.new("ShaderNodeMixShader"); tr = t.nodes.new("ShaderNodeBsdfTransparent"); gl = t.nodes.new("ShaderNodeBsdfGlossy")
gl.inputs["Roughness"].default_value = .03; x.inputs[0].default_value = .035; t.links.new(tr.outputs[0], x.inputs[1]); t.links.new(gl.outputs[0], x.inputs[2]); t.links.new(x.outputs[0], o.inputs[0]); g.diffuse_color = (.8, .9, 1, .15)
if hasattr(g, "surface_render_method"): g.surface_render_method = 'BLENDED'
M["scheibe"] = g

def rein(datei, name, k, m, uv=None):
    bpy.ops.wm.stl_import(filepath=os.path.join(D, "teile", datei + ".stl")); ob = bpy.context.selected_objects[0]; ob.name = ob.data.name = name
    me = ob.data; me.transform(ob.matrix_world); ob.matrix_world = Matrix()
    import bmesh; bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-3); bm.to_mesh(me); bm.free()
    if uv:
        cx, cy, bx, by = uv; l = me.uv_layers.new(name="UV")
        for lo in me.loops: v = me.vertices[lo.vertex_index].co; l.data[lo.index].uv = ((v.x - cx) / bx + .5, (v.y - cy) / by + .5)
    me.transform(DREH); c = sum((Vector(q) for q in ob.bound_box), Vector()) / 8
    me.update(); vs = [v.co for v in me.vertices]; c = Vector([(min(v[i] for v in vs) + max(v[i] for v in vs)) / 2 for i in range(3)])
    me.transform(Matrix.Translation(-c)); ob.location = c
    me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.set_sharp_from_angle(angle=math.radians(28))
    me.materials.clear(); me.materials.append(M[m] if isinstance(m, str) else m)
    for q in list(ob.users_collection): q.objects.unlink(ob)
    K[k].objects.link(ob); return ob
# --- Kombi
for d, n, m in (("geh_maske", "Blende", "maske"), ("geh_wand", "Gehäuse und Haube", "kunst"), ("geh_dome", "Schraubdome", "kunst"), ("geh_lampenkasten", "Lichtkasten Warnlampen", "kunst"), ("geh_blinker", "Schacht Blinkerpfeil", "kunst"),
                ("blinkerscheibe", "Blinkerpfeile", "blinker"), ("traeger", "Träger weiß", "weiss"), ("tachoanschluss", "Anschluss Tachowelle", "messing"), ("rundstecker", "Rundstecker", "kunst"), ("knopf_links", "Knopf Tageskilometer", "knopf"), ("glas", "Scheibe", "scheibe")):
    rein(d, n, "kombi", m)
lx = (50.1 + 50.1 - 20.35 * 5) / 2
rein("blatt_links", "Zifferblatt Tank Wasser Öl", "kombi", bild("Blatt Anzeigen", "anzeigen.png", .12), (*LINKS, 90, 90)); rein("blatt_mitte", "Zifferblatt Tacho", "kombi", bild("Blatt Tacho", "tacho.png", .12), (*MITTE, 112, 112))
rein("lampenscheibe_r", "Warnlampen rechts", "kombi", bild("Lampen rechts", "lampen_r.png", .1, .3), (lx, -54.8, 122, 10)); rein("lampenscheibe_l", "Warnlampen links", "kombi", bild("Lampen links", "lampen_l.png", .1, .3), (LINKS[0] - lx, -54.8, 122, 10))
def zeiger(name, x, y, winkel, lang, breit, kappe, k, z=H + 2.6):
    a = math.radians(winkel); u = Vector((math.sin(a), math.cos(a))); q = Vector((u.y, -u.x)); P = []
    for h in (z, z + .7):
        for r, b in ((0, breit), (lang, breit * .3)):
            for s in (-1, 1): p = Vector((x, y)) + u * r + q * s * b / 2; P.append(W(p.x, p.y, h))
    me = bpy.data.meshes.new(name); me.from_pydata(P, [], [(0, 1, 3, 2), (4, 6, 7, 5), (0, 2, 6, 4), (1, 5, 7, 3), (2, 3, 7, 6), (0, 4, 5, 1)]); me.materials.append(M["nadel"]); ob = bpy.data.objects.new(name, me); K[k].objects.link(ob)
    bpy.ops.mesh.primitive_cylinder_add(vertices=64, radius=kappe, depth=z - H + 2.2, location=W(x, y, H + (z - H + 2.2) / 2), rotation=(math.pi / 2, 0, 0)); c = bpy.context.object; c.name = name + " Kappe"; c.data.materials.append(M["knopf"])
    me = c.data; me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.set_sharp_from_angle(angle=.5)
    for w in list(c.users_collection): w.objects.unlink(c)
    K[k].objects.link(c); return [ob, c]
zeiger("Zeiger Tacho", *MITTE, -128, 44, 2.6, 6, "kombi")
for n, x, y, w, l in (("Zeiger Tank", 0, 9, 20, 22), ("Zeiger Wasser", -20, -8, -75, 17), ("Zeiger Öl", 20, -8, 45, 17), ("Zeiger Economy", 0, -21, 125, 17)): zeiger(n, LINKS[0] + x, y, w, l, 2, 4.4, "kombi")
# --- Druckteile
halter = rein("halter", "HALTER (PETG)", "druck", "petg"); ring = rein("ring", "RING schwarz (PETG)", "druck", "petgs"); stopfen = rein("stopfen_eingebaut", "STOPFEN Uhrknopf (PETG)", "druck", "petgs")
# --- Display
disp = [rein("display_" + a, "Display " + n, "disp", m) for a, n, m in (("glas", "Glas und Rahmen", "glas_d"), ("platine", "Platine", "platine"), ("metall", "USB, SD, Gewindebuchsen", "stahl"), ("stecker", "Stecker", "natur"), ("bauteile", "Bauteile", "chip"))]
def scheibe(n, r, z, m, k):
    N = 160; P = [W(r * math.cos(2 * math.pi * i / N), r * math.sin(2 * math.pi * i / N), z) for i in range(N)]; me = bpy.data.meshes.new(n); me.from_pydata(P, [], [tuple(range(N))]); l = me.uv_layers.new(name="UV")
    for lo in me.loops: v = me.vertices[lo.vertex_index].co; l.data[lo.index].uv = (v.x / 2 / r + .5, v.z / 2 / r + .5)
    me.materials.append(m); ob = bpy.data.objects.new(n, me); K[k].objects.link(ob); return ob
ms = bild("Bild Übersicht", "display_uebersicht.png", 1.0, .08); mt = ms.node_tree; mb = mt.nodes["Principled BSDF"]; mt.links.remove(mb.inputs["Base Color"].links[0]); mb.inputs["Base Color"].default_value = (.004, .004, .005, 1)
bild("Bild Kurve und Sport", "display_sport.png", 1.0, .08).use_fake_user = True
schirm = scheibe("Display BILD", 35.06, GLAS + .03, ms, "disp"); disp.append(schirm)
# --- Schrauben, Original
s_alt = rein("schraube_alt", "Originalschrauben", "schr", "messing"); s_disp = rein("schraube_m2_display", "4x M2x6 Display", "schr", "stahl"); s_ring = rein("schraube_m2_ring", "3x M2x8 Ring", "schr", "stahl")
orig = [rein(d, n, "orig", m) for d, n, m in (("orig_blech", "Original Blech", "blech"), ("orig_huelsen", "Original Hülsen", "huelse"), ("orig_deckel", "Original Deckel", "blech"), ("orig_stecker", "Original Stecker TD und Plus", "natur"), ("orig_stifte", "Original Stifte", "messing"),
        ("orig_stuetzen", "Original Stützen", "messing"), ("orig_uhrwerk", "Original Uhrwerk", "chip"), ("orig_knopf", "Original Uhrknopf", "knopf"))]
orig.append(rein("orig_blatt", "Original Zifferblatt", "orig", bild("Blatt Drehzahl", "drehzahl.png", .12), (0, 0, 90, 90)))
orig += zeiger("Zeiger Drehzahl", 0, 11.9, -113, 29, 2.4, 6.4, "orig") + zeiger("Zeiger Stunde", 0, -20.5, -70, 11, 2, 3.8, "orig") + zeiger("Zeiger Minute", 0, -20.5, 120, 17, 1.6, 3.8, "orig", H + 3.4)
# --- Griffe zum gemeinsamen Bewegen
def griff(n, obs, k):
    e = bpy.data.objects.new(n, None); e.empty_display_size = 12; e.empty_display_type = 'ARROWS'; K[k].objects.link(e); e.location = (0, 0, 0)
    for q in obs: q.parent = e
    return e
g_orig = griff("GRIFF Original", orig, "orig"); g_disp = griff("GRIFF Display", disp, "disp"); g_neu = griff("GRIFF Neue Einheit", [halter, ring, s_disp, s_ring, g_disp], "druck")
# --- Licht, Kamera
def flaeche(n, ort, ziel, gr, w, farbe=(1, 1, 1)):
    l = bpy.data.lights.new(n, 'AREA'); l.energy = w; l.size = gr; l.color = farbe; ob = bpy.data.objects.new(n, l); ob.location = ort; ob.rotation_euler = (Vector(ziel) - Vector(ort)).to_track_quat('-Z', 'Y').to_euler(); K["licht"].objects.link(ob); return ob
flaeche("Licht oben", (-200, -350, 600), (-60, 0, 0), 500, 4e6); flaeche("Licht rechts", (500, -350, 200), (0, 0, 0), 300, 1.4e6, (1, .93, .84))
flaeche("Licht hinten oben", (150, 600, 450), (-20, 0, 0), 450, 2.6e6); flaeche("Licht hinten links", (-500, 500, 100), (-60, 0, 0), 400, 1.3e6, (.86, .92, 1))
w = bpy.data.worlds.new("Welt"); sc.world = w; w.use_nodes = True; w.node_tree.nodes["Background"].inputs[0].default_value = (.60, .62, .65, 1); w.node_tree.nodes["Background"].inputs[1].default_value = .55
cam = bpy.data.objects.new("Kamera", bpy.data.cameras.new("Kamera")); cam.data.lens = 50; cam.data.clip_end = 5000; cam.data.clip_start = 1; K["licht"].objects.link(cam); sc.camera = cam
ziel = bpy.data.objects.new("Kameraziel", None); K["licht"].objects.link(ziel); c = cam.constraints.new('TRACK_TO'); c.target = ziel; c.track_axis = 'TRACK_NEGATIVE_Z'; c.up_axis = 'UP_Y'
# --- Einbau als Ablauf (25 Bilder/s)
sc.render.fps = 25; sc.frame_start = 1; sc.frame_end = 425
def key(ob, f, **k):
    for a, v in k.items(): setattr(ob, a, v); ob.keyframe_insert(a, frame=f)
def fahrt(ob, *kk):
    ort = ob.location.copy()
    for f, d in kk: key(ob, f, location=ort + Vector(d))
fahrt(s_alt, (95, (0, 0, 0)), (120, (0, 280, 0)), (320, (0, 280, 0)), (352, (0, 0, 0)))
key(g_orig, 115, location=(0, 0, 0), rotation_euler=(0, 0, 0)); key(g_orig, 150, location=(0, 130, 0), rotation_euler=(0, 0, 0)); key(g_orig, 185, location=(330, 190, 40), rotation_euler=(0, 0, .5))
V = (0, 190, 0)
key(g_neu, 180, location=(0, 190, 330)); key(g_neu, 205, location=V); key(g_neu, 300, location=V); key(g_neu, 330, location=(0, 0, 0))
fahrt(g_disp, (205, (0, -45, 0)), (232, (0, 0, 0))); fahrt(ring, (240, (0, -95, 0)), (262, (0, 0, 0))); fahrt(s_ring, (262, (0, -120, 0)), (280, (0, 0, 0))); fahrt(s_disp, (222, (0, 30, 0)), (242, (0, 0, 0)))
fahrt(stopfen, (365, (0, -80, 0)), (392, (0, 0, 0)))
for ob in [stopfen]:
    for f, v in ((1, True), (364, False)): ob.hide_render = v; ob.keyframe_insert("hide_render", frame=f); ob.hide_viewport = v; ob.keyframe_insert("hide_viewport", frame=f)
for obs, plan in (([halter, ring, s_disp, s_ring] + disp, ((1, True), (180, False))), (orig, ((1, False), (190, True)))):
    for ob in obs:
        for f, v in plan: ob.hide_render = v; ob.keyframe_insert("hide_render", frame=f); ob.hide_viewport = v; ob.keyframe_insert("hide_viewport", frame=f)
e = mb.inputs["Emission Strength"]
for f, v in ((1, 0), (385, 0), (400, 1.0)): e.default_value = v; e.keyframe_insert("default_value", frame=f)
for f, o, zi in ((1, (-70, -640, 90), (-85, 0, 0)), (35, (-60, -600, 90), (-80, 0, 0)), (64, (560, -160, 170), (-40, 10, 0)), (95, (330, 330, 170), (-15, 20, 0)), (190, (330, 330, 170), (-10, 45, 0)), (215, (320, 60, 140), (0, 125, 0)), (280, (310, 40, 120), (0, 140, 0)), (320, (330, 330, 170), (-10, 25, 0)), (352, (330, 330, 170), (-15, 10, 0)), (376, (430, -80, 130), (-15, 0, -3)), (400, (60, -330, 60), (-20, 0, -5)), (425, (10, -290, 30), (-5, 0, -6))): key(cam, f, location=o); key(ziel, f, location=zi)
for f, n in ((1, "Vorher"), (95, "Schrauben raus"), (115, "Original raus"), (205, "Display auf den Halter"), (240, "Ring drauf"), (300, "Einsetzen"), (330, "Schrauben rein"), (365, "Stopfen"), (400, "Fertig")): sc.timeline_markers.new(n, frame=f)
def kam(n, ort, zi, brenn=60):
    q = bpy.data.objects.new(n, bpy.data.cameras.new(n)); q.location = ort; q.rotation_euler = (Vector(zi) - Vector(ort)).to_track_quat('-Z', 'Y').to_euler(); q.data.lens = brenn; q.data.clip_end = 5000; q.data.clip_start = 1; K["licht"].objects.link(q); return q
KA = dict(vorne=kam("Kam vorne", (-85, -760, 80), (-103, 0, 2), 70), hinten=kam("Kam hinten", (230, 420, 190), (-75, 0, -5), 56), nah=kam("Kam nah", (70, -290, 70), (-6, 0, -8), 55), druck=kam("Kam Druckteile", (180, -330, 190), (0, 0, 0), 60), explo=kam("Kam Explosion", (330, -210, 150), (0, 172, -2), 58))
# --- Rendern
sc.render.engine = 'CYCLES' if 'cycles' in arg else ('BLENDER_EEVEE' if 'BLENDER_EEVEE' in [i.identifier for i in bpy.types.RenderSettings.bl_rna.properties['engine'].enum_items] else 'BLENDER_EEVEE_NEXT')
sc.view_settings.view_transform = 'Standard'; sc.view_settings.exposure = -.15
ee = sc.eevee
for a, v in (("use_raytracing", True), ("taa_render_samples", 48)):
    if hasattr(ee, a): setattr(ee, a, v)
sc.frame_set(425); bpy.ops.file.pack_all()
n3d = 0
for scr in bpy.data.screens:
    for a in scr.areas:
        if a.type == 'VIEW_3D':
            for s in a.spaces:
                if s.type == 'VIEW_3D': s.clip_end = 5000; s.shading.type = 'MATERIAL'; s.overlay.show_floor = False; s.region_3d.view_perspective = 'CAMERA'; n3d += 1
print("ANSICHTEN", n3d)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(D, "W124-Halter.blend"), compress=True)
import time
if "bilder" in arg:
    sc.render.engine = 'CYCLES'; cy = sc.cycles; cy.samples = 96; cy.use_denoising = True
    try:
        p = bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type = 'METAL'; p.get_devices()
        for d in p.devices: d.use = d.type == 'METAL'
        cy.device = 'GPU'
    except Exception as ex: print("GPU", ex)
    sc.render.resolution_x, sc.render.resolution_y = 1600, 1000; os.makedirs(os.path.join(D, "bilder"), exist_ok=True)
    def knips(n, kam, f, aus=()):
        t0 = time.time(); sc.camera = KA[kam]; sc.frame_set(f)
        if n[0] == '5': mt.animation_data_clear(); mb.inputs['Emission Strength'].default_value = 1.0; s_alt.hide_render = True
        for q in K: K[q].hide_render = q in aus
        sc.render.filepath = os.path.join(D, "bilder", n + ".png"); bpy.ops.render.render(write_still=True); print("BILD", n, round(time.time() - t0, 1), "s")
    knips("1_vorher", "vorne", 1); knips("2_nachher", "vorne", 425); knips("3_nah", "nah", 425); knips("4_hinten", "hinten", 425); knips("6_druckteil", "druck", 425, ("kombi", "disp", "schr")); knips("5_explosion", "explo", 207, ("kombi",))

if "film" in arg:
    # Einzelbilder mit Eevee; arg "von=1 bis=425" teilt den Lauf
    von, bis = [int(next((a.split("=")[1] for a in arg if a.startswith(p + "=")), d)) for p, d in (("von", 1), ("bis", 425))]
    sc.camera = cam; sc.render.resolution_x, sc.render.resolution_y = 1280, 720; ee.taa_render_samples = 16; ee.use_raytracing = False
    for q in K: K[q].hide_render = False
    sc.frame_start, sc.frame_end = von, bis; sc.render.image_settings.file_format = 'JPEG'; sc.render.image_settings.quality = 92; sc.render.filepath = os.path.join(D, "film", "b"); t0 = time.time()
    if "probe" in arg: sc.render.resolution_percentage = 40; sc.frame_step = 12; sc.render.filepath = os.path.join(D, "film", "p")
    bpy.ops.render.render(animation=True); print("FILM", von, bis, round(time.time() - t0), "s")
