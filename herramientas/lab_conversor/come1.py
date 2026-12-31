exec(open('/home/user/lab/scripts/tartas.py').read().split("def plato(")[0])
for o,n in (('onion',2),('kelp_roll',12)):
    vacia(); cmd('gamemode survival'); cmd('clear @s'); ten(M+o); cmd('tp @s 28.5 150 43.5 180 -60'); a=hambre(); do('mouse right down'); time.sleep(4); do('mouse right up'); time.sleep(.5); print(o,'hambre',a,'->',hambre(),'debe sumar',n,c('data get entity @s foodSaturationLevel')[-30:],inv())
