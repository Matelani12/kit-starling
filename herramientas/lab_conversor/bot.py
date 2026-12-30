exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
cmd('gamemode creative'); cmd('fill 44 156 58 48 156 63 minecraft:smooth_stone')
for b in ('basalt_brick_wall','end_stone_pillar','cobbled_quartz_stairs','tuff_tile_wall','calcite_pillar'):
    cmd('gamemode creative'); cmd('fill 44 157 58 48 159 63 air'); cmd('tp @s 46.5 157 59.2 0 45'); cmd('gamemode survival'); cmd('item replace entity @s weapon.mainhand with minecraft:diamond_pickaxe'); print(cmd(f'setblock 46 157 61 stoneworks:{b}').get('chat')); cmd('kill @e[type=item]'); time.sleep(1); r=do('break 46 157 61 --timeout 8'); time.sleep(.1); 
    print(b,str(r)[:130],do('block 46 157 61').get('state'),[c[-90:] for c in cmd('execute as @e[type=item] run data get entity @s Item').get('chat') or []],(cmd(f'clear @s stoneworks:{b}').get('chat') or [''])[0][:60])
cmd('gamemode creative')
