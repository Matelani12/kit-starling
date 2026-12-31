# cultivos.py : plantas de un mod convertido (Farmer's Delight en `granja`): sembrar, crecer, oscuridad, abono, cosecha, apoyo y botín
import sys; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split('H=(')[0])
import time,re
M='farmersdelight:'
def es(p,b): return 'passed' in c(f'execute if block {p} {b}').lower()
def edad(p,b):
    for a in range(8):
        if es(p,f'{M}{b}[age={a}]'): return a
    return None
def caidos():
    r={}
    for _ in range(30):
        t=c('data get entity @e[type=item,limit=1] Item')
        m=re.findall(r'id: "([^"]+)"',t)
        if not m: break
        n=re.findall(r'count: (\d+)',t); r[m[0].split(':')[1]]=r.get(m[0].split(':')[1],0)+int(n[0] if n else 1); cmd('kill @e[type=item,limit=1]')
    return r
def limpia(): cmd('fill 24 149 36 40 154 46 air'); cmd('fill 24 148 36 40 148 46 stone'); cmd('fill 24 149 36 40 149 46 stone'); cmd('kill @e[type=!player]'); time.sleep(.4)
def yo(x,z): cmd('gamemode creative'); cmd(f'tp @s {x}.5 150 {z-2}.5 0 40'); time.sleep(.4)
def clic(x,y,z,mano):
    item('weapon.mainhand',mano); time.sleep(.4); do(f'look-at {x} {y} {z}'); time.sleep(.2); do('mouse right click'); time.sleep(.6)
sala(); cmd('gamerule random_tick_speed 0'); cmd('gamerule spawn_mobs false'); limpia()

# 1. Sembrar con la semilla, en su suelo y en piedra
for i,(sem,bl,suelo) in enumerate((('cabbage_seeds','cabbages','farmland'),('onion','onions','farmland'),('tomato_seeds','budding_tomatoes','farmland'),('brown_mushroom_colony','brown_mushroom_colony','mycelium'))):
    x=26+i*3
    for s,z in ((suelo,40),('stone',44)):
        cmd(f'setblock {x} 149 {z} {s}'); yo(x,z); clic(x+.5,150.0,z+.5,M+sem)
        cual=next((b for b in (bl,'tomatoes') if es(f'{x} 150 {z}',M+b)),None); print('siembra',sem,'en',s,'->',cual)
limpia(); cmd('setblock 27 149 40 dirt'); cmd('setblock 27 150 40 water'); cmd('setblock 30 149 40 dirt'); time.sleep(.5)
yo(27,40); clic(27.5,150.0,40.5,M+'rice'); print('arroz en agua ->',es('27 150 40',M+'rice'))
yo(30,40); clic(30.5,150.0,40.5,M+'rice'); print('arroz en seco ->',es('30 150 40',M+'rice'))

# 2. Crecer con luz (random_tick_speed alto) y no crecer a oscuras
P=(('cabbages','farmland[moisture=7]',7),('onions','farmland[moisture=7]',7),('budding_tomatoes','farmland[moisture=7]',4),('tomatoes','farmland[moisture=7]',3),('brown_mushroom_colony','mycelium',3))
limpia()
for i,(b,s,t) in enumerate(P): cmd(f'setblock {26+i*3} 149 40 {s}'); cmd(f'setblock {26+i*3} 150 40 {M}{b}')
cmd('setblock 26 149 44 dirt'); cmd('fill 25 150 43 27 150 45 stone'); cmd(f'setblock 26 150 44 {M}rice')
cmd('fill 29 148 43 34 151 45 stone'); cmd('setblock 31 149 44 farmland[moisture=7]'); cmd('setblock 32 150 44 air'); cmd('setblock 33 150 44 torch'); time.sleep(.5); cmd(f'setblock 31 150 44 {M}cabbages[age=1]'); time.sleep(.5); cmd('setblock 33 150 44 air'); time.sleep(.5)
cmd(f'setblock 35 149 44 {M}rich_soil'); cmd(f'setblock 35 150 44 {M}brown_mushroom_colony'); cmd('setblock 38 149 44 mycelium'); cmd('fill 37 152 43 39 152 45 stone'); cmd(f'setblock 38 150 44 {M}red_mushroom_colony')
time.sleep(1); print('antes',[edad(f'{26+i*3} 150 40',b) for i,(b,s,t) in enumerate(P)])
cmd('gamemode spectator'); cmd('tp @s 30 155 40'); cmd('gamerule random_tick_speed 600'); time.sleep(25); cmd('gamerule random_tick_speed 0')
for i,(b,s,t) in enumerate(P):
    p=f'{26+i*3} 150 40'; otro=next((o for o in ('budding_tomatoes','tomatoes') if es(p,M+o)),None)
    print('crece',b,'-> edad',edad(p,b),'de',t,'' if es(p,M+b) else f'(ahora {otro})')
print('arroz edad',edad('26 150 44','rice'),'panículas encima',es('26 151 44',M+'rice_panicles'),edad('26 151 44','rice_panicles'))
print('a oscuras col edad',edad('31 150 44','cabbages'),'(puesta con 1)')
print('colonia sobre tierra fértil edad',edad('35 150 44','brown_mushroom_colony'),'| sobre micelio a la sombra',edad('38 150 44','red_mushroom_colony'))

# 3. Abono
limpia()
for i,(b,s,t) in enumerate(P):
    x=26+i*3; cmd(f'setblock {x} 149 40 {s}'); cmd(f'setblock {x} 150 40 {M}{b}'); yo(x,40); clic(x+.5,150.1,40.5,'minecraft:bone_meal'); print('abono',b,'-> edad',edad(f'{x} 150 40',b))
cmd('setblock 27 149 44 dirt'); cmd('fill 26 150 43 28 150 45 stone'); cmd(f'setblock 27 150 44 {M}rice[age=3]'); yo(27,44); cmd('tp @s 27.5 151 42.5 0 40'); clic(27.5,150.6,44.5,'minecraft:bone_meal'); print('abono arroz maduro -> panículas',edad('27 151 44','rice_panicles'),'arroz',edad('27 150 44','rice'))

# 4. Cosecha con la mano y botín al romper
limpia(); cmd('setblock 28 149 40 farmland[moisture=7]'); cmd(f'setblock 28 150 40 {M}tomatoes[age=3]'); yo(28,40); cmd('gamemode survival'); cmd('clear @s'); time.sleep(.3); do('look-at 28.5 150.4 40.5'); time.sleep(.2); do('mouse right click'); time.sleep(.3)
cmd('tp @s 28.5 150 46.5'); print('cosecha tomates -> edad',edad('28 150 40','tomatoes'),'caídos',caidos(),'mano',c('clear @s farmersdelight:tomato 0')[-60:])
for b,a,s in (('cabbages',7,'farmland[moisture=7]'),('cabbages',2,'farmland[moisture=7]'),('onions',7,'farmland[moisture=7]'),('rice_panicles',3,None),('brown_mushroom_colony',3,'mycelium')):
    limpia()
    if s: cmd(f'setblock 28 149 40 {s}')
    else: cmd('setblock 28 148 40 dirt'); cmd('fill 27 149 39 29 149 41 stone'); cmd(f'setblock 28 149 40 {M}rice[age=3]')
    cmd(f'setblock 28 150 40 {M}{b}[age={a}]'); time.sleep(.4); cmd('setblock 28 150 40 air destroy'); time.sleep(.5); print('botín',b,a,caidos())

# 5. Quitar el apoyo
for b,a,s in (('cabbages',7,'farmland[moisture=7]'),('budding_tomatoes',2,'farmland[moisture=7]'),('tomatoes',3,'farmland[moisture=7]'),('brown_mushroom_colony',2,'mycelium'),('rice_panicles',3,None)):
    limpia()
    if s: cmd(f'setblock 28 149 40 {s}'); base='28 149 40'
    else: cmd('setblock 28 148 40 dirt'); cmd('fill 27 149 39 29 149 41 stone'); cmd(f'setblock 28 149 40 {M}rice[age=3]'); base='28 149 40'
    cmd(f'setblock 28 150 40 {M}{b}[age={a}]'); time.sleep(.4); cmd(f'setblock {base} air'); time.sleep(.8); print('sin apoyo',b,'->','sigue' if es('28 150 40',M+b) else 'cae',caidos())
limpia(); foto('fd_limpio')
for i,(b,s,t) in enumerate(P): cmd(f'setblock {26+i*3} 149 40 {s}'); cmd(f'setblock {26+i*3} 150 40 {M}{b}[age={t}]')
cmd('gamemode spectator'); cmd('tp @s 32 151.5 36.5 0 20'); time.sleep(1); foto('fd_cultivos')
