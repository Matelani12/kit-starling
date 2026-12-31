# botin.py CARRY [TIRADAS] : saca muchas veces cada tabla del juego a la que el mod añade cosas (loot_modifiers) y cuenta lo que
# sale, al lado de lo que tocaría por las probabilidades del archivo. Con pocos aciertos esperados la diferencia es normal.
CARRY,N=__import__('sys').argv[1],int((__import__('sys').argv+['300'])[2]) if len(__import__('sys').argv)>2 else 300
import sys; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
import glob
sala(); cmd('gamemode creative'); med=lambda v: v if isinstance(v,(int,float)) else (v['min']+v['max'])/2
for _ in range(100): cmd('summon marker 28.5 150 38.5')
print('marcas',c('execute if entity @e[type=marker]')[-12:])
for ar in sorted(glob.glob(CARRY+'/data/*/loot_modifiers/**/*.json',recursive=True)):
    m=json.load(open(ar)); i=m['condition']['loot_table_id']; ns,t=m['table'].split(':'); toca={}
    for p in json.load(open(f'{CARRY}/data/{ns}/loot_table/{t}.json'))['pools']:
        pr=p.get('condition',{}).get('chance',1); W=sum(e.get('weight',1) for e in p['entries'])
        for e in p['entries']:
            if e['type']!='minecraft:item': continue
            mo=p.get('modifier') or e.get('modifier') or {'count':1}; mo=mo[0] if isinstance(mo,list) else mo
            toca[e['name']]=toca.get(e['name'],0)+med(p['rolls'])*pr*e.get('weight',1)/W*med(mo.get('count',1))
    sale=dict.fromkeys(toca,0); n=100 if i.startswith('minecraft:entities') else 4; tot=N*(8 if n==100 else 1)
    for _ in range(tot//n):
        cmd('clear @s'); cmd(f'execute as @e[type=marker,limit={n}] run loot give @p loot {i}')
        for x in toca:
            r=re.search(r'Found (\d+)',c(f'clear @s {x} 0')); sale[x]+=int(r[1]) if r else 0
    print(i,tot,'tiradas:',{x.split(':')[1]:(sale[x],round(toca[x]*tot,1)) for x in toca})
