import sys,time,json; sys.path.insert(0,'/tmp/claude-0/s/300192018221/scratchpad')
from h import G
g=G(sys.argv[1]); g.raw('wait-for loaded --timeout 200'); time.sleep(6)
pos=[(0,201,0),(0,201,3),(1,200,3),(1,200,6),(0,201,9),(1,200,9),(1,200,12),(7,201,12),(0,201,15),(10,200,0),(9,201,0),(11,201,0),(10,201,0),(15,201,0),(15,200,0),(21,200,-1),(21,200,1),(20,200,0),(0,200,24),(4,200,24),(8,200,24)]
extra=[(2,200,27),(5,201,27),(5,200,27),(8,200,27),(16,200,24),(16,200,26),(12,200,24)]
if sys.argv[2]=='prep':
    T='tconstruct:seared_fuel_tank'
    g.set((2,200,27),T); g.c('data merge block 2 200 27 {tank:[{id:"tconstruct:potion",amount:750,potion:"minecraft:swiftness"}]}')
    g.set((5,201,27),T); g.fill_tank((5,201,27),'molten_gold',40); g.set((5,200,27),'tconstruct:seared_table'); g.put((5,200,27),0,'tconstruct:ingot_cast'); g.set((6,201,27),'tconstruct:seared_faucet[facing=west]')
    g.set((6,201,27),'minecraft:air'); g.set((4,201,27),'minecraft:air')
    g.set((5,201,27),'tconstruct:seared_channel'); g.fill_tank((5,201,27),'molten_iron',40)
    g.fill_tank((5,200,27),'molten_gold',40)
    g.set((8,200,27),'tconstruct:scorched_ingot_tank'); g.fill_tank((8,200,27),'molten_copper',4320)
    for x in ['fill 15 199 23 17 201 25 tconstruct:seared_bricks','fill 16 200 24 16 202 24 minecraft:air']: g.c(x,.6)
    g.set((16,200,25),T); g.set((16,200,23),'tconstruct:smeltery_controller[facing=north]'); time.sleep(3)
    g.c('data merge block 16 200 23 {tank:[{id:"tconstruct:molten_iron",amount:777},{id:"tconstruct:molten_copper",amount:333}]}')
    g.set((12,200,24),'tconstruct:seared_melter'); g.fill_tank((12,200,24),'molten_tin',123)
    extra+=[(16,200,23)]
    time.sleep(3)
extra=[(2,200,27),(5,201,27),(5,200,27),(8,200,27),(16,200,23),(12,200,24)]
g.c('forceload add -2 -4 30 30')
d={str(p):g.tank(p) for p in pos+extra}
json.dump(d,open(sys.argv[3],'w'),sort_keys=True)
print(len(d),'bloques',sum(bool(v) for v in d.values()),'con liquido',sum(sum(v.values()) for v in d.values()),'mB')
g.c('save-all',3); g.raw('quit')
