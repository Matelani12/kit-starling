# bloques_fd.py [suelo|tierra|fuego] : bloques de suelo, cuerda, redes, tierras y combustibles de Farmer's Delight ya convertido
import sys; q_=sys.argv[1] if len(sys.argv)>1 else 'suelo'; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
import re,time
F='farmersdelight:'
def es(p,s): return 'pass' in c(f'execute if block {p} {s}').lower()
def estado(p,b,*ks):   # el valor de cada propiedad, preguntando
    V={'facing':'down up north south west east','paired':'true false','part':'foot head','north':'true false','south':'true false','east':'true false','west':'true false','tied_to_bell':'true false'}
    return {k:next((v for v in V[k].split() if es(p,f'{b}[{k}={v}]')),'no está') for k in ks} if es(p,b) else 'no es '+b.split(':')[1]
def clic(x,y,z,n=.3): do(f'look-at {x} {y} {z}'); time.sleep(.2); do('mouse right click'); time.sleep(n)
def yo(x,z,yaw=0): cmd(f'tp @s {x} 150 {z} {yaw} 0'); time.sleep(.5)
def sueltos(): return re.findall(r'id: "([^"]+)"',c('execute as @e[type=item] run data get entity @s Item.id')) or c('execute as @e[type=item] run data get entity @s Item')[-200:]
def cuantos():
    r=c('execute if entity @e[type=item]'); return int((re.findall(r'Count: (\d+)',r) or [0])[0])
if q_=='suelo':
    sala(); cmd('gamemode creative'); yo(28.5,38.5)
    T=F+'tatami'; item('weapon.mainhand',T+' 16')
    clic(28.5,150,41.5); print('tatami en el suelo',estado('28 150 41',T,'facing','paired'))
    clic(28.5,150.5,41); print('segundo por su cara',estado('28 150 40',T,'facing','paired'),'| primero',estado('28 150 41',T,'facing','paired'))
    cmd('setblock 28 150 40 air'); time.sleep(.4); print('quitado el segundo, primero',estado('28 150 41',T,'facing','paired'))
    clic(28.5,150.5,41); yo(30.5,38.5); do('key shift down'); time.sleep(.6); clic(30.5,150,41.5); clic(30.5,150.5,41); do('key shift up'); yo(28.5,38.5)
    print('agachado',estado('30 150 41',T,'paired'),estado('30 150 40',T,'facing','paired'))
    cmd('kill @e[type=item]')
    M=F+'full_tatami_mat'; item('weapon.mainhand',M+' 16')
    yo(26.5,38.5); clic(26.5,150,41.5); print('estera',estado('26 150 41',M,'facing','part'),estado('26 150 42',M,'facing','part'))
    cmd('setblock 25 150 42 stone'); yo(25.5,38.5); clic(25.5,150,41.5); print('estera sin sitio (piedra delante)',estado('25 150 41',M,'part'))
    cmd('gamemode survival'); cmd('clear @s')
    for nombre,pos in (('pies',41),('cabeza',42)):
        cmd('fill 26 150 41 26 150 42 air'); cmd('kill @e[type=item]'); cmd(f'setblock 26 150 41 {M}[facing=south,part=foot]'); cmd(f'setblock 26 150 42 {M}[facing=south,part=head]'); time.sleep(.3)
        yo(26.5,38.5) if pos==41 else yo(26.5,45.5,180); do(f'look-at 26.5 150.1 {pos}.5'); time.sleep(.6); do('mouse left down'); time.sleep(2.2); do('mouse left up'); time.sleep(.4)
        print('roto por',nombre,'quedan',es('26 150 41',M),es('26 150 42',M),'sueltos',cuantos()); 
    cmd('gamemode creative'); cmd('kill @e[type=item]'); cmd(f'setblock 26 150 41 {M}[facing=south,part=foot]'); cmd(f'setblock 26 150 42 {M}[facing=south,part=head]'); time.sleep(.3)
    yo(26.5,38.5); do('look-at 26.5 150.1 41.5'); do('mouse left click'); time.sleep(.5); print('creativo por los pies: quedan',es('26 150 41',M),es('26 150 42',M),'sueltos',cuantos())
    H=F+'half_tatami_mat'; item('weapon.mainhand',H); yo(24.5,38.5); clic(24.5,150,41.5); print('media estera',estado('24 150 41',H,'facing'))
    cmd('setblock 24 149 41 air'); time.sleep(.5); print('sin suelo queda',es('24 150 41',H)); cmd('setblock 24 149 41 smooth_stone')
    # cuerda
    R=F+'rope'; cmd('fill 24 150 30 42 156 50 air'); cmd('kill @e[type=item]'); yo(34.5,38.5)
    item('weapon.mainhand',R+' 32'); cmd('setblock 34 153 42 stone'); clic(34.5,153.5,42)
    print('cuerda contra una pared',estado('34 153 41',R,'north','south','east','west','tied_to_bell'))
    for _ in range(2): clic(34.5,153.5,41.5)
    print('alargada: hay a 152',es('34 152 41',R),'151',es('34 151 41',R))
    cmd('setblock 35 153 41 iron_bars'); cmd('setblock 33 153 41 cobblestone_wall'); cmd('setblock 34 153 40 oak_leaves'); time.sleep(.4)
    print('con barrotes al este, muro al oeste, hojas al norte',estado('34 153 41',R,'north','south','east','west'))
    cmd('setblock 34 154 41 bell[attachment=ceiling]'); time.sleep(.4); print('campana encima',estado('34 153 41',R,'tied_to_bell'))
    cmd('clear @s'); do('key shift down'); time.sleep(.8); clic(34.5,153.5,41.5,.6); do('key shift up')
    print('recoger agachado: quedan',[es(f'34 {y} 41',R) for y in (153,152,151)],'en la mano',c('clear @s '+R+' 0')[-60:])
    cmd('gamemode survival'); cmd('fill 36 150 41 36 156 41 '+R); cmd('tp @s 36.5 156 41.5 0 0'); time.sleep(.5); h=c('data get entity @s Pos[1]')[-12:]; time.sleep(2.5)
    print('dentro de la cuerda: y',h,'->',c('data get entity @s Pos[1]')[-12:],'vida',c('data get entity @s Health')[-6:])
    # caídas desde 12 bloques
    def cae(b,agacha=False):
        cmd('fill 30 150 44 32 164 46 air'); cmd('gamemode creative'); cmd('tp @s 31.5 164 45.5 0 0'); cmd(f'fill 30 150 44 32 150 46 {b}'); cmd('difficulty easy'); cmd('gamerule natural_health_regeneration false'); cmd('effect give @s instant_health 1 10'); time.sleep(.3)
        if agacha: do('key shift down')
        cmd('tp @s 31.5 164 45.5'); cmd('gamemode survival'); alto=0; baja=False; ys=[]
        for _ in range(30):
            time.sleep(.1); y=float((re.findall(r'(-?[\d.]+)d',c('data get entity @s Pos[1]')) or [0])[-1]); ys.append(y)
        if agacha: do('key shift up')
        m=next((n for n,y in enumerate(ys) if y<152),len(ys)-1); print('caída en',b.split(':')[1],'agachado' if agacha else '','vida',c('data get entity @s Health')[-6:],'mínimo',round(min(ys),2),'rebote hasta',round(max(ys[m:])-min(ys[m:]),2))
    for b in ('minecraft:smooth_stone',F+'safety_net',F+'straw_bale',F+'rice_bale','minecraft:hay_block'): cae(b)
    cae(F+'safety_net',True)
    # foto
    cmd('gamemode creative'); cmd('fill 24 150 30 42 164 50 air'); cmd('kill @e[type=item]')
    cmd(f'setblock 26 150 42 {T}[facing=east,paired=true]'); cmd(f'setblock 27 150 42 {T}[facing=west,paired=true]'); cmd(f'setblock 26 150 44 {T}[facing=down]')
    cmd(f'setblock 29 150 42 {M}[facing=south,part=foot]'); cmd(f'setblock 29 150 43 {M}[facing=south,part=head]'); cmd(f'setblock 30 150 42 {H}[facing=north]'); cmd(f'setblock 31 150 42 {F}canvas_rug')
    cmd(f'fill 33 150 43 33 153 43 {R}'); cmd(f'setblock 34 153 43 {R}[west=true]'); cmd(f'setblock 33 153 43 {R}[east=true]'); cmd('setblock 35 153 43 stone'); cmd(f'setblock 34 153 43 {R}[west=true,east=true]')
    cmd(f'fill 25 151 45 27 151 45 {F}safety_net'); cmd(f'setblock 31 150 45 {F}straw_bale'); cmd(f'setblock 32 150 45 {F}rice_bale[facing=up]')
    cmd('tp @s 29.5 153 37.5 0 28'); do('key f1 tap'); time.sleep(1.5); foto('fd_suelo'); do('key f1 tap')
if q_=='fuego':
    sala(); cmd('gamemode creative'); cmd('gamerule fire_spread_radius_around_player 128')
    # combustibles: cuánto tarda el horno en quedar con cada uno (lit_total_time)
    for n in 'straw canvas tree_bark safety_net canvas_rug tatami full_tatami_mat half_tatami_mat cutting_board wooden_basket oak_cabinet rope'.split():
        cmd('setblock 30 150 42 air'); cmd(f'setblock 30 150 42 furnace{{Items:[{{Slot:0b,id:"minecraft:raw_iron",count:1}},{{Slot:1b,id:"{F}{n}",count:1}}]}}'); time.sleep(.5)
        print(n,c('data get block 30 150 42 lit_total_time')[-12:])
    for b in ('straw_bale','rice_bale','wild_onions','oak_planks'):
        cmd('fill 26 150 40 34 152 46 air'); cmd('kill @e[type=item]')
        k=b if b=='oak_planks' else F+b
        if 'wild' in b: cmd('fill 27 149 43 33 149 43 dirt'); cmd(f'fill 27 150 43 33 150 43 {k}')
        else: cmd(f'fill 27 150 43 33 150 43 {k}')
        cmd('fill 27 150 42 33 150 42 fire'); time.sleep(12)
        print(b,'quedan tras 12 s con fuego al lado',sum(es(f'{x} 150 43',k) for x in range(27,34)),'de 7'); cmd('fill 27 149 42 33 149 43 smooth_stone')
if q_=='cuerda':
    R=F+'rope'; sala(); yo(34.5,38.5); cmd(f'fill 34 151 41 34 153 41 {R}'); cmd('clear @s')
    do('key shift down'); time.sleep(.8); clic(34.5,153.5,41.5,.8); do('key shift up'); print('recoger en superviviencia: quedan',[es(f'34 {y} 41',R) for y in (153,152,151)],'en la mochila',c('clear @s '+R+' 0')[-60:])
if q_=='foto':
    T,M,H,R=(F+x for x in ('tatami','full_tatami_mat','half_tatami_mat','rope'))
    sala(); cmd('gamemode creative'); cmd('setblock 29 152 37 barrier')
    cmd(f'setblock 27 150 42 {T}[facing=east,paired=true]'); cmd(f'setblock 28 150 42 {T}[facing=west,paired=true]'); cmd(f'setblock 27 150 44 {T}[facing=down]')
    cmd(f'setblock 29 150 41 {M}[facing=south,part=foot]'); cmd(f'setblock 29 150 42 {M}[facing=south,part=head]'); cmd(f'setblock 30 150 41 {H}[facing=north]'); cmd(f'setblock 31 150 41 {F}canvas_rug')
    cmd(f'fill 31 150 44 31 152 44 {R}'); cmd(f'setblock 31 153 44 {R}[west=true,east=true]'); cmd(f'setblock 30 153 44 {R}[east=true]'); cmd(f'setblock 32 153 44 {R}[west=true]')
    cmd(f'fill 25 150 41 26 150 42 {F}safety_net'); cmd(f'setblock 29 150 45 {F}straw_bale'); cmd(f'setblock 25 150 45 {F}rice_bale[facing=up]')
    cmd('tp @s 29.5 153 37.5 0 24'); do('key f1 tap'); time.sleep(1.5); foto('fd_suelo'); do('key f1 tap')
    cmd('setblock 30 150 46 air'); cmd(f'setblock 30 150 46 furnace{{Items:[{{Slot:0b,id:"minecraft:raw_iron",count:1}},{{Slot:1b,id:"{R}",count:1}}]}}'); time.sleep(.6); print('horno con cuerda',c('data get block 30 150 46 lit_total_time')[-20:])
