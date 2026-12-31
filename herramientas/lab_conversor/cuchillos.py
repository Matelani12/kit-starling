# cuchillos.py NS:CUCHILLO... : daño y gasto al pegar, minar contra un palo, mesa de encantar, paja de la hierba y jamón del cerdo
import sys; K=sys.argv[1:] or ['farmersdelight:flint_knife','farmersdelight:netherite_knife']; sys.argv=['x','1']; NS=K[0].split(':')[0]
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
def num(t): return (re.findall(r'data: ([-\d.]+)',t) or [None])[0]
def pega(mano,bicho='cow',vida=1000,espera=1.6):
    cmd('kill @e[type=!player]'); item('weapon.mainhand',mano); cmd(f'summon {bicho} 28.5 150 40.5 {{NoAI:1b,Tags:["v"],attributes:[{{id:"minecraft:max_health",base:1000}}],Health:{vida}f}}')
    time.sleep(espera); do('look-at 28.5 150.5 40.5'); do('mouse left click'); time.sleep(.5)
def mina(mano,bloque):
    do('mouse left up'); cmd('setblock 28 150 40 air'); time.sleep(.3); cmd('setblock 28 150 40 '+bloque); item('weapon.mainhand',mano); do('look-at 28.5 150.3 40.5'); time.sleep(1.2)
    if 'air' in str(do('block 28 150 40').get('state')): return 'sin bloque'
    t=time.time(); do('mouse left down')
    while time.time()-t<8 and 'air' not in str(do('block 28 150 40').get('state')): time.sleep(.02)
    t=time.time()-t; do('mouse left up'); return round(t,2)
sala(); cmd('gamemode survival'); cmd('difficulty easy'); cmd('gamerule spawn_mobs false')
for k in K+['minecraft:iron_sword']:
    pega(k); print(k,'daño',round(1000-float(num(c('data get entity @e[tag=v,limit=1] Health')) or 0),2),'gasto',(re.findall(r'"minecraft:damage": (\d+)',c('data get entity @s SelectedItem')) or ['0'])[0])
cmd('kill @e[type=!player]')
for b in ('melon','white_wool','cake'):
    for k in K+['minecraft:stick']: print('minar',b,'con',k.split(':')[1],mina(k,b),'s')
cmd('kill @e[type=item]'); cmd('fill 26 150 40 30 151 44 bookshelf'); cmd('fill 27 150 40 29 151 43 air'); cmd('setblock 28 150 42 enchanting_table')
for i,k in enumerate(K):
    cmd('tp @s 28.5 150 40.5 0 0'); cmd('clear @s'); item('hotbar.0',k); item('hotbar.1','minecraft:lapis_lazuli 64'); cmd('xp set @s 60 levels'); time.sleep(.3)
    do('use 28 150 42'); time.sleep(.5); do('click-slot 0 shift'); do('click-slot 1 shift'); time.sleep(.6); foto(f'cuchillo_mesa{i}'); do('click-gui 100 57'); time.sleep(.5); do('close'); time.sleep(.3)
    print('encantado',k,c('data get entity @s Inventory[{id:"%s"}].components'%k)[-200:])
sala(); cmd('difficulty easy'); cmd('gamerule spawn_mobs false')
def cuantos(o): return int((re.findall(r'Found (\d+) matching',c('clear @s %s 0'%o)) or [0])[0])
def sueltos(o): return int((re.findall(r'Count: (\d+)',c('execute if entity @e[type=item,nbt={Item:{id:"%s"}}]'%o)) or [0])[0])
cmd('setblock 30 151 42 air')
for mano in (K[0],'minecraft:stick'):   # 200 hierbas, con el botín del juego
    cmd('clear @s'); cmd('setblock 30 150 42 grass_block'); cmd('setblock 30 151 42 short_grass')
    for i in range(200): c(f'loot give @s mine 30 151 42 {mano}')
    print('paja en 200 hierbas con',mano.split(':')[1],cuantos(NS+':straw'))
cmd('setblock 28 149 40 grass_block'); n=0
for i in range(20):   # romper de verdad
    cmd('setblock 28 150 40 short_grass'); item('weapon.mainhand',K[0]); do('look-at 28.5 150.2 40.5'); do('mouse left click'); time.sleep(.1)
time.sleep(2); cmd('tp @s 28.5 150 40.5'); time.sleep(1.5); print('paja rompiendo 20 hierbas a mano:',cuantos(NS+':straw'))
cmd('tp @s 28.5 150 38.5 0 0')
for mano in (K[0],'minecraft:iron_sword'):
    cmd('kill @e[type=item]'); cmd('clear @s'); ham=0
    for i in range(16):
        pega(mano,'pig',1,.8); ham+=sueltos(NS+':ham'); cmd('kill @e[type=item]')
    print('16 cerdos con',mano.split(':')[1],'jamones',ham)
