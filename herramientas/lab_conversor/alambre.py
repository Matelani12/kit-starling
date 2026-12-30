exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
def vida(): return do('state')['player'].get('health')
cmd('difficulty peaceful'); print(str(do('click-button Respawn'))[:80]); time.sleep(1.5); cmd('gamemode survival'); cmd('tp @s 30.5 150 25.5'); time.sleep(3); cmd('fill 20 149 20 40 149 40 minecraft:smooth_stone'); cmd('fill 20 150 20 40 156 40 air'); cmd('gamerule natural_health_regeneration false')
for b in ('minecraft:oak_fence','mcwfences:oak_wired_fence','mcwfences:iron_cheval_de_frise','mcwfences:pale_oak_wired_fence'):
    cmd('setblock 30 150 30 '+b); cmd('tp @s 30.5 150 25.5'); cmd('effect give @s minecraft:instant_health 1 5 true'); time.sleep(1.2); a=vida(); cmd('tp @s 30.5 150 30.05'); time.sleep(.35); b1=vida(); time.sleep(1.3); c=vida(); cmd('tp @s 30.5 150 25.5'); time.sleep(.7); d=vida(); time.sleep(.8); print(b,'vida',a,'-> al tocarla',b1,'-> 1,3 s',c,'-> fuera',d,vida())
cmd('setblock 30 150 30 mcwfences:oak_wired_fence'); cmd('kill @e[type=cow]'); cmd('summon minecraft:cow 30.5 150 30.0 {NoAI:1b}'); time.sleep(2); print('vaca',cmd('data get entity @e[type=cow,limit=1] Health').get('chat'))
print(cmd('gamerule natural_health_regeneration true').get('ok'))
