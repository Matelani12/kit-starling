# abren.py CARRY door|trapdoor : pone cada puerta o trampilla del mod, la toca y mira si se abre y se cierra
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
import glob,os
q2=sys.argv[2]; B=sorted((p.split('/data/')[1].split('/')[0]+':'+os.path.basename(p)[:-5]) for p in glob.glob(sys.argv[1]+'/data/*/sunrise/block/**/*.json',recursive=True))
sala(); cmd('gamemode creative'); B=[b for b in B if b.endswith(q2)]; ok,mal=0,[]
for b in B[::max(1,len(B)//32)]:
    cmd('setblock 28 151 41 air'); cmd('setblock 28 150 41 air'); cmd(f'setblock 28 150 41 {b}[half={"lower" if q2=="door" else "bottom"}]')
    if q2=='door': cmd(f'setblock 28 151 41 {b}[half=upper]')
    def esta(v):   # el servidor manda; se espera un poco
        for _ in range(12):
            if es('28 150 41',f'{b}[open={v}]'): return True
            time.sleep(.1)
    time.sleep(.4); v=[bool(esta('false'))]; do('interact 28 150 41'); v.append(bool(esta('true'))); time.sleep(.4); do('interact 28 150 41'); v.append(bool(esta('false')))
    if all(v): ok+=1
    else: mal.append((b,v))
print(q2,'bien',ok,'de',ok+len(mal),mal[:12])
