exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import glob,os
D='/tmp/claude-0/s/232115658983/scratchpad/g/conv/carry/data/mcwfences/sunrise/block/'
V={os.path.basename(p)[:-5]:'middle' in json.load(open(p))['state_properties']['fencepart']['values'] for p in sorted(glob.glob(D+'*.json')) if json.load(open(p))['template'].endswith('oak_fence') and 'fencepart' in json.load(open(p)).get('state_properties',{})}
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state'))
P=lambda x,y,z,k='fencepart':(re.search(k+r'=(\w+)',st(x,y,z)) or [0,'-'])[1]
def espera(f,quiere):
    for _ in range(25):
        r=f()
        if r==quiere: break
        time.sleep(.1)
    return r
pos={g:(1+(i%7)*4,4+(i//7)*6) for i,g in enumerate(V)}; fallos=[]
def mira(t,ys,quiere,g):
    x,z=pos[g]; r=espera(lambda:[P(x,150+y,z) for y in ys],quiere)
    if r!=quiere: fallos.append((t,g,r,quiere))
if sys.argv[1]=='1':
    cmd('gamemode spectator'); cmd('tp @s 14.5 158 -4 0 40'); time.sleep(3); cmd('fill 0 149 -8 40 149 40 minecraft:smooth_stone'); cmd('fill 0 150 -8 40 157 40 air'); cmd('gamemode creative'); time.sleep(.5)
    for g,(x,z) in pos.items():
        for y in range(3): cmd(f'setblock {x} {150+y} {z} mcwfences:{g}'); cmd(f'setblock {x+1} {150+y} {z} mcwfences:{g}')
    for g,m in V.items(): mira('3 altas',(0,1,2),['bottom','middle' if m else 'bottom','top'],g)
    for g,(x,z) in pos.items(): cmd(f'setblock {x} 152 {z} air')
    for g in V: mira('sin la de arriba',(0,1),['bottom','top'],g)
    for g,(x,z) in pos.items(): cmd(f'setblock {x} 150 {z} air'); cmd(f'setblock {x} 152 {z} mcwfences:{g}')
    for g in V: mira('sin la de abajo',(1,2),['bottom','top'],g)
    for g,(x,z) in pos.items(): cmd(f'setblock {x} 150 {z} mcwfences:{g}')
    for g,m in V.items(): mira('repuesta',(0,1,2),['bottom','middle' if m else 'bottom','top'],g)
    print('VALLAS',len(V),'FALLOS',len(fallos),fallos[:4])
    # a manos: se une a otras cosas
    x=5; vecinos=['minecraft:oak_fence','minecraft:cobblestone_wall','minecraft:oak_fence_gate[facing=north]','mcwfences:oak_curved_gate','mcwfences:cathedral_metal_fence','minecraft:stone','minecraft:oak_leaves','minecraft:glass_pane','minecraft:torch']
    for i,v in enumerate(vecinos):
        zz=22+i*2; cmd(f'setblock {x} 150 {zz} mcwfences:acorn_metal_fence'); cmd(f'setblock {x+1} 150 {zz} {v}')
    time.sleep(.6); print('UNE',{v.split(':')[1]:P(x,150,22+i*2,'east') for i,v in enumerate(vecinos)})
    # colocadas a mano, tocando la cara de arriba
    cmd('tp @s 20.5 150 22.5 0 30'); cmd('item replace entity @s weapon.mainhand with mcwfences:cathedral_metal_fence 9'); time.sleep(.5)
    for y in (149,150,151): r=do(f'interact 20 {y} 25 up'); time.sleep(.4)
    print('A MANO',espera(lambda:[P(20,150+y,25) for y in range(3)],['bottom','middle','top']))
    cmd('tp @s 14.5 154 -2.5 0 25'); time.sleep(1); do('screenshot /home/user/lab/v1.png'); cmd('tp @s 4 152 0 0 10'); time.sleep(1); do('screenshot /home/user/lab/v2.png')
json.dump({g:[st(x+d,150+y,z) for d in (0,1) for y in range(3)] for g,(x,z) in pos.items()},open(f'/home/user/lab/vest{sys.argv[1]}.json','w'))
if sys.argv[1]=='2': print('IGUAL TRAS REINICIAR',json.load(open('/home/user/lab/vest1.json'))==json.load(open('/home/user/lab/vest2.json')))
