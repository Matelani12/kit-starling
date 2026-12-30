exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
S='/tmp/claude-0/s/232115658983/scratchpad/'
ef=lambda e='@s': re.findall(r'(?:amplifier: (\d+)b?, )?[^{}]*?id: "minecraft:(\w+)"',c(f'data get entity {e} active_effects'))
raw=lambda e='@s': c(f'data get entity {e} active_effects')[-700:]
llueve=lambda: re.findall(r"'[^']*(?:rain|thunder|weather)[^']*': [^,}]*",str(do('state')))
item=lambda h,i: cmd(f'item replace entity @s {h} with {i}')
if q=='armadura':
    do('click-button Respawn'); time.sleep(1); do('close'); cmd('gamemode survival'); cmd('difficulty peaceful'); cmd('time set noon'); cmd('fill 24 149 36 42 149 50 minecraft:smooth_stone'); cmd('fill 24 150 36 42 199 50 air'); cmd('tp @s 26.5 150 38.5 0 20'); time.sleep(3); cmd('effect clear @s'); cmd('clear @s')
    print('sin nada',raw())
    for h,p in (('armor.head','helmet'),('armor.chest','chestplate'),('armor.legs','leggings')): item(h,'moreores:radiant_'+p)
    time.sleep(1); print('con 3',raw()); item('armor.feet','moreores:radiant_boots'); time.sleep(1); print('con 4',raw())
    cmd('tp @s 26.5 185 38.5'); time.sleep(1.2); print('cayendo',raw()); time.sleep(9); print('suelo',raw()); print(c('data get entity @s equipment.feet'), c('data get entity @s Health'))
    item('weapon.offhand','air'); do('key e'); time.sleep(1); do('screenshot '+S+'ar1.png'); do('close')
    item('armor.head','minecraft:diamond_helmet'); time.sleep(1); print('casco normal',raw()); item('armor.head','air'); time.sleep(1); print('sin casco',raw())
if q=='espada':
    cmd('effect clear @s'); item('weapon.mainhand','moreores:radiant_sword'); time.sleep(1); print('espada',raw()); item('weapon.mainhand','air'); item('weapon.offhand','moreores:radiant_sword'); time.sleep(1.5); print('en la otra mano',raw()); item('weapon.offhand','air')
if q=='lingote':
    cmd('gamemode survival'); cmd('clear @s'); cmd('effect clear @s'); cmd('kill @e[type=!player]'); item('weapon.mainhand','moreores:energy_ingot 3'); cmd('tp @s 28.5 150 38.5 0 -60'); time.sleep(1); do('mouse right click'); time.sleep(1); print('usar',raw())
    cmd('effect clear @s'); cmd('tp @s 28.5 150 38.5 0 0'); cmd('summon pig 28.5 150 40.5 {NoAI:1b,Tags:["z"]}'); time.sleep(1); do('look-at 28.5 150.5 40.5'); do('mouse left click'); time.sleep(.3); do('screenshot '+S+'ray.png'); time.sleep(.5); print('golpe: al otro',raw('@e[tag=z,limit=1]')); print('a mí',raw()); cmd('kill @e[tag=z]'); cmd('difficulty peaceful')
if q=='bloque':
    cmd('gamemode creative'); cmd('kill @e[type=item]'); cmd('fill 24 150 36 42 156 50 air'); cmd('setblock 30 150 42 moreores:radiant_block'); cmd('tp @s 30.5 150 38.8 0 0'); item('weapon.mainhand','moreores:energy_ingot 3'); time.sleep(1)
    for i in range(9):
        do('look-at 30.5 150.5 42.0'); do('mouse right click'); time.sleep(.6)
        b=str(do('block 30 150 42').get('state'))
        if 'radiant' not in b: print('rompe al golpe',i+1); break
    else: print('no se rompe',b)
    time.sleep(1); print(c('data get entity @e[type=item,limit=1] Item'),c('data get entity @e[type=item,limit=1] Pos'))
if q=='energia':
    cmd('gamemode survival'); cmd('clear @s'); cmd('weather clear'); cmd('fill 30 150 42 31 150 43 moreores:energy_block'); cmd('effect clear @s'); cmd('tp @s 30.9 151 42.9'); time.sleep(.6); print('pisar',raw()); cmd('effect clear @s'); cmd('fill 24 150 36 42 156 50 air')
    cmd('gamemode creative'); time.sleep(1); do('click-button Respawn'); time.sleep(2); cmd('fill 24 62 36 34 62 46 minecraft:smooth_stone'); cmd('fill 24 63 36 34 67 46 air'); cmd('tp @s 28.5 63 38.5 0 0'); item('weapon.mainhand','moreores:energy_block'); time.sleep(3)
    do('look-at 28.5 63.0 40.5'); do('mouse right click'); time.sleep(1); print(str(do('block 28 63 40').get('state')),'lluvia',llueve())
    do('screenshot '+S+'llu.png'); do('look-at 28.5 63.5 40.2'); do('mouse left click'); time.sleep(1); print(str(do('block 28 63 40').get('state'))); print(llueve()); time.sleep(8); print("luego",llueve())
if q=='textos':
    do('click-button Respawn'); time.sleep(1); do('close'); cmd('gamemode survival'); cmd('clear @s')
    for h,p in (('armor.head','radiant_helmet'),('armor.chest','radiant_chestplate'),('armor.legs','radiant_leggings'),('armor.feet','radiant_boots'),('container.9','radiant'),('container.10','kashmir_sapphire'),('container.11','radiant_upgrade_smithing_template'),('container.12','guardian_armor_trim_smithing_template'),('container.13','radiant_sword'),('container.14','ruby_upgrade_smithing_template'),('container.15','energy_ingot')): item(h,'moreores:'+p)
    do('open-inventory'); time.sleep(1); print(str(do('screen'))[:300])
    for i,(x,y) in enumerate(((88,23),(88,77),(88,99),(106,99),(124,99),(142,99),(178,99),(196,99))):
        do(f'scroll-at {x} {y} 0'); time.sleep(.4); do('screenshot '+S+f'tx{i}.png')
