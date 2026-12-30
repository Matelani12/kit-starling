exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
print(str(do('state'))[:700])
cmd('gamemode survival')
for m in ('minecraft:diamond','moreores:ruby','moreores:radiant'):
    for s,i in (('head','helmet'),('chest','chestplate'),('legs','leggings'),('feet','boots')): r=c(f'item replace entity @s armor.{s} with {m}_{i}')
    time.sleep(1.5); print(m,r); print([cmd(f'attribute @s minecraft:{a} get').get('chat') for a in ('armor','armor_toughness','knockback_resistance')])
for a in ('minecraft:diamond_sword','moreores:ruby_sword'):
    cmd(f'item replace entity @s weapon.mainhand with {a}'); time.sleep(1.5); print(a,cmd('attribute @s minecraft:attack_damage get').get('chat'))
for p in ('help','attack','mine'): print(p,str(do(p))[:900])
