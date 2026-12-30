exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import glob,os
D='/tmp/claude-0/s/232115658983/scratchpad/t/doors3/carry/data/mcwdoors/sunrise/block/'
T={os.path.basename(p)[:-5]:json.load(open(p))['template'].split(':')[1] for p in sorted(glob.glob(D+'*.json'))}
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state')); 
def P(s,k): m=re.search(k+r'=(\w+)',s); return m and m[1]
def espera(f,quiere,n=25):
    for _ in range(n):
        r=f()
        if r==quiere: break
        time.sleep(.08)
    return r
def limpio():
    cmd('gamemode spectator'); cmd('tp @s 30 156 10 0 40'); time.sleep(2.5); cmd('fill 0 149 0 63 149 63 minecraft:smooth_stone'); cmd('fill 0 150 0 63 157 31 air'); cmd('fill 0 150 32 63 157 63 air'); cmd('gamemode creative'); cmd('clear @s'); time.sleep(.3)
def fin(): json.dump({f'{x},{y},{z}':st(x,y,z) for x,y,z in ps},open(f'/home/user/lab/dest{sys.argv[1]}.json','w'))
if sys.argv[1]=='todas':
    limpio(); N=[b for b,t in T.items() if t.endswith('_door')]; a,b=map(int,sys.argv[2:4]); mal=[]; bien=0
    pos={n:(1+(i%30)*2,150,2+(i//30)*5) for i,n in enumerate(N)}
    t0=time.time()
    for n in N[a:b]:
        x,y,z=pos[n]; cmd(f'tp @s {x+.5} 150 {z-1.8} 0 20'); 
        for y2,h in ((150,'lower'),(151,'upper')): cmd(f'setblock {x} {y2} {z} mcwdoors:{n}[facing=south,half={h}] strict')
        dos=lambda:[P(st(x,150+k,z),'open') if n in st(x,150+k,z) else '-' for k in (0,1)]
        r1=espera(dos,['false']*2); time.sleep(.12); do(f'interact {x} {150+(len(mal)+bien)%2} {z}')
        q=['false']*2 if T[n]=='iron_door' else ['true']*2; 
        if T[n]=='iron_door': time.sleep(.4)
        r2=espera(dos,q)
        if r1==['false']*2 and r2==q: bien+=1
        else: mal.append((n,T[n],r1,r2))
    print(round(time.time()-t0),'s BIEN',bien,'MAL',len(mal),mal[:6])
if sys.argv[1]=='garaje':
    limpio(); G=[b for b,t in T.items() if t.startswith('white')]; print(G); mal=[]
    for i,g in enumerate(G):
        z=3+i*5; cmd(f'fill 9 154 {z} 13 154 {z} minecraft:stone')
        for x in (10,11,12): cmd(f'setblock {x} 153 {z} mcwdoors:{g}[facing=west,part=top]')
        cmd(f'tp @s 11.5 150 {z-2} 0 -20'); time.sleep(.5)
        ver=lambda:[(lambda s:('T' if P(s,'part')=='top' else 'm')+('a' if P(s,'open')=='true' else 'c') if g in s else '.' if s.endswith('air') else '?')(st(x,y,z)) for x in (10,11,12) for y in (153,152,151,150)]
        # la primera vez nace cerrada y suelta: un toque la abre, el siguiente la despliega
        pasos=[]
        for q in (['Ta','.','.','.']*3,['Tc','mc','mc','mc']*3,['Ta','.','.','.']*3):
            yy=153 if q[1]=='.' and not pasos else (151 if q[1]=='.' else 153); do(f'interact 11 {yy} {z}'); r=espera(ver,q); pasos.append(r==q)
            if r!=q: mal.append((g,q[:4],r))
        print(g,pasos)
    print('MAL',mal[:4])
    # redstone y suelo desigual
    cmd('setblock 30 154 5 minecraft:stone'); cmd('setblock 30 150 5 minecraft:stone'); cmd('setblock 30 153 5 mcwdoors:garage_white_door[facing=west,part=top,open=true]'); time.sleep(.3)
    cmd('tp @s 30.5 150 3 0 -20'); time.sleep(.4); do('interact 30 153 5'); time.sleep(.5); print('hasta el suelo',[st(30,y,5).split('[')[0].split(':')[-1] for y in (153,152,151,150)])
    cmd('setblock 31 153 5 minecraft:redstone_block'); time.sleep(.5); print('con corriente',[st(30,y,5)[9:75] for y in (153,152)])
    cmd('setblock 31 153 5 air'); time.sleep(.5); print('sin corriente',[st(30,y,5)[9:75] for y in (153,152)])
    # a mano: hacia dónde queda
    cmd('item replace entity @s weapon.mainhand with mcwdoors:garage_white_door 9')
    for yaw,dx,dz in ((0,0,2),(90,-2,0),(180,0,-2),(-90,2,0)):
        cmd(f'tp @s 45.5 150 20.5 {yaw} 40'); time.sleep(.5); do(f'interact {45+dx} 149 {20+dz} up'); time.sleep(.4); s=st(45+dx,150,20+dz); print('yaw',yaw,P(s,'facing'),P(s,'part'))
    cmd('clear @s'); cmd('tp @s 11.5 152 -3 0 5'); do('look 0 5'); time.sleep(1)

if sys.argv[1]=='tandas':
    limpio(); N=[b for b,t in T.items() if t.endswith('_door')]; mal=[]; t0=time.time()
    pos={n:(1+(i%30)*2,150,2+(i//30)*5) for i,n in enumerate(N)}
    for n,(x,y,z) in pos.items():
        for y2,h in ((150,'lower'),(151,'upper')): cmd(f'setblock {x} {y2} {z} mcwdoors:{n}[facing=south,half={h}] strict')
    time.sleep(1); est=lambda n:[(P(s,'half'),P(s,'open')) if n+'[' in s else s for s in (st(pos[n][0],150+k,pos[n][2]) for k in (0,1))]
    a={n:est(n) for n in N}; print('puestas',sum(v==[('lower','false'),('upper','false')] for v in a.values()),'de',len(N),round(time.time()-t0),'s')
    for i,n in enumerate(N):
        x,y,z=pos[n]
        if i%30%3==0: cmd(f'tp @s {x+2.5} 150 {z-1.9} 0 20'); time.sleep(.35)
        do(f'interact {x} {150+i%2} {z}')
    time.sleep(1); 
    for n in N:
        q='false' if T[n]=='iron_door' else 'true'; b=est(n)
        if b!=[('lower',q),('upper',q)]: mal.append((n,T[n],b))
    print(round(time.time()-t0),'s ABREN BIEN',len(N)-len(mal),'MAL',len(mal),mal[:6])
    ps=[(x,150+k,z) for x,_,z in pos.values() for k in (0,1)]; fin()
    cmd('tp @s 8 153 -3 -10 25'); do('look -10 25'); time.sleep(1); do('screenshot /home/user/lab/d2.png')
if sys.argv[1]=='tras':
    v=json.load(open('/home/user/lab/desttandas.json')); print('IGUAL TRAS REINICIAR',sum(st(*map(int,k.split(',')))==s for k,s in v.items()),'de',len(v))
if sys.argv[1]=='andar':
    limpio()
    for i,(n,abre) in enumerate((('oak_japanese_door',1),('oak_japanese2_door',1),('oak_stable_door',1),('sliding_glass_door',1),('jail_door',0),('acacia_classic_door',1),('metal_door',0))):
        x,z=5+i*5,10; cmd(f'fill {x-1} 150 {z} {x+1} 152 {z} minecraft:stone')
        for y2,h in ((150,'lower'),(151,'upper')): cmd(f'setblock {x} {y2} {z} mcwdoors:{n}[facing=south,half={h}] strict')
        r=[]
        for paso in (0,1):
            if paso: do(f'interact {x} 151 {z}'); time.sleep(.5)
            cmd(f'tp @s {x+.5} 150 {z-1.5} 0 0'); time.sleep(.5); ab=P(st(x,150,z),'open'); do('move forward 1.2'); time.sleep(1.4)
            zz=do('state').get('position') or do('state').get('player',{}).get('position') or do('state').get('pos'); r.append((ab,zz[2] if isinstance(zz,list) else zz))
        print(n,'abre a mano' if abre else 'solo redstone',r)
    print('la pared está en z=10..11')
    cmd('setblock 40 149 30 minecraft:stone'); 
    for y2,h in ((150,'lower'),(151,'upper')): cmd(f'setblock 40 {y2} 30 mcwdoors:oak_japanese_door[facing=south,half={h}] strict')
    cmd('setblock 41 150 30 minecraft:redstone_block'); time.sleep(.6); print('redstone',[P(st(40,y,30),'open') for y in (150,151)])
    cmd('tp @s 20.5 151 4 0 5'); do('look 0 5'); time.sleep(1); do('screenshot /home/user/lab/d3.png')
