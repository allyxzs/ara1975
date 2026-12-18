#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (52, 211, 153)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'Mushroom Foraging Safety Notebook'
SUB = 'A forest log for observations — never a licence to eat.'
STATS = [('Completeness %', 90), ('Red flags', 0), ('Photos', 6), ('Edibility', 'not assessed')]
N = 1975

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    for (dx, cap_r, stem_h, col) in [(-120, 52, 60, ACC), (0, 78, 92, (5,150,105)), (118, 42, 48, (110,231,183))]:
        sway = 3*math.sin(phase+dx)
        d.rounded_rectangle([cx+dx*s-13*s, cy-stem_h*s, cx+dx*s+13*s, cy+52*s], radius=10*s, fill=(231,229,228))
        d.pieslice([cx+(dx-cap_r)*s+sway, cy-(stem_h+cap_r)*s, cx+(dx+cap_r)*s+sway, cy-(stem_h-cap_r)*s], 180, 360, fill=col)
        for j in range(4):
            x = cx+(dx-cap_r//2+j*cap_r//3)*s+sway; y = cy-(stem_h+cap_r//3+(j%2)*10)*s
            d.ellipse([x-6*s, y-6*s, x+6*s, y+6*s], fill=(209,250,229))
    d.rounded_rectangle([cx-190*s, cy+52*s, cx+190*s, cy+82*s], radius=14*s, fill=(42,29,18), outline=(74,53,32), width=3)
    for j in range(14):
        x = cx+(-170+j*26)*s; y = cy-(110+((j*37) % 40))*s+6*math.sin(phase+j)
        d.ellipse([x-2.5*s, y-2.5*s, x+2.5*s, y+2.5*s], fill=(167,243,208))

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(44 if full else 34, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:74], font=font(21), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.52), 1.45 if full else 1.05, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(38, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
