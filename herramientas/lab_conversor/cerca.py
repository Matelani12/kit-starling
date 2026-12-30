exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
def st(x,y,z): return do(f'block {x} {y} {z}').get('state')
cmd('tp @s 7 154 68'); time.sleep(3)
cmd('fill -2 149 44 34 149 76 minecraft:grass_block')
def row(x,z,b,n=4):
    for i in range(n): cmd(f'setblock {x+i} 150 {z} {b}')
hedges=['oak','spruce','birch','jungle','cherry','dark_oak','mangrove','azalea','flowering_azalea','pale_oak']
have=open('/home/user/lab/blocks.txt').read().split()
hedges=[h+'_hedge' for h in hedges if h+'_hedge' in have]
for i,h in enumerate(hedges): row((i%5)*4, 50+(i//5)*3, 'mcwfences:'+h, 3)
# gates between fences
for j,(fb,g) in enumerate([('mcwfences:acacia_picket_fence','mcwfences:acacia_pyramid_gate'),('mcwfences:oak_stockade_fence','mcwfences:oak_highley_gate'),('mcwfences:railing_andesite_wall','mcwfences:andesite_railing_gate')]):
    x=j*7+22; row(x,50,fb,2); cmd(f'setblock {x+2} 150 50 {g}'); row(x+3,50,fb,2)
# connections to vanilla / solid blocks
for j,(a,b) in enumerate([('mcwfences:oak_picket_fence','minecraft:oak_fence'),('mcwfences:oak_picket_fence','minecraft:stone'),('mcwfences:modern_andesite_wall','minecraft:cobblestone_wall'),('mcwfences:modern_andesite_wall','minecraft:stone'),('mcwfences:modern_andesite_wall','minecraft:oak_fence'),('mcwfences:oak_picket_fence','mcwfences:andesite_pillar_wall')]):
    x=j*4; cmd(f'setblock {x} 150 60 {a}'); cmd(f'setblock {x+1} 150 60 {b}')
time.sleep(5)
for j in range(6): print(st(j*4,150,60),'|',st(j*4+1,150,60))
def shot(n,x,y,z,yaw=180,pitch=35):
    cmd(f'tp @s {x} {y} {z} {yaw} {pitch}'); time.sleep(6); do(f'screenshot /home/user/lab/{n}.png')
shot('setos',9.5,154,59)
shot('puertas_cerradas',31.5,153,56)
for j in range(3): print(cmd(f'setblock {j*7+24} 150 50 '+['mcwfences:acacia_pyramid_gate','mcwfences:oak_highley_gate','mcwfences:andesite_railing_gate'][j]+'[open=true]').get('chat'), st(j*7+24,150,50))
time.sleep(5); shot('puertas_abiertas',31.5,153,56)
shot('uniones',11,154,67)
