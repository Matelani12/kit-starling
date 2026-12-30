exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
st=lambda y,x:str(do(f'block {x} {y} 30').get('state')).split(':')[-1]
cmd('gamemode creative'); cmd('fill 18 150 24 30 156 34 air')
for x,b in ((20,'mcwfences:cathedral_metal_fence'),(24,'minecraft:oak_fence'),(28,'mcwfences:acorn_metal_fence')):
    cmd(f'item replace entity @s weapon.mainhand with {b} 9')
    for y in (149,150,151):
        cmd(f'fill {x-1} {y+1} 26 {x+1} {y+1} 27 minecraft:smooth_stone'); cmd(f'tp @s {x+.5} {y+2} 27.8 0 40'); time.sleep(.6)
        do(f'look-at {x+.5} {y+1} 30.5'); time.sleep(.3); l=(do('state').get('looking_at') or {}).get('block'); do('mouse right click'); time.sleep(.6)
        print(b[-20:],y,l and (l['pos'],l['face']),st(y+1,x))
    print('  =>',[st(150+k,x) for k in range(3)])
