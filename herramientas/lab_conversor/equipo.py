exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
A=lambda a:(re.findall(r'is (-?[\d.]+)',c(f'attribute @s minecraft:{a} get')) or ['?'])[-1]
cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('time set day'); cmd('tp @s 30.5 151 26.5 0 30'); time.sleep(3); cmd('fill 20 149 20 40 149 40 minecraft:stone'); cmd('fill 20 150 20 40 158 40 air'); cmd('tp @s 30.5 150 27.5 0 30'); time.sleep(.5); cmd('gamemode survival')
for m in ('minecraft:diamond','moreores:ruby','moreores:radiant'):
    for s,i in (('head','helmet'),('chest','chestplate'),('legs','leggings'),('feet','boots')): cmd(f'item replace entity @s armor.{s} with {m}_{i}')
    time.sleep(.6); print(m,[A(a) for a in ('armor','armor_toughness','knockback_resistance')])
for a in ('minecraft:diamond_sword','moreores:ruby_sword','moreores:ruby_axe'):
    cmd('kill @e[type=iron_golem]'); cmd('summon minecraft:iron_golem 30.5 150 29.5 {NoAI:1b}'); cmd(f'item replace entity @s weapon.mainhand with {a}'); time.sleep(2.2); do('look-at 30.5 151.5 29.5'); time.sleep(.3)
    l=do('state').get('looking_at'); do('mouse left click'); time.sleep(.6); print(a,'ataque',A('attack_damage'),'velocidad',A('attack_speed'),'mira',str(l)[:90],'golem',c('data get entity @e[type=iron_golem,limit=1] Health')[-8:])
cmd('kill @e[type=iron_golem]'); time.sleep(1.2)
for p in ('minecraft:diamond_pickaxe','moreores:ruby_pickaxe','minecraft:iron_pickaxe'):
    cmd('setblock 30 151 29 minecraft:obsidian'); cmd('kill @e[type=item]'); cmd('clear @s minecraft:obsidian'); cmd(f'item replace entity @s weapon.mainhand with {p}'); time.sleep(.8); do('look-at 30.5 151.5 29.2'); time.sleep(.2); T=time.time(); do('mouse left down')
    while time.time()-T<13 and 'obsidian' in str(do('block 30 151 29').get('state')): time.sleep(.1)
    T=time.time()-T; do('mouse left up'); time.sleep(.8); print(p,round(T,1),'s',do('block 30 151 29').get('state'),'suelta',c('execute if entity @e[type=item]')[:40],{k:v for k,v in (do('inventory').get('counts') or {}).items() if 'obsid' in k})
print('salud',do('state')['player']['health']); do('screenshot /tmp/claude-0/s/232115658983/scratchpad/equipo.png')
