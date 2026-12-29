"""Die vier Zifferblätter im Cockpit, je ein Bild: blender -b ../W124-Halter.blend -P blaetter_cockpit.py -- g hd s64
Nutzt die letzte Filmszene aus umbau_film.py. Displaybilder: anzeige/blatt_*.png aus emulator/lauf/auto (echte Firmware, 50 km/h im 3. Gang)."""
import bpy, os, sys
D = os.path.dirname(os.path.abspath(__file__)); __file__ = os.path.join(D, "umbau_film.py")
quelle = open(__file__).read().splitlines(); assert quelle[-1].startswith("sc.render.filepath"); exec(compile("\n".join(quelle[:-1]), __file__, "exec"))
zeige = lambda n, an=1.0: setattr(leucht, "default_value", an)
tempo_alt = tempo; tempo = lambda v: tempo_alt(50)
for b in ("klassik", "zeiger", "balken", "ruhe"):
    bild = bpy.data.images.load(os.path.join(D, "anzeige", f"blatt_{b}.png"))
    for n in ms.node_tree.nodes:
        if n.type == 'TEX_IMAGE': n.image = bild
    sc.frame_set(int(9.5 * FPS) + 1); sc.render.filepath = os.path.join(D, "umbau", f"blatt_{b}"); bpy.ops.render.render(write_still=True); print("BILD", b, flush=True)
