# encanto.py ID ESPADA [NIVELES] : pega a una vaca con ese encantamiento en cada nivel y cuenta los rayos, la dinamita y el agujero
import sys; ID,ESP=sys.argv[1:3]; NV=sys.argv[3] if len(sys.argv)>3 else '01234'; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
cu=lambda e: int((re.findall(r'Count: (\d+)',c('execute if entity '+e)) or [0])[0])
for n in NV:
    sala(); cmd('gamemode creative'); cmd('gamerule mob_drops false'); item('weapon.mainhand',ESP+(f'[enchantments={{"{ID}":{n}}}]' if n!='0' else '')); cmd('fill 24 145 36 42 149 50 minecraft:stone')
    cmd('summon cow 28.5 150 41.5 {NoAI:1b,Tags:["v"],attributes:[{id:"minecraft:max_health",base:1000}],Health:1000f}'); time.sleep(.6); do('look-at 28.5 150.8 41.5'); cmd('tick rate 4'); time.sleep(.3)
    do('mouse left click'); ray=tnt=0; me=set(); po=set()
    for _ in range(14):
        ray=max(ray,cu('@e[type=lightning_bolt]')); tnt=max(tnt,cu('@e[type=tnt]')); time.sleep(.04)
        me|=set(re.findall(r'fuse: (\d+)s',c('execute as @e[type=tnt] run data get entity @s')))
    if n=='4': foto('encanto4')
    cmd('tick rate 20'); time.sleep(1.5)
    r=c('fill 20 140 32 46 149 54 minecraft:glass replace air'); print('nivel',n,'rayos',ray,'tnt',tnt,'mechas',sorted(me),'vida',c('data get entity @e[tag=v,limit=1] Health')[-8:],'agujero',(re.findall(r'filled (\d+)',r) or [0])[0]); cmd('fill 20 140 32 46 149 54 air replace minecraft:glass')
