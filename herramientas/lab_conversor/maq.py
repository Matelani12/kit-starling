exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
S='/tmp/claude-0/s/232115658983/scratchpad/'
P='30 150 43'; K='34 150 43'
pon=lambda p,h,i,n=1: cmd(f'item replace block {p} container.{h} with {i} {n}')
dat=lambda p: c(f'data get block {p}')
est=lambda p: str(do(f'block {p}').get('state'))[-110:]
def abre(p,foto=None):
    x,y,z=p.split(); do(f'look-at {x}.5 150.5 {z}.1'); time.sleep(.2); do('mouse right click'); time.sleep(1); s=do('screen')
    if foto: do('screenshot '+S+foto)
    return s
if q=='pon':
    do('click-button Respawn'); time.sleep(1); cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('time set noon'); cmd('tp @s 32.5 151 40.5 0 20'); time.sleep(4)
    cmd('fill 24 149 36 42 149 50 minecraft:smooth_stone'); cmd('fill 24 150 36 42 156 50 air'); cmd('tp @s 32.5 150 40.5 0 20'); cmd('clear @s')
    print(c(f'setblock {P} moreores:gem_purifier_block[facing=north]'),c(f'setblock {K} moreores:gem_crystallizer_block[facing=north]'))
    pon(P,0,'moreores:raw_ruby',3); pon(P,2,'moreores:energy_ingot',5); pon(P,3,'minecraft:water_bucket'); time.sleep(5)
    pon(K,0,'moreores:ruby',2); pon(K,1,'moreores:radiant',2); pon(K,3,'moreores:energy_block',5); pon(K,4,'moreores:radiant_dust',5); time.sleep(2)
    print(dat(P)); print(dat(K)); print(est(P)); cmd('tp @s 30.5 150 40.7'); time.sleep(1); print(str(abre(P,'pur.png'))[:1500])
def pulsa(p,b,cual):   # botón: 0 empezar, 1 pausar, 2 seguir, 3 parar
    xy=[(48,108),(96,108),(48,156),(96,156)] if p==P else [(128,24),(176,24),(128,72),(176,72)]
    ox,oy=(127,34) if p==P else (136,37); r=do(f'click-at {ox+xy[b][0]} {oy+xy[b][1]}'); time.sleep(.4)
    if 'error' in r: print(r)
import os; GUI=int(os.environ.get('GUI',2))
num=lambda p,k: (lambda m: int(m[1]) if m else 0)(re.search(r'\b%s: (\d+)L'%k,dat(p)))
sal=lambda p: re.findall(r'\{count: (\d+), Slot: (\d+)b, id: "([^"]+)"',dat(p))
if q=='marcha':
    do('click-button Respawn'); cmd('gamemode creative'); print(c('tick rate 100'))
    cmd('tp @s 30.5 150 40.7'); time.sleep(1); print(str(abre(P))[:0], 'agua',num(P,'hay1'),'estado',num(P,'estado'))
    pulsa(P,0,''); print('empezar',num(P,'estado'),num(P,'avance')); time.sleep(.6); a=num(P,'avance'); do('screenshot '+S+'pur2.png'); pulsa(P,1,''); x=num(P,'avance'); time.sleep(.6); print('pausa',num(P,'estado'),x,num(P,'avance')); pulsa(P,2,''); print('seguir',num(P,'estado'))
    time.sleep(5); print(sal(P),est(P),'gastado',num(P,'gastado'),'agua',num(P,'hay1')); pulsa(P,3,''); print('parar',num(P,'estado'),num(P,'avance')); time.sleep(.5); print(sal(P)); do('screenshot '+S+'pur3.png'); do('close')
    cmd('tp @s 34.5 150 40.7'); time.sleep(1); abre(K); pulsa(K,0,''); print('crist',num(K,'estado')); time.sleep(1); do('screenshot '+S+'cri2.png'); time.sleep(6); print(sal(K),est(K),num(K,'estado'),num(K,'hay0'),num(K,'hay1')); do('screenshot '+S+'cri3.png'); do('close'); cmd('tick rate 20')
if q=='raton':
    h=str(do('help')); print([h[m.start()-60:m.start()+200] for m in re.finditer('mouse',h)][:4])
    do('close'); cmd('tp @s 30.5 150 40.7'); time.sleep(1); abre(P)
    for l in ('mouse move 350 284','mouse move 350.0 284.0','cursor 350 284'): print(l,do(l))
    time.sleep(.5); do('screenshot '+S+'rat.png'); print(do('mouse left click')); time.sleep(.5); print(num(P,'estado'))
if q=='clic':
    do('close'); cmd('tp @s 30.5 150 40.7'); time.sleep(1); abre(P)
    for l in ('click-gui 48 108','click-at 175 142','click-at 176 143'): print(l,do(l)); time.sleep(.6); print(num(P,'estado'))
    pon(P,2,'moreores:energy_ingot',5); do('click-gui 48 108'); time.sleep(1); print(num(P,'estado'),num(P,'avance'),num(P,'hay0'))
if q=='pre':
    do('close'); pulsa  # deja las dos paradas y con todo
    for p,xs in ((P,[(0,'moreores:raw_ruby',3)]),(K,[(0,'moreores:radiant',3),(1,'moreores:ruby',2)])):
        [pon(p,*x) for x in xs]
    pon(P,1,'air'); print(sal(P),sal(K))
if q=='recetas':
    do('close'); M=json.load(open(S+'t/f_mas/maquinas.json')); cmd('tp @s 14 156 60'); time.sleep(2); cmd('fill 0 149 52 30 149 70 minecraft:smooth_stone'); cmd('fill 0 150 52 30 150 70 air'); cmd('tick rate 100'); L=[]
    for m in M:
        for r in m['recetas']:
            i=len(L); p=(1+2*(i%14),150,53+2*(i//14)); e=m['entra']; it=','.join('{Slot:%db,id:"%s",count:1}'%(h,x[0]) for h,x in zip(e,r['entra']))
            h=','.join(f'hay{k}:{d["tope"]}L,escalon{k}:{d["tope"]}L' for k,d in enumerate(m['depositos']))
            cmd('setblock %d %d %d %s{estado:1L,%s,Items:[%s]}'%(*p,m['bloque'],h,it)); L.append((p,r,m))
    time.sleep(5); mal=[]
    for p,r,m in L:
        d=dat('%d %d %d'%p); s=str(do('block %d %d %d'%p).get('state')); v=m['valores'].get(r['sale'])
        if f'id: "{r["sale"]}"' not in d or f'{m["propiedad"]}={v},' not in s: mal.append((r['sale'],d[:200],s))
    print('recetas',len(L),'mal',len(mal),mal[:3]); cmd('tick rate 20')
if q=='resto':
    do('close'); cmd('time set noon'); cmd('tp @s 32.5 150 40.5 0 20'); time.sleep(1); cmd('fill 26 150 41 40 152 48 air'); cmd('kill @e[type=item]')
    G='moreores:gem_purifier_block'
    # tolva por arriba, de lado y por abajo
    cmd(f'setblock 30 150 43 {G}[facing=north]'); pon(P,2,'moreores:energy_ingot',1); pon(P,1,'moreores:ruby',2); pon(P,0,'moreores:raw_ruby',1)
    cmd('setblock 30 151 43 minecraft:hopper'); cmd('item replace block 30 151 43 container.0 with moreores:energy_ingot 2'); cmd('setblock 30 149 43 minecraft:hopper'); cmd('setblock 29 150 43 minecraft:hopper[facing=east]'); cmd('item replace block 29 150 43 container.0 with moreores:raw_ruby 2'); time.sleep(3)
    print('tolvas: máquina',sal(P),'abajo',sal('30 149 43')); cmd('setblock 30 151 43 air'); cmd('setblock 29 150 43 air')
    cmd('setblock 31 150 43 minecraft:redstone_block'); time.sleep(.5); print('con corriente',est(P)); cmd('setblock 31 150 43 air'); time.sleep(.6); print('sin',est(P))
    # mayúsculas+clic y objeto que no va
    cmd('clear @s'); cmd('give @s moreores:raw_topaz 4'); cmd('give @s minecraft:redstone 4'); cmd('give @s minecraft:dirt 4'); cmd('tp @s 30.5 150 40.7'); time.sleep(1); pon(P,0,'air'); abre(P)
    for i in (0,1,2): print(do(f'click-slot {i} right shift'.replace(' right','')).get('ok'),end=' '); time.sleep(.4)
    print('mayúsculas+clic',sal(P)); do('click-slot 300 shift'); time.sleep(.5); print('de vuelta',sal(P)); do('close')
    cmd('clear @s'); cmd('setblock 30 150 43 air destroy'); time.sleep(.6); print('suelta',c('execute as @e[type=item] run data get entity @s Item.id'))
if q=='foto':
    do('close'); cmd('time set noon'); cmd('tp @s 32.5 150 40.5 0 20'); time.sleep(1); cmd('fill 26 149 41 40 149 50 minecraft:smooth_stone'); cmd('fill 26 150 41 40 152 48 air')
    I='Items:[{Slot:0b,id:"moreores:%s",count:1},{Slot:1b,id:"moreores:%s",count:1},{Slot:2b,id:"moreores:%s",count:1},{Slot:3b,id:"moreores:%s",count:1}]'
    for i,lado in enumerate(('north','east','south','west')):
        cmd(f'setblock {29+2*i} 150 44 moreores:gem_purifier_block[facing={lado}]{{'+I%('raw_ruby','ruby','energy_ingot','energy_ingot')+'}'); cmd(f'setblock {29+2*i} 150 47 moreores:gem_crystallizer_block[facing={lado}]{{'+I%('ruby','radiant','alexandrite','energy_ingot')+'}')
    cmd('gamemode spectator'); cmd('tp @s 32.5 153.5 41.5 0 45'); time.sleep(5); do('screenshot '+S+'maqs.png'); cmd('gamemode creative')
if q=='rompe':
    do('close'); cmd('kill @e[type=item]'); cmd('tp @s 32.5 158 34.5'); time.sleep(1); cmd('setblock 30 150 43 moreores:gem_purifier_block[facing=north]{Items:[{Slot:0b,id:"moreores:raw_ruby",count:3},{Slot:1b,id:"moreores:ruby",count:2},{Slot:16b,id:"minecraft:dirt",count:5}]}'); time.sleep(.5); cmd('setblock 30 150 43 air destroy'); time.sleep(.6)
    for i in ('raw_ruby','ruby','dirt','gem_purifier_block'): print(i,c('execute if entity @e[type=item,nbt={Item:{id:"%s"}}]'%(('minecraft:' if i=='dirt' else 'moreores:')+i)))
if q=='vuelve':
    do('click-button Respawn'); time.sleep(1); print('de antes', sum('moreores:' in dat('%d 150 %d'%(1+2*(i%14),53+2*(i//14))) for i in range(47)), dat('29 150 44')[:260])
    cmd('gamemode creative'); cmd('time set noon'); cmd('clear @s'); cmd('fill 26 150 41 40 152 48 air'); cmd('kill @e[type=item]'); cmd('tp @s 30.5 150 41.5 0 40'); cmd('give @s moreores:gem_purifier_block'); do('key 1 tap'); time.sleep(.6); do('look-at 30.5 150.0 43.5'); do('mouse right click'); time.sleep(.6); print('mirando al sur',est('30 150 43'))
    pon(P,0,'moreores:raw_ruby',3); cmd(f'data merge block {P} {{hay0:7000000L,hay1:500000L,hay2:6000L,escalon0:10000000L,escalon1:810000L,escalon2:10000L}}'); pon(P,2,'moreores:energy_ingot',3); pon(P,4,'minecraft:redstone',9); pon(P,1,'moreores:ruby',2); cmd('clear @s'); cmd('give @s moreores:raw_topaz 12'); cmd('give @s moreores:energy_block 3'); time.sleep(.5); cmd('tp @s 30.5 150 40.7'); time.sleep(4); abre(P); pulsa(P,0,''); do('click-at 137 120'); time.sleep(1.5); do('screenshot '+S+'final.png'); do('close'); print(num(P,'estado'),sal(P))
if q=='letrero':
    from PIL import Image
    cmd('tp @s 30.5 150 40.7'); time.sleep(.6); abre(P); ims=[]
    for x,y in ((140,116),(175,110),(238,88)): do(f'click-at {x} {y}'); time.sleep(.5); do('screenshot '+S+'l.png'); ims.append(Image.open(S+'l.png').convert('RGB').crop((250,60,710,260)))
    o=Image.new('RGB',(460,600)); [o.paste(i,(0,200*k)) for k,i in enumerate(ims)]; o.save(S+'letreros.png')
