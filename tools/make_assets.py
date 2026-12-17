#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL). Reflects the dark premium UI."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets")
BG="#0b1220"; ACC="#7fb2e5"; ACC2="#c7d7ea"; MOTIF="circles"
TITLE="Accessibility Guide"; LABELS=['Arrival 100%', 'Circulation 100%', 'Services 73%']
def font(s,bold=True):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def motif(d,x,y,s,t=1.0):
    if MOTIF=="circles":
        for r in (s,int(s*.68),int(s*.38)): d.ellipse([x-r,y-r,x+r,y+r],outline=hx(ACC),width=5)
        d.ellipse([x-16,y-16,x+16,y+16],fill=hx(ACC))
    elif MOTIF=="diagonal":
        for i in range(-2,7): d.line([x-s+i*44,y+s,x+i*44,y-s],fill=hx(ACC if i%2 else ACC2),width=13)
    elif MOTIF=="drops":
        for dx,rr in ((-90,44),(0,66),(90,36)):
            d.polygon([(x+dx,y-rr-40),(x+dx-rr,y+20),(x+dx+rr,y+20)],fill=hx(ACC))
            d.ellipse([x+dx-rr,y-rr+20,x+dx+rr,y+rr+20],fill=hx(ACC))
    else:
        for i in range(4):
            h=int((50+i*38)*t); d.rounded_rectangle([x-150+i*80,y+110-h,x-92+i*80,y+110],12,fill=hx(ACC if i%2 else ACC2))
def frame(W,H,prog):
    img=Image.new("RGB",(W,H),hx(BG)); d=ImageDraw.Draw(img,"RGBA")
    for i in range(160): d.ellipse([W-320+i*2,-260+i,W+260,-260+560-i],fill=hx(ACC)+(2,))
    d.rounded_rectangle([44,36,300,82],23,fill=(255,255,255,22),outline=(255,255,255,50))
    d.text((66,48),"ARA 1171 · local",font=font(24),fill=(244,246,251))
    for i,l in enumerate(["EN","PT","ES"]):
        x=W-330+i*92; d.rounded_rectangle([x,36,x+78,82],23,fill=hx(ACC) if i==0 else (255,255,255,22))
        d.text((x+22,48),l,font=font(24),fill=(11,15,22) if i==0 else (244,246,251))
    d.text((52,120),TITLE,font=font(46),fill=(244,246,251))
    motif(d,W-250,270,120,0.4+0.6*prog)
    d.rounded_rectangle([52,300,W-52,H-120],26,fill=(255,255,255,16),outline=(255,255,255,45))
    big="92"
    d.text((86,330),big,font=font(96),fill=hx(ACC))
    bw=int((W-420)*prog); d.rounded_rectangle([86,470,W-334,496],13,fill=(255,255,255,30))
    if bw>26: d.rounded_rectangle([86,470,86+bw,496],13,fill=hx(ACC))
    for i,lab in enumerate(LABELS):
        x=86+i*((W-172)//3); d.rounded_rectangle([x,H-96,x+(W-220)//3,H-44],16,fill=(255,255,255,18))
        d.text((x+18,H-82),lab,font=font(22,False),fill=(200,208,226))
    return img
os.makedirs(ROOT,exist_ok=True)
frame(1200,675,0.86).save(os.path.join(ROOT,"print.png"))
frames=[frame(800,450,0.12+0.82*i/13) for i in range(14)]
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok")
