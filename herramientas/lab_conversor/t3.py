exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
est=lambda x,y,z: str(do(f'block {x} {y} {z}').get('state'))
cmd('gamemode creative'); cmd('tp @s 10.5 150 79.5 0 10'); time.sleep(3); cmd('fill 0 150 76 30 156 90 air')
for b in ('oak_blinds','iron_blinds','lamp_light_bulb','lamp_candelabra'):
    cmd('setblock 10 151 81 air'); cmd('setblock 10 150 81 air'); cmd(f'item replace entity @s weapon.mainhand with beautify:{b}'); time.sleep(.3)
    do('interact 10 149 81 up'); time.sleep(.6); print('puesto',est(10,150,81))
    if 'blinds' in b:
        cmd('clear @s'); s=est(10,150,81).split('beautify:')[1]; cmd('setblock 10 150 81 air'); cmd(f'setblock 10 151 81 beautify:{s}'); time.sleep(.6)
        for k in range(2):
            a=est(10,151,81); r=do('interact 10 151 81'); time.sleep(.6); print('  tocada cambia',a!=est(10,151,81),str(r)[:110] if 'error' in r else '')
cmd('clear @s'); cmd('gamemode survival'); 
for b in ('mcwfences:oak_curved_gate','mcwfences:acorn_metal_fence','beautify:oak_trellis','beautify:lamp_candelabra'):
    cmd(f'setblock 10 150 81 {b}'); time.sleep(.8); r=do('break 10 150 81 --timeout 25'); print(b,r.get('ticks'),'suelta a mano',r.get('drops'),r.get('error','')); cmd('clear @s')
