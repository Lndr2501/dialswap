"""Macht aus den Einzelbildern film/b*.jpg den Einbau-Film mit Untertiteln. Aufruf: python film.py BILDORDNER AUSGABE.mp4"""
import sys, glob, os, subprocess
from PIL import Image, ImageDraw, ImageFont
f = ImageFont.truetype("/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf", 34)
T = [(1, "So ist es jetzt"), (45, "Kombi raus, von hinten draufschauen"), (95, "1. Fünf alte Schrauben raus"), (121, "2. Drehzahlmesser als Ganzes rausnehmen"), (180, "3. Display an den Halter schrauben (4x M2)"),
     (240, "4. Schwarzen Ring drauf (3x M2)"), (296, "5. Einsetzen"), (328, "6. Alte Schrauben wieder rein"), (366, "7. Stopfen ins Loch vom Uhrknopf"), (398, "Fertig")]
B = sorted(glob.glob(sys.argv[1] + "/b*.jpg")); assert len(B) == 425, len(B)
p = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1280x720", "-r", "25", "-i", "-", "-c:v", "libx264", "-crf", "19", "-pix_fmt", "yuv420p", "-movflags", "+faststart", sys.argv[2]], stdin=subprocess.PIPE)
for n, b in enumerate(B, 1):
    i = Image.open(b).convert("RGB"); d = ImageDraw.Draw(i); t = [x for a, x in T if a <= n][-1]; w = d.textlength(t, font=f)
    d.rounded_rectangle((640 - w / 2 - 24, 636, 640 + w / 2 + 24, 696), 14, fill=(20, 21, 23)); d.text((640, 666), t, font=f, fill="white", anchor="mm")
    for _ in range(50 if n == 425 else 1): p.stdin.write(i.tobytes())
p.stdin.close(); assert p.wait() == 0
