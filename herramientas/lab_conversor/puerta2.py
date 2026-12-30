exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
B='mcwfences:oak_curved_gate'; Y=150
def st(x,y,z): return str(do(f'block {x} {y} {z}').get('state'))
def prop(s,k):
    m=re.search(k+r"\W+(\w+)",s); return m and m[1]
def ver(t,ps):
    r={p:st(*p) for p in ps}; print(t); [print('  ',p,*(f'{k}={prop(s,k)}' for k in ('facing','fencepart','hinge','open')),'' if 'curved' in s else s[:60]) for p,s in r.items()]; return r
def tocar(x,y,z):
    do(f'look-at {x} {y} {z}'); time.sleep(.3); l=do('state').get('looking_at'); do('mouse right click'); time.sleep(.6); return l
def tocar_(p):
    b=(tocar(*p) or {}).get('block'); print('   toca', b and (b['pos'],b['block'][-18:],b['face']))
def buscar(x,y,z):
    for i in range(1,10):
        for h in (.3,.7,.95):
          for d in (.05,.2,.5):
            do(f'look-at {x+i/10} {y+h} {z+d}'); time.sleep(.06)
            b=(do('state').get('looking_at') or {}).get('block')
            if b and b['pos']==[x,y,z]: do('mouse right click'); time.sleep(.6); print('   toca',b['pos'],b['face']); return
    print('   NO LA ENCUENTRA')
cmd('gamemode spectator'); cmd('tp @s 10.5 155 10.5'); time.sleep(3)
cmd('fill 0 149 0 40 149 40 minecraft:smooth_stone'); cmd('fill 0 150 0 40 158 40 air'); cmd('gamemode creative'); cmd('fill 8 151 7 14 151 8 minecraft:smooth_stone')
cmd('tp @s 11.0 152 8.4 0 40'); time.sleep(1); cmd(f'item replace entity @s weapon.mainhand with {B} 16')
# 2x2 a mano, mirando al sur: izquierda y derecha tocando la mitad de fuera de cada bloque
tocar_((11.8,150,11.5)); tocar_((10.2,150,11.5))
P=[(11,150,11),(10,150,11),(11,151,11),(10,151,11)]
ver('abajo',P[:2])
tocar_((11.1,151,11.5)); tocar_((10.9,151,11.5)); ver('2x2',P)
do('look 0 35'); time.sleep(.5); do('screenshot /home/user/lab/p1.png')
cmd('clear @s'); tocar_((11.5,150.5,11.5)); ver('toque 1 (abrir)',P)
do('look 0 35'); time.sleep(.5); do('screenshot /home/user/lab/p2.png')
buscar(11,150,11); ver('toque 2 (cerrar)',P)
# romper la de arriba: la de abajo pasa a ser parte de arriba
cmd('setblock 11 151 11 air destroy'); time.sleep(.5); ver('sin la de arriba',P)
# otra que mira distinto no se mueve; redstone no la abre
cmd(f'setblock 12 150 11 {B}[facing=east]'); cmd(f'setblock 20 150 20 {B}'); cmd('setblock 21 150 20 minecraft:redstone_block'); time.sleep(.5)
buscar(10,150,11); ver('con vecina girada',[P[1],P[0],(12,150,11),(20,150,20)])
