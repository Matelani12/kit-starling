import sys,time; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
cmd('gamerule natural_health_regeneration false'); 
for b in ('smooth_stone','farmland[moisture=7]','farmersdelight:rich_soil_farmland[moisture=7]','farmersdelight:rich_soil'):
    cmd('gamemode creative'); cmd('fill 8 150 8 12 159 12 air'); cmd(f'fill 8 149 8 12 149 12 {b}'); cmd('tp @s 10.5 151 10.5'); time.sleep(.5); cmd('gamemode survival'); cmd('effect give @s instant_health 1 5'); time.sleep(1.2); a=c('data get entity @s Health')[-6:]
    cmd('tp @s 10.5 158 10.5 0 90'); time.sleep(3); print(b,'antes',a,'después',c('data get entity @s Health')[-6:],'sigue',c(f'execute if block 10 149 10 {b.split("[")[0]}')[-14:])
