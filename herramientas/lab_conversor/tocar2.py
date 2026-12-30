exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
est=lambda x,y,z: str(do(f'block {x} {y} {z}').get('state'))
cmd('tp @s 10.5 150 78.5 0 30'); time.sleep(2); cmd('fill 0 150 76 30 156 90 air')
for i,b in enumerate(('mcwfences:oak_curved_gate','beautify:oak_blinds','beautify:lamp_candelabra','beautify:oak_trellis','beautify:oak_picture_frame','mcwfences:acorn_metal_fence')):
    x=8+i; cmd(f'item replace entity @s weapon.mainhand with {b}'); time.sleep(.3)
    r=do(f'interact {x} 149 81 up'); time.sleep(.6); a=est(x,150,81); print('puesto',a, str(r)[:150] if 'mcw' not in a and 'beau' not in a else '')
    if i<3:
        cmd('clear @s'); r=do(f'interact {x} 150 81'); time.sleep(.6); c=est(x,150,81); print('   tocado: cambia',a!=c,c,str(r)[:120] if a==c else '')
cmd('clear @s'); time.sleep(1); do('screenshot /home/user/lab/w1.png')
