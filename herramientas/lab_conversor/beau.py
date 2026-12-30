exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
ns='beautify:'; q=sys.argv[1]; P0=(30,150,30)
st=lambda p=P0:str(do('block %d %d %d'%tuple(p)).get('state')); P=lambda k,p=P0:(m:=re.search(k+r'=(\w+)',st(p))) and m[1]
def usa(p=P0,shift=False): r=do('interact %d %d %d'%tuple(p)+(' --sneak' if shift else '')); time.sleep(.25); return r
def mano(i=None): cmd('item replace entity @s weapon.mainhand with '+(i or 'air')); time.sleep(.1)
def tengo(): h=do('state').get('held') or {}; return (str(h.get('item')).split(':')[-1], h.get('count'))
luz=lambda:[x for x in range(16) if 'passed' in ' '.join(cmd(f'execute if predicate {{condition:"minecraft:location_check",offsetY:1,predicate:{{light:{{light:{x}}}}}}} positioned 30 150 30 run say passed').get('chat') or [])]
def pon(b,p=P0): cmd('setblock %d %d %d air'%p); cmd('setblock %d %d %d '%p+ns+b); time.sleep(.2)
if q=='prep':
    cmd('difficulty peaceful'); do('click-button Respawn'); time.sleep(1); cmd('gamemode survival'); cmd('tp @s 30.5 150 28.3 0 20'); time.sleep(3); cmd('fill 20 149 20 40 149 40 minecraft:smooth_stone'); cmd('fill 20 150 20 40 156 40 air'); cmd('tp @s 30.5 150 28.3 0 20'); cmd('time set noon'); cmd('effect give @s minecraft:regeneration infinite 5 true')
if q=='lamp':
    for b in ('lamp_light_bulb','lamp_bamboo'):
        mano(); pon(b); a=[P('on')]; usa(); a.append(P('on')); usa(); a.append(P('on')); usa(); a.append(P('on')); cmd('setblock 31 150 30 minecraft:redstone_block'); time.sleep(.3); a.append('red '+P('on')); cmd('setblock 31 150 30 air'); time.sleep(.3); a.append('sin '+P('on')); print(b,a)
    for b in ('lamp_candelabra','lamp_candelabra_red'):
        mano(); pon(b); a=[P('on')]; usa(); a.append(P('on')); mano('minecraft:flint_and_steel'); usa(); a.append(P('on')); w=str(cmd('execute if items entity @s weapon.mainhand minecraft:flint_and_steel[damage=1]')); a.append('gasto' if "'success': True" in w else 'sin gasto'); mano(); usa(); a.append(P('on')); print(b,a)
    pon('lamp_jar'); a=[P('fill_level')]; mano('minecraft:glowstone_dust 5')
    for _ in range(4): usa(); a.append((P('fill_level'),tengo()[1]))
    mano(); usa(); a.append((P('fill_level'),tengo())); print('lamp_jar',a)
if q=='dibujo':
    for b,k,n in (('oak_picture_frame','frame_motive',13),('bookstack','bookstack_model',7)):
        mano(); pon(b); usa(); a=[P(k)]
        for _ in range(n): usa(shift=True); a.append(P(k))
        print(b,'de pie, luego agachado:',a)
if q=='flores':
    for b,k in (('oak_trellis','flowers'),('hanging_pot','potflower')):
        pon(b); a=[]; mano('minecraft:stone 3'); usa(); a.append(('piedra',P(k),tengo())); mano('minecraft:peony 3'); usa(); a.append(('flor',P(k),tengo())); usa(); a.append(('otra vez',P(k),tengo())); usa(); mano(); usa(); a.append(('vacia',P(k),tengo())); print(b,a)
    cmd('setblock 30 152 30 beautify:hanging_pot'); p=(30,152,30); a=[]
    mano('minecraft:vine 2'); usa(p); mano('minecraft:bone_meal 2'); usa(p); a.append((P('grown',p),tengo())); cmd('kill @e[type=item]'); mano('minecraft:shears'); usa(p); a.append((P('grown',p),cmd('execute as @e[type=item] run data get entity @s Item').get('chat'))); mano('minecraft:bone_meal'); usa(p); mano(); usa(p); a.append((P('potflower',p),P('grown',p),tengo())); print('crece',a)
