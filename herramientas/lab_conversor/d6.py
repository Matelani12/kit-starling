exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
cmd('gamemode creative'); cmd('tp @s 30 156 20 0 60'); time.sleep(4)
v=json.load(open('desttandas.json')); st=lambda k:str(do('block '+k.replace(',',' ')).get('state')); r={k:st(k) for k in v}
d=[(k,v[k],r[k]) for k in v if v[k]!=r[k]]; print('IGUAL TRAS REINICIAR',len(v)-len(d),'de',len(v),d[:3])
q=lambda:[re.search(r'(\w+:\w+)',c)[0] for c in cmd('execute as @e[type=item] run data get entity @s Item.id').get('chat') or [] if 'minecraft:' in c or 'mcw' in c]
cmd('gamemode survival'); 
for y,parte in ((151,'middle'),(152,'top')):
    cmd('tp @s 23.5 150 85 0 -10'); cmd('gamemode survival'); cmd('clear @s'); cmd('item replace entity @s weapon.mainhand with minecraft:netherite_pickaxe'); cmd('kill @e[type=item]'); time.sleep(.6); print('antes',q())
    cmd('setblock 23 152 87 mcwdoors:garage_white_door[facing=west,part=top]'); cmd('setblock 23 151 87 mcwdoors:garage_white_door[facing=west,part=middle]'); time.sleep(.3)
    print(str(do(f'block 23 {y} 87').get('state'))); do(f'break 23 {y} 87 --timeout 8'); time.sleep(.5); print(parte,'suelta',q(), str(do(f'block 23 {y} 87').get('state')))
