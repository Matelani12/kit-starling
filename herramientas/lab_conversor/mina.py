exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
import glob,os,json
R=sys.argv[2]; NS=sys.argv[3]
cmd('gamemode creative'); cmd('difficulty peaceful'); cmd('tp @s 30.5 152 26.5 0 20'); time.sleep(3); cmd('fill 0 149 0 60 149 60 minecraft:stone'); cmd('fill 0 150 0 60 158 60 air'); cmd('gamerule do_tile_drops true')
B=sorted(os.path.basename(p)[:-5] for p in glob.glob(f'{R}/data/{NS}/sunrise/block/*.json')); mal=[]
for i,b in enumerate(B):
    x,z=2+2*(i%25),30+2*(i//25); cmd(f'setblock {x} 150 {z} {NS}:{b}')
time.sleep(.5)
for i,b in enumerate(B):
    x,z=2+2*(i%25),30+2*(i//25)
    if f'{NS}:{b}' not in str(do(f'block {x} 150 {z}').get('state')): mal.append(b)
print('bloques',len(B),'mal',mal)
# botín: cada mineral con pico de hierro y con pico de madera
def cae(b,pico):
    m=c(f'loot spawn 10 160 10 mine 10 150 20 {pico}'); return m[:90]
for b in [x for x in B if x.endswith('_ore') and 'deepslate' not in x][:3]:
    cmd(f'setblock 10 150 20 {NS}:{b}'); print(b,'| diamante:',cae(b,'minecraft:diamond_pickaxe'),'| madera:',cae(b,'minecraft:wooden_pickaxe'))
I=sorted(os.path.basename(p)[:-5] for p in glob.glob(f'{R}/data/{NS}/sunrise/item/*.json')); ok=0; no=[]
for i in I:
    r=c(f'item replace entity @s weapon.mainhand with {NS}:{i}')
    if 'Replaced' in r and f'{NS}.{i}' not in r: ok+=1
    else: no.append((i,r[:70]))
print('objetos',ok,'de',len(I),no[:5])
a=[i for i in I if i.startswith('ruby_') and re.search('helmet|chestplate|leggings|boots',i)]
for s,i in zip(('legs','chest','feet','head'),sorted(a,key=lambda x:['leg','che','boo','hel'].index(x.split('_')[1][:3]))): print(c(f'item replace entity @s armor.{s} with {NS}:{i}'),end=' ')
print(c('attribute @s minecraft:armor get')); cmd('gamemode survival'); cmd('kill @e[type=item]')
