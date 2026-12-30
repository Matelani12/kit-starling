exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state')).split('[')[-1]
cmd('gamemode creative')
for i,g in enumerate(('cherry','dark_oak','oak')):
    x=5+i*4; cmd(f'fill {x} 150 25 {x} 151 25 air'); cmd(f'tp @s {x+.5} 150 22.5 0 30'); time.sleep(.6)
    for y in (150,151): cmd(f'setblock {x} {y} 25 mcwfences:{g}_curved_gate[facing=south]')
    time.sleep(.6); print(g,st(x,150,25),st(x,151,25))
    for n in range(4):
        r=do(f'interact {x} 150 25'); time.sleep(.6); print('  toque',n+1,r.get('ok'),st(x,150,25),st(x,151,25))
