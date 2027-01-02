"""Papierschablone 1:1 des Blechs, zum Auflegen auf das ausgebaute Original. Aufruf: python schablone.py -> druck/schablone_1zu1.pdf"""
from halter import *
import subprocess, glob, tempfile
P = lambda x, y: f"{105 + x:.2f},{118 - y:.2f}"
s = f'<polygon points="{" ".join(P(*p) for p in UMRISS)}" fill="none" stroke="#000" stroke-width=".3"/>'
def k(x, y, r, c="#000", t=""):
    a, b = P(x, y).split(","); return f'<circle cx="{a}" cy="{b}" r="{r}" fill="none" stroke="{c}" stroke-width=".25"/><path d="M{float(a)-2} {b}h4M{a} {float(b)-2}v4" stroke="{c}" stroke-width=".15"/><text x="{float(a)+r+.8}" y="{float(b)-1}" font-size="3">{t}</text>'
s += "".join(k(*p, 2.4, t=f"G{i+1}") for i, p in enumerate(GROSS)) + "".join(k(*p, 1.8, t=f"K{i+1}") for i, p in enumerate(KLEIN))
s += "".join(k(*p, HUELSE_INNEN / 2, t="") for p in LAMPEN) + "".join(k(*p, 1.2, "#777", "Stütze") for p in STUETZEN) + k(*STIFT, 1.25, t="Stift")
s += k(0, 0, 42, "#999") + f'<text x="105" y="112" font-size="3.4" text-anchor="middle" fill="#666">Öffnung etwa 82 bis 84 mm</text>'
for x, y, b, l in KERBEN: s += f'<rect x="{105 + x - b/2:.2f}" y="{118 - y - l/2:.2f}" width="{b}" height="{l}" fill="none" stroke="#000" stroke-width=".25"/>'
h = f'''<!DOCTYPE html><meta charset=utf-8><style>@page{{size:A4;margin:0}}body{{margin:0;font-family:sans-serif}}svg{{position:absolute;inset:0;width:210mm;height:297mm}}</style><svg viewBox="0 0 210 297"><g font-family="sans-serif">
<text x="15" y="18" font-size="6" font-weight="700">W124: Blech vom Drehzahlmesser, 1:1, von vorne</text>
<text x="15" y="26" font-size="4">1. In 100 % drucken. Der Strich unten muss genau 100 mm lang sein.</text>
<text x="15" y="32" font-size="4">2. Ausgebautes Blech auflegen und bei jedem Loch notieren, wie weit es daneben liegt.</text>
{s}<path d="M55 215h100M55 212v6M155 212v6" stroke="#000" stroke-width=".4"/><text x="105" y="223" font-size="4" text-anchor="middle">100 mm</text>
<text x="15" y="240" font-size="4.5" font-weight="700">Dazu messen:</text>
<text x="15" y="248" font-size="4">Höhe vom Blech bis zur Vorderseite des Zifferblatts: ________ mm (angenommen {H:.1f})</text>
<text x="15" y="256" font-size="4">Durchmesser der runden Öffnung im Kombi: ________ mm (angenommen 82 bis 84)</text>
<text x="15" y="264" font-size="4">Loch vom Uhrknopf in der Scheibe: ________ mm (angenommen {KNOPF_LOCH})</text></g></svg>'''
t = tempfile.NamedTemporaryFile("w", suffix=".html", delete=False); t.write(h); t.close()
c = sorted(glob.glob(os.path.expanduser("~/.cache/ms-playwright/chromium_headless_shell-*/*/*headless*shell")))[-1]
subprocess.run([c, "--no-sandbox", "--headless", "--no-pdf-header-footer", "--print-to-pdf=druck/schablone_1zu1.pdf", "file://" + t.name], check=True, capture_output=True)
