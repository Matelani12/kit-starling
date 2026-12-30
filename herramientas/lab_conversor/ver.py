exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
cmd('gamemode creative'); cmd('fill 0 149 60 40 149 90 minecraft:smooth_stone'); cmd('fill 0 150 60 40 156 90 air'); cmd('clear @s')
def pon(x,y,z,b): cmd(f'setblock {x} {y} {z} {b}')
# fila A: macaw nuevos
for i,b in enumerate(('acorn_metal_fence','gothic_metal_fence','bastion_metal_fence')):
    for k in range(3): pon(2+i*5+k,150,72,f'mcwfences:{b}')
for i,b in enumerate(('oak_curved_gate','mesh_metal_fence_gate')):
    for part,y in (('bottom',150),('top',151)):
        pon(18+i*4,y,72,f'mcwfences:{b}[facing=south,hinge=left,fencepart={part}]'); pon(19+i*4,y,72,f'mcwfences:{b}[facing=south,hinge=right,fencepart={part}]')
# fila B: beautify
q=['oak_blinds[open=true]','oak_blinds[open=false]','oak_trellis[flowers=0]','oak_trellis[flowers=1]','oak_trellis[flowers=4]','oak_picture_frame[frame_motive=3]','bookstack[bookstack_model=2]','lamp_candelabra[on=true]','lamp_candelabra[on=false]','lamp_jar','lamp_bamboo[on=true]','lamp_light_bulb[on=true]','hanging_pot[potflower=3]','multi_flower_pot[pots=4]','botanist_workbench','rope']
for i,b in enumerate(q): pon(2+i*2,150,66,'beautify:'+b)
cmd('tp @s 10 153 61 0 28'); time.sleep(6); do('screenshot /home/user/lab/v1.png')
cmd('tp @s 25 153 61 0 28'); time.sleep(4); do('screenshot /home/user/lab/v2.png')
cmd('tp @s 9 152 68.5 0 22'); time.sleep(3); do('screenshot /home/user/lab/v3.png')
cmd('tp @s 21 152 68.5 0 15'); time.sleep(3); do('screenshot /home/user/lab/v4.png')
print([c for c in do('help')['commands'] if c.startswith(('use','interact','place','click','look-at'))])
