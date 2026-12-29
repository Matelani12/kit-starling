import sys,time,re; sys.path.insert(0,'/home/user/lab/scripts/auto'); from g import G
g=G(sys.argv[1]); c=lambda x:' '.join(g('command '+x).get('chat',[]))
g('wait-for loaded --timeout 300')
B='ore_amber ore_cinnabar ore_quartz crystal_terra greatwood_log silverwood_log'.split()
def scan(dim,X,Z,ys):
    c(f'execute in {dim} run tp @s {X} 150 {Z}'); time.sleep(15); tot={}
    vis=0
    for b in ['thaumcraft:'+x for x in B]+['minecraft:coal_ore']:
        for x in range(X-64,X+64,32):
            for z in range(Z-64,Z+64,32):
                for y in ys:
                    r=c(f'execute in {dim} run fill {x} {y} {z} {x+31} {y+31} {z+31} minecraft:barrier replace {b}')
                    m=re.search(r'filled (\d+)',r)
                    if m: tot[b]=tot.get(b,0)+int(m.group(1))
                    elif 'No blocks' not in r: tot[r[:60]]=tot.get(r[:60],0)+1
    print(dim,X,Z,tot,flush=True)
F='twilightforest:twilight_forest'
scan(F,int(sys.argv[2]),int(sys.argv[3]),[-32,0,32])
g('quit')
