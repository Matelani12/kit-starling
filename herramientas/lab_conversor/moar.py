exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import glob,os
T={os.path.basename(p)[:-5]:json.load(open(p)) for p in sorted(glob.glob('/tmp/claude-0/s/232115658983/scratchpad/t/f_moar/carry/data/moarconcrete/sunrise/block/*.json'))}; N=list(T)
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state')); P=lambda s,k:(m:=re.search(k+r'=(\w+)',s)) and m[1]
pos={n:(1+(i%20)*3,150,2+(i//20)*3) for i,n in enumerate(N)}; q=sys.argv[1]; ns='moarconcrete:'
def suelo():
    cmd('gamemode creative'); cmd('tp @s 30 158 20 0 60'); time.sleep(3); cmd('fill 0 149 0 63 149 63 minecraft:smooth_stone'); 
    for z in (0,32): cmd(f'fill 0 150 {z} 63 156 {z+31} air')
    cmd('clear @s')
if q=='poner':
    suelo()
    for n,(x,y,z) in pos.items(): cmd(f'setblock {x} {y} {z} {ns}{n}')
    time.sleep(1); mal=[n for n,p in pos.items() if not st(*p).startswith(ns+n)]; print('puestos',len(N)-len(mal),'de',len(N),mal[:5])
    json.dump({n:st(*p) for n,p in pos.items()},open('/home/user/lab/desmoar.json','w'))
    r=[re.search(r'\[(.*?)\]',' '.join(cmd(f'give @s {ns}{b}').get('chat') or ['[?]']))[1] for b in N[::9]]; print(r); cmd('clear @s')
if q=='usar':
    mal=[]; n0=0
    for n,(x,y,z) in pos.items():
        if not n.endswith(('_gate','_button')): continue
        n0+=1; k='open' if n.endswith('gate') else 'powered'; cmd(f'tp @s {x+.5} 150 {z-1.6} 0 35'); time.sleep(.1); do(f'interact {x} {y} {z}')
        for _ in range(16):
            r=P(st(x,y,z),k)
            if r=='true': break
            time.sleep(.04)
        if r!='true': mal.append((n,r))
    print('puertas y botones',n0-len(mal),'de',n0,mal[:5])
    c=lambda x:[k for k in ('north','south','east','west') if P(st(x,150,40),k) in('true','low','tall')]
    for i,(a,b) in enumerate((('red_concrete_panel','red_concrete_panel'),('red_concrete_panel','minecraft:stone'),('red_concrete_panel','minecraft:glass_pane'),('red_concrete_fence','red_concrete_fence'),('red_concrete_fence','red_concrete_gate[facing=north]'),('red_concrete_wall','red_concrete_wall'),('red_concrete_fence','minecraft:oak_fence'))):
        x=2+i*5; cmd('tp @s 20 151 36 0 20') if i==0 else 0; gg=lambda s:s if ':' in s else ns+s; cmd(f'setblock {x+1} 150 40 {gg(b)}'); cmd(f'setblock {x} 150 40 {gg(a)}'); time.sleep(.3); print(a,'+',b,c(x))
    for b in ('red_concrete_panel','red_concrete_fence'):
        cmd(f'fill 40 150 44 46 150 44 {ns}{b}'); cmd('tp @s 43.5 150 42.5 0 0'); time.sleep(.5); do('move forward 1 --jump'); time.sleep(1.3); print('saltar',b,round(do('state')['player']['position'][2],2),'(al otro lado si > 45)'); cmd('fill 40 150 44 46 150 44 air')
if q=='botin':
    ids=lambda:[(re.search(r'(mc\w+|min\w+|moar\w+):(\w+)',c.split('data:')[1])[2],re.search(r'count: (\d+)',c)[1]) for c in cmd('execute as @e[type=item] run data get entity @s Item').get('chat') or [] if 'data:' in c]
    for b in ('red_concrete_slab[type=double]','red_concrete_stairs','red_concrete_panel','red_concrete_gate','red_concrete_bricks','red_concrete_texture'):
        cmd('gamemode creative'); cmd('fill 44 150 58 48 152 63 air'); cmd('tp @s 46.5 150 59.2 0 45'); cmd('gamemode survival'); cmd('item replace entity @s weapon.mainhand with minecraft:diamond_pickaxe'); cmd(f'setblock 46 150 61 {ns}{b}'); cmd('kill @e[type=item]'); time.sleep(.4); do('break 46 150 61 --timeout 8'); time.sleep(.25); print(b,ids())
    cmd('gamemode creative'); cmd('clear @s')
if q=='tras':
    cmd('tp @s 30 158 20 0 60'); time.sleep(3); v=json.load(open('/home/user/lab/desmoar.json')); g={n:st(*pos[n]) for n in v}; d=[(s,g[n]) for n,s in v.items() if re.sub(r'(open|powered)=\w+','',s)!=re.sub(r'(open|powered)=\w+','',g[n])]; print('tras reiniciar',len(v)-len(d),'de',len(v),d[:2])
if q=='foto':
    cmd('gamerule send_command_feedback false'); cmd('fill 0 149 40 63 149 63 minecraft:grass_block'); cmd('fill 0 150 32 63 156 63 air'); C=('white','light_blue','blue','cyan','lime','green','yellow','orange','red','pink','magenta','purple')
    for i,c in enumerate(C):
        x=10+i*2
        for y,b in ((150,'bricks'),(151,'texture'),(152,'stairs[facing=south]')): cmd(f'fill {x} {y} 52 {x+1} {y} 52 {ns}{c}_concrete_{b}')
        for z,b in ((50,'panel'),(48,'fence'),(46,'wall')): cmd(f'fill {x} 150 {z} {x+1} 150 {z} {ns}{c}_concrete_{b}')
    cmd('clear @s'); cmd('tp @s 22 157 43 0 32'); do('look 0 32'); time.sleep(13); print(do('screenshot /home/user/lab/m1.png').get('ok'))
