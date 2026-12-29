import sys,time; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
d=sys.argv[1]; g=G(d)
def c(x,s=0.3): r=g('command '+x); time.sleep(s); return r
for _ in range(120):
    if g('wait-for loaded --timeout 5').get('ok'): break
c('tp @s 1000.5 201 1008.5',3); c('fill 995 199 995 1012 199 1012 minecraft:stone'); c('fill 995 200 995 1012 204 1012 minecraft:air'); c('tp @s 1003.5 200 1008.5',1)
for r in ('puente:matar puente:niveles 3','puente:romper prueba_clima:sed 4','puente:consumir prueba_magia:aura -7','puente:fabricar puente:vida -3'): c('puente une '+r)
print('sucesos', c('clima ver'), c('magia ver'))
c('gamemode survival'); c('setblock 1003 201 1006 minecraft:dirt',1.5)
print('romper', g('break 1003 201 1006').get('block')); c('clima ver')
c('clear @s'); c('give @s minecraft:golden_apple',1.5); print('comer', g('use-item --hold 2.5')); time.sleep(1); c('magia ver')
c('xp query @s levels'); c('summon minecraft:chicken 1003.5 200 1006.8 {NoAI:1b,Health:1f,Tags:["x"]}',1.5)
e=g('entities'); ids=[x.get('id') for x in str(e) and e.get('entities',[]) if 'chicken' in str(x)]
print('matar', ids, g(f'attack {ids[0]}') if ids else str(e)[:300]); time.sleep(2); print(c('xp query @s levels'))
# el conversor puesto a mano: espalda contra el bloque tocado
c('gamemode creative'); c('clear @s'); c('tp @s 1003.5 200 1008.5 270 40'); c('setblock 1003 200 1006 prueba_maquinas:compresor'); c('maquinas pon 1003 200 1006 77'); c('give @s puente:conversor',1.5)
print('poner', g('place 1004 200 1006')); time.sleep(.5)
print(c('execute if block 1004 200 1006 puente:conversor[facing=east]'))
c('setblock 1005 200 1006 prueba_magia:cristal',4); c('tp @s 1003.5 200 1008.0 180 40',1); c('item replace entity @s weapon.mainhand with minecraft:air',1); print('tocar', g('interact 1004 200 1006')); time.sleep(1)
c('magia cristal 1005 200 1006'); c('maquinas ver 1003 200 1006'); c('tp @s 1006.5 203 1008.5 150 50',1.5); print(g(f'screenshot /home/user/lab/{d}.png'))
c('reload',4); c('puente'); c('puente reglas'); print(g('quit'))
