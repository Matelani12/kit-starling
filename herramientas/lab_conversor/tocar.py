exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
est=lambda x,y,z: (lambda r: r.get('block','')+str(r.get('state') or ''))(do(f'block {x} {y} {z}'))
cmd('gamemode creative'); cmd('tp @s 10 150 78 0 20'); time.sleep(4); cmd('fill 0 150 76 30 156 90 air')
print('persistencia', est(2,150,72)[:90],'|',est(24,150,66)[:60])
def poner(b,x,z):
    r=do(f'place {x} 150 {z} --item {b}'); time.sleep(.7); return est(x,150,z) or r
for i,b in enumerate(('mcwfences:oak_curved_gate','beautify:oak_blinds','beautify:oak_trellis','beautify:oak_picture_frame','beautify:lamp_candelabra','mcwfences:acorn_metal_fence','beautify:lamp_bamboo')):
    x=7+i; print('puesto',str(poner(b,x,81))[:200])
for x in (7,8,11,13):
    a=est(x,150,81); r=do(f'interact {x} 150 81'); time.sleep(.8); print('tocar',x,a[:60],'cambia=',a!=est(x,150,81), str(r)[:90] if 'error' in r else '', est(x,150,81)[-110:])
do('screenshot /home/user/lab/w1.png')
cmd('time set midnight'); cmd('fill 0 150 76 30 156 90 air')
cmd('setblock 8 150 84 beautify:lamp_candelabra[on=true]'); cmd('setblock 20 150 84 beautify:lamp_candelabra[on=false]'); time.sleep(3)
print('luz',str(do('light 9 150 84'))[:160],'|',str(do('light 21 150 84'))[:160]); do('screenshot /home/user/lab/w2.png')
cmd('time set noon'); cmd('tp @s 29 153 62 0 35'); time.sleep(4); do('screenshot /home/user/lab/w3.png')
