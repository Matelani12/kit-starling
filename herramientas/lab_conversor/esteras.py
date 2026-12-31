import sys,re,time,subprocess; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
F='farmersdelight:'; M=F+'full_tatami_mat'; R=F+'rope'
def es(p,s): return 'pass' in c(f'execute if block {p} {s}').lower()
def n(i): 
    t=c(f'execute as @e[type=item,nbt={{Item:{{id:"{i}"}}}}] run data get entity @s Item.count'); return re.findall(r'data: (\d+)',t) or t[-70:]
cmd('gamemode creative'); cmd('fill 20 149 30 45 149 50 smooth_stone'); cmd('fill 20 150 30 45 156 50 air'); cmd('gamemode survival'); cmd('clear @s')
for r in range(4):
    for nombre,pos in (('pies',41),('cabeza',42)):
        cmd('fill 26 150 41 26 150 42 air'); time.sleep(.5); cmd('kill @e[type=item]'); time.sleep(1)
        cmd(f'setblock 26 150 42 {M}[facing=south,part=head]'); cmd(f'setblock 26 150 41 {M}[facing=south,part=foot]'); time.sleep(.5); antes=n(M); pares=(es('26 150 41',M),es('26 150 42',M))
        cmd('tp @s 26.5 150 38.5 0 0' if pos==41 else 'tp @s 26.5 150 45.5 180 0'); time.sleep(.6); do(f'look-at 26.5 150.1 {pos}.5'); time.sleep(.6); do('mouse left down'); time.sleep(2.2); do('mouse left up'); time.sleep(1)
        print('estera',nombre,'puesta',pares,'antes',antes,'después',n(M),es('26 150 41',M),es('26 150 42',M))
cmd('gamemode creative'); cmd('kill @e[type=item]')
for r in range(3):
    cmd('fill 34 150 41 34 153 41 air'); cmd('setblock 34 154 41 stone'); cmd('clear @s')
    for y in (153,152,151): cmd(f'setblock 34 {y} 41 {R}')
    cmd('gamemode survival'); cmd('tp @s 34.5 150 38.5 0 0'); time.sleep(1); do('look-at 34.5 151.6 41.5'); time.sleep(.5); do('key shift down'); time.sleep(1); do('mouse right click'); time.sleep(1); do('key shift up'); time.sleep(.5)
    print('cuerda',[es(f'34 {y} 41',R) for y in (153,152,151)],c('execute if items entity @s container.* '+R)[-60:],'suelta',n(R)); cmd('gamemode creative')
