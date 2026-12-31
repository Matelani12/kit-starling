# verfd.py : dibujo de tarta y pollo en cada ración (foto) y pollo entero roto a mano muchas veces
exec(open('/home/user/lab/scripts/tartas.py').read().split("def plato(")[0])
sala(); cmd('gamemode creative'); cmd('time set noon'); cmd('clear @s')
for i in range(4): cmd(f'setblock {26+i} 150 42 {M}apple_pie[bites={i}]')
for i in range(5): cmd(f'setblock {26+i} 150 40 {M}roast_chicken_block[servings={4-i}]')
cmd('tp @s 28.5 151.2 45 180 35'); time.sleep(6); foto('raciones')
cmd('fill 24 150 38 32 151 43 air'); cmd('gamemode survival'); n=0
for i in range(12):
    cmd('kill @e[type=item]'); cmd('clear @s'); cmd(f'setblock 28 150 41 {M}roast_chicken_block'); cmd('tp @s 28.5 150 43.5 180 40'); time.sleep(.3); do('look-at 28.5 150.1 41.5'); do('mouse left down'); 
    for _ in range(30):
        time.sleep(.1)
        if es('28 150 41','air'): break
    do('mouse left up'); time.sleep(.6); t=str(caidos())+str(inv()); n+='roast_chicken_block' in t; 
    if 'roast_chicken_block' not in t: print('sin botín',i,t[:150])
print('pollo entero roto a mano:',n,'de 12')
for i in range(12):
    cmd('kill @e[type=item]'); cmd(f'setblock 28 150 41 {M}roast_chicken_block'); cmd('setblock 28 150 41 air destroy'); time.sleep(.3); n+=0; 
    if 'roast_chicken_block' not in str(caidos()): print('sin botín destruido',i)
