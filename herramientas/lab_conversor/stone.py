exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import glob,os,collections
N=sorted(os.path.basename(p)[:-5] for p in glob.glob('/tmp/claude-0/s/232115658983/scratchpad/t/f_stone/carry/data/stoneworks/sunrise/block/*.json')); ns='stoneworks:'
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state')); pos={n:((i%32)*2,150,(i//32)*2) for i,n in enumerate(N)}; q=sys.argv[1]; J='/home/user/lab/desstone.json'
if q=='poner':
    cmd('gamemode creative'); cmd('tp @s 32 158 32 0 60'); time.sleep(3); cmd('fill 0 149 0 63 149 63 minecraft:smooth_stone')
    for z in (0,32): cmd(f'fill 0 150 {z} 63 156 {z+31} air')
    for n,(x,y,z) in pos.items(): cmd(f'setblock {x} {y} {z} {ns}{n}')
    time.sleep(1); g={n:st(*p) for n,p in pos.items()}; mal=[n for n in N if not g[n].startswith(ns+n)]; print('puestos',len(N)-len(mal),'de',len(N),mal[:5]); json.dump(g,open(J,'w'))
if q=='nombres':
    r=[re.search(r'\[(.*?)\]',' '.join(cmd(f'give @s {ns}{b}').get('chat') or ['[?]']))[1] for b in N]; mal=[a for a in r if '.' in a or a=='?']; print('nombres',len(r)-len(mal),'de',len(r),mal[:4],r[::120]); cmd('clear @s')
if q=='botin':
    ids=lambda:[(re.search(r'(stone\w+):(\w+)',c.split('data:')[1])[2],re.search(r'count: (\d+)',c)[1]) for c in cmd('execute as @e[type=item] run data get entity @s Item').get('chat') or [] if 'stoneworks:' in c]
    cmd('fill 44 156 58 48 156 63 minecraft:smooth_stone'); 
    for b in ('andesite_bricks','andesite_brick_slab[type=double]','basalt_brick_wall','end_stone_pillar','chiseled_purpur','cobbled_quartz_stairs'):
        cmd('gamemode creative'); cmd('fill 44 157 58 48 159 63 air'); cmd('tp @s 46.5 157 59.2 0 45'); cmd('gamemode survival'); cmd('item replace entity @s weapon.mainhand with minecraft:diamond_pickaxe'); cmd(f'setblock 46 157 61 {ns}{b}'); cmd('kill @e[type=item]'); time.sleep(.4); do('break 46 157 61 --timeout 8'); time.sleep(.25); print(b,ids())
    cmd('gamemode creative'); cmd('fill 44 156 58 48 159 63 air'); cmd('clear @s')
if q=='receta': print(cmd('recipe give @s *').get('chat'))
if q=='tras':
    cmd('tp @s 32 158 32 0 60'); time.sleep(3); v=json.load(open(J)); d=[(n,st(*pos[n])) for n in v]; d=[(n,s) for n,s in d if s!=v[n]]; print('tras reiniciar',len(v)-len(d),'de',len(v),d[:3])
if q=='foto':
    cmd('fill 0 149 0 63 149 63 minecraft:grass_block'); [cmd(f'fill 0 150 {z} 63 156 {z+31} air') for z in (0,32)]
    F=('andesite','basalt','calcite','dripstone','end_stone','granite','obsidian','prismarine','purpur','sulfur','cinnabar','red_nether_brick')
    for i,fa in enumerate(F):
        x=10+i*2
        for y,b in enumerate((f'{fa}_bricks',f'{fa}_tiles',f'chiseled_{fa}',f'{fa}_shingles',f'{fa}_pavers')):
            b=b.replace('brick_bricks','brick_tiles'); cmd(f'fill {x} {150+y} 52 {x+1} {150+y} 52 {ns}{b}')
        cmd(f'fill {x} 150 50 {x+1} 150 50 {ns}{fa}_paver_stairs[facing=south]'); cmd(f'fill {x} 150 48 {x+1} 150 48 {ns}{fa}_paver_wall')
    cmd('gamerule send_command_feedback false'); cmd('clear @s'); do('tp 22 154 43') ; cmd('tp @s 22 155 44 0 24'); do('look 0 24'); time.sleep(13); print(do('screenshot /home/user/lab/s1.png').get('ok'))
