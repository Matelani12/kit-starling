exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
import glob,os
N='storagedelight:'; B=sorted(os.path.basename(p)[:-5] for p in glob.glob('/tmp/claude-0/s/232115658983/scratchpad/t/f_alma/carry/data/storagedelight/sunrise/block/*.json'))
st=lambda x,y,z: str(do(f'block {x} {y} {z}').get('state')).replace(N,''); datos=lambda x,y,z:c(f'data get block {x} {y} {z}')
pos={b:(1+2*(i%28),150,1+2*(i//28)) for i,b in enumerate(B)}
if q=='mira':
    cmd('tp @s 20 156 10'); time.sleep(4); print('siguen con lo suyo',sum('count: 7, Slot: 26b' in datos(*p) and b in st(*p) for b,p in pos.items()),'de',len(B)); sys.exit()
if q=='foto':
    do('click-button Respawn'); cmd('gamemode creative'); cmd('time set noon'); cmd('fill 100 99 100 130 99 130 minecraft:smooth_stone'); T=['oak_drawer','spruce_drawer_with_door','birch_drawer_with_books','small_cherry_drawers','glass_oak_cabinet','oak_bookshelf_with_door','dark_oak_single_door_cabinet','acacia_cabinet_with_polished_andesite_countertop','oak_cabinet_with_glass_doors']; print([x for x in T if x not in B]); cmd('tp @s 112.5 101 108.5 0 18'); time.sleep(4)
    for i,b in enumerate(T):
        for y,o in ((100,'false'),(101,'true')): cmd(f'setblock {108+i} {y} 114 {N}{b}[facing=north,open={o}]')
    cmd('gamemode spectator'); cmd('tp @s 112.5 100 109.2 0 12'); time.sleep(1); do('look 0 5'); time.sleep(5); do('screenshot /tmp/claude-0/s/232115658983/scratchpad/muebles.png'); sys.exit()
if q=='todo':
    do('click-button Respawn'); time.sleep(1); cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('time set noon'); cmd('tp @s 20 156 10'); time.sleep(4); cmd('fill 0 149 0 60 149 30 minecraft:smooth_stone'); cmd('fill 0 150 0 60 155 30 air')
    pos={b:(1+2*(i%28),150,1+2*(i//28)) for i,b in enumerate(B)}
    for b,p in pos.items(): cmd('setblock %d %d %d %s'%(*p,N+b))
    for b,p in pos.items(): cmd('item replace block %d %d %d container.26 with minecraft:diamond 7'%p)
    n=sum('diamond' in datos(*p) for p in pos.values()); print('puestos',sum(b in st(*p) for b,p in pos.items()),'guardan en el hueco 27',n,'de',len(B)); print(datos(*pos['oak_drawer']))
if q=='uso':
    cmd('gamemode survival'); cmd('fill 28 149 38 40 149 48 minecraft:smooth_stone'); cmd('tp @s 30.5 150 40.5 0 20'); time.sleep(2)
    cmd('setblock 30 150 43 '+N+'oak_drawer[facing=north]'); cmd('clear @s'); cmd('item replace block 30 150 43 container.0 with minecraft:apple 5'); time.sleep(.4); print('cerrado',st(30,150,43))
    do('look-at 30.5 150.5 43.1'); time.sleep(.2); do('mouse right click'); time.sleep(1); print('abierto',st(30,150,43)); print(str(do('screen'))[:500]); do('screenshot /tmp/claude-0/s/232115658983/scratchpad/cajon.png')
    print({k:v for k,v in do('inventory').items() if k!='slots'} if 0 else str(do('inventory'))[:500]); do('close'); time.sleep(.8); print('cerrado otra vez',st(30,150,43))
    # tolva encima y debajo, y comparador
    cmd('setblock 34 150 43 '+N+'oak_cabinet_with_glass_doors[facing=north]'); cmd('setblock 34 151 43 minecraft:hopper'); cmd('item replace block 34 151 43 container.0 with minecraft:stone 3'); time.sleep(2.5); print('tolva mete',datos(34,150,43)[:300])
    cmd('setblock 37 150 43 '+N+'oak_drawer[facing=north]'); cmd('setblock 37 149 43 minecraft:hopper'); cmd('item replace block 37 150 43 container.3 with minecraft:gold_ingot 2'); time.sleep(2.5); print('tolva saca',datos(37,149,43)[:300])
    cmd('setblock 32 150 43 minecraft:comparator[facing=west]'); 
    for k in (0,64*13):
        [cmd(f'item replace block 30 150 43 container.{i} with minecraft:stone 64') for i in range(13)] if k else 0; time.sleep(.6)
    cmd('setblock 31 150 43 minecraft:comparator[facing=west]'); time.sleep(.6); print('comparador',st(31,150,43),datos(31,150,43)[-80:])
    cmd('kill @e[type=item]'); cmd('setblock 30 150 43 air destroy'); time.sleep(.6); print('al romper suelta',c('execute if entity @e[type=item]'))
