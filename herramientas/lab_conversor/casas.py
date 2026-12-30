exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
cmd('gamemode spectator'); cmd('gamerule max_block_modifications 9000000'); B='beautify:botanist_workbench'; fin=time.time()+75
for i,t in enumerate(q.split(',')):
    x=3000+500*i+int(sys.argv[2]); cmd(f'tp @s {x} 130 400'); time.sleep(4)
    r=c(f'place structure minecraft:village_{t}'); time.sleep(1.2); tot={}
    for nom,b in (('camas','#minecraft:beds'),('bancos',B)):
        for dx in (-80,-32,16):
            for dz in (-80,-32,16):
                m=c(f'fill {x+dx} 45 {400+dz} {x+dx+47} 110 {400+dz+47} minecraft:gold_block replace {b}'); n=re.search(r'filled (\d+)',m); tot[nom]=tot.get(nom,0)+(int(n[1]) if n else 0)
    print(t,x,tot,r[:60])
    if time.time()>fin: break
