exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
ids=lambda:[re.search(r'mcwdoors:\w+',c)[0] for c in cmd('execute as @e[type=item] run data get entity @s Item.id').get('chat') or [] if 'mcw' in c]
for n in ('acacia_classic_door','oak_stable_door','oak_japanese_door','metal_door','jail_door'):
  for y in (150,151):
    cmd('gamemode creative'); cmd('fill 22 150 87 24 153 87 air'); cmd('tp @s 23.5 150 84.7 0 0'); cmd('gamemode survival'); cmd('clear @s'); cmd('item replace entity @s weapon.mainhand with minecraft:diamond_pickaxe'); time.sleep(.3)
    for y2,h in ((150,'lower'),(151,'upper')): cmd(f'setblock 23 {y2} 87 mcwdoors:{n}[facing=south,half={h}] strict')
    cmd('kill @e[type=item]'); time.sleep(.3); do(f'break 23 {y} 87 --timeout 8'); time.sleep(.7); print(n,'abajo' if y==150 else 'arriba',ids(),[do(f'block 23 {k} 87').get('block') for k in (150,151)])
