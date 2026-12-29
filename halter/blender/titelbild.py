"""Bilder für die Webseite: blender -b ../W124-Halter.blend -P titelbild.py -- g [probe]
web/titel.png ohne Tachonadel und mit dunklem Display, web/nadel.png nur die Nadel (durchsichtig), web/titel.json sagt der Seite, wo beides sitzt.
web/05.png, 06.png, 08.png: Teile mit durchsichtigem Hintergrund, aus umbau.py."""
import bpy, os, sys, json, math
D = os.path.dirname(os.path.abspath(__file__)); PROBE = "probe" in sys.argv; os.makedirs(os.path.join(D, "web"), exist_ok=True); alt_argv = sys.argv[:]
__file__ = os.path.join(D, "umbau_film.py"); quelle = open(__file__).read().splitlines()
exec(compile("\n".join(quelle[:-1]), __file__, "exec"))
bpy.app.handlers.frame_change_pre.clear(); lenkrad(1); raus_lage(0); K["lenk"].hide_render = True; tempo(0); zeige(1, 0.0)
bpy.context.view_layer.update()
BX, BY = (2400, 1500); MITTE = (MX, 62); FK.location = W(*MITTE, 1500); FK.rotation_euler = (W(*MITTE, 0) - W(*MITTE, 1500)).to_track_quat('-Z', 'Y').to_euler(); FK.data.sensor_width = 36; FK.data.lens = 36 * 1460 / 430; FK.data.clip_end = 10000
sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = BX, BY, 50 if PROBE else 100
sc.eevee.taa_render_samples = 16 if PROBE else 128
sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGBA'
# Abend: Draußen ist es fast dunkel, die Skalen leuchten wie bei eingeschaltetem Licht
hg = sc.world.node_tree.nodes["Background"].inputs; hg[0].default_value = (.5, .56, .66, 1); hg[1].default_value = .035
for o in O:
    if o.type == 'LIGHT': o.data.energy *= .42
for m in MA:
    if not m.use_nodes: continue
    b = m.node_tree.nodes.get("Principled BSDF"); x = next((n for n in m.node_tree.nodes if n.type == 'TEX_IMAGE' and n.image and n.image.name.split(".")[0] in ("tacho", "anzeigen")), None)
    if b and x: m.node_tree.links.new(x.outputs["Color"], b.inputs["Emission Color"]); b.inputs["Emission Strength"].default_value = .55; print("BILD-MATERIAL", m.name)
for ob in O:
    if ob.name.startswith("Zeiger"):
        for m in ob.data.materials:
            if "kappe" in m.name: continue
            b = m.node_tree.nodes["Principled BSDF"]; b.inputs["Emission Color"].default_value = (.95, .38, .02, 1); b.inputs["Emission Strength"].default_value = .55
bild_ob = O["Display BILD"]; bpy.context.view_layer.update()
def px(v): c = w2c(sc, FK, v); return [c.x * 100, (1 - c.y) * 100]
ecken = [bild_ob.matrix_world @ v.co for v in bild_ob.data.vertices]; xs, ys = zip(*[px(e_) for e_ in ecken])
json.dump(dict(breite=BX, hoehe=BY, display=dict(links=min(xs), oben=min(ys), breit=max(xs) - min(xs), hoch=max(ys) - min(ys)), nabe=px(p0)), open(os.path.join(D, "web", "titel.json"), "w"), indent=1)
nadel.hide_render = True
sc.render.filepath = os.path.join(D, "web", "titel.png"); bpy.ops.render.render(write_still=True); print("BILD titel", flush=True)
nadel.hide_render = False; sc.render.film_transparent = True
for o in O:
    if o.type in ('MESH', 'CURVE') and o is not nadel and not any(m and m.name == "Zeigerkappe" for m in o.data.materials): o.hide_render = True
sc.render.filepath = os.path.join(D, "web", "nadel.png"); bpy.ops.render.render(write_still=True); print("BILD nadel", flush=True)
