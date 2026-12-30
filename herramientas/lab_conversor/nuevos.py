exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import pathlib
S='/tmp/claude-0/s/232115658983/scratchpad/t/'
B=[f'{ns}:{p.stem}' for d,ns in (('macaw','mcwfences'),('beautify','beautify')) for p in sorted(pathlib.Path(f'{S}{d}/carry/data/{ns}/sunrise/block').glob('*.json'))]
cmd('gamemode spectator'); cmd('time set noon'); cmd('tp @s 24 165 20'); time.sleep(5); cmd('gamerule doDaylightCycle false')
cmd('fill 0 149 0 59 149 49 minecraft:smooth_stone')
pos={b:(1+(i%28)*2,1+(i//28)*3) for i,b in enumerate(B)}
for b,(x,z) in pos.items(): cmd(f'setblock {x} 150 {z} {b}')
time.sleep(3); bad=[b for b,(x,z) in pos.items() if do(f'block {x} 150 {z}').get('block')!=b]
print('COLOCADOS',len(B)-len(bad),'de',len(B),bad[:8])
raw=[]
for b in B:
    c=' '.join(cmd(f'give @s {b}').get('chat') or []); cmd('clear @s')
    if 'Gave 1' not in c or b.split(':')[0]+'.' in c: raw.append((b,c[:70]))
print('SIN NOMBRE',len(raw),raw[:4])
