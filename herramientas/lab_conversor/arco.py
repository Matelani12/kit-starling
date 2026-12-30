src=open('/home/user/lab/scripts/tra.py').read(); exec(src.split("if q=='armadura'")[0])
F='@e[type=moreores:gem_arrow,limit=1]'
g=lambda p,e='@s': c(f'data get entity {e} {p}')[-160:]
def tira(seg):
    do('mouse right down'); time.sleep(seg); do('mouse right up')
def sala():
    do('click-button Respawn'); time.sleep(1); do('close'); cmd('gamemode survival'); cmd('difficulty peaceful'); cmd('time set noon'); cmd('weather clear'); cmd('kill @e[type=!player]')
    cmd('fill 24 149 30 42 149 70 minecraft:smooth_stone'); cmd('fill 24 150 30 42 170 70 air'); cmd('fill 24 150 60 42 158 60 minecraft:oak_planks'); cmd('clear @s'); cmd('tp @s 30.5 150 40.5 0 0'); time.sleep(2)
if q=='tiro':
    sala(); item('weapon.mainhand','moreores:radiant_bow'); time.sleep(.5)
    tira(1.3); time.sleep(.5); print('sin flechas:',g('Pos',F))
    item('container.9','minecraft:arrow 5'); tira(1.3); time.sleep(.5); print('con flecha normal:',g('Pos',F),g('Pos','@e[type=arrow,limit=1]'))
    item('container.10','moreores:gem_arrow 5'); do('mouse right down'); time.sleep(1.2); do('screenshot '+S+'tensa.png'); do('mouse right up'); time.sleep(.15); print('volando:',g('Pos',F),g('Motion',F)); time.sleep(1.5)
    print('clavada:',g('Pos',F),g('Rotation',F)); print('quedan:',g('Inventory')); print('arco:',g('SelectedItem'))
    cmd('tp @s 30.5 150 57.5 0 0'); time.sleep(1); do('screenshot '+S+'clav.png'); print('sin tocar:',g('Pos',F)); cmd('tp @s 30.5 150 59.2 0 0'); time.sleep(1); print('recogida:',g('Pos',F),g('Inventory'))
if q=='golpe':
    sala(); item('weapon.mainhand','moreores:radiant_bow'); item('container.10','moreores:gem_arrow 9'); cmd('summon cow 30.5 150 50.5 {NoAI:1b,Tags:["z"],attributes:[{id:"minecraft:max_health",base:200}],Health:200f}'); time.sleep(.5); cmd('tp @s 30.5 150 40.5 0 0'); time.sleep(.4); Z='@e[tag=z,limit=1]'
    print('antes',g('Pos',Z),g('Health',Z)); do('look-at 30.5 151.2 50.5'); tira(1.3); time.sleep(.45); do('screenshot '+S+'golpe.png'); time.sleep(.6); print('después',g('Pos',Z),g('Health',Z),g('Fire',Z)); print('flecha',g('Pos',F))
if q=='creativo':
    sala(); cmd('gamemode creative'); item('weapon.mainhand','moreores:radiant_bow'); time.sleep(.5); tira(1.3); time.sleep(1.5); print('sin flechas en creativo:',g('Pos',F),g('SelectedItem')); cmd('gamemode survival'); cmd('tp @s 30.5 150 59.2 0 0'); time.sleep(1); print('no se recoge en normal:',g('Pos',F)); cmd('gamemode creative'); time.sleep(1); print('en creativo sí:',g('Pos',F),g('Inventory'))
    cmd('gamemode survival'); cmd('clear @s'); item('weapon.mainhand','moreores:radiant_bow[enchantments={infinity:1,power:5}]'); item('container.10','moreores:gem_arrow 3'); cmd('tp @s 30.5 150 40.5 0 0'); time.sleep(.6); tira(1.3); time.sleep(1.5); print('infinidad:',g('Pos',F),g('Inventory'))
if q=='guarda': print('sigue:',g('Pos',F)); print(c(f'data get entity {F}')[-900:])
foto=lambda n: do('screenshot '+S+n+'.png')
if q=='fotos':
    sala(); item('weapon.mainhand','moreores:radiant_bow'); item('container.10','moreores:gem_arrow 9'); do('key f1 tap'); time.sleep(11)
    do('mouse right down'); time.sleep(1.3); foto('k_tensa'); do('mouse right up'); time.sleep(.12); foto('k_vuela'); time.sleep(1.2)
    cmd('tp @s 28.5 151 57.7 -50 10'); time.sleep(12); foto('k_clava')
    cmd('gamemode creative'); cmd('tp @s 34.5 150 50.5 0 0'); time.sleep(.5); tira(1.3); time.sleep(1); cmd('gamemode survival'); cmd('tp @s 34.5 150 59.2 0 10'); time.sleep(1); print('creativa, en normal',g('Inventory')); cmd('tp @s 32.5 151 57.7 -40 10'); time.sleep(11); foto('k_crea1'); cmd('gamemode creative'); cmd('tp @s 34.5 150 59.2 0 0'); time.sleep(1); print('creativa, en creativo',g('Inventory')); cmd('gamemode survival'); cmd('tp @s 32.5 151 57.7 -40 10'); time.sleep(11); foto('k_crea2')
if q=='infinita':
    sala(); item('weapon.mainhand','moreores:radiant_bow[enchantments={infinity:1,power:5}]'); item('container.10','moreores:gem_arrow 3'); cmd('summon cow 30.5 150 50.5 {NoAI:1b,Tags:["z"],attributes:[{id:"minecraft:max_health",base:200}],Health:200f}'); time.sleep(.6); do('look-at 30.5 151.2 50.5'); tira(1.3); time.sleep(1.2); print('infinidad y poder 5:',g('Inventory'),g('Health','@e[tag=z,limit=1]'))
if q=='vuelve': cmd('tp @s 28.5 151 57.7 -50 10'); time.sleep(11); foto('k_vuelve')
if q=='fuego':
    sala(); cmd('gamerule fire_damage false'); item('weapon.mainhand','moreores:radiant_bow[enchantments={flame:1,punch:2}]'); item('container.10','moreores:gem_arrow 9'); Z='@e[tag=z,limit=1]'
    cmd('summon cow 30.5 150 47.5 {Tags:["z"],attributes:[{id:"minecraft:max_health",base:200}],Health:200f}'); time.sleep(.4); do('look-at 30.5 151.2 47.5'); tira(1.3); time.sleep(.35); print(g('Motion',Z),g('Fire',Z),g('Health',Z),g('last_hurt_by_player',Z)); time.sleep(.6); print(g('Pos',Z),c(f'data get entity {Z}')[-900:])
if q=='agua':
    sala(); cmd('fill 29 150 42 32 153 55 water'); cmd('fill 28 150 41 33 153 56 glass outline') if 0 else None; item('weapon.mainhand','moreores:radiant_bow'); item('container.10','moreores:gem_arrow 9'); cmd('tp @s 30.5 150 40.5 0 0'); time.sleep(.5); do('look-at 30.5 151.5 45'); do('key f1 tap'); tira(1.3); cmd('gamemode spectator'); time.sleep(1); cmd('tp @s 27.5 151 46.5 -60 15'); time.sleep(11); foto('agua'); cmd('fill 24 150 36 42 156 56 air')
