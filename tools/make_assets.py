#!/usr/bin/env python3
"""Generate logo.svg, print.png and demo.gif with PIL (deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
PAL="#818cf8"; PAL2="#f472b6"; TITLE="Restaurant Robot Kitchen Lab"; N="ARA 2019"; MOTIF="kitchen"
DATA=[('Automated fry station', 85.0), ('Salad assembly arm', 74.3), ('Noodle cooker line', 82.8), ('Coffee bar robot', 73.4), ('Dish return and sorting', 73.9)]
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def font(sz,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    try: return ImageFont.truetype(p,sz)
    except Exception: return ImageFont.load_default()
def motif(d,x,y,w,h,t=0):
    p,p2=hx(PAL),hx(PAL2)
    if MOTIF=="console":
        d.rounded_rectangle([x+w*.3,y+10,x+w*.7,y+h*.55],16,outline=p2,width=5); d.ellipse([x+w*.42,y+h*.12,x+w*.58,y+h*.44],outline=p,width=6)
        for cx in (x+w*.16,x+w*.84): d.ellipse([cx-34,y+h*.62,cx+34,y+h*.62+68],outline=p,width=7); d.line([cx,y+h*.72,x+w*.5,y+h*.3],fill=p2,width=3)
    elif MOTIF=="gait":
        d.line([x+30,y+h-30,x+w-30,y+h-30],fill=p2,width=5); d.rounded_rectangle([x+w*.34,y+18,x+w*.66,y+58],18,fill=p)
        d.line([x+w*.4,y+58,x+w*.46,y+h*.55,x+w*.4,y+h-32],fill=p,width=13); d.line([x+w*.62,y+58,x+w*.56,y+h*.55,x+w*.66,y+h-32],fill=p,width=13)
    elif MOTIF=="home":
        for i in range(3):
            bx=x+40+i*(w-80)//3; bw=(w-120)//3
            d.polygon([(bx,y+h*.48),(bx+bw//2,y+h*.16),(bx+bw,y+h*.48)],outline=p,width=5)
            d.rectangle([bx+8,y+h*.48,bx+bw-8,y+h-36],outline=p,width=5); d.rectangle([bx+bw//2-18,y+h*.62,bx+bw//2+18,y+h-36],fill=p2)
    elif MOTIF=="corridor":
        pts=[(x+50,y+h-50),(x+w*.4,y+h-50),(x+w*.4,y+70),(x+w*.68,y+70),(x+w*.68,y+h*.62),(x+w-50,y+h*.62)]
        d.line(pts,fill=p,width=17,joint="curve")
        for cx,cy in pts[::2]: d.ellipse([cx-17,cy-17,cx+17,cy+17],fill=(10,20,36),outline=p2,width=5)
    elif MOTIF=="lobby":
        pts=[(x+60+int((w-120)*i/24), int(y+h-60-(h-130)*(i/24)**1.4)) for i in range(25)]
        for i in range(0,24,2): d.line([pts[i],pts[i+1]],fill=p,width=6)
        for cx,cy in (pts[2],pts[10],pts[17],pts[24]): d.ellipse([cx-24,cy-24,cx+24,cy+24],outline=p2,width=6)
    elif MOTIF=="kitchen":
        for i in range(4):
            bx=x+35+i*(w-70)//4; bw=(w-110)//4
            d.rounded_rectangle([bx,y+h*.3,bx+bw,y+h-42],15,outline=p if i%2==0 else p2,width=5)
            d.ellipse([bx+bw//2-21,y+h*.4,bx+bw//2+21,y+h*.4+42],outline=p2 if i%2==0 else p,width=5)
        d.line([x+25,y+h-26,x+w-25,y+h-26],fill=p2,width=5)
    elif MOTIF=="crane":
        d.line([x+w*.24,y+h-34,x+w*.24,y+42,x+w-55,y+42],fill=p,width=10); d.line([x+w*.24,y+42,x+w*.58,y+h*.42],fill=p,width=5)
        d.line([x+w*.78,y+42,x+w*.78,y+h*.52],fill=p,width=5); d.rectangle([x+w*.78-38,y+h*.52,x+w*.78+38,y+h*.52+44],fill=p2)
        d.line([x+35,y+h-30,x+w-35,y+h-30],fill=p2,width=5)
        for i in range(3): d.rectangle([x+w*.36+i*66,y+h-78,x+w*.36+i*66+52,y+h-34],outline=p,width=4)
    else: # layers
        for i in range(7):
            yy=y+h-58-i*30; ww=w-150-i*20
            d.rounded_rectangle([x+65+i*10,yy,x+65+i*10+ww,yy+21],10,fill=p if i%2==0 else p2)
        d.line([x+w-62,y+45,x+w-62,y+h-40],fill=p2,width=5); d.ellipse([x+w-76,y+32,x+w-48,y+60],fill=p)
    # moving scanner dot for gif frames
    sx=x+40+int((w-80)*(t/11)); d.ellipse([sx-9,y+14,sx+9,y+32],fill=(255,255,255))
def scene(t=0):
    im=Image.new("RGB",(1200,750),(7,13,24)); d=ImageDraw.Draw(im)
    for i in range(40): d.ellipse([-200+i*8,-260+i*5,500+i*8,300+i*5],outline=(16,32,54))
    d.rounded_rectangle([44,40,300,112],20,fill=hx(PAL)); d.text((66,56),N,fill=(8,17,31),font=font(38,True))
    d.text((44,132),TITLE,fill=(238,244,252),font=font(40,True))
    d.rounded_rectangle([44,196,730,520],26,fill=(13,24,42),outline=(36,53,79),width=2)
    motif(d,64,216,640,280,t)
    for i,(nm,sc) in enumerate(DATA):
        y=548+i*38; d.text((44,y),nm[:44],fill=(203,216,233),font=font(21))
        d.rounded_rectangle([560,y+4,1040,y+20],8,fill=(22,38,63)); d.rounded_rectangle([560,y+4,560+int(480*sc/100*(0.35+0.65*t/11 if t else 1)),y+20],8,fill=hx(PAL))
        d.text((1060,y),str(sc),fill=hx(PAL2),font=font(22,True))
    return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
scene(11).save(os.path.join(ROOT,"assets","print.png"))
frames=[scene(t).resize((800,500)) for t in range(12)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
logo='<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240"><rect width="240" height="240" rx="48" fill="#0a1424"/><circle cx="120" cy="104" r="58" fill="none" stroke="'+PAL+'" stroke-width="12"/><circle cx="120" cy="104" r="18" fill="'+PAL2+'"/><text x="120" y="208" text-anchor="middle" fill="#e8eef7" font-family="sans-serif" font-size="30" font-weight="700">'+N+'</text></svg>\n'
open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
print("assets ok")
