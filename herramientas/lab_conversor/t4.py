exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
est=lambda: str(do('block 10 151 81').get('state'))
cmd('gamemode creative'); cmd('clear @s'); cmd('fill 0 150 76 30 156 90 air'); cmd('tp @s 10.5 150 79.5 0 10'); time.sleep(1)
for b in ('oak_blinds','iron_blinds'):
    cmd(f'setblock 10 151 81 beautify:{b}[facing=south]'); time.sleep(.7)
    for k in range(3):
        a=est(); hit=None
        for z in (81.06,81.94):
            for y in (151.93,151.5):
                do(f'look-at 10.5 {y} {z}'); time.sleep(.25); l=do('state')['looking_at']
                if 'blinds' in str(l.get('block')): hit=(y,z); break
            if hit: break
        do('mouse right click'); time.sleep(.6); print(b,'apunta',hit,'cambia',a!=est(),est()[8:75])
cmd('setblock 10 151 81 beautify:oak_blinds[open=true,facing=south]'); cmd('setblock 12 151 81 beautify:oak_blinds[open=false,facing=south]'); do('look 0 10'); time.sleep(1); do('screenshot /home/user/lab/w4.png')
