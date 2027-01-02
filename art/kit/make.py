"""Buildings at the game's exact angle.  uv run --with pillow --with numpy python -I art/kit/make.py STEP SET SHEET
  guide  render the plain blocks        paint  have Codex paint over them
  fit    lay the painting exactly on the blocks, bake shadow and height, write art/town/
  all    the three in turn              look   art/kit/work/SHEET/look.png, finished pieces on grass with their shadows
Written per building: NAME.png (magenta = team cloth), NAME.shade.png (light on the ground, 255 = open sun),
NAME.height.png (height above ground, 255 = 4 tiles) and a line in SHEET.txt: name tiles px_per_tile anchor_x anchor_y shade_anchor_x shade_anchor_y
(anchor = pixel of the centre of the plan on the ground; the shade picture is at 128 px per tile)."""
import sys, os, re, json, subprocess
import numpy as np
from PIL import Image, ImageFilter
H=os.path.dirname(os.path.abspath(__file__)); OUT=f'{H}/../town'; BL=os.environ.get('BLENDER','blender')
step,name,sheet=sys.argv[1:4]; W=f'{H}/work/{sheet}'; os.makedirs(W,exist_ok=True); os.makedirs(OUT,exist_ok=True); SKY=(169,212,255)
LOOK=[l for l in open(f'{H}/look.txt').read().split('\n') if l.strip()]
CAM="""THE ATTACHED PICTURE IS THE EXACT GEOMETRY. Paint finished, detailed surfaces over these plain blocks and keep every block in place: same position, same size, same outline, same angles in every cell. It is a true isometric parallel projection: there is NO perspective, nothing converges, nothing gets smaller with distance; every horizontal edge stays on the 2:1 diagonals exactly as drawn, every vertical is exactly vertical. Do not turn, tilt, re-frame or enlarge anything; outlines must not grow outward. Irregularity comes from texture, small chips, moss, sagging thatch edges of a few pixels, never from bending or moving the structure. Light is as in the guide: faces looking to the lower left are sunlit, faces looking to the lower right are in cool shade. The plain light blue backdrop of the guide becomes fully transparent; everything else stays solid, including flat roofs and the tops of walls and towers. Magenta blocks are clean cloth banners, flat pure magenta (#FF00FF)."""
def blender(job): 
    r=subprocess.run([BL,'-b','--python-exit-code','3','-P',f'{H}/render.py','--',job,name,sheet],capture_output=True,text=True)
    if r.returncode: sys.exit(r.stdout[-1500:]+r.stderr[-1500:])
def names(): return [m for m in json.load(open(f'{W}/list.json'))]
def listing():                       # read the sheet without importing Blender modules
    code=f"import sys,types,json;b=types.ModuleType('bpy');m=types.ModuleType('mathutils');m.Matrix=type('M',(),{{}});V=type('V',(),{{'__init__':lambda s,*a:None,'normalized':lambda s:s}});m.Vector=V;sys.modules['bpy']=b;sys.modules['mathutils']=m;sys.path.insert(0,{H!r});x=__import__({name!r});print(json.dumps([x.STYLE,[[a,t,d] for a,_,t,d in x.SHEETS[{sheet!r}]]]))"
    return json.loads(subprocess.run([sys.executable,'-c',code,sheet],capture_output=True,text=True,check=True).stdout)
style,L=listing(); one=len(L)==1; cols=1 if one else 2 if len(L)<5 else 3; cell=1254//cols; at=lambda i:(i%cols*cell,i//cols*cell); mask=lambda im:np.asarray(im.convert('RGBA'))[...,3]
def guide():
    blender('guide'); g=Image.new('RGB',(1254,1254),SKY)
    for i,(n,t,d) in enumerate(L): p=Image.open(f'{W}/{n}.guide.png').convert('RGBA'); g.paste(p,at(i),p)
    g.save(f'{W}/guide.png')
def paint():
    where=['Top left','Top right','Bottom left','Bottom right'] if cols<3 else [f'Row {i//3+1}, column {i%3+1}' for i in range(9)]; f=f'{W}/paint.png'
    body=f'{style}. '+(f'One building filling the square: {L[0][2]}.' if one else ' '.join(f'{w}: {d}.' for w,(n,t,d) in zip(where,L)))
    ask=f"Use the built-in image_gen tool exactly once, with the attached picture as its input image, then copy the generated file to ./paint.png. Do not write code, do not post-process, do nothing else. Image prompt: {LOOK[0]} {CAM} Square 1254x1254{'' if one else f', {cols} columns, {cols} rows'}. {LOOK[1]} {body}"
    for _ in range(3):
        if os.path.exists(f): os.remove(f)
        subprocess.run(['codex','exec','--ephemeral','--skip-git-repo-check','-s','workspace-write','-C',W,'-i',f'{W}/guide.png','-'],input=ask,text=True,capture_output=True,timeout=900)
        if os.path.exists(f) and mask(Image.open(f)).min()<40: return
    sys.exit('no transparent painting after 3 tries')
def fit():
    S=Image.open(f'{W}/paint.png').convert('RGBA').resize((1254,1254),Image.LANCZOS); txt=[]
    last=f'{W}/{L[-1][0]}.ground.png'
    if not os.path.exists(last) or os.path.getmtime(last)<os.path.getmtime(f'{W}/guide.png'): blender('bake')     # a mere repaint keeps its shadows
    for i,(n,t,d) in enumerate(L):
        x,y=at(i); im=S.crop((x,y,x+cell,y+cell)); small=209; g=mask(Image.open(f'{W}/{n}.guide.png').resize((small,small)))>120; best=(0,)
        for k in np.arange(.70,1.05,.01):
            z=round(small*k); p=mask(im.resize((z,z)))>140; o=20+(small-z)//2
            for dx in range(-13,14):
                for dy in range(-13,14):
                    X,Y=o+dx,o+dy
                    if min(X,Y)<0 or max(X,Y)+z>small+40: continue
                    q=np.zeros((small+40,)*2,bool); q[Y:Y+z,X:X+z]=p; q=q[20:-20,20:-20]; v=(q&g).sum()/(q|g).sum()
                    if v>best[0]: best=(v,k,X-20,Y-20)
        v,k,X,Y=best; r=cell/small; z=round(cell*k); a=Image.new('RGBA',(cell,cell)); a.paste(im.resize((z,z),Image.LANCZOS),(round(X*r),round(Y*r)))
        c=np.asarray(a).astype(float); c[...,3]=np.clip((c[...,3]/255-.25)/.65,0,1)*255; c[c[...,3]==0]=0        # the painter leaves a faint veil and hidden colour behind
        h=np.asarray(Image.open(f'{W}/{n}.height.png')).astype(float); al=h[...,3]/h[...,3].max(); hh=np.round(h[...,0]/(65535 if h.max()>255 else 255)*255).clip(0,255); hh[al<.5]=0; known=al>=.5
        for _ in range(40):                                                                                    # thatch and weeds stick out: they take the height next to them
            if known.all(): break
            m=np.asarray(Image.fromarray(np.where(known,hh,0).astype('uint8')).filter(ImageFilter.MaxFilter(3))); kn=np.asarray(Image.fromarray((known*255).astype('uint8')).filter(ImageFilter.MaxFilter(3)))>0; hh=np.where(known,hh,m); known=kn
        J=json.load(open(f'{W}/{n}.json')); ppu=cell/J['span']; ax,ay=cell/2-J['mid'][0]*ppu,cell/2+J['mid'][1]*ppu
        ys,xs=np.nonzero(c[...,3]>8); x0,y0,x1,y1=xs.min(),ys.min(),xs.max()+1,ys.max()+1
        Image.fromarray(c.astype('uint8')).crop((x0,y0,x1,y1)).save(f'{OUT}/{n}.png'); Image.fromarray(np.where(c[...,3]>8,hh,0).astype('uint8')).crop((x0,y0,x1,y1)).save(f'{OUT}/{n}.height.png')
        s=np.asarray(Image.open(f'{W}/{n}.ground.png')).astype(float)[...,:3].mean(-1); s=np.clip(s/np.median(s[:6]),.25,1); sh,sw=s.shape
        ys,xs=np.nonzero(s<.97); q=(xs.min(),ys.min(),xs.max()+1,ys.max()+1); Image.fromarray((s*255).astype('uint8')).crop(q).save(f'{OUT}/{n}.shade.png')
        txt.append(f'{n} {t} {ppu*1.41421:.2f} {ax-x0:.1f} {ay-y0:.1f} {sw/2-q[0]:.1f} {sh/2-q[1]:.1f}'); print(n,f'match {v:.3f} scale {k:.2f}','' if v>.86 else '  <-- POOR: repaint')
    open(f'{OUT}/{sheet}.txt','w').write('\n'.join(txt)+'\n')
def look():
    g=np.asarray(Image.open(f'{H}/../../assets/t_grass.png').convert('RGB').resize((620,620))).astype(float)*.5+45; P=[l.split() for l in open(f'{OUT}/{sheet}.txt')]
    w=int(max(float(p[1]) for p in P)*128)+380; hh=int(w*1.0); C=np.tile(g,(hh*cols//620+1,w*cols//620+1,1))[:hh*cols,:w*cols].copy()
    for i,p in enumerate(P):
        cx,cy=(i%cols)*w+w//2-60,(i//cols)*hh+int(hh*.68); s=np.asarray(Image.open(f'{OUT}/{p[0]}.shade.png')).astype(float)/255; x,y=cx-round(float(p[5])),cy-round(float(p[6]))
        def on(a,x,y,fn):
            X,Y=max(0,x),max(0,y); b=C[Y:y+a.shape[0],X:x+a.shape[1]]; a=a[Y-y:Y-y+b.shape[0],X-x:X-x+b.shape[1]]; b[:]=fn(b,a)
        on(s,x,y,lambda b,a:b*(a[...,None]*.93+.07)); im=Image.open(f'{OUT}/{p[0]}.png'); k=128/float(p[2]); im=np.asarray(im.resize((round(im.width*k),round(im.height*k)),Image.LANCZOS)).astype(float)
        on(im,cx-round(float(p[3])*k),cy-round(float(p[4])*k),lambda b,a:b*(1-a[...,3:]/255)+a[...,:3]*a[...,3:]/255)
    Image.fromarray(C.clip(0,255).astype('uint8')).save(f'{W}/look.png')
for f in (guide,paint,fit,look) if step=='all' else (globals()[step],): f()
