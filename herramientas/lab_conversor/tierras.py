# tierras.py : compost, tierra fértil, su tierra de labor y la azada, con cuentas frente a la probabilidad del original.
# Mundo nuevo y juego abierto con ANCHO=960 ALTO=540.
import sys, math, re, time; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
F='farmersdelight:'
def espera(t): time.sleep(t)
def num(o): return int((re.findall(r'filled (\d+)',c(o)) or [0])[0])
def cuenta(caja,bloque): return num(f'fill {caja} minecraft:glass replace {bloque}')
def es(p,x): return 'pass' in c(f'execute if block {p} {x}').lower()
def pon(p,x): cmd(f'setblock {p} {x}')
def llena(a,x): cmd(f'fill {a} {x}')
def ticks(vel,n):
    cmd('tick freeze'); cmd(f'gamerule random_tick_speed {vel}'); cmd(f'tick step {n}'); espera(n/20+2); cmd('gamerule random_tick_speed 0'); cmd('tick unfreeze'); espera(.5)
    return vel*n/4096
def limpia():
    cmd('kill @e[type=!player]'); cmd('fill 0 147 0 63 147 31 minecraft:stone'); cmd('fill 0 148 0 63 148 31 minecraft:stone'); cmd('fill 0 149 0 63 149 31 minecraft:smooth_stone'); cmd('fill 0 150 0 63 155 31 minecraft:air')
sala(); cmd('gamemode creative'); cmd('gamerule random_tick_speed 0'); cmd('gamerule block_drops false'); cmd('tp @s 30 170 16 0 90')
for _ in range(30):
    espera(.5); limpia()
    if es('0 149 0','minecraft:smooth_stone') and es('63 149 31','minecraft:smooth_stone'): break

# 1) compost: cuatro grupos de 25, separados para que no se ayuden entre sí
G={'solo':(1,0.02+0.1),'agua':(17,0.02+0.1+0.1),'podzol':(33,0.02*10+0.1),'oscuro':(49,0.02+0.05)}
for n,(x0,_) in G.items():
    if n=='oscuro': llena(f'{x0-1} 149 0 {x0+13} 153 14','minecraft:stone hollow')
    for i in range(5):
        for j in range(5):
            x,z=x0+3*i,1+3*j
            if n=='agua': pon(f'{x+1} 149 {z}','minecraft:water')
            if n=='podzol': llena(f'{x-1} 149 {z-1} {x+1} 149 {z+1}','minecraft:podzol')
            pon(f'{x} 150 {z}',F+'organic_compost')
espera(3); print('agua puesta:',sum(es(f'{18+3*i} 149 {1+3*j}','minecraft:water') for i in range(5) for j in range(5)),'/25')
lam=ticks(410,120)
for n,(x0,p) in G.items():
    caja=f'{x0} 150 1 {x0+12} 150 13'
    por=[cuenta(caja,f'{F}organic_compost[composting={k}]') for k in range(8)]; rica=cuenta(caja,F+'rich_soil')
    tot=sum(k*v for k,v in enumerate(por))+8*rica
    print(f'compost {n}: bloques {sum(por)+rica} avances {tot}, esperados {25*lam*p:.0f} +- {math.sqrt(25*lam*p):.0f} (p={p:.2f})')
limpia()
# comparador: señal 8-etapa
pon('4 150 4',F+'organic_compost[composting=3]'); pon('4 150 5','minecraft:comparator[facing=north]'); pon('4 150 6','minecraft:redstone_wire'); espera(1.5)
print('comparador etapa 3 (esperado 5):',[k for k in range(16) if es('4 150 6',f'minecraft:redstone_wire[power={k}]')])
limpia()
# 2) tierra fértil a oscuras (la mata de bayas no crece sola sin luz): solo la abona la tierra
llena('0 149 0 40 155 14','minecraft:stone'); llena('1 150 1 39 150 13','minecraft:air')
for i in range(5):
    for j in range(5):
        pon(f'{1+2*i} 149 {1+2*j}',F+'rich_soil'); pon(f'{1+2*i} 150 {1+2*j}','minecraft:sweet_berry_bush')
        pon(f'{13+2*i} 149 {1+2*j}','minecraft:dirt'); pon(f'{13+2*i} 150 {1+2*j}','minecraft:sweet_berry_bush')
        pon(f'{25+2*i} 153 {1+2*j}',F+'rich_soil'); llena(f'{25+2*i} 151 {1+2*j} {25+2*i} 152 {1+2*j}','minecraft:air'); pon(f'{25+2*i} 152 {1+2*j}','minecraft:cave_vines')
for i in range(5):
    pon(f'{1+2*i} 149 12',F+'rich_soil'); pon(f'{1+2*i} 150 12','minecraft:short_grass')
    pon(f'{13+2*i} 149 12',F+'rich_soil'); pon(f'{13+2*i} 150 12','minecraft:brown_mushroom' if i<3 else 'minecraft:red_mushroom')
espera(2); lam=ticks(205,100); p=0.2
def esperado(tope): q=lam*p; return sum(min(k,tope)*math.exp(-q)*q**k/math.factorial(k) for k in range(30))
for n,x0 in (('fértil',1),('control dirt',13)):
    por=[cuenta(f'{x0} 150 1 {x0+8} 150 9',f'minecraft:sweet_berry_bush[age={k}]') for k in range(4)]
    print(f'bayas {n}: matas {sum(por)} por edad {por} suma {sum(k*v for k,v in enumerate(por))} (fértil esperado {25*esperado(3):.0f}, control 0)')
con=cuenta('25 152 1 33 152 9','minecraft:cave_vines[berries=true]')+cuenta('25 152 1 33 152 9','minecraft:cave_vines_plant[berries=true]')
print(f'lianas colgando: con bayas {con}/25, esperado {25*(1-math.exp(-lam*p)):.0f}')
print('hierba corta intacta:',cuenta('1 150 12 9 150 12','minecraft:short_grass'),'/5')
print('setas en colonia:',cuenta('13 150 12 17 150 12',F+'brown_mushroom_colony'),'/3',cuenta('19 150 12 21 150 12',F+'red_mushroom_colony'),'/2 (P de tocarle %.2f)'%(1-math.exp(-lam)))
limpia()
# 3) tierra de labor frente a la normal, al sol
for x0,t in ((1,F+'rich_soil_farmland'),(13,'minecraft:farmland')):
    llena(f'{x0} 149 1 {x0+8} 149 9',t); pon(f'{x0+4} 149 5','minecraft:water')
    for z in (2,4,6,8): llena(f'{x0} 150 {z} {x0+8} 150 {z}','minecraft:wheat')
llena('25 149 1 29 149 1',F+'rich_soil_farmland'); pon('27 149 2','minecraft:water')
MIOS=('cabbages','onions','budding_tomatoes')
for i,m in enumerate(MIOS): pon(f'{25+i} 150 1',F+m)
llena('40 149 1 44 149 5',F+'rich_soil_farmland[moisture=3]')
espera(2)
print('cultivos del mod puestos:',[m for i,m in enumerate(MIOS) if es(f'{25+i} 150 1',F+m)])
lam=ticks(205,100)
for n,x0 in (('fértil',1),('normal',13)):
    hum=sum(1 for x in (x0,x0+4,x0+8) for z in (1,3,9) if es(f'{x} 149 {z}',('rich_soil_farmland' if x0==1 else 'minecraft:farmland').join([F if x0==1 else '',''])+'[moisture=7]'))
    print(f'labor {n}: humedad 7 en {hum}/9, trigo en pie',sum(es(f'{x} 150 {z}','minecraft:wheat') for x in range(x0,x0+9) for z in (2,4,6,8)),'/36')
foto('tierras_trigo')
for n,x0 in (('fértil',1),('normal',13)):
    por=[cuenta(f'{x0} 150 1 {x0+8} 150 9',f'minecraft:wheat[age={k}]') for k in range(8)]
    print(f'trigo {n}: {sum(por)}/36, edad media {sum(k*v for k,v in enumerate(por))/max(1,sum(por)):.2f}')
print('cultivos del mod vivos:',[m for i,m in enumerate(MIOS) if es(f'{25+i} 150 1',F+m)])
sec=[cuenta('40 149 1 44 149 5',f'{F}rich_soil_farmland[moisture={k}]') for k in range(8)]
print(f'seca desde 3: por humedad {sec}, sigue siendo labor {sum(sec)}/25')
limpia()
# tapada, melón, pisoteo y azada
for x in (2,4,6): pon(f'{x} 149 2',F+'rich_soil_farmland')
pon('2 150 2','minecraft:stone'); pon('4 150 2','minecraft:melon'); pon('6 150 2','minecraft:oak_fence_gate'); espera(1)
print('tapada con piedra -> tierra fértil:',es('2 149 2',F+'rich_soil'),'| con melón sigue:',es('4 149 2',F+'rich_soil_farmland'),'| con portón sigue:',es('6 149 2',F+'rich_soil_farmland'))
llena('8 149 8 12 149 12',F+'rich_soil_farmland'); cmd('gamemode survival'); cmd('tp @s 10.5 158 10.5 0 90'); espera(3)
print('tras caer 8 bloques (la vida ya puede haberse recuperado): labor',cuenta('8 149 8 12 149 12',F+'rich_soil_farmland'),'/25, vida',c('data get entity @s Health')[-6:])
limpia(); cmd('effect give @s minecraft:instant_health 1 4')
pon('28 149 41',F+'rich_soil'); pon('28 149 43',F+'rich_soil'); pon('28 150 43','minecraft:torch'); llena('24 149 36 32 149 40','minecraft:smooth_stone')
def azada(z):
    cmd(f'tp @s 28.5 150 {z-1.5} 0 0'); item('weapon.mainhand','minecraft:iron_hoe'); espera(.8); do(f'look-at 28.5 150 {z+.2}'); espera(.3); do('mouse right click'); espera(1)
azada(41); print('azada en tierra fértil -> labor:',es('28 149 41',F+'rich_soil_farmland'),'| gastada:',c('data get entity @s SelectedItem.components')[-40:])
azada(43); print('con antorcha encima no se labra:',es('28 149 43',F+'rich_soil'))
# foto de conjunto
limpia(); cmd('gamemode creative')
llena('2 149 2 10 149 8',F+'rich_soil_farmland'); llena('2 149 5 10 149 5','minecraft:water')
for z,x in ((2,'minecraft:wheat[age=7]'),(3,F+'cabbages'),(4,'minecraft:carrots[age=7]'),(6,F+'onions'),(7,'minecraft:potatoes[age=7]'),(8,'minecraft:wheat[age=3]')): llena(f'2 150 {z} 10 150 {z}',x)
for i,k in enumerate((0,2,4,6,7)): pon(f'{2+2*i} 150 10',f'{F}organic_compost[composting={k}]')
llena('2 149 12 10 149 12',F+'rich_soil'); llena('2 150 12 5 150 12','minecraft:brown_mushroom'); llena('7 150 12 10 150 12','minecraft:red_mushroom'); ticks(2000,20)
cmd('tp @s 6.5 157 18.5 180 40'); cmd('gamemode spectator'); espera(2); foto('tierras')
# 4) valla de cuerda: consigo misma, su portón de lado y caras firmes; no con las otras vallas
cmd('gamemode creative'); limpia(); R_=F+'rope_fence'
une=lambda p: [d for d in ('north','south','east','west') if es(p,f'{R_}[{d}=true]')]
pon('5 150 5',R_); pon('6 150 5',R_); pon('4 150 5','minecraft:nether_brick_fence'); pon('5 150 4','minecraft:stone'); pon('5 150 6',F+'rope_fence_gate[facing=east]')
pon('10 150 5',R_); pon('11 150 5',F+'rope_fence_gate[facing=north]'); pon('9 150 5','minecraft:oak_fence_gate[facing=north]'); espera(1)
print('valla de cuerda (esperado north, south, east):',une('5 150 5'),'| con su portón sí y el de roble no (esperado east):',une('10 150 5'))
pon('14 150 5',F+'rope_fence_gate[facing=north]'); pon('15 150 5','minecraft:cobblestone_wall'); espera(1); print('portón junto a muro, hundido:',es('14 150 5',F+'rope_fence_gate[in_wall=true]'))
pon('20 150 5',R_); pon('21 150 5',R_); pon('22 150 5',F+'rope_fence_gate[facing=north]'); pon('23 150 5','minecraft:oak_fence'); cmd('tp @s 8.5 153 10.5 180 35'); cmd('gamemode spectator'); espera(1); foto('tierras_vallas')
