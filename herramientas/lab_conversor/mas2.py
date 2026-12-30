exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
st=lambda:do('block 24 150 24').get('state')
cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('time set day'); cmd('tp @s 24.5 151 26.5 180 40'); time.sleep(3); cmd('fill 15 149 15 40 149 40 minecraft:smooth_stone'); cmd('fill 15 150 15 40 158 40 air')
cmd('item replace entity @s weapon.mainhand with air'); cmd('setblock 24 150 24 moreores:ruby_lamp'); time.sleep(.4); a=[st()]
cmd('setblock 25 150 24 minecraft:redstone_block'); time.sleep(.6); a.append(st()); cmd('setblock 25 150 24 air'); time.sleep(.8); a.append(st()); do('interact 24 150 24'); time.sleep(.4); a.append(st()); print('lampara: puesta, redstone, sin, a mano',a)
cmd('fill 29 150 29 34 154 34 minecraft:glass hollow'); cmd('setblock 31 150 32 moreores:gem_purifier_block'); cmd('summon minecraft:villager 32.5 150 31.5')
for _ in range(20):
    time.sleep(1); d=c('data get entity @e[type=villager,limit=1] VillagerData')
    if 'jeweller' in d: break
print(d[:250]); print(c('data get entity @e[type=villager,limit=1] Offers.Recipes')[:400])
