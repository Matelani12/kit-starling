exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
cmd('gamemode spectator'); cmd('execute in minecraft:overworld run tp @s 5000 130 0'); time.sleep(5); cmd('fill 4980 100 -20 5019 119 19 minecraft:stone'); cmd('fill 4980 80 -20 5019 99 19 minecraft:deepslate')
for i in open('/home/user/lab/ids_mas.txt').read().split():
    if 'deepslate' in i: continue
    n=i.split(':')[1].removesuffix('_ore'); r=''
    for ff in (f'{n}',f'ore_{n}',f'{n}_small',f'ore_{n}_small',f'ore_{n}_medium',f'ore_{n}_large'):
        for y in (110,90):
            for k in range(5): r=c(f'place feature moreores:{ff} {4985+7*k} {y} 0') or r
    z=[]
    for q_ in (i,i.replace(':',':deepslate_')):
        m=c(f'fill 4970 78 -30 5029 125 29 minecraft:stone replace {q_}'); x=re.search(r'filled (\d+)',m); z.append(int(x[1]) if x else 0)
    print(n,z,end=' ; ')
