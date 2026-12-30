exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
import glob,os
C='/tmp/claude-0/s/232115658983/scratchpad/t/f_inv/carry'; B=sorted(os.path.basename(p)[:-5] for p in glob.glob(C+'/data/stoneworks/sunrise/block/*.json'))
import threading
def tanda(k,n,fin):
    s2=socket.socket(socket.AF_UNIX); s2.connect('/home/user/lab/xdg/p.sock'); g=s2.makefile('rw')
    def d(l): g.write(l+'\n'); g.flush(); return json.loads(g.readline())
    fin.append(d)
pos={b:(1+2*(i%29),150,1+2*(i//29)) for i,b in enumerate(B)}; L=list(pos.items())
if q in '12':
    if q=='1': cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('tp @s 30 160 30'); time.sleep(4); cmd('fill 0 149 0 60 149 60 minecraft:smooth_stone')
    L=L[:430] if q=='1' else L[430:]; T=time.time()
    for b,p in L: cmd('setblock %d %d %d stoneworks:%s'%(*p,b))
    time.sleep(.5); print('puestos',sum(b in str(do('block %d %d %d'%p).get('state')) for b,p in L),'de',len(L),round(time.time()-T),'s'); sys.exit()
print('nombre',c('item replace entity @s weapon.mainhand with stoneworks:andesite_brick_stairs')); cmd('gamemode creative'); cmd('time set noon'); cmd('tp @s 25 183.5 14.5 0 18'); time.sleep(2)
cmd('clear @s'); cmd('fill 10 180 10 40 180 40 minecraft:grass_block')
cas=[b for b in ('andesite_bricks','granite_tiles','basalt_shingles','calcite_plates','diorite_pavers','cinnabar_bricks','chiseled_andesite','cobbled_sandstone','mossy_cobbled_tuff','prismarine_bricks','blue_nether_brick_tiles','polished_purpur') if b in B]
for i,b in enumerate(cas): cmd(f'fill {13+2*i} 181 26 {14+2*i} 183 26 stoneworks:{b}')
s=lambda x,y,z,b: cmd(f'setblock {x} {y} {z} stoneworks:{b}')
for i,b in enumerate(('andesite_pillar','andesite_brick_stairs','andesite_brick_slab','andesite_brick_wall','granite_tile_stairs','granite_tile_wall','basalt_shingle_slab','calcite_pillar','diorite_paver_stairs','cinnabar_brick_wall')): print(b, b in B, end=' '); s(14+2*i,181,23,b)
cmd('gamemode spectator'); cmd('tp @s 25 183.5 14.5 0 18'); time.sleep(3); do('look 0 18'); time.sleep(6); do('screenshot /tmp/claude-0/s/232115658983/scratchpad/invjuego.png')
