"""Ships in eight true directions.  uv run --with pillow --with numpy python -I art/kit/make_ships.py STEP SHIP
  guide  render the model in 8 directions     paint  have Codex paint all eight in one picture
  fit    lay each painting on its model       look   the finished ship on water, art/kit/work/ships_SHIP/look.png
  all    the four in turn
SHIP is a name in ships.py. Written to art/ships/: SHIP_DIR.png (magenta = team cloth), SHIP_DIR.height.png (height above
the water, 255 = 4 tiles, 0 = at or below the waterline) and in ships.txt: name direction px_per_tile anchor_x anchor_y
(128 px per tile in the game; anchor = centre of the hull at the waterline). Direction 0 faces the viewer, then clockwise from above: 2 left, 4 away, 6 right."""
import sys, os, json, math, subprocess
H=os.path.dirname(os.path.abspath(__file__)); BLEND='--' in sys.argv; step,name=sys.argv[sys.argv.index('--')+1:] if BLEND else sys.argv[1:3]
W=f'{H}/work/ships_{name}'; OUT=f'{H}/../ships'; os.makedirs(W,exist_ok=True); os.makedirs(OUT,exist_ok=True); CW,CH=384,512; COS=math.cos(math.pi/6)
if BLEND:                                    # inside Blender: guide and height pictures of all eight
    sys.path.insert(0,H); from kit import *; import ships
    f,desc=ships.SHIPS[name]; s=bpy.context.scene; views=[]; heading=lambda d:math.atan2(-math.cos(d*math.pi/4),-math.sin(d*math.pi/4))
    def model(d): clear(); k=Kit(0); k.M=Matrix.Rotation(heading(d),4,'Z'); f(k); return k
    for d in range(8):
        v=[p.co for o in model(d).objs for p in o.data.vertices]; x=[p.x for p in v]; y=[p.y*.5+p.z*COS for p in v]; views.append((min(x),max(x),min(y),max(y)))
    ppu=min(min(CW*.88/(b-a),CH*.88/(q-p)) for a,b,p,q in views); mid=[((a+b)/2,(p+q)/2) for a,b,p,q in views]
    json.dump(dict(ppu=ppu,mid=mid,desc=desc),open(f'{W}/ship.json','w'))
    def shot(p): s.render.filepath=p; bpy.ops.render.render(write_still=True)
    m=bpy.data.materials.new('h'); m.use_nodes=True; t=m.node_tree; e=t.nodes.new('ShaderNodeEmission'); g=t.nodes.new('ShaderNodeNewGeometry'); x=t.nodes.new('ShaderNodeSeparateXYZ'); q=t.nodes.new('ShaderNodeMath'); q.operation='DIVIDE'; q.inputs[1].default_value=4
    t.links.new(g.outputs['Position'],x.inputs[0]); t.links.new(x.outputs['Z'],q.inputs[0]); t.links.new(q.outputs[0],e.inputs['Color']); t.links.new(e.outputs[0],t.nodes['Material Output'].inputs['Surface'])
    for d in range(8):
        k=model(d); setup(48); s.view_settings.view_transform='Standard'; s.render.image_settings.color_depth='8'; camera(CW,CH,CH/ppu,(mid[d][0],0,mid[d][1]/COS)); light(); shot(f'{W}/{d}.guide.png')
        for o in k.objs: o.data.materials.clear(); o.data.materials.append(m)
        s.view_settings.view_transform='Raw'; s.render.image_settings.color_depth='16'; s.cycles.samples=8; s.cycles.use_denoising=False; shot(f'{W}/{d}.height.png')
    sys.exit(0)
import numpy as np
from PIL import Image, ImageFilter
SKY=(169,212,255); at=lambda d:(d%4*CW,d//4*CH); alpha=lambda im:np.asarray(im.convert('RGBA'))[...,3]
CAM="""THE ATTACHED PICTURE IS THE EXACT GEOMETRY: one and the same ship in eight headings, 4 columns and 2 rows. Paint finished, detailed surfaces over these plain models and keep every part in place in every cell: same position, same size, same outline, same heading, same mast, sail, oars and ropes. It is a true isometric parallel projection: there is NO perspective, nothing converges, nothing gets smaller with distance; every vertical is exactly vertical. Do not turn, tilt, mirror, re-frame, straighten or enlarge anything; outlines must not grow outward. All eight cells show the identical ship: same colours, same planks, same rigging, same load, same wear. The sun stays fixed in the upper left of the picture in all cells while the ship turns, as in the guide. Planks run along the hull. The plain light blue backdrop of the guide becomes fully transparent, also between oars and ropes; everything else stays solid. The hull is shown complete down to the keel, dry and hanging in empty space. Never paint water, waves, foam, splashes, reflections, ground or shadow around a ship. Magenta parts are clean cloth, flat pure magenta (#FF00FF); one even colour with soft folds only: no patches, stains, holes or fading on it; no other pink or purple anywhere. No people, no text, no emblems, no lines between cells."""
WEAR="Working vessels, weathered and used: grey-brown old wood, tar stains, salt-bleached rails, creased undyed sailcloth with a few patches. Muted natural colours, dull and slightly dark, never bright, clean or toy-like. Details few and large enough to read at 200 pixels."
def guide():
    r=subprocess.run([os.environ.get('BLENDER','blender'),'-b','--python-exit-code','3','-P',__file__,'--','guide',name],capture_output=True,text=True)
    if r.returncode: sys.exit(r.stdout[-1500:]+r.stderr[-1500:])
    g=Image.new('RGB',(CW*4,CH*2),SKY)
    for d in range(8): p=Image.open(f'{W}/{d}.guide.png').convert('RGBA'); g.paste(p,at(d),p)
    g.save(f'{W}/guide.png')
def paint():
    look=open(f'{H}/look.txt').read().split('\n')[0]; f=f'{W}/paint.png'; J=json.load(open(f'{W}/ship.json'))
    ask=f"Use the built-in image_gen tool exactly once, with the attached picture as its input image, then copy the generated file to ./paint.png. Do not write code, do not post-process, do nothing else. Image prompt: {look} {CAM} Landscape 1536x1024, 4 columns, 2 rows. {WEAR} The ship: {J['desc']}."
    for _ in range(3):
        if os.path.exists(f): os.remove(f)
        subprocess.run(['codex','exec','--ephemeral','--skip-git-repo-check','-s','workspace-write','-C',W,'-i',f'{W}/guide.png','-'],input=ask,text=True,capture_output=True,timeout=900)
        if os.path.exists(f) and alpha(Image.open(f)).min()<40: return
    sys.exit('no transparent painting after 3 tries')
def fit():
    S=Image.open(f'{W}/paint.png').convert('RGBA'); print(name,'painted',S.size); S=S.resize((CW*4,CH*2),Image.LANCZOS); J=json.load(open(f'{W}/ship.json')); ppu=J['ppu']; b=60; txt=[]; A=alpha(S)>60
    def cut(m,c):                            # painted ships drift: part them at the emptiest line near a cell edge
        n=m.sum(1)[c-45:c+45]; q=np.nonzero(n==n.min())[0]; return c-45+int(q[np.abs(q-45).argmin()])
    mid=cut(A,CH)
    middle=lambda m:[(q.min()+q.max())/2 for q in np.nonzero(m)[::-1]]
    for d in range(8):
        i,j=d%4,d//4; T=A[mid*j:mid if j==0 else CH*2].T; L=[0,*(cut(T,CW*q) for q in (1,2,3)),CW*4]; im=S.crop((L[i],mid*j,L[i+1],mid if j==0 else CH*2)); g=alpha(Image.open(f'{W}/{d}.guide.png'))>120; gx,gy=middle(g); g=np.pad(g,b); best=(0,)
        for k in np.arange(.88,1.08,.01):    # middle on middle, then nudge
            p=alpha(im.resize((round(im.width*k),round(im.height*k))))>140; px,py=middle(p); ys,xs=np.nonzero(p); n=len(ys); ox,oy=round(gx-px),round(gy-py)
            for dx in range(ox-6,ox+7):
                for dy in range(oy-6,oy+7):
                    X,Y=xs+dx+b,ys+dy+b; i=g[Y.clip(0,CH+2*b-1),X.clip(0,CW+2*b-1)].sum(); v=i/(n+g.sum()-i)
                    if v>best[0]: best=(v,k,dx,dy)
        v,k,X,Y=best; a=Image.new('RGBA',(CW,CH)); a.paste(im.resize((round(im.width*k),round(im.height*k)),Image.LANCZOS),(X,Y))
        c=np.asarray(a).astype(float); c[...,3]=np.clip((c[...,3]/255-.25)/.65,0,1)*255; c[c[...,3]==0]=0        # the painter's faint veil
        q=np.asarray(Image.open(f'{W}/{d}.height.png')).astype(float); al=q[...,3]/q[...,3].max(); hh=np.round(q[...,0]/(65535 if q.max()>255 else 255)*255).clip(0,255); known=al>=.5; hh[~known]=0
        for _ in range(40):                  # what sticks out of the model takes the height next to it
            if known.all(): break
            m=np.asarray(Image.fromarray(hh.astype('uint8')).filter(ImageFilter.MaxFilter(3))); kn=np.asarray(Image.fromarray((known*255).astype('uint8')).filter(ImageFilter.MaxFilter(3)))>0; hh=np.where(known,hh,m); known=kn
        ys,xs=np.nonzero(c[...,3]>8); x0,y0,x1,y1=xs.min(),ys.min(),xs.max()+1,ys.max()+1
        cloth=np.clip((c[...,2]-c[...,1])/np.maximum(c[...,0],1)*4-.2,0,1); c[...,2]+=(np.maximum(c[...,0],c[...,2])-c[...,2])*cloth     # crimson cloth would look violet on a blue player
        Image.fromarray(c.astype('uint8')).crop((x0,y0,x1,y1)).save(f'{OUT}/{name}_{d}.png'); Image.fromarray(np.where(c[...,3]>8,hh,0).astype('uint8')).crop((x0,y0,x1,y1)).save(f'{OUT}/{name}_{d}.height.png')
        txt.append(f"{name} {d} {ppu*2**.5:.2f} {CW/2-J['mid'][d][0]*ppu-x0:.1f} {CH/2+J['mid'][d][1]*ppu-y0:.1f}"); print(name,d,f'match {v:.3f} scale {k:.2f}','' if v>.86 else '  <-- POOR')
    f=f'{OUT}/ships.txt'; old=[l for l in open(f).read().split('\n') if l and l.split()[0]!=name] if os.path.exists(f) else []; open(f,'w').write('\n'.join(sorted(old+txt))+'\n')
def look():                                  # game size, with the shadow its heights throw and the drowned part of the hull tinted
    w,h=300,350; g=np.asarray(Image.open(f'{H}/../../assets/t_water.png').convert('RGB').resize((600,600))).astype(float)*.55+22; C=np.tile(g,(2,3,1))[:h*2,:w*4].copy()
    for l in open(f'{OUT}/ships.txt'):
        n,d,t,ax,ay=l.split(); d=int(d)
        if n!=name: continue
        k=128/float(t); I=Image.open(f'{OUT}/{n}_{d}.png'); z=(round(I.width*k),round(I.height*k)); im=np.asarray(I.resize(z,Image.LANCZOS)).astype(float); hh=np.asarray(Image.open(f'{OUT}/{n}_{d}.height.png').resize(z,Image.NEAREST))/255*4*90.51
        X=d%4*w+w//2-round(float(ax)*k); Y=d//4*h+h-75-round(float(ay)*k); S=np.zeros(C.shape[:2]); ys,xs=np.nonzero((im[...,3]>128)&(hh>0)); q=hh[ys,xs]
        S[(Y+ys+q*(COS+.125)).round().astype(int).clip(0,h*2-1),(X+xs+q*.8).round().astype(int).clip(0,w*4-1)]=255
        S=np.asarray(Image.fromarray(S.astype('uint8')).filter(ImageFilter.MaxFilter(3)).filter(ImageFilter.GaussianBlur(1)))/255; C*=1-.4*S[...,None]
        im[hh<=0,:3]=im[hh<=0,:3]*.35+np.array((30,62,66)); im[hh<=0,3]*=.6; a=im[...,3:]/255; b=C[Y:Y+z[1],X:X+z[0]]; b[:]=b*(1-a)+im[...,:3]*a
    Image.fromarray(C.clip(0,255).astype('uint8')).save(f'{W}/look.png')
for f in (guide,paint,fit,look) if step=='all' else (globals()[step],): f()
