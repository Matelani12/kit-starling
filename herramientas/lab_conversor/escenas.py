exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
scenes={'A':['acacia_picket_fence','oak_stockade_fence','spruce_horse_fence','birch_wired_fence'],
'B':['oak_hedge','acacia_pyramid_gate','oak_highley_gate','andesite_railing_gate'],
'C':['railing_andesite_wall','modern_andesite_wall','andesite_grass_topped_wall','andesite_pillar_wall'],
'D':[b for b in open('/home/user/lab/blocks.txt').read().split() if 'cheval' in b or b=='bamboo_fence' ]+['brick_grass_topped_wall']}
cmd('tp @s 24 170 40'); time.sleep(3)
for n,(k,rows) in enumerate(scenes.items()):
    x0=n*14
    cmd(f'fill {x0} 149 16 {x0+11} 149 40 minecraft:smooth_stone')
    for j,b in enumerate(rows):
        z=20+j*4
        for x in range(x0+3,x0+8): cmd(f'setblock {x} 150 {z} mcwfences:{b}')
        if 'gate' not in b:
            for dz in (1,2): cmd(f'setblock {x0+7} 150 {z-dz} mcwfences:{b}')
    print(k,rows)
time.sleep(5)
for n,(k,rows) in enumerate(scenes.items()):
    x0=n*14
    cmd(f'tp @s {x0+5} 155 39 180 33'); time.sleep(8)
    do(f'screenshot /home/user/lab/{k}.png')
    for j,b in enumerate(rows): print(b, do(f'block {x0+5} 150 {20+j*4}').get('state'))
