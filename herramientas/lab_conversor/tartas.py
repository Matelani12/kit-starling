# tartas.py : tartas y platos por raciones de un mod convertido (Farmer's Delight): bocados, cuchillo, recipiente,
# comparador, apoyo, botín a medias y orientación
import sys; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
import time,re
M='farmersdelight:'; P='28 150 41'; SUELTOS='@e[type=item,x=28,y=149,z=41,distance=..5,limit=1]'
def es(p,b): return 'passed' in c(f'execute if block {p} {b}').lower()
def estado(k,b,p=P): return next((n for n in range(10) if es(p,f'{M}{b}[{k}={n}]')),'no' if not es(p,M+b) else '?')
def senal(): time.sleep(.5); return next((n for n in range(16) if es('28 150 43',f'redstone_wire[power={n}]')),'?')
def inv():
    r={}
    for k in range(36):
        t=c(f'data get entity @s Inventory[{k}]')
        m=re.findall(r'id: "([^"]+)"',t)
        if not m: break
        n=re.findall(r'count: (\d+)',t); q=m[0].split(':')[1]; r[q]=r.get(q,0)+int(n[0] if n else 1)
    return r
def caidos():
    r={}
    for _ in range(12):
        t=c(f'data get entity {SUELTOS} Item'); m=re.findall(r'id: "([^"]+)"',t)
        if not m: break
        n=re.findall(r'count: (\d+)',t); q=m[0].split(':')[1]; r[q]=r.get(q,0)+int(n[0] if n else 1); cmd(f'kill {SUELTOS}')
    return r
def hambre(): return int((re.findall(r'data: (\d+)',c('data get entity @s foodLevel')) or ['-1'])[0])
def ten(x='air'): item('weapon.mainhand',x); time.sleep(.4)
def clic(): do('look-at 28.5 150.1 41.5'); time.sleep(.2); do('mouse right click'); time.sleep(.6)
def pon(b):
    cmd('fill 26 149 39 30 151 43 air'); cmd('fill 26 149 39 30 149 43 smooth_stone'); cmd('kill @e[type=!player]'); cmd('clear @s')
    cmd(f'setblock {P} {M}{b}'); cmd('setblock 28 150 42 comparator[facing=north]'); cmd('setblock 28 150 43 redstone_wire'); cmd('tp @s 28.5 150 39.3 0 40'); time.sleep(.6)
def vacia(): cmd('effect give @s minecraft:hunger 4 255'); time.sleep(4.5); cmd('effect clear @s')
sala(); cmd('difficulty easy'); cmd('gamerule spawn_mobs false'); cmd('gamerule natural_health_regeneration false')
# 1. Tarta: sin hambre, a bocados y con cuchillo
pon('apple_pie'); ten(); clic(); print('tarta llena de comida:',estado('bites','apple_pie'),'señal',senal(),'hambre',hambre())
vacia(); h=hambre(); print('con hambre',h)
for i in range(4): clic(); print(' bocado',i+1,'bites',estado('bites','apple_pie'),'señal',senal(),'hambre',hambre(),'efectos',re.findall(r'id: "([^"]+)"',c('data get entity @s active_effects'))[:2])
pon('apple_pie'); ten(M+'iron_knife')
for i in range(4): clic(); print(' cuchillo',i+1,'bites',estado('bites','apple_pie'),'señal',senal(),'cae',caidos(),inv())
# 2. Platos
def plato(b,n,mal=True):
    pon(b); print(b,'puesto servings',estado('servings',b),'señal',senal())
    if mal:
        ten(); clic(); print(' mano vacía',estado('servings',b),inv()); ten('minecraft:stick'); clic(); print(' con palo',estado('servings',b),inv())
    cmd('clear @s'); ten(f'minecraft:bowl {n}')
    for i in range(n):
        clic(); print(' ración',i+1,'servings',estado('servings',b),'señal',senal(),inv(),'cae',caidos())
plato('roast_chicken_block',4)
ten(); clic(); print(' toque a las sobras:',estado('servings','roast_chicken_block'),'cae',caidos())
plato('rice_roll_medley_block',8,False)
plato('stuffed_pumpkin_block',4,False); plato('shepherds_pie_block',4,False); plato('honey_glazed_ham_block',4,False); plato('gleaming_salad_block',4,False)
# 3. Apoyo y botín a medias
for b,k,v in (('apple_pie','bites',0),('apple_pie','bites',2),('roast_chicken_block','servings',4),('roast_chicken_block','servings',2)):
    pon(f'{b}[{k}={v}]'); cmd('setblock 28 149 41 air'); time.sleep(.6); print('sin apoyo',b,v,'queda',es(P,M+b),'cae',caidos())
    pon(f'{b}[{k}={v}]'); cmd(f'setblock {P} air destroy'); time.sleep(.6); print(' roto a mano',b,v,'cae',caidos())
# 4. Orientación y dónde se puede poner
for yaw,(x,z) in {0:(28.5,39.3),90:(30.7,41.5),180:(28.5,43.7),270:(26.3,41.5)}.items():
    for b in ('apple_pie','roast_chicken_block'):
        cmd('fill 26 149 39 30 151 43 air'); cmd('fill 26 149 39 30 149 43 smooth_stone'); cmd('clear @s'); cmd(f'tp @s {x} 150 {z} {yaw} 40'); ten(M+b); time.sleep(.3); do('look-at 28.5 150.0 41.5'); time.sleep(.2); do('mouse right click'); time.sleep(.6)
        print('mirando',yaw,b,next((d for d in ('north','south','east','west') if es(P,f'{M}{b}[facing={d}]')),'no puesto'))
pon('apple_pie'); cmd(f'setblock {P} air'); cmd(f'setblock 28 149 41 torch'); cmd('tp @s 28.5 150 39.3 0 40'); ten(M+'apple_pie'); time.sleep(.3); do('look-at 28.5 149.4 41.5'); time.sleep(.2); do('mouse right click'); time.sleep(.6); print('sobre antorcha:',es(P,M+'apple_pie'))
pon('apple_pie'); ten(); vacia(); clic(); clic(); do('look-at 28.5 150.1 41.5'); time.sleep(.3); do('screenshot /home/user/lab/tmp/tarta_medias.png')
pon('roast_chicken_block'); ten('minecraft:bowl 2'); clic(); clic(); cmd('clear @s'); time.sleep(.3); do('look-at 28.5 150.3 41.5'); time.sleep(.3); do('screenshot /home/user/lab/tmp/plato_medias.png')
