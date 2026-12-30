exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
cmd('gamemode spectator'); cmd('gamerule max_block_modifications 9000000'); cmd('tp @s 5000 130 0'); time.sleep(5)
for ff,b in (('ore_sapphire_small','sapphire'),('ore_jade_small','jade'),('ore_topaz_small','topaz'),('ore_pyrope_small','pyrope'),('ore_kyawthuite','kyawthuite'),('ore_peridot_small','peridot'),('ore_eclipse_gem','eclipse_gem')):
    cmd('fill 4980 100 -20 5019 119 19 minecraft:stone'); ok=0; r=''
    for k in range(64):
        r=c(f'place feature moreores:{ff} {4984+4*(k%8)} 110 {-16+4*(k//8)}'); ok+='Placed' in r
    m=c(f'fill 4970 98 -30 5029 125 29 minecraft:stone replace moreores:{b}_ore'); print(ff,'aciertos',ok,'/64',m[-40:],'|',r[:60])
