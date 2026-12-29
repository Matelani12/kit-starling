#!/usr/bin/env python3
# w.py hacer|leer PARTIDA salida : coloca el contenido (hacer) y guarda lo que devuelve /data de todo.
import sys,time,re; sys.path.insert(0,'/home/user/kit-starling/herramientas/auto'); sys.dont_write_bytecode=True
from g import G
modo,P,out=sys.argv[1:4]; g=G(P)
def c(x):
    r=g('command '+x); return ' '.join(r.get('chat',[])) or str(r)
CHEST=['prueba_veta:tin_ingot','prueba_veta:tin_nugget','prueba_veta:tin_block','prueba_veta:raw_tin','prueba_veta:tin_ore','prueba_veta:tin_plate','prueba_veta:sauco_planks',
 'prueba_taller:junta','prueba_taller:clavo','prueba_taller:remache','prueba_taller:malla','prueba_taller:marco','prueba_taller:tabla','prueba_taller:mesa',
 'puente_prueba_b:lingote_lunarium','tconstruct:ingot_cast','tconstruct:molten_tin_bucket','tconstruct:molten_iron_bucket','tconstruct:cobalt_ingot','tconstruct:manyullyn_ingot',
 'thaumcraft:thaumium_ingot','thaumcraft:void_ingot','thaumcraft:salis_mundus','thaumcraft:thaumonomicon','thaumcraft:phial','thaumcraft:thaumium_pickaxe','minecraft:lava_bucket']
B={'chest':(0,200,0),'tank':(2,200,0),'melter':(4,200,0),'fuel':(4,199,0),'table':(6,200,0),'basin':(8,200,0),'crucible':(10,200,0),'jar':(12,200,0),'bench':(14,200,0),'ingot_tank':(16,200,0),'thchest':(18,200,0)}
def pos(k): return '%d %d %d'%B[k]
if modo=='hacer':
    c('tp @s 8 202 -6'); time.sleep(3); c('fill -1 198 -1 20 198 1 stone'); c('gamerule doMobSpawning false')
    for k,b in [('chest','minecraft:chest'),('fuel','tconstruct:seared_fuel_tank'),('tank','tconstruct:seared_fuel_tank'),('melter','tconstruct:seared_melter'),('table','tconstruct:seared_table'),('basin','tconstruct:seared_basin'),
                ('crucible','thaumcraft:crucible'),('jar','thaumcraft:jar'),('bench','thaumcraft:arcane_workbench'),('ingot_tank','tconstruct:seared_ingot_tank')]:
        print(k,c(f'setblock {pos(k)} {b}')[:80])
    for i,it in enumerate(CHEST):
        r=c(f'item replace block {pos("chest")} container.{i} with {it} {1 if re.search("bucket|pickaxe|nomicon",it) else 7}')
        if 'Replaced' not in r: print('NO',it,r[:100])
    print(c(f'data merge block {pos("tank")} {{tank:[{{id:"tconstruct:molten_tin",amount:1234}}]}}'))
    print(c(f'data merge block {pos("ingot_tank")} {{tank:[{{id:"tconstruct:molten_iron",amount:810}}]}}'))
    print(c(f'data merge block {pos("fuel")} {{tank:[{{id:"minecraft:lava",amount:4000}}]}}'))
    print(c(f'data merge block {pos("melter")} {{tank:[{{id:"tconstruct:molten_tin",amount:270}}]}}'))
    print(c(f'item replace block {pos("table")} container.0 with tconstruct:ingot_cast'))
    print(c(f'item replace block {pos("basin")} container.1 with prueba_veta:tin_block'))
    for i,it in enumerate(['prueba_veta:tin_ingot 33','prueba_taller:junta 5','puente_prueba_b:lingote_lunarium 9','thaumcraft:void_ingot 3','tconstruct:molten_tin_bucket','tconstruct:ingot_cast 2','thaumcraft:thaumium_pickaxe']):
        print(c(f'item replace entity @s hotbar.{i} with {it}')[:80])
    time.sleep(5)
with open(out,'w') as f:
    c('tp @s 8 202 -6'); time.sleep(3)
    for k in B:
        if k=='thchest': continue
        f.write(k+': '+c(f'execute if block {pos(k)} '+{'chest':'minecraft:chest','fuel':'tconstruct:seared_fuel_tank','tank':'tconstruct:seared_fuel_tank','melter':'tconstruct:seared_melter','table':'tconstruct:seared_table','basin':'tconstruct:seared_basin','crucible':'thaumcraft:crucible','jar':'thaumcraft:jar','bench':'thaumcraft:arcane_workbench','ingot_tank':'tconstruct:seared_ingot_tank'}[k])+'\n')
        f.write(k+' data: '+c(f'data get block {pos(k)}')+'\n')
    f.write('inv: '+c('data get entity @s Inventory')+'\n')
