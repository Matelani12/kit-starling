exec(open('/home/user/lab/scripts/tra.py').read().split("if q=='armadura'")[0])
foto=lambda n: do('screenshot '+S+n+'.png')
b=lambda p,*f: c(f'execute if block {p} {f[0]}')[-60:]
dat=lambda p,k: re.sub(r'.*data: ?','',c(f'data get block {p} {k}'))[-60:]
def sala(z=0):
    do('click-button Respawn'); time.sleep(.6); do('close'); cmd('gamemode survival'); cmd('difficulty peaceful'); cmd('time set noon'); cmd('weather clear'); cmd('kill @e[type=!player]'); cmd('gamemode spectator'); cmd('tp @s 28.5 150 38.5 0 0')
    for _ in range(20):   # en un mundo nuevo tarda en cargar
        time.sleep(.5); cmd('fill 24 149 30 42 149 50 minecraft:smooth_stone')
        if 'pass' in c('execute if block 42 149 50 minecraft:smooth_stone').lower() and 'pass' in c('execute if block 24 149 30 minecraft:smooth_stone').lower(): break
    else: print('la sala no carga')
    cmd('fill 24 149 30 42 149 50 minecraft:smooth_stone'); cmd('fill 24 150 30 42 156 50 air'); cmd('gamemode survival'); cmd('tp @s 28.5 150 38.5 0 0'); cmd('clear @s'); cmd('effect clear @s'); time.sleep(.5)
H=('minecraft:furnace','simpleores:copper_furnace','simpleores:tin_furnace','simpleores:mythril_furnace','simpleores:adamantium_furnace','simpleores:onyx_furnace')
if q=='hornos':
    sala()
    for i,h in enumerate(H): cmd(f'setblock {26+i*2} 150 44 {h}[facing=north]{{Items:[{{Slot:0b,id:"minecraft:raw_iron",count:9}},{{Slot:1b,id:"minecraft:coal",count:3}}]}}')
    t=time.time(); time.sleep(3)
    for i,h in enumerate(H): print(h,dat(f'{26+i*2} 150 44','cooking_time_spent'),dat(f'{26+i*2} 150 44','cooking_total_time'))
    do('look-at 31 150.5 44'); foto('so_hornos'); time.sleep(max(0,21-(time.time()-t)))
    for i,h in enumerate(H): print(h,'hechos tras',round(time.time()-t,1),'s:',dat(f'{26+i*2} 150 44','Items[2]')[-60:] if False else c(f'data get block {26+i*2} 150 44 Items')[-190:])
PL=[f'simpleores:{x}_pressure_plate' for x in ('copper','tin','mythril','adamantium','onyx')]
def fuerza(i,z=44):
    return next((n for n in range(16) if 'pass' in c(f'execute if block {26+i*3} 150 {z} {PL[i]}[power={n}]').lower()),'no está')
def lampara(i): return 'pass' in c(f'execute if block {27+i*3} 150 44 minecraft:redstone_lamp[lit=true]').lower()
def todas(t): print(t,[(PL[i].split(':')[1].split('_')[0],fuerza(i),lampara(i)) for i in range(5)])
if q=='placas':
    sala(); print(c('execute if block 28 149 38 minecraft:smooth_stone'))
    for i in range(5): cmd(f'setblock {26+i*3} 150 44 {PL[i]}'); cmd(f'setblock {27+i*3} 150 44 minecraft:redstone_lamp')
    todas('vacías')
    for que,s in (('objeto','item %s 150.2 44.5 {Item:{id:"minecraft:stone",count:1},PickupDelay:32000}'),('soporte','armor_stand %s 150 44.5'),('vaca','cow %s 150 44.5 {NoAI:1b}')):
        for i in range(5): cmd('summon '+s%(26.5+i*3))
        time.sleep(1.3); todas(que); cmd('kill @e[type=!player]'); time.sleep(1.3); todas('  quitado')
    for i in range(5):
        for _ in range(9): cmd(f'summon cow {26.5+i*3} 150 44.5 {{NoAI:1b}}')
    time.sleep(1.3); todas('nueve vacas'); foto('so_placas'); cmd('kill @e[type=!player]'); time.sleep(1)
    for i in (0,2,4): cmd(f'tp @s {26.5+i*3} 150 44.5'); time.sleep(.8); print('yo en',i,fuerza(i),lampara(i))
    cmd('tp @s 28.5 150 38.5'); time.sleep(1.5); todas('me voy')
    cmd('setblock 26 149 44 air'); time.sleep(.5); print('sin suelo:',fuerza(0)); cmd('summon cow 29.5 150 44.5 {NoAI:1b}')
if q=='cofres':
    n={}
    for t in ('abandoned_mineshaft','simple_dungeon','village/village_mason','bastion_other','jungle_temple','ancient_city'):
        for _ in range(6):
            cmd('setblock 30 150 40 air'); cmd('setblock 30 150 40 chest'); cmd(f'loot insert 30 150 40 loot minecraft:chests/{t}'); n.setdefault(t,[]).extend(re.findall(r'simpleores:\w+',c('data get block 30 150 40 Items')))
    for t,v in n.items(): print(t,{x:v.count(x) for x in sorted(set(v))})
if q=='pistas':
    sala()
    for i,x in enumerate(('onyx_furnace','tin_pressure_plate','onyx_pressure_plate','mythril_bow','onyx_bow','tin_shears','copper_bucket')): item(f'inventory.{i}','simpleores:'+x)
    do('key e'); time.sleep(1); foto('so_inv')
if q=='soporte':
    sala(); cmd('setblock 26 150 44 light_weighted_pressure_plate'); cmd('setblock 29 150 44 '+PL[1]); cmd('setblock 32 150 44 oak_pressure_plate')
    for x in (26,29,32): cmd(f'summon armor_stand {x}.5 151 44.5')
    time.sleep(1.5); print('normal',[c(f'execute if block 26 150 44 light_weighted_pressure_plate[power={n}]')[-7:] for n in (0,1)],'mía',fuerza(1),'madera',c('execute if block 32 150 44 oak_pressure_plate[powered=true]')[-7:])
if q=='abre':
    sala(); cmd('setblock 28 150 41 simpleores:onyx_furnace[facing=north]'); item('container.9','minecraft:raw_iron 4'); item('container.10','minecraft:coal 2'); time.sleep(.5); do('look-at 28.5 150.5 41.5'); do('mouse right click'); time.sleep(1); foto('so_abre')
    do('close'); cmd('setblock 28 150 41 air'); time.sleep(.5)
V=lambda t: '@e[tag=%s,limit=1]'%t
if q=='tijeras':
    sala(); item('weapon.mainhand','simpleores:tin_shears'); cmd('summon sheep 28.5 150 40.5 {NoAI:1b,Tags:["o"]}'); time.sleep(.5); do('look-at 28.5 150.8 40.5'); do('mouse right click'); time.sleep(.7)
    print('oveja',c('data get entity '+V('o')+' Sheared')[-12:],c('data get entity @e[type=item,limit=1] Item')[-60:],'gasto',c('data get entity @s SelectedItem')[-90:]); cmd('kill @e[type=!player]')
    for n,bl,k in (('calabaza','pumpkin','carved_pumpkin'),('colmena','bee_nest[honey_level=5]','bee_nest[honey_level=0]')):
        cmd('setblock 28 150 40 air'); cmd('setblock 28 150 40 '+bl); time.sleep(.3); do('look-at 28.5 150.5 40.2'); do('mouse right click'); time.sleep(.6); print(n,c(f'execute if block 28 150 40 {k}')[-7:],c('data get entity @e[type=item,limit=1] Item')[-60:]); cmd('kill @e[type=!player]')
    for bl in ('oak_leaves[persistent=true]','cobweb','short_grass','vine[south=true]'):
        cmd('setblock 28 150 40 air'); cmd('kill @e[type=item]'); cmd('setblock 28 150 40 '+bl); r=c('loot spawn 28.5 151 38.5 mine 28 150 40 mainhand'); print(bl,r[-70:]); 
    cmd('kill @e[type=item]'); cmd('setblock 28 150 40 air'); cmd('setblock 28 150 41 dispenser[facing=north]{Items:[{Slot:0b,id:"simpleores:onyx_shears",count:1}]}'); cmd('summon sheep 28.5 150 40.5 {NoAI:1b,Tags:["d"]}'); time.sleep(.3); cmd('setblock 28 151 41 redstone_block'); time.sleep(.8)
    print('dispensador',c('data get entity '+V('d')+' Sheared')[-12:],c('data get block 28 150 41 Items')[-110:])
def tira(s): do('mouse right down'); time.sleep(s); do('mouse right up')
if q=='arcos':
    for arco in ('mythril','onyx'):
        sala(); item('weapon.mainhand',f'simpleores:{arco}_bow'); time.sleep(.3); tira(1.2); time.sleep(.3); print(arco,'sin flechas',c('data get entity @e[type=arrow,limit=1] Pos')[-30:]); item('container.9','minecraft:arrow 20')
        cmd('summon cow 28.5 150 46.5 {NoAI:1b,Tags:["v"],attributes:[{id:"minecraft:max_health",base:200}],Health:200f}'); time.sleep(.4); do('look-at 28.5 151 46.5'); do('mouse right down'); time.sleep(1.2); foto('so_'+arco); do('mouse right up'); time.sleep(.8)
        print(' vaca',c('data get entity '+V('v')+' Health')[-20:],'fuego',c('data get entity '+V('v')+' Fire')[-10:],'quién',c('data get entity '+V('v')+' last_hurt_by_mob')[-50:]); cmd('kill @e[type=cow]')
        for _ in range(6): tira(1.1); time.sleep(.25)
        print(' quedan',c('data get entity @s Inventory')[-150:]); print(' arco',c('data get entity @s SelectedItem')[-150:])
    item('container.9','air'); item('container.10','minecraft:spectral_arrow 3'); tira(1.2); time.sleep(.6); print('espectral',c('data get entity @e[type=spectral_arrow,limit=1]')[-420:])
CU='simpleores:copper_bucket'
lleva=lambda: (lambda t: (re.findall(r'cubo: ?"(\w*)"',t)+re.findall(r'bicho: ?"([\w:]*)"',t)) or t[-70:])(c('data get entity @s SelectedItem'))
def clic(x,y,z): do(f'look-at {x} {y} {z}'); time.sleep(.2); do('mouse right click'); time.sleep(.6)
def es(p,x): return 'pass' in c(f'execute if block {p} {x}').lower()
def nuevo(s=CU): cmd('clear @s'); item('weapon.mainhand',s); time.sleep(.3)
def hoyo(x): cmd('fill 26 147 38 31 149 43 minecraft:smooth_stone'); cmd('fill 26 150 38 31 153 43 air'); cmd('kill @e[type=!player]'); cmd('setblock 28 149 41 '+x); time.sleep(.4)
if q=='cubo':
    sala()
    for l in ('water','lava'):
        nuevo(); hoyo(l); clic(28.5,149.9,41.5); print(l,'coge',lleva(),'casilla vacía',es('28 149 41','air'))
        foto('so_cubo_'+l); clic(28.5,149.02,41.5); print('  echa',lleva(),'puesto',es('28 150 40',l))
    nuevo(); hoyo('powder_snow'); clic(28.5,149.9,41.5); print('nieve coge',lleva(),es('28 149 41','air')); clic(28.5,149.02,41.5); print('  pone',lleva(),es('28 150 40','powder_snow'))
    for k,ll in (('water_cauldron[level=3]','agua'),('lava_cauldron','lava'),('powder_snow_cauldron[level=3]','nieve')):
        nuevo(); hoyo('smooth_stone'); cmd('setblock 28 150 41 '+k); time.sleep(.3); clic(28.5,150.95,41.1); print('caldero',ll,'saca',lleva(),es('28 150 41','cauldron')); clic(28.5,150.95,41.1); print('  llena',lleva(),es('28 150 41',k))
    hoyo('smooth_stone')
    for v in ('cow','goat','mooshroom'):
        nuevo(); cmd(f'summon {v} 28.5 150 40.5 {{NoAI:1b}}'); time.sleep(.5); clic(28.5,150.7,40.5); print(v,'ordeña',lleva()); cmd('kill @e[type=!player]')
    cmd('effect give @s speed 60'); do('look 0 -40'); do('mouse right down'); time.sleep(2.2); do('mouse right up'); print('bebe',lleva(),'efectos',c('data get entity @s active_effects')[-50:])
if q=='cubo2':
    sala()
    for pez in ('cod','salmon','tropical_fish','pufferfish','axolotl','tadpole'):
        nuevo(); hoyo('water'); clic(28.5,149.9,41.5); cmd('setblock 28 149 41 smooth_stone'); cmd(f'summon {pez} 28.5 150 40.5 {{NoAI:1b,CustomName:"Pepe"}}'); time.sleep(.5); clic(28.5,150.15,40.5)
        a=lleva(); foto('so_cubo_'+pez); queda=c('execute if entity @e[type=%s]'%pez)[-7:]; clic(28.5,150.02,42.5); print(pez,'coge',a,'quedan',queda,'suelta',lleva(),c(f'data get entity @e[type={pez},limit=1] CustomName')[-20:])
    hoyo('smooth_stone'); nuevo(CU+' 16'); cmd('setblock 28 149 41 water'); time.sleep(.3); clic(28.5,149.9,41.5); print('de 16 en 16:',c('data get entity @s SelectedItem.count')[-10:],c('data get entity @s Inventory')[-260:])
    for l,k in (('water','agua'),('lava','lava'),('powder_snow','nieve')):
        hoyo('smooth_stone'); cmd('setblock 28 150 42 dispenser[facing=north]{Items:[{Slot:0b,id:"%s",count:1}]}'%CU); cmd('setblock 28 150 41 '+l); time.sleep(.3)
        cmd('setblock 28 151 42 redstone_block'); time.sleep(.8); print('dispensador coge',k,es('28 150 41','air'),c('data get block 28 150 42 Items')[-150:])
        cmd('setblock 28 151 42 air'); time.sleep(.4); cmd('setblock 28 151 42 redstone_block'); time.sleep(.8); print('  echa',es('28 150 41',l),c('data get block 28 150 42 Items')[-60:]); cmd('setblock 28 150 41 air')
    hoyo('lava'); nuevo(); clic(28.5,149.9,41.5); cmd('item replace block 28 150 42 container.0 with air'); cmd('setblock 28 150 42 air'); cmd('setblock 28 150 42 furnace[facing=north]{Items:[{Slot:0b,id:"minecraft:raw_iron",count:2}]}'); cmd('item replace block 28 150 42 container.1 from entity @s weapon.mainhand'); time.sleep(2); print('horno',c('data get block 28 150 42 Items')[-120:],c('data get block 28 150 42 lit_time_remaining')[-20:])
    time.sleep(3); print('arde quien lo lleva:',c('data get entity @s Fire')[-12:])
if q=='calabaza':
    sala(); item('weapon.mainhand','simpleores:tin_shears'); cmd('setblock 28 150 41 pumpkin'); time.sleep(.3); clic(28.5,150.5,41.05); print('tallada',es('28 150 41','carved_pumpkin'),'suelta',c('data get entity @e[type=item,limit=1] Item')[-70:],'gasto',c('data get entity @s SelectedItem')[-70:])
