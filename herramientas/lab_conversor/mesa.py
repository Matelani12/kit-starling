# mesa.py : pone una mesa de encantamientos con libros alrededor y mira qué ofrece para una espada y para un pico
import sys; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
sala(); cmd('gamemode survival'); cmd('fill 26 150 40 30 151 44 bookshelf'); cmd('fill 27 150 40 29 151 43 air'); cmd('setblock 28 150 42 enchanting_table'); cmd('xp set @s 60 levels'); visto={}
for h in ('minecraft:diamond_sword','minecraft:diamond_pickaxe'):
    for i in range(9):
        cmd('clear @s'); item('hotbar.0',h); item('hotbar.1','minecraft:lapis_lazuli 64'); cmd('xp set @s 60 levels'); time.sleep(.2)
        do('use 28 150 42'); time.sleep(.4); do('click-slot 0 shift'); do('click-slot 1 shift'); time.sleep(.4)
        if i==0: foto('mesa')
        do('click-gui 100 57'); time.sleep(.4); do('close'); time.sleep(.3)
        for e in re.findall(r'"([a-z]+:[a-z_]+)": \d+[,}]',c('data get entity @s Inventory')): visto.setdefault(h,{}).setdefault(e,0); visto[h][e]+=1
print(visto)
