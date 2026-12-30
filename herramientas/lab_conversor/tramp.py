exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import glob,os
S='/tmp/claude-0/s/232115658983/scratchpad/t/n_trap/carry/'
T={os.path.basename(p)[:-5]:json.load(open(p)) for p in sorted(glob.glob(S+'data/mcwtrpdoors/sunrise/block/*.json'))}; N=list(T)
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state')); P=lambda s,k:(m:=re.search(k+r'=(\w+)',s)) and m[1]
pos={n:(1+(i%20)*3,150,2+(i//20)*3) for i,n in enumerate(N)}; q=sys.argv[1]
def limpio():
    cmd('gamemode creative'); cmd('tp @s 30 158 20 0 60'); time.sleep(3)
    for z in (0,32): cmd(f'fill 0 149 {z} 63 149 {z+31} minecraft:smooth_stone'); cmd(f'fill 0 150 {z} 63 156 {z+31} air')
    cmd('clear @s'); time.sleep(.3)
if q=='poner':
    limpio()
    for n,(x,y,z) in pos.items(): cmd(f'setblock {x} {y} {z} mcwtrpdoors:{n}')
    time.sleep(1); mal=[n for n,p in pos.items() if not st(*p).startswith('mcwtrpdoors:'+n)]; print('puestos',len(N)-len(mal),'de',len(N),mal[:5])
    json.dump({n:st(*p) for n,p in pos.items()},open('/home/user/lab/destrap.json','w'))
if q=='grabar':
    C=[(n,'flattened' if 'flattened' in d.get('state_properties',{}) else 'engraved') for n,d in T.items() if d.get('state_properties')]; mal=[]
    cmd('gamemode creative'); ult=None
    for v in ('true','false'):
      for n,k in sorted(C,key=lambda c:c[1]):
        x,y,z=pos[n]; h='diamond_shovel' if k=='flattened' else 'diamond_pickaxe'
        if h!=ult: cmd('item replace entity @s weapon.mainhand with minecraft:'+h); ult=h; time.sleep(.3)
        cmd(f'tp @s {x+.5} 152 {z-1.5} 0 50'); time.sleep(.12); do(f'interact {x} {y} {z} up')
        for _ in range(20):
            r=P(st(x,y,z),k)
            if r==v: break
            time.sleep(.05)
        if r!=v: mal.append((n,k,v,r))
    print('cambian',len(C)*2-len(mal),'de',len(C)*2,mal[:5])
if q=='detalle':
    n=next(k for k in N if 'engraved' in T[k].get('state_properties',{})); x,y,z=pos[n]; cmd('gamemode survival'); cmd(f'tp @s {x+.5} 150 {z-1.5} 0 40')
    for it in ('stick','diamond_shovel','iron_pickaxe'):
        cmd('item replace entity @s weapon.mainhand with minecraft:'+it); time.sleep(.4); a=P(st(x,y,z),'engraved'); do(f'interact {x} {y} {z}'); time.sleep(.5); print(it,a,'->',P(st(x,y,z),'engraved'),cmd('data get entity @s SelectedItem').get('chat'))
    cmd('item replace entity @s weapon.mainhand with minecraft:iron_pickaxe[damage=249]'); time.sleep(.4); do(f'interact {x} {y} {z}'); time.sleep(.5); print('a punto de romperse ->',cmd('data get entity @s SelectedItem').get('chat'))
if q=='colocar':
    cmd('gamemode creative'); cmd('item replace entity @s weapon.mainhand with mcwtrpdoors:birch_planks_path 9'); cmd('fill 20 150 58 40 152 63 air')
    for i,yaw in enumerate((0,90,180,-90)):
        X=24+i*4; dx,dz=((0,1),(-1,0),(0,-1),(1,0))[i]; cmd(f'tp @s {X+.5} 150 60.5 {yaw} 50'); time.sleep(.5); do(f'interact {X+dx} 149 {60+dz} up'); time.sleep(.4); print('yaw',yaw,st(X+dx,150,60+dz)[-14:])
    cmd('clear @s'); cmd('fill 20 150 50 30 150 50 mcwtrpdoors:brick_square_paving'); cmd('tp @s 25.5 150 49.2 0 0'); time.sleep(.6); do('move forward 0.3'); time.sleep(1.2); print('anda por encima',do('state')['player']['position'])
if q=='nombres':
    r=[re.search(r'\[(.*?)\]',' '.join(cmd(f'give @s mcwtrpdoors:{b}').get('chat') or ['[?]']))[1] for b in N[::12]]; print(r); cmd('clear @s')
if q=='tras':
    cmd('tp @s 30 158 20 0 60'); time.sleep(3); v=json.load(open('/home/user/lab/destrap.json')); g={n:st(*pos[n]) for n in v}; print([(n,s,g[n]) for n,s in v.items() if g[n]!=s]); print('tras reiniciar',sum(g[n]==s for n,s in v.items()),'de',len(v))

if q=='botin':
    ids=lambda:[(re.search(r'mcw\w+:\w+',c)[0],re.search(r'count: (\d+)',c)[1]) for c in cmd('execute as @e[type=item] run data get entity @s Item').get('chat') or [] if 'mcw' in c]
    for b in ('oak_ranch_trapdoor','pale_oak_blossom_trapdoor','dark_oak_blossom_trapdoor','metal_trapdoor'):
        cmd('gamemode creative'); cmd('fill 44 150 58 48 152 63 air'); cmd('tp @s 46.5 150 59.5 0 45'); cmd('gamemode survival'); cmd('item replace entity @s weapon.mainhand with minecraft:diamond_pickaxe'); cmd(f'setblock 46 150 61 mcwtrpdoors:{b}'); cmd('kill @e[type=item]'); time.sleep(.4)
        do('break 46 150 61 --timeout 8'); time.sleep(.3); r=ids(); print(b,r)
    cmd('gamemode creative')
if q=='foto':
    cmd('gamemode creative'); cmd('fill 0 149 40 63 149 63 minecraft:grass_block'); cmd('fill 0 150 40 63 156 63 air')
    A=[f'{m}_{p}' for m in ('andesite','brick','sandstone') for p in ('flagstone','running_bond','windmill_weave','crystal_floor')]; B=[f'brick_{p}' for p in ('basket_weave_paving','square_paving','diamond_paving','clover_paving','dumble_paving','honeycomb_paving')]+['birch_planks_path','cherry_planks_path','brick_strewn_rocky_path','brick_running_bond_path']
    for i,b in enumerate(A): cmd(f'fill {10+i*2} 149 50 {11+i*2} 149 53 mcwtrpdoors:{b}'); cmd(f'setblock {10+i*2} 149 50 mcwtrpdoors:{b}[engraved=true]')
    for i,b in enumerate(B): cmd(f'fill {11+i*2} 150 45 {12+i*2} 150 47 mcwtrpdoors:{b}')
    cmd('clear @s'); cmd('tp @s 22 153.5 41.5 0 38'); do('look 0 38'); time.sleep(13); print(do('screenshot /home/user/lab/c1.png').get('ok')); cmd('gamerule send_command_feedback true')
if q=='andar':
    cmd('gamemode creative'); cmd('fill 20 150 44 30 155 56 air'); cmd('fill 20 149 44 30 149 56 smooth_stone'); cmd('fill 20 150 46 30 150 56 mcwtrpdoors:brick_square_paving'); cmd('tp @s 25.5 150 45.2 0 0'); time.sleep(.6); do('move forward 0.6'); time.sleep(.9); print('anda por encima',do('state')['player']['position'])
if q=='abrir':
    mal=[]
    for n,(x,y,z) in pos.items():
        hierro=T[n]['template'].endswith('iron_trapdoor'); v='false' if hierro else 'true'
        cmd(f'tp @s {x+.5} 152 {z-1.2} 0 60'); time.sleep(.08); do(f'interact {x} {y} {z}'); 
        if hierro: time.sleep(.3)
        for _ in range(20):
            r=P(st(x,y,z),'open')
            if r==v: break
            time.sleep(.05)
        if r!=v: mal.append((n,r))
    print('abren bien',len(N)-len(mal),'de',len(N),mal[:5],'de hierro',[n for n in N if T[n]['template'].endswith('iron_trapdoor')])
    json.dump({n:st(*p) for n,p in pos.items()},open('/home/user/lab/destrap.json','w'))
if q=='red':
    n='metal_trapdoor'; x,y,z=pos[n]; cmd(f'setblock {x} {y} {z+1} redstone_block'); time.sleep(.5); print('hierro con redstone',P(st(x,y,z),'open'))
if q=='foto2':
    cmd('gamemode creative'); cmd('fill 0 149 40 63 149 63 minecraft:grass_block'); cmd('fill 0 150 40 63 156 63 air'); cmd('fill 10 151 51 34 153 51 white_concrete')
    L=[n for n in N if n.startswith('oak_')][:12]
    for i,b in enumerate(L):
        cmd(f'setblock {11+i*2} 152 50 mcwtrpdoors:{b}[facing=north,open=true]')
        cmd(f'fill {11+i*2} 149 46 {11+i*2} 149 46 stone_bricks'); cmd(f'setblock {11+i*2} 150 46 mcwtrpdoors:{b}[facing=north,half=bottom]')
    # Las que no tapan a los vecinos: ¿agujeros en la pared?
    for i,b in enumerate(('oak_ranch_trapdoor','oak_bark_trapdoor','metal_trapdoor')): cmd(f'setblock {14+i*3} 153 50 mcwtrpdoors:{b}[facing=north,open=true]')
    cmd('clear @s'); cmd('tp @s 22 151.5 41.5 0 12'); do('look 0 12'); time.sleep(13); print(do('screenshot /home/user/lab/c2.png').get('ok'))
