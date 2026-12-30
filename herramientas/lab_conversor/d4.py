exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
cmd('gamemode creative'); cmd('fill 0 149 70 40 149 90 smooth_stone'); cmd('tp @s 14.5 151 72 0 8'); time.sleep(2)
Z=80
for i,(n,ab) in enumerate((('oak_japanese_door','false'),('oak_japanese_door','true'),('spruce_stable_door','false'),('spruce_stable_door','true'),('sliding_glass_door','false'),('jail_door','false'),('acacia_classic_door','false'),('cherry_waffle_door','false'),('metal_warning_door','false'))):
    x=6+i*2
    for y2,h in ((150,'lower'),(151,'upper')): cmd(f'setblock {x} {y2} {Z} mcwdoors:{n}[facing=south,half={h},open={ab}] strict')
    cmd(f'fill {x+1} 150 {Z} {x+1} 151 {Z} stone_bricks')
for x in (7,8,9): cmd(f'setblock {x} 156 {Z} stone')
cmd('fill 25 153 80 30 153 80 stone')
for x,g in ((25,'garage_white_door'),(26,'garage_white_door'),(27,'garage_white_door'),(29,'iron_portcullis'),(30,'iron_portcullis')): cmd(f'setblock {x} 152 80 mcwdoors:{g}[facing=west,part=top,open=true]')
cmd('tp @s 28 150 77.5 0 0'); time.sleep(.6); do('interact 26 152 80'); time.sleep(.4); do('interact 29 152 80'); time.sleep(.4)
cmd('tp @s 18.5 150.5 73 0 0'); cmd('gamerule send_command_feedback false'); do('look 0 0'); time.sleep(8); print(do('screenshot /home/user/lab/d4.png').get('ok'))
