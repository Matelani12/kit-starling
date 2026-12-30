exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
do('click-button Respawn'); time.sleep(1); cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('time set noon'); cmd('tp @s 33 152 41'); time.sleep(3); cmd('fill 26 149 36 40 149 48 minecraft:smooth_stone'); cmd('fill 26 150 36 40 153 48 air'); cmd('tp @s 30.5 150 40.5 0 20'); cmd('gamemode survival'); cmd('clear @s')
st=lambda x:str(do(f'block {x} 150 43').get('state')).split('[')[-1]
cmd('setblock 30 150 43 storagedelight:oak_drawer[facing=north]'); cmd('setblock 35 150 43 minecraft:barrel[facing=north]'); time.sleep(.5)
for x in (30,35):
    cmd(f'item replace block {x} 150 43 container.0 with minecraft:apple 5'); cmd(f'tp @s {x}.5 150 40.5 0 20'); time.sleep(.8); do(f'look-at {x}.5 150.5 43.1'); time.sleep(.3); a=[st(x)]; do('mouse right click'); time.sleep(.9); a+=[do('screen').get('screen'),st(x)]; do('screenshot /tmp/claude-0/s/232115658983/scratchpad/cajon%d.png'%x); do('close'); time.sleep(.8); a.append(st(x)); print(x,a)
    cmd(f'setblock {x+1} 150 43 minecraft:comparator[facing=west]'); time.sleep(.4); o=[]
    for n in (0,13,27):
        for i in range(n): cmd(f'item replace block {x} 150 43 container.{i} with minecraft:stone 64')
        time.sleep(.5); o.append(c(f'data get block {x+1} 150 43 OutputSignal')[-3:])
    print('comparador con manzanas, 13 y 27 huecos llenos',o)
