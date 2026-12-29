"""Teilebilder mit durchsichtigem Hintergrund für die Webseite: blender -b ../W124-Halter.blend -P teile_frei.py -- 05 06 08"""
import os
D = os.path.dirname(os.path.abspath(__file__)); __file__ = os.path.join(D, "umbau.py"); os.makedirs(os.path.join(D, "web"), exist_ok=True)
q = open(__file__).read().replace('os.path.join(D, "umbau", nr + ".png")', 'os.path.join(D, "web", nr + ".png")').replace("bpy.ops.render.render(write_still=True)", "(setattr(sc.render, 'film_transparent', True), setattr(sc.render.image_settings, 'color_mode', 'RGBA'), setattr(K['boden'], 'hide_render', True), bpy.ops.render.render(write_still=True))")
exec(compile(q, __file__, "exec"))
