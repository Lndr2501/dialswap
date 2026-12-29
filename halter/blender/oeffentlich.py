"""Macht aus einer Arbeitsdatei die öffentliche Fassung: blender -b DATEI.blend -P oeffentlich.py -- ZIEL.blend
Das genaue Modell des Displays gehört Waveshare und wird hier durch einfache eigene Körper ersetzt. Wer das genaue braucht, lädt die STEP-Datei bei Waveshare."""
import bpy, sys, math
from mathutils import Matrix, Vector
ziel = sys.argv[sys.argv.index("--") + 1]
def koerper(name, teile):
    vs, fs = [], []
    for art, m, g in teile:                                    # Mitte und Größe in mm, y zeigt vom Fahrer weg
        n = 4 if art == "quader" else 96; b = len(vs); w0 = math.pi / 4 if n == 4 else 0; r = math.sqrt(.5) if n == 4 else .5
        for s in (-.5, .5):
            for i in range(n):
                a = w0 + 2 * math.pi * i / n; vs.append((m[0] + g[0] * r * math.cos(a), m[1] + g[1] * s, m[2] + g[2] * r * math.sin(a)))
        fs += [tuple(b + i for i in range(n)), tuple(b + n + i for i in reversed(range(n)))] + [(b + i, b + n + i, b + n + (i + 1) % n, b + (i + 1) % n) for i in range(n)]
    me = bpy.data.meshes.new(name); me.from_pydata(vs, [], fs); me.validate(); me.update()
    import bmesh; bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.to_mesh(me); bm.free(); return me
weg = set()
for me in [m for m in bpy.data.meshes if m.users and m.name != "Display BILD" and (m.name.startswith("Display ") or m.name.startswith("Schnitt display"))]:
    k = [Vector(v.co) for v in me.vertices]; lo = Vector([min(v[i] for v in k) for i in range(3)]); hi = Vector([max(v[i] for v in k) for i in range(3)]); g = hi - lo; m = (lo + hi) / 2; n = me.name
    if n.startswith("Display Glas"): t = [("scheibe", (m.x, m.y, hi.z - g.x / 2), (g.x, g.y, g.x)), ("quader", (m.x, m.y, lo.z + 5), (24, g.y, 10))]
    elif n.startswith("Display Platine"): t = [("scheibe", m, g)]
    elif n.startswith("Display Bauteile"): t = [("quader", (m.x, m.y, m.z + 6), (18, g.y * .7, 24)), ("quader", (m.x + 14, m.y, m.z - 12), (8, g.y * .5, 8))]
    elif n.startswith("Display Stecker"): t = [("quader", (m.x + 16, m.y, m.z + 18), (15, g.y, 5)), ("quader", (m.x - 20, m.y, m.z), (5, g.y, 9))]
    elif n.startswith("Display USB"): t = [("scheibe", (sx * x, m.y, z), (4, g.y, 4)) for x, z in ((18, -27.5), (29.5, 13.2)) for sx in (-1, 1)]
    else: t = [("quader", m, g)]
    neu = koerper(n + " (vereinfacht)", t)
    for x in me.materials: neu.materials.append(x)
    print("ERSETZT", n, len(me.polygons), "->", len(neu.polygons)); me.user_remap(neu); weg.add(me)
for me in weg: bpy.data.meshes.remove(me)
sc = bpy.context.scene; sc.render.filepath = "//"
for i in bpy.data.images:
    for q in i.packed_files: q.filepath = "//texturen/" + i.name
    if i.packed_file: i.filepath = "//texturen/" + i.name
for _ in range(4): bpy.ops.outliner.orphans_purge(do_recursive=True)
for ws in bpy.data.screens:
    for a in ws.areas:
        for s in a.spaces:
            if s.type == 'FILE_BROWSER' and s.params: s.params.directory = b"//"
bpy.context.preferences.filepaths.save_version = 0
# Reste alter Pfade stehen auch in Feldern, die Blender nicht leert: roh speichern, gleich lang überschreiben, neu packen
import os, tempfile, getpass
roh = os.path.join(tempfile.mkdtemp(), "roh.blend"); bpy.ops.wm.save_as_mainfile(filepath=roh, compress=False, relative_remap=False)
d = open(roh, "rb").read(); wer = getpass.getuser().encode(); open(roh, "wb").write(d.replace(wer, b"x" * len(wer)))
bpy.ops.wm.open_mainfile(filepath=roh); bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=ziel, compress=True, relative_remap=False); print("FERTIG", ziel, max((len(m.polygons), m.name) for m in bpy.data.meshes))
