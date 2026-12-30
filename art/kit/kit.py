# Block models seen through the game's exact camera (2:1, no converging lines).
# Local +x runs up-right on screen, +y up-left; the faces at x0 (sunlit) and y0 (shaded) look at the viewer.
import bpy, math
from mathutils import Matrix, Vector as V
# Plain colours only tell the painter what is what. Nothing may be light blue (the backdrop).
COL=dict(rug=(.36,.09,.07),thatch=(.42,.31,.14),wall=(.74,.66,.50),timber=(.20,.12,.07),stone=(.40,.39,.36),tile=(.50,.17,.08),wood=(.33,.25,.17),cloth=(.9,0,.9),dark=(.03,.02,.02),straw=(.62,.47,.2),plank=(.36,.32,.27),leaf=(.1,.2,.05),white=(.8,.8,.8))
SUN=V((.80,-.25,-1)).normalized()      # travels right and slightly toward the viewer
MAT={}; WHITE=False
def mat(c):
    c='white' if WHITE else c
    if c not in MAT:
        m=bpy.data.materials.new(c); m.use_nodes=True; b=m.node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value=(*COL[c],1); b.inputs['Roughness'].default_value=1; MAT[c]=m
    return MAT[c]
class Kit:
    def __init__(s,n,at=(0,0),name='b'):   # n tiles square, centred on `at` (screen-aligned ground coordinates)
        s.M=Matrix.Translation((at[0],at[1],0))@Matrix.Rotation(math.pi/4,4,'Z')@Matrix.Translation((-n/2,-n/2,0)); s.objs=[]; s.name=name
    def mesh(s,vs,fs,c):
        me=bpy.data.meshes.new(s.name); me.from_pydata([s.M@V(v) for v in vs],[],fs); me.materials.append(mat(c)); o=bpy.data.objects.new(s.name,me); bpy.context.collection.objects.link(o); s.objs.append(o)
    def box(s,x0,y0,z0,x1,y1,z1,c):
        s.mesh([(x,y,z) for z in (z0,z1) for x,y in ((x0,y0),(x1,y0),(x1,y1),(x0,y1))],[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],c)
    def slab(s,q,t,c):                      # four corners, thickness downward
        s.mesh([(x,y,z-t) for x,y,z in q]+list(q),[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],c)
    def gable(s,x0,y0,x1,y1,z,h,ax,c,wall='wall',o=.13,t=.08):
        if ax=='x':
            m=(y0+y1)/2; k=h/(m-y0); a=(x0,y0,z),(x0,y1,z),(x0,m,z+h),(x1,y0,z),(x1,y1,z),(x1,m,z+h)
            s.slab([(x0-o,y0-o,z-o*k+t),(x1+o,y0-o,z-o*k+t),(x1+o,m,z+h+t),(x0-o,m,z+h+t)],t,c); s.slab([(x0-o,m,z+h+t),(x1+o,m,z+h+t),(x1+o,y1+o,z-o*k+t),(x0-o,y1+o,z-o*k+t)],t,c)
        else:
            m=(x0+x1)/2; k=h/(m-x0); a=(x0,y0,z),(x1,y0,z),(m,y0,z+h),(x0,y1,z),(x1,y1,z),(m,y1,z+h)
            s.slab([(x0-o,y0-o,z-o*k+t),(m,y0-o,z+h+t),(m,y1+o,z+h+t),(x0-o,y1+o,z-o*k+t)],t,c); s.slab([(m,y0-o,z+h+t),(x1+o,y0-o,z-o*k+t),(x1+o,y1+o,z-o*k+t),(m,y1+o,z+h+t)],t,c)
        if wall: s.mesh(a,[(0,1,2),(3,5,4),(0,2,5,3),(1,4,5,2),(0,3,4,1)],wall)
    def post(s,x,y,h,c='timber',r=.045,z=0): s.box(x-r,y-r,z,x+r,y+r,h,c)
    def fence(s,a,b,h=.26):
        d=V(b)-V(a); n=max(2,round(d.length/.3))
        for i in range(n+1): p=V(a)+d*i/n; s.post(p.x,p.y,h,'wood',.025)
        for z in (.09,.19):
            q=(min(a[0],b[0])-.012,min(a[1],b[1])-.012,max(a[0],b[0])+.012,max(a[1],b[1])+.012); s.box(q[0],q[1],z,q[2],q[3],z+.04,'wood')
def camera(w,h,scale,look=(0,0,0)):       # scale: ground units across the picture
    c=bpy.data.cameras.new('c'); o=bpy.data.objects.new('c',c); bpy.context.collection.objects.link(o); c.type='ORTHO'; c.clip_end=400; c.ortho_scale=scale
    fw=V((0,math.cos(math.pi/6),-.5)); o.rotation_euler=(math.pi/3,0,0); o.location=V(look)-fw*150
    s=bpy.context.scene; s.camera=o; s.render.resolution_x=w; s.render.resolution_y=h; return o
def light(sun=3.2,sky=.8):       # guides; the bake uses less so that open ground stays below white
    l=bpy.data.lights.new('s','SUN'); l.energy=sun; l.angle=.03; o=bpy.data.objects.new('s',l); bpy.context.collection.objects.link(o); o.rotation_euler=SUN.to_track_quat('-Z','Y').to_euler()
    w=bpy.data.worlds.new('w'); w.use_nodes=True; w.node_tree.nodes['Background'].inputs[0].default_value=(.8,.88,1,1); w.node_tree.nodes['Background'].inputs[1].default_value=sky; bpy.context.scene.world=w
def clear():
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
    for m in list(bpy.data.meshes): bpy.data.meshes.remove(m)
def setup(n=24):
    s=bpy.context.scene; s.render.engine='CYCLES'; s.cycles.samples=n; s.cycles.use_denoising=True; s.cycles.max_bounces=3; s.view_settings.view_transform='Standard'; s.render.film_transparent=True
def merlons(k,x0,y0,x1,y1,z,step=.16):
    def run(a,b,f):
        n=max(2,round((b-a)/step/2)*2+1); w=(b-a)/n
        for i in range(0,n,2): f(a+i*w,a+(i+1)*w)
    run(x0,x1,lambda p,q:(k.box(p,y0,z,q,y0+.07,z+.13,'stone'),k.box(p,y1-.07,z,q,y1,z+.13,'stone')))
    run(y0+.16,y1-.16,lambda p,q:(k.box(x0,p,z,x0+.07,q,z+.13,'stone'),k.box(x1-.07,p,z,x1,q,z+.13,'stone')))
def lathe(k,x,y,P,c,n=20,turn=0):        # turned solid from (height, radius) pairs, bottom first
    a=[2*math.pi*(i+turn)/n for i in range(n)]
    vs=[(x+max(r,.002)*math.cos(t),y+max(r,.002)*math.sin(t),z) for z,r in P for t in a]
    k.mesh(vs,[tuple(range(n))[::-1],tuple(range(len(vs)-n,len(vs)))]+[(j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i) for j in range(len(P)-1) for i in range(n)],c)
def envoy(k,poles=((.2,1.8,'x'),(1.8,.2,'y')),h=1.55,c='timber'):   # the common sign of an embassy: two tall poles with long banners, one at each end of the front, and gift chests
    for x,y,ax in poles:
        k.post(x,y,h,c,.032); k.box(x-.06,y-.06,h,x+.06,y+.06,h+.07,c); k.box(x-.09,y-.09,0,x+.09,y+.09,.1,'stone')
        k.box(*((x-.075,y-.2,h-.1,x-.035,y+.2,h-.06) if ax=='x' else (x-.2,y-.075,h-.1,x+.2,y-.035,h-.06)),c); k.box(*((x-.065,y-.15,h-.95,x-.045,y+.15,h-.1) if ax=='x' else (x-.15,y-.065,h-.95,x+.15,y-.045,h-.1)),'cloth')
def chest(k,x,y,z=0,w=.24,d=.16,h=.13):
    k.box(x,y,z,x+d,y+w,z+h,'wood'); k.box(x-.01,y-.01,z+h,x+d+.01,y+w+.01,z+h+.05,'timber')
    for u in (.05,w-.08): k.box(x-.014,y+u,z,x+d*.5,y+u+.03,z+h+.055,'dark')
