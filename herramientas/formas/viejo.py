import sys,time; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
g=G('W1')
def c(x,s=0.3): r=g('command '+x); time.sleep(s); return r
for _ in range(100):
    if g('wait-for loaded --timeout 5').get('ok'): break
time.sleep(2); p=(1003.5,200,1008.5)
c('gamemode creative'); c('tp @s 1003.5 201 1008.5',3); c('fill 998 199 1000 1010 199 1012 minecraft:stone'); c('fill 998 200 1000 1010 204 1012 minecraft:air'); c('tp @s 1003.5 200 1008.5',1)
c('puente_prueba',1); c('xp set @s 0 levels')
for m in('minecraft:chicken','twilightforest:deer'):
    print(c(f'summon {m} 1003.5 200 1006.8 {{NoAI:1b,Health:1f}}',1.5).get('success')); e=g('entities').get('entities',[]); i=[x['id'] for x in e if m.split(':')[1] in str(x)]
    print(m,i,g(f'attack {i[0]}').get('alive') if i else e[:2]); time.sleep(1.5); print(c('xp query @s levels')['chat'])
c('clear @s'); c('give @s puente:conversor 5'); c('give @s minecraft:observer 5',1.5); print(g('inventory').get('ok')); time.sleep(.6); g('screenshot /home/user/lab/W1.png'); print(g('quit'))
