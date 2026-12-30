exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
import glob,os,json
R=S='/tmp/claude-0/s/232115658983/scratchpad/t/f_beautify/carry'; F='/home/user/lab/vuelve.json'
B=sorted(os.path.basename(p)[:-5] for p in glob.glob(R+'/data/beautify/sunrise/block/*.json'))
pos={b:(2+3*(i%12),150,2+3*(i//12)) for i,b in enumerate(B)}
def lee(): return {b:do('block %d %d %d'%p).get('state') for b,p in pos.items()}
cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('tp @s 18 156 10'); time.sleep(4)
if q=='pon':
    cmd('fill 0 149 0 40 149 24 minecraft:smooth_stone'); cmd('fill 0 150 0 40 156 24 air'); cmd('item replace entity @s weapon.mainhand with air')
    for b,p in pos.items(): cmd('setblock %d %d %d beautify:%s'%(*p,b))
    time.sleep(.5); a=lee()
    for i,(b,p) in enumerate(pos.items()):
        if i%2: cmd('tp @s %.1f 150 %.1f'%(p[0]+.5,p[2]+2.1)); time.sleep(.15); do('interact %d %d %d'%p); do('interact %d %d %d --sneak'%p)
    time.sleep(1); d=lee(); json.dump(d,open(F,'w')); print('puestos',sum('beautify' in str(x) for x in d.values()),'de',len(B),'cambiados a mano',sum(a[b]!=d[b] for b in B))
else:
    v=json.load(open(F)); d=lee(); m=[(b,v[b],d[b]) for b in B if v[b]!=d[b]]; print('iguales al volver',len(B)-len(m),'de',len(B),m[:4])
