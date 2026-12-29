"""Schreibt Titel und Beschriftung auf die Bilder aus umbau.py. Aufruf: python3 beschriften.py EINGANG AUSGANG"""
import sys, os, json, glob
from PIL import Image, ImageDraw, ImageFont
T = '/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf'; f = lambda n: ImageFont.truetype(T, n)
ein, aus = sys.argv[1:3]; os.makedirs(aus, exist_ok=True); G = 27; P = 11
for j in sorted(glob.glob(ein + '/[0-9][0-9].json')):
    nr = os.path.basename(j)[:2]; a = json.load(open(j)); i = Image.open(j[:-4] + 'png').convert('RGB').resize((1600, 1000), Image.LANCZOS); d = ImageDraw.Draw(i)
    t = f"{int(nr)}  {a['name']}"; b = d.textbbox((0, 0), t, font=f(38)); d.rounded_rectangle((28, 24, 28 + b[2] + 40, 24 + 66), 12, fill='#17181a'); d.text((48, 34), t, font=f(38), fill='white'); titel = 28 + b[2] + 40
    K = []
    for m in a['marken']:
        w, h = d.multiline_textbbox((0, 0), m['text'], font=f(G))[2:]; K.append(dict(m, w=w + 2 * P, h=h + 2 * P, zx=m['x'] * 1600, zy=m['y'] * 1000))
    # Seiten: l/r untereinander nach Höhe des Ziels, o/u nebeneinander nach x
    for s in 'lr':
        l = sorted([k for k in K if k['seite'] == s], key=lambda k: k['zy']); y = 0
        for n, k in enumerate(l): k['by'] = max(y, k['zy'] - k['h'] / 2, 110); y = k['by'] + k['h'] + 22; k['bx'] = 28 if s == 'l' else 1600 - 28 - k['w']
        u = 972
        for k in reversed(l): k['by'] = min(k['by'], u - k['h']); u = k['by'] - 22
    for s in 'ou':
        l = sorted([k for k in K if k['seite'] == s], key=lambda k: k['zx']); x = 28
        for k in l: k['bx'] = max(x, k['zx'] - k['w'] / 2); x = k['bx'] + k['w'] + 22; k['by'] = 112 if s == 'o' else 972 - k['h']
        r = 1572
        for k in reversed(l): k['bx'] = min(k['bx'], r - k['w']); r = k['bx'] - 22
    for k in K:
        x0, y0, x1, y1 = k['bx'], k['by'], k['bx'] + k['w'], k['by'] + k['h']; zx, zy = k['zx'], k['zy']
        s = (min(max(zx, x0 + 12), x1 - 12), y1 if zy > y1 else y0) if k['seite'] in 'ou' else (x1 if k['seite'] == 'l' else x0, min(max(zy, y0 + 12), y1 - 12))
        d.line((*s, zx, zy), fill='#17181a', width=8); d.line((*s, zx, zy), fill='white', width=4); d.ellipse((zx - 10, zy - 10, zx + 10, zy + 10), fill='#17181a'); d.ellipse((zx - 7, zy - 7, zx + 7, zy + 7), fill='white')
    for k in K:
        x0, y0 = k['bx'], k['by']; d.rounded_rectangle((x0, y0, x0 + k['w'], y0 + k['h']), 9, fill='white'); d.multiline_text((x0 + P, y0 + P - 3), k['text'], font=f(G), fill='#17181a')
        if not (0 <= k['zx'] <= 1600 and 0 <= k['zy'] <= 1000): print(nr, 'Ziel außerhalb', k['text'])
    n = [(k['bx'], k['by'], k['bx'] + k['w'], k['by'] + k['h'], k['text']) for k in K]
    for p in range(len(n)):
        for q in range(p): 
            if n[p][0] < n[q][2] and n[q][0] < n[p][2] and n[p][1] < n[q][3] and n[q][1] < n[p][3]: print(nr, 'Felder überlappen', n[p][4], '/', n[q][4])
    i.save(f"{aus}/{nr}.jpg", quality=92)
