import sys,time; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
g=G('K1')
def c(x,s=0.4): r=g('command '+x); time.sleep(s); return r
for _ in range(100):
    if g('wait-for loaded --timeout 5').get('ok'): break
time.sleep(2); c('gamemode survival'); c('xp set @s 0 levels'); c('clear @s'); c('item replace entity @s hotbar.0 with minecraft:oak_log 2',1.5)
print(str(g('key e tap'))[:150]); time.sleep(1); print(str(g('screen'))[:200])
def pon():
    v=g('screen'); ss=v.get('slots',[]); return v,ss
v,ss=pon(); print([str(x)[:130] for x in ss[:3]],len(ss))
print([str(x) for x in ss[40:]])
for a in ('click-slot 0','click-slot 100','click-slot 200'):
    g(a); time.sleep(1); v=g('screen'); print(a,v.get('carried'),[str(x) for x in v['slots'][40:]])
print(c('xp query @s levels').get('chat')); g('screenshot /home/user/lab/K1.png'); g('quit')
