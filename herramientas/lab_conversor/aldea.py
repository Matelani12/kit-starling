exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
q=sys.argv[1]; c=lambda x:' '.join(cmd(x).get('chat') or [])[:400]
if q=='casa':
    cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('tp @s 400 120 400'); time.sleep(5); n=0
    for t in ('plains','snowy','savanna','taiga','desert'):
        for k in range(6):
            r=c(f'place structure minecraft:village_{t}'); time.sleep(.6); p=c('locate poi beautify:botanist_workbench_poi'); 
            if '[' in p: print(t,k,r[:80],'|',p); break
        else: print(t,'ninguna en 6',r[:80],'|',p)
        x=int(400+300*(n:=n+1)); cmd(f'tp @s {x} 120 400'); time.sleep(4)
if q=='oficio':
    cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('tp @s 30.5 151 26.5 0 20'); time.sleep(3); cmd('fill 25 149 25 36 149 36 minecraft:smooth_stone'); cmd('fill 25 150 25 36 156 36 minecraft:glass hollow'); cmd('fill 26 150 26 35 155 35 air'); cmd('time set 2000'); cmd('tp @s 30.5 150 27.5 0 20')
    cmd('setblock 30 150 31 beautify:botanist_workbench'); cmd('summon minecraft:villager 31.5 150 30.5'); 
    for _ in range(20):
        time.sleep(1); d=c('data get entity @e[type=villager,limit=1,sort=nearest] VillagerData')
        if 'botanist' in d: break
    print(d); print(c('data get entity @e[type=villager,limit=1,sort=nearest] Offers.Recipes'))
    print([k for k in str(do('help')).split("'") if 'entity' in k.lower()][:6])
