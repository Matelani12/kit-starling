exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
cmd('gamemode spectator'); cmd('tp @s 10.5 152 68.5'); time.sleep(5); cmd('time set day')
cmd('fill 4 149 62 18 149 76 minecraft:smooth_stone'); cmd('tp @s 10.5 150 68.5'); time.sleep(1); cmd('gamemode survival'); time.sleep(1)
assert do('state')['player']['block_pos'][1]==150
T=[('stone_brick_railing_gate','iron_pickaxe'),('modern_andesite_wall','iron_pickaxe'),('iron_cheval_de_frise','iron_pickaxe'),('oak_picket_fence','iron_axe'),('oak_hedge','iron_hoe'),('minecraft:andesite','iron_pickaxe')]
for b,tool in T:
    full=b if ':' in b else 'mcwfences:'+b; o=[]
    for h in (None,tool):
        cmd('clear @s'); cmd('kill @e[type=item]')
        if h: cmd('item replace entity @s weapon.mainhand with minecraft:'+h)
        cmd('setblock 11 150 70 '+full); time.sleep(1)
        t=time.time(); r=do('break 11 150 70 --timeout 40'); t=time.time()-t
        o.append(f"{h or 'mano'} {t:.1f}s {json.dumps(r)[:230]}")
        cmd('setblock 11 150 70 air'); time.sleep(.5)
    print(b,*o,sep='\n   ',flush=True)
