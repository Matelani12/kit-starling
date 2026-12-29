import sys,time; sys.path.insert(0,'/tmp/claude-0/s/300192018221/scratchpad')
from h import G,total
g=G(sys.argv[1]); g.raw('wait-for loaded --timeout 200'); time.sleep(6)
for x in ['gamerule spawn_mobs false','time set day','forceload add -2 -4 30 30','fill -2 199 -3 27 199 28 minecraft:stone','fill -2 200 -3 27 204 28 minecraft:air','tp @s 8 200 -2','gamemode survival','clear @s']: g.c(x,1)
def P(*a): print(*a,flush=True)
F='tconstruct:seared_faucet[facing=east]'; T='tconstruct:seared_fuel_tank'
def faucet_rig(z,src=T,dst=T):
    S,Fa,D=(0,201,z),(1,201,z),(1,200,z); g.set(S,src); g.set(D,dst); g.set(Fa,F); g.near(D); return S,Fa,D
def all3(S,Fa,D): return total(g.tank(S),g.tank(Fa),g.tank(D))
# A: melter -> mesa con molde, 3 veces
S,Fa,D=faucet_rig(0,'tconstruct:seared_melter','tconstruct:seared_table'); g.fill_tank(S,'molten_iron',1000); g.put(D,0,'tconstruct:ingot_cast')
for i in range(3):
    g.click(Fa,6); P('A',i,'salida',g.items(D),'fuente',g.tank(S),'grifo',g.tank(Fa),'mesa',g.tank(D)); g.put(D,1,'minecraft:air'); time.sleep(.5)
# B: tanque->tanque y cortar a medias
S,Fa,D=faucet_rig(3); g.fill_tank(S,'molten_iron',3000); g.click(Fa,3); g.click(Fa,3); a=(g.tank(S),g.tank(Fa),g.tank(D)); time.sleep(3); b=(g.tank(S),g.tank(Fa),g.tank(D))
P('B cortado',a,'quieto',a==b,'total',total(*a))
# C: redstone
S,Fa,D=faucet_rig(6); g.fill_tank(S,'molten_iron',500); g.set((1,202,6),'minecraft:redstone_block'); time.sleep(7); P('C redstone fuente',g.tank(S),'destino',g.tank(D),'total',all3(S,Fa,D)); g.set((1,202,6),'minecraft:air')
# D: destino lleno, incompatible, casi lleno, mesa ocupada
for name,f,n in [('lleno','molten_iron',4000),('otro','water',100),('casi','molten_iron',3950)]:
    S,Fa,D=faucet_rig(9); g.set(D,'minecraft:air'); g.set(S,'minecraft:air'); g.set(S,T); g.set(D,T); g.fill_tank(S,'molten_iron',500); g.fill_tank(D,f,n); g.click(Fa,3); P('D',name,'fuente',g.tank(S),'grifo',g.tank(Fa),'destino',g.tank(D))
S,Fa,D=faucet_rig(21,T,'tconstruct:seared_table'); g.fill_tank(S,'molten_iron',500); g.put(D,0,'tconstruct:ingot_cast'); g.put(D,1,'minecraft:stick'); g.click(Fa,3); P('D mesa ocupada fuente',g.tank(S),'grifo',g.tank(Fa),'mesa',g.tank(D),g.items(D))
# E: canal hacia abajo y hacia un lado
for x,state,D in [(0,'[down=true]',(1,200,12)),(5,'[east=out]',(7,201,12))]:
    S,Fa,C=(x,202,12),(x+1,202,12),(x+1,201,12); g.set(S,T); g.set(D,T); g.set(C,'tconstruct:seared_channel'+state); g.set(Fa,F); g.fill_tank(S,'molten_iron',1000); g.near((x+1,201,12)); g.click(Fa,10)
    P('E canal',state,'fuente',g.tank(S),'grifo',g.tank(Fa),'canal',g.tank(C),'destino',g.tank(D),'total',total(g.tank(S),g.tank(Fa),g.tank(C),g.tank(D)))
# F: cuenca
S,Fa,D=faucet_rig(15,T,'tconstruct:seared_basin'); g.fill_tank(S,'molten_iron',1000); g.click(Fa,14); P('F cuenca',g.items(D),'fuente',g.tank(S),'grifo',g.tank(Fa),'cuenca',g.tank(D))
# G: tanque de moldeo con cubos
K=(0,200,18); g.set(K,'tconstruct:seared_casting_tank'); g.put(K,0,'minecraft:lava_bucket'); time.sleep(1.5); P('G mete',g.tank(K),g.items(K)); g.put(K,1,'minecraft:air'); g.put(K,0,'minecraft:bucket'); time.sleep(1.5); P('G saca',g.tank(K),g.items(K))
# I: aleadora
A=(10,201,0); g.set((10,200,0),T); g.fill_tank((10,200,0),'lava',4000); g.set((9,201,0),T); g.set((11,201,0),T); g.fill_tank((9,201,0),'molten_copper',900); g.fill_tank((11,201,0),'molten_tin',300); g.set(A,'tconstruct:scorched_alloyer'); time.sleep(12)
r=(g.tank((9,201,0)),g.tank((11,201,0)),g.tank(A)); P('I cobre,estano,aleadora',r,'total',total(*r),'lava',g.tank((10,200,0)))
# M: fundidora
M=(15,201,0); g.set((15,200,0),T); g.fill_tank((15,200,0),'lava',4000); g.set(M,'tconstruct:seared_melter'); g.put(M,0,'minecraft:iron_ingot'); time.sleep(15); P('M fundidora',g.tank(M),g.items(M),'lava',g.tank((15,200,0)))
# K: horno de fundicion (chamuscado)
for x in ['fill 20 199 -1 22 201 1 tconstruct:scorched_bricks','fill 21 200 0 21 202 0 minecraft:air']: g.c(x,.6)
g.set((20,200,0),'tconstruct:scorched_drain'); g.set((22,200,0),'tconstruct:scorched_drain'); FT=(21,200,1); g.set(FT,'tconstruct:scorched_fuel_tank'); g.fill_tank(FT,'lava',4000)
g.set((21,201,1),'tconstruct:scorched_chute'); Q=(21,200,-1); g.set(Q,'tconstruct:foundry_controller[facing=north]'); time.sleep(3)
g.put(Q,0,'minecraft:iron_ingot'); g.put((21,201,1),0,'minecraft:iron_ingot 1'); time.sleep(30); P('K fundido',g.tank(Q),g.items(Q),'tolva',g.items((21,201,1)),'lava',g.tank(FT))
g.fill_tank(Q,'molten_iron',270)
D=(19,199,0); g.set(D,'tconstruct:scorched_table'); g.put(D,0,'tconstruct:ingot_cast'); Fa=(19,200,0); g.set(Fa,'tconstruct:scorched_faucet[facing=west]'); g.c('tp @s 19.5 200 -1.6 0 30',.6); g.click(Fa,7); P('K grifo->mesa',g.items(D),'horno',g.tank(Q),'grifo',g.tank(Fa),'mesa',g.tank(D))
# L: cubos en la mano sobre depositos con liquido
for name,p,b in [('fundidora',(0,200,24),'tconstruct:seared_melter'),('aleadora',(4,200,24),'tconstruct:scorched_alloyer'),('t.moldeo',(8,200,24),'tconstruct:seared_casting_tank')]:
    g.set(p,b); g.fill_tank(p,'molten_iron',90); g.near(p); log=[]
    for it in ['tconstruct:molten_iron_bucket','minecraft:lava_bucket','minecraft:bucket']:
        g.c('clear @s'); g.hand(it); g.click(p,1.5); log.append((it.split(':')[1],g.tank(p),g.held(),g.items(p))); g.raw('close')
        if 'casting' in b: g.put(p,0,'minecraft:air'); g.put(p,1,'minecraft:air')
    P('L',name,log)
g.c('save-all',3); g.raw('quit')
