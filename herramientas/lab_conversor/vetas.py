exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
assert do('state').get('dimension'),'sin mundo'
import glob,os
dim,y0,y1,x0=sys.argv[2],int(sys.argv[3]),int(sys.argv[4]),int(sys.argv[5]); ids=[l for l in open(sys.argv[1]).read().split()]
cmd('gamemode spectator'); cmd('gamerule max_block_modifications 9000000'); cmd(f'execute in {dim} run tp @s {x0} 100 0'); time.sleep(12); print(do('state')['dimension'])
tot={}; T=time.time()
for i in ids:
    for a,b in ((-48,-1),(0,47)):
        for y in range(y0,y1,64):
            m=c(f'fill {x0+a} {y} -48 {x0+b} {min(y+63,y1)} 47 minecraft:glass replace {i}'); n=re.search(r'filled (\d+)',m); tot[i]=tot.get(i,0)+(int(n[1]) if n else 0)
    if time.time()-T>70: print('tiempo'); break
print(len(tot),'mirados;',sum(1 for v in tot.values() if v),'aparecen'); print({k.split(':')[1]:v for k,v in tot.items()})
