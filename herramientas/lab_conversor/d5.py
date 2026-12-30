exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state')).split(':')[-1]
cmd('gamerule send_command_feedback true'); cmd('gamemode creative'); cmd('tp @s 20.5 150 85.5 0 40'); time.sleep(.6)
cmd('item replace entity @s weapon.mainhand with mcwdoors:oak_stable_door 4'); do('interact 20 149 87 up'); time.sleep(.5); print('a mano',st(20,150,87),st(20,151,87))
cmd('clear @s'); do('interact 20 150 87'); time.sleep(.5); print('abierta',st(20,150,87)[-30:],st(20,151,87)[-30:])
# botín: arriba suelta, en medio no
cmd('kill @e[type=item]'); cmd('setblock 23 152 87 mcwdoors:garage_white_door[facing=west,part=top]'); cmd('setblock 23 151 87 mcwdoors:garage_white_door[facing=west,part=middle]')
cmd('gamemode survival'); cmd('item replace entity @s weapon.mainhand with minecraft:netherite_pickaxe'); cmd('tp @s 23.5 150 85 0 -10'); time.sleep(.6)
n=lambda:' '.join(cmd('execute if entity @e[type=item]').get('chat') or [])
print(do('break 23 151 87 --timeout 8').get('ok')); time.sleep(.5); print('medio suelta:',n()); print(do('break 23 152 87 --timeout 8').get('ok')); time.sleep(.3); print('arriba suelta:',n(),str(do('inventory'))[:0])
cmd('gamemode creative'); cmd('clear @s')
r=[]
for b in ('garage_white_door','oak_japanese_door','cherry_waffle_door','iron_portcullis'): r.append(re.search(r'\[(.*?)\]',' '.join(cmd(f'give @s mcwdoors:{b}').get('chat') or ['[?]']))[1]); 
print('nombres',r); cmd('clear @s')
