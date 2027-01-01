"""Pages to look through every movement of every unit, and a list of where it flickers or jumps.
  uv run --with pillow --with numpy python art/kit/review.py target/smooth OUT [NAME...]
OUT/UNIT-MOVEMENT.png shows every picture in order from three directions. What to look for is in docs/EXPANDING.md."""
import sys, os, glob, numpy as np
from concurrent.futures import ProcessPoolExecutor
from PIL import Image, ImageDraw
R, OUT = (a.rstrip("/") for a in (sys.argv + ["", ""])[1:3])
def load(f):
    im=Image.open(f"{R}/{f}"+".png").convert("RGBA"); W=H=0; k=0; C={}
    for l in open(f"{R}/{f}"+".txt"):
        p=l.split()
        if p and p[0]=="cell": W,H=int(p[1]),int(p[2])
        if p and p[0]=="clip": n,d=int(p[2]),int(p[3]); C[p[1]]=(k,n,d); k+=n*d
    def cell(c,d,i):
        k,n,_=C[c]; j=k+d*n+i; x,y=j%32*W,j//32*H; return im.crop((x,y,x+W,y+H))
    return C,cell

def pages(f):
    C,cell=load(f); n0=f.split("/")[1]
    for c,(k,n,D) in C.items():
        dirs=[2,5,13] if D==16 else [1,3,6]
        rows=[]
        for d in dirs:
            L=[cell(c,d,i) for i in range(n)]; bb=[x.getbbox() for x in L]; b=(min(x[0] for x in bb),min(x[1] for x in bb),max(x[2] for x in bb),max(x[3] for x in bb)); rows.append([x.crop(b) for x in L])
        w=max(r[0].width for r in rows)+8; per=max(1,min(n,int(1500/w))); z=min(1.6,1500/(w*per)); parts=[(d,i,r[i:i+per]) for d,r in zip(dirs,rows) for i in range(0,n,per)]
        H=sum(p[2][0].height+14 for p in parts); o=Image.new("RGBA",(w*per,H),(112,130,80,255)); g=ImageDraw.Draw(o); y=0
        for d,i,r in parts:
            for a,x in enumerate(r): o.alpha_composite(x,(a*w,y+12)); g.text((a*w+2,y),f"d{d} f{i+a}",fill=(255,255,255))
            y+=r[0].height+14
        o.resize((int(o.width*z),int(o.height*z)),Image.LANCZOS).convert("RGB").save(f"{OUT}/{n0}-{c}.png")
LOOP={"walk","idle","wood","food","ore","chop","mine","farm","build","forage","sow"}
def flicker(f):
    C,cell=load(f); out=[]
    for c,(k,n,D) in C.items():
        if n<3: continue
        for d in range(D):
            a=[]
            for i in range(n):
                x=np.asarray((lambda z:z.resize((z.width//2,z.height//2)))(cell(c,d,i))).astype(np.float32); m=x[...,3:]/255; a.append(x[...,:3]*m+128*(1-m))
            A=np.mean([(np.abs(x-128).sum(2)>20).sum() for x in a])
            t=lambda p,q: np.abs(a[p%n]-a[q%n]).sum()/3/A
            I=range(n) if c in LOOP else range(1,n-1)
            s=[t(i,i+1) for i in range(n if c in LOOP else n-1)]
            pop=[(min(t(i-1,i),t(i,i+1))/max(t(i-1,i+1),1.0),i) for i in I]
            p=max(pop); j=int(np.argmax(s)); med=np.median(s)
            out.append((f,c,d,p[0],p[1],s[j]/max(med,1),j,float(np.mean([q[0] for q in pop])),med))
    return out
if __name__ == "__main__":
    F = [x[len(R) + 1:-4] for x in sorted(glob.glob(f"{R}/*/*.txt")) if len(sys.argv) < 4 or os.path.basename(x)[:-4] in sys.argv[3:]]; os.makedirs(OUT, exist_ok=True)
    with ProcessPoolExecutor(8) as e: list(e.map(pages, F)); L = sum(e.map(flicker, F), [])
    print("most flicker (unit, movement, direction, how much, picture):"); [print(" ", *r[:3], f"{r[3]:.2f}", r[4]) for r in sorted(L, key=lambda r: -r[3])[:25]]
    print("largest jump (times the usual step):"); [print(" ", *r[:3], f"{r[5]:.1f}", r[6]) for r in sorted([r for r in L if r[1] != "die"], key=lambda r: -r[5])[:25]]
