exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
ids=lambda:[re.search(r'mcwdoors:\w+',c)[0] for c in cmd('execute as @e[type=item] run data get entity @s Item.id').get('chat') or [] if 'mcw' in c]
st=lambda y:str(do(f'block 23 {y} 87').get('state'))
def parte(y): m=re.search(r'part=(\w+)',st(y)); return m[1] if m else st(y).split(':')[1]
for y in (151,152,151,152):
    cmd('gamemode creative'); cmd('fill 22 150 87 24 153 87 air'); cmd('tp @s 23.5 150 84.7 0 -10'); cmd('gamemode survival'); cmd('clear @s'); cmd('item replace entity @s weapon.mainhand with minecraft:iron_pickaxe'); time.sleep(.5)
    cmd('setblock 23 152 87 mcwdoors:garage_white_door[facing=west,part=top]'); cmd('setblock 23 151 87 mcwdoors:garage_white_door[facing=west,part=middle]'); cmd('kill @e[type=item]'); time.sleep(.5); a=(parte(151),parte(152),ids())
    r=do(f'break 23 {y} 87 --timeout 8'); time.sleep(1.2); print('rompo',y,'antes',a,'después 151,152:',parte(151),parte(152),'suelta',ids(),{k:v for k,v in r.items() if k!='ok'} if y==151 else '')
