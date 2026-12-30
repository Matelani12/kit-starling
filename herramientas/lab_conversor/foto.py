exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import sys
cmd('gamemode spectator'); cmd('tp @s 24 165 4 180 35'); time.sleep(12)
out={}
for box in ('0 150 -48 47 150 -1','0 150 16 53 150 32','-2 150 44 45 150 72'):
    r=do('blocks '+box)
    for e in r['blocks']:
        if e[3].startswith('mcwfences'): out[f'{e[0]},{e[1]},{e[2]}']=e[3]
    print(box, 'truncated' if r.get('truncated') else '', r.get('loaded',''))
json.dump(out,open(sys.argv[1],'w')); print(len(out),'mod blocks,',len({v.split('[')[0] for v in out.values()}),'kinds')
do('screenshot '+sys.argv[1]+'.png')
