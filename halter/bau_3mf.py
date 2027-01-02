"""Baut druck/W124-Halter_P2S_eSUN-PETG.3mf (Bambu Studio): vier Druckplatten, Profil P2S 0,4 mm, eSUN PETG schwarz, und slicet zur Probe.
Aufruf: python3 bau_3mf.py ORDNER_BAMBU_STUDIO(squashfs-root) ARBEITSORDNER [probe]   (probe: nur die Passprobe -> druck/W124-Passprobe-V3_P2S_eSUN-PETG.3mf)"""
import json, os, subprocess, sys, zipfile
HIER = os.path.dirname(os.path.abspath(__file__)); APP, T = map(os.path.abspath, sys.argv[1:3]); P = APP + "/resources/profiles/BBL"
ANDERS = {}; EIN = {}
def lade(art, name):
    d = json.load(open(f"{P}/{art}/{name}.json")); b = lade(art, d["inherits"]) if d.get("inherits") else {}
    for i in d.get("include", []): b.update({k: v for k, v in lade(art, i).items() if k not in ("name", "type", "from", "instantiation", "setting_id")})
    b.update(d); return b
def fertig(art, basis, name, neu):
    d = lade(art, basis); fehlt = [k for k in neu if k not in d]; print(basis, "-> nicht im Grundprofil, neu gesetzt:", fehlt)
    for k, v in neu.items(): alt = d.get(k); d[k] = [str(v)] * len(alt) if isinstance(alt, list) else str(v)
    # Kurzfassung fuers Einbetten ins 3MF, sonst zeigt Bambu Studio nur "* Generic PETG"
    if neu: EIN[art] = dict(type=art, name=name, inherits=basis, version=d.get("version", "2.9.0.0"), **{"from": "project", "print_settings_id" if art == "process" else "filament_settings_id": name if art == "process" else [name]}, **{k: d[k] for k in neu})
    if neu: d.update(name=name, inherits=basis); d["from"] = "User"
    else: d["from"] = "system"; d["inherits"] = ""
    for k in ("include", "instantiation", "setting_id"): d.pop(k, None)
    ANDERS[art] = ";".join(sorted(neu)) if neu else ""
    json.dump(d, open(f"{T}/{art}.json", "w"), ensure_ascii=False, indent=1); return d
fertig("machine", "Bambu Lab P2S 0.4 nozzle", "", {})
# Festigkeit statt Tempo; eSUN nennt weniger als 150 mm/s
fertig("process", "0.20mm Standard @BBL P2S", "0.20mm W124 Halter @BBL P2S", dict(wall_loops=4, sparse_infill_density="40%", sparse_infill_pattern="gyroid", enable_support=0, outer_wall_speed=80, inner_wall_speed=140, sparse_infill_speed=140, internal_solid_infill_speed=140, top_surface_speed=80, gap_infill_speed=80))
# eSUN: Datenblatt PETG V2.0 (Juli 2025): 230-260 Grad, Bett 75-90, getestet mit 260/80 auf Bambu P1S. Rest aus eSUNs Bambu-Profil laut 3dhaber.com
bett = {f"{a}_plate_temp{b}": 80 for a in ("textured", "hot", "eng") for b in ("", "_initial_layer")}
fertig("filament", "Generic PETG @BBL P2S", "eSUN PETG Black @BBL P2S", dict(filament_vendor="eSUN", default_filament_colour="#161616", nozzle_temperature=260, nozzle_temperature_initial_layer=260, nozzle_temperature_range_low=230, nozzle_temperature_range_high=260, filament_flow_ratio=0.98,
       filament_max_volumetric_speed=15, filament_density=1.27, fan_max_speed=70, overhang_fan_speed=50, overhang_fan_threshold="25%", slow_down_layer_time=8, slow_down_min_speed=10, **bett))
pl = lambda name, *t: dict(plate_name=name, need_arrange=True, plate_params={"curr_bed_type": "Textured PEI Plate"}, objects=[dict(path=f"{HIER}/druck/{n}.stl", count=1, filaments=[1], assemble_index=[0], pos_x=[128.0], pos_y=[128.0], pos_z=[0.0]) for n in t])
PROBE = sys.argv[3:] == ["probe"]
json.dump(dict(plates=[pl("Passprobe V3", "passprobe", "treppe", "keil")] if PROBE else [pl("1 ZUERST - Passprobe V3", "passprobe", "treppe", "keil"), pl("2 Halter + Stopfen", "halter", "stopfen"), pl("3 Ring", "ring"), pl("4 Technikbox (nur wenn Platz ist)", "technikbox", "technikdeckel")]), open(T + "/platten.json", "w"), indent=1)
ziel = "W124-Passprobe-V3_P2S_eSUN-PETG.3mf" if PROBE else "W124-Halter_P2S_eSUN-PETG.3mf"
def studio(*mehr):
    # xvfb-run: ohne Bildschirm gibt es sonst keine Vorschaubilder
    r = subprocess.run(["xvfb-run", "-a", APP + "/bin/bambu-studio", "--debug", "2", "--datadir", T + "/data", "--outputdir", T, *mehr], capture_output=True, text=True, env=dict(os.environ, LD_LIBRARY_PATH=APP + "/bin", LIBGL_ALWAYS_SOFTWARE="1"))
    print("Ende", r.returncode); print("\n".join(l for l in (r.stdout + r.stderr).splitlines() if "[error]" in l or "rror:" in l)[-1500:])
    if r.returncode: sys.exit("Bambu Studio meldet einen Fehler")
studio("--load-settings", f"{T}/machine.json;{T}/process.json", "--load-filaments", f"{T}/filament.json", "--load-assemble-list", T + "/platten.json", "--curr-bed-type", "Textured PEI Plate", "--filament-colour", "#161616", "--orient", "0", "--slice", "0", "--export-3mf", "geslict.3mf")
# Ausgeliefert wird das Projekt ohne G-Code (sliced wird beim Drucken). different_settings_to_system muss gefuellt sein,
# sonst darf Bambu Studio beim Oeffnen auf die Werte des Grundprofils zurueckfallen.
with zipfile.ZipFile(f"{T}/geslict.3mf") as a, zipfile.ZipFile(f"{HIER}/druck/{ziel}", "w", zipfile.ZIP_DEFLATED) as b:
    for i in a.infolist():
        if ".gcode" in i.filename or i.filename.endswith(("slice_info.config", "filament_sequence.json")): continue
        d = a.read(i)
        if i.filename.endswith("project_settings.config"):
            c = json.loads(d); c["different_settings_to_system"] = [ANDERS["process"], ANDERS["filament"], ""]; d = json.dumps(c, ensure_ascii=False, indent=4).encode()
        if i.filename.endswith("/model_settings.config"): d = b"\n".join(l for l in d.split(b"\n") if b'key="gcode_file"' not in l)
        if i.filename.endswith("model_settings.config.rels"): d = b'<?xml version="1.0" encoding="UTF-8"?>\n<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">\n</Relationships>'
        b.writestr(i.filename, d)
    for art in EIN: b.writestr(f"Metadata/{art}_settings_1.config", json.dumps(EIN[art], ensure_ascii=False, indent=4))
print("fertig:", f"{HIER}/druck/{ziel}")
