exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
print(do('click-slot 200 shift')); time.sleep(2); print('inv',do('inventory')['counts']); do('close')
cmd('clear @s')
for b in ['acacia_picket_fence','modern_andesite_wall','oak_hedge','oak_highley_gate','iron_cheval_de_frise','andesite_railing_gate']:
    cmd('kill @e[type=item]'); cmd('clear @s')
    cmd(f'setblock 11 150 70 mcwfences:{b}'); time.sleep(3)
    t=time.time(); r=do('break 11 150 70 --timeout 40'); t=time.time()-t; time.sleep(3)
    print(b,round(t,1),'s', json.dumps(r)[:150], '| inv',do('inventory')['counts'],'| ents',json.dumps(do('entities 6'))[:200])
