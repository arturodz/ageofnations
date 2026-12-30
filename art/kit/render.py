"""Blender side of make.py:  Blender -b -P render.py -- guide|bake SET SHEET"""
import sys, os, json, importlib
H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H)
import kit; from kit import *
job,name,sheet=sys.argv[sys.argv.index('--')+1:]
mod=importlib.import_module(name); W=f'{H}/work/{sheet}'; os.makedirs(W,exist_ok=True); s=bpy.context.scene; n=len(mod.SHEETS[sheet]); cell=1254//(1 if n==1 else 2 if n<5 else 3)
def shot(p): s.render.filepath=p; bpy.ops.render.render(write_still=True)
def plain(k):                       # everything white, or its height above ground as brightness (4 tiles = 1)
    m=bpy.data.materials.new('h'); m.use_nodes=True; t=m.node_tree; o=t.nodes['Material Output']; e=t.nodes.new('ShaderNodeEmission'); g=t.nodes.new('ShaderNodeNewGeometry'); x=t.nodes.new('ShaderNodeSeparateXYZ'); d=t.nodes.new('ShaderNodeMath'); d.operation='DIVIDE'; d.inputs[1].default_value=4
    t.links.new(g.outputs['Position'],x.inputs[0]); t.links.new(x.outputs['Z'],d.inputs[0]); t.links.new(d.outputs[0],e.inputs['Color']); t.links.new(e.outputs[0],o.inputs['Surface'])
    for o in k.objs: o.data.materials.clear(); o.data.materials.append(m)
for n,f,t,_ in mod.SHEETS[sheet]:
    clear(); setup(24); k=Kit(t); f(k)
    v=[p.co for o in k.objs for p in o.data.vertices]; sx=[p.x for p in v]; sy=[p.y*.5+p.z*.8660254 for p in v]
    mid=((max(sx)+min(sx))/2,(max(sy)+min(sy))/2); span=max(max(sx)-min(sx),max(sy)-min(sy),t*1.4142)*1.2
    if job=='guide':
        s.view_settings.view_transform='Standard'; camera(cell,cell,span,(mid[0],0,mid[1]/.8660254)); light(); shot(f'{W}/{n}.guide.png')
        json.dump(dict(tiles=t,span=span,mid=mid),open(f'{W}/{n}.json','w'))
    else:
        s.view_settings.view_transform='Raw'; s.render.image_settings.color_depth='16'
        plain(k); s.cycles.samples=8; s.cycles.use_denoising=False; camera(cell,cell,span,(mid[0],0,mid[1]/.8660254)); shot(f'{W}/{n}.height.png')
        kit.WHITE=True; kit.MAT.clear(); clear(); k=Kit(t); f(k); light(1.9,.5); s.cycles.samples=64; s.cycles.use_denoising=True
        me=bpy.data.meshes.new('g'); me.from_pydata([(-60,-60,0),(60,-60,0),(60,60,0),(-60,60,0)],[],[(0,1,2,3)]); me.materials.append(mat('white')); g=bpy.data.objects.new('g',me); bpy.context.collection.objects.link(g)
        for o in k.objs: o.visible_camera=False
        q=t*1.4142+5; camera(int(q*90.51),int(q*45.25),q,(0,0,0)); shot(f'{W}/{n}.ground.png'); kit.WHITE=False; kit.MAT.clear()   # 128 px per tile width
