import re
exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
S='/tmp/claude-0/s/232115658983/scratchpad/'
est=lambda p: str(do(f'block {p}').get('state'))
item=lambda h,i: cmd(f'item replace entity @s {h} with {i}')
def base():
    do('click-button Respawn'); time.sleep(1); do('close'); cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('time set noon'); cmd('tp @s 26.5 150 38.5 0 20'); time.sleep(3); cmd('fill 24 149 36 42 149 50 minecraft:smooth_stone'); cmd('fill 24 150 36 42 160 50 air'); cmd('kill @e[type=item]'); cmd('clear @s')
if q=='vela':
    base(); cmd('setblock 30 150 42 beautify:lamp_candelabra_blue'); cmd('setblock 33 150 42 beautify:lamp_candelabra'); time.sleep(.5); print(est('30 150 42'))
    cmd('summon arrow 30.5 152 42.5 {Motion:[0.0,-1.0,0.0]}'); time.sleep(1); print('flecha normal',est('30 150 42')[-60:])
    cmd('summon arrow 30.5 152 42.5 {Motion:[0.0,-1.0,0.0],HasVisualFire:1b,Fire:2000s}'); time.sleep(1); print('con fuego',est('30 150 42')[-60:],'la otra',est('33 150 42')[-60:])
if q=='maceta':
    base(); cmd('setblock 30 153 42 stone'); cmd('setblock 30 152 42 beautify:hanging_pot[hanging=true,potflower=3,grown=true]'); time.sleep(.5); print(est('30 152 42')); cmd('setblock 30 151 42 stone'); time.sleep(1); print(est('30 152 42')); print(c('data get entity @e[type=item,limit=1] Item'))
if q=='libros':
    base(); cmd('setblock 30 150 42 beautify:bookstack'); cmd('gamemode survival'); do('events'); cmd('tp @s 30.5 154 42.5'); time.sleep(1.5); print(est('30 150 42')); print([l for l in str(do('events')).split('}') if 'sound' in l][-4:])
if q=='textos':
    base(); cmd('gamemode survival')
    for i,n in enumerate(('bookstack','hanging_pot','multi_flower_pot','lamp_jar','oak_blinds','lamp_candelabra')): item(f'container.{9+i}','beautify:'+n)
    do('open-inventory'); time.sleep(1)
    for i in range(4):
        do(f'scroll-at {88+18*i} 99 0'); time.sleep(.4); do('screenshot '+S+f'tx{i}.png')
    do('key shift down'); time.sleep(.3)
    for i in range(4):
        do(f'scroll-at {88+18*i} 99 0'); time.sleep(.4); do('screenshot '+S+f'tx{4+i}.png')
    do('key shift up'); do('close')
if q=='macetas':
    base(); cmd('gamemode survival'); cmd('clear @s'); cmd('kill @e[type=item]')
    B='30 150 42'; cmd(f'setblock {B} beautify:multi_flower_pot[facing=south,pots=2,variant=0]'); cmd('tp @s 30.5 150 40.4'); time.sleep(1)
    dat=lambda: re.sub(r'.*data: ','',str(c('data get block '+B)))[:330]
    mano=lambda: re.sub(r'.*data: ','',str(c('data get entity @s SelectedItem')))[:90]
    def toca(x,z,i=None,y=150.3):
        if i: item('weapon.mainhand',i); time.sleep(.3)
        do(f'look-at {30+x} {y} {42+z}'); time.sleep(.3); do('mouse right click'); time.sleep(.6)
    toca(.3125,.3125,'poppy 5'); print('amapola',mano(),dat())
    toca(.3125,.3125); print('otra en la misma',mano())
    toca(.7125,.325,'cactus[custom_name="Pepe"] 2'); print('cactus',mano(),dat())
    toca(.5,.3,'flower_pot 3'); print('maceta',est(B)[-40:],mano()); toca(.5,.3); print(est(B)[-40:],mano()); toca(.5,.3); print('tope',est(B)[-40:],mano())
    toca(.325,.7125,'oak_sapling'); toca(.725,.6875,'azalea'); print(dat())
    do('screenshot '+S+'mac1.png')
    item('weapon.mainhand','air'); do('key shift down'); time.sleep(.4); toca(.3125,.3125); do('key shift up'); print('agachado',est(B)[-40:]); time.sleep(.5); do('screenshot '+S+'mac2.png')
    toca(.6575,.3125); print('recoge',mano(),dat())
    toca(.3,.3,'dirt 2'); print('tierra',mano(),dat()[:60])
if q=='macetas2':
    B='30 150 42'; cmd('gamemode creative'); cmd('clear @s'); cmd('kill @e[type=item]')
    for i,g in enumerate(('north','east','west')): cmd(f'setblock {32+2*i} 150 42 beautify:multi_flower_pot[facing={g},pots=4,variant=0]{{Plant0:{{id:poppy,count:1}},Plant1:{{id:blue_orchid,count:1}},Plant2:{{id:fern,count:1}},Plant3:{{id:red_mushroom,count:1}}}}')
    cmd('tp @s 34.5 150 39.6 0 25'); time.sleep(1.5); do('look-at 34.5 150.3 42.5'); time.sleep(.5); do('screenshot '+S+'mac3.png')
    cmd('gamemode survival'); cmd('tp @s 30.5 150 40.4'); time.sleep(.5); do('look-at 30.35 150.2 42.3'); do('mouse left down'); time.sleep(1.5); do('mouse left up'); time.sleep(.5); print(est(B)); time.sleep(1); print(str(c('data get entity @s Inventory'))[:900])
    print(re.findall(r'id: "[^"]+"',str(c('execute as @e[type=item] run data get entity @s Item'))))
if q=='foto':
    cmd('gamemode spectator'); cmd('kill @e[type=item]'); cmd('fill 28 150 40 40 152 46 air')
    P='Plant0:{id:poppy,count:1},Plant1:{id:blue_orchid,count:1},Plant2:{id:oak_sapling,count:1},Plant3:{id:cactus,count:1}'
    for i,(g,v) in enumerate((('south',0),('west',0),('north',0),('east',0),('south',1),('west',1))): cmd(f'setblock {30+i} 150 42 beautify:multi_flower_pot[facing={g},pots=4,variant={v}]{{{P}}}')
    cmd('tp @s 33.0 150.2 40.2 0 30'); do('key f1 tap') ; time.sleep(11); do('look-at 33.0 150.2 42.5'); time.sleep(.4); do('screenshot '+S+'mac3.png')
    cmd('tp @s 33.0 153.4 42.2 0 90'); time.sleep(.8); do('look-at 33.0 150 42.5'); time.sleep(11); do('screenshot '+S+'mac4.png'); cmd('save-all')
if q=='vuelve':
    print(re.findall(r'id: "[^"]+"',str(c('data get block 32 150 42')))); print(est('32 150 42'))
if q=='cerca':
    print(est('32 150 42')); print(re.findall(r'id: "[^"]+"',str(c('data get block 32 150 42'))))
    cmd('gamemode spectator'); cmd('tp @s 34.9 150.0 40.9 0 20'); do('key f1 tap'); time.sleep(11); do('look-at 34.9 150.25 42.5'); time.sleep(.4); do('screenshot '+S+'mac5.png')
