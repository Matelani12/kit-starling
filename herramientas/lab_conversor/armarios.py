# armarios.py [todo|mira] : armarios y cestas de Farmer's Delight convertido (`mira`: tras cerrar y reabrir el mundo)
import sys; q=sys.argv[1] if len(sys.argv)>1 else 'todo'; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
F='farmersdelight:'; M='oak spruce birch jungle acacia dark_oak mangrove cherry bamboo crimson warped pale_oak poplar'.split()
S='/home/user/lab/tmp/'; P={m:(25+i,150,45) for i,m in enumerate(M)}
pon=lambda p,b:cmd('setblock %d %d %d %s'%(*p,b))
dat=lambda p,k='Items':c('data get block %d %d %d %s'%(*p,k))
es=lambda p,b:'passed' in c('execute if block %d %d %d %s'%(*p,b)).lower()
estado=lambda p:str(do('block %d %d %d'%p).get('state')).replace(F,'')
mete=lambda p,i,x:cmd('item replace block %d %d %d container.%d with %s'%(*p,i,x))
tira=lambda x,y,z,i,n=1:cmd(f'summon item {x} {y} {z} {{Item:{{id:"{i}",count:{n}}},Motion:[0d,0d,0d],PickupDelay:32000}}')
sueltos=lambda:int((re.findall(r'Count: (\d+)',c('execute if entity @e[type=item]')) or [0])[0])
pilas=lambda p:len(re.findall(r'Slot:',dat(p)))
if q=='mira':
    cmd('tp @s 30 156 40'); time.sleep(4)
    print('armarios que conservan',sum('count: 7' in dat(p) and 'Slot: 26b' in dat(p) for p in P.values()),'de',len(M))
    print('cesta conserva',dat((27,150,34))[-90:]); sys.exit()
sala(); cmd('gamemode creative'); cmd('gamerule doTileDrops true')
for m,p in P.items(): pon(p,F+m+'_cabinet[facing=north]'); mete(p,26,'minecraft:diamond 7')
print('armarios puestos',sum(es(p,F+m+'_cabinet') for m,p in P.items()),'guardan en el hueco 27',sum('diamond' in dat(p) for p in P.values()),'de',len(M))
# ventana, dibujo y sonidos
p=(28,150,41); pon(p,F+'oak_cabinet[facing=north]'); mete(p,0,'minecraft:apple 5'); cmd('gamemode survival'); cmd('tp @s 28.5 150 38.5 0 15'); time.sleep(1)
do('look-at 28.5 150.5 41.1'); time.sleep(.3); print('cerrado',estado(p)); do('mouse right click'); time.sleep(1); print('abierto',estado(p)); v=do('screen'); print('ventana',str(v)[:700]); foto('fd_ventana'); 
print('sonidos',str(do('sounds'))[:600]); do('close'); time.sleep(.8); print('cierra',estado(p)); print('sonidos',str(do('sounds'))[:600])
# comparador (cofre: 0, 1 objeto, 13 pilas, lleno)
p=(34,150,41); pon(p,F+'oak_cabinet[facing=north]'); pon((33,150,41),'minecraft:comparator[facing=east]'); cmd('setblock 32 150 41 minecraft:redstone_wire')
def senal(): time.sleep(.6); return next((n for n in range(16) if es((32,150,41),f'minecraft:redstone_wire[power={n}]')),None)
r=[senal()]; mete(p,0,'minecraft:stone 1'); r.append(senal()); [mete(p,i,'minecraft:stone 64') for i in range(13)]; r.append(senal()); [mete(p,i,'minecraft:stone 64') for i in range(13,27)]; r.append(senal()); print('comparador armario (esperado 0 1 7 15)',r)
# tolvas y romper
p=(37,151,41); pon(p,F+'birch_cabinet[facing=north]'); pon((37,152,41),'minecraft:hopper'); mete((37,152,41),0,'minecraft:stone 3'); pon((37,150,41),'minecraft:hopper'); time.sleep(3.5); print('tolvas: armario',dat(p)[-60:],'| abajo',dat((37,150,41))[-90:])
cmd('kill @e[type=item]'); mete(p,5,'minecraft:emerald 4'); cmd('setblock 37 151 41 air destroy'); time.sleep(.8); print('al romper, esmeraldas sueltas',c('execute if entity @e[type=item,nbt={Item:{id:"minecraft:emerald",count:4}}]')[-20:]); cmd('kill @e[type=item]')
# colocar cestas: mirando abajo y de frente
for n,(mira,esp) in enumerate((('30.5 150 40.5','up'),('30.5 151.5 41','north'))):
    pon((30,151,41),'minecraft:stone'); cmd('setblock 30 150 40 air'); cmd('tp @s 30.5 150 38.8 0 30'); item('weapon.mainhand',F+'bamboo_basket'); time.sleep(.5); do('look-at '+mira); time.sleep(.3); do('mouse right click'); time.sleep(.7)
    print('colocada, esperado',esp,estado((30,150,40)))
cmd('setblock 30 150 40 air'); cmd('setblock 30 151 41 air'); cmd('clear @s'); cmd('gamemode spectator'); cmd('tp @s 28 154 36 0 40'); cmd('kill @e[type=item]')
# ritmo, con el tiempo parado: 5 pilas llenas encima de una boca arriba
p=(27,150,34); pon(p,F+'wooden_basket[facing=up]'); time.sleep(.5); cmd('tick freeze'); time.sleep(.3)
for i in range(5): tira(27.5,151.3,34.5,'minecraft:stone',64)
time.sleep(.3); hist=[]
for t in range(40): cmd('tick step 1'); time.sleep(.2); hist.append(pilas(p))
cmd('tick unfreeze'); print('pilas tras cada tic',hist,'| cambios en los tics',[i for i in range(1,40) if hist[i]!=hist[i-1]])
cmd('tp @s 28.5 150 38.5 0 15'); cmd('gamemode survival'); time.sleep(.5); cmd('tp @s 27.5 150 32.5 0 30'); time.sleep(.8); do('look-at 27.5 150.9 34.1'); do('mouse right click'); time.sleep(.8); print('ventana cesta',str(do('screen'))[:500]); foto('fd_ventana_cesta'); do('close'); cmd('gamemode spectator'); cmd('tp @s 28 154 36 0 40')
def cesta(x,cara,item_en,espera=1.5,b='wooden_basket'):
    p=(x,151,34); cmd('kill @e[type=item]'); pon(p,F+b+f'[facing={cara}]'); time.sleep(.4); tira(*item_en,'minecraft:apple',3); time.sleep(espera); return ('apple' in dat(p), sueltos())
cmd('tick rate 20')
print('de lado: este',cesta(30,'east',(31.5,151.3,34.5)),'oeste',cesta(33,'west',(32.5,151.3,34.5)),'norte',cesta(36,'north',(36.5,151.3,33.5)),'sur',cesta(39,'south',(39.5,151.3,35.5),b='bamboo_basket'))
pon((27,153,30),'minecraft:stone'); print('por detrás no (este)',cesta(30,'east',(29.5,151.3,34.5)))
p=(30,151,30); pon(p,F+'wooden_basket[facing=up]'); cmd('setblock 31 151 30 minecraft:redstone_block'); time.sleep(.5); cmd('kill @e[type=item]'); tira(30.5,152.2,30.5,'minecraft:apple',3); time.sleep(1.5)
print('con redstone',estado(p),'coge',"apple" in dat(p)); cmd('setblock 31 151 30 air'); time.sleep(1.5); print('sin redstone coge',"apple" in dat(p),estado(p))
p=(33,151,30); pon(p,F+'wooden_basket[facing=up]'); [mete(p,i,'minecraft:stone 64') for i in range(26)]; mete(p,26,'minecraft:stone 60'); cmd('kill @e[type=item]'); tira(33.5,152.2,30.5,'minecraft:stone',10); time.sleep(1.5); print('casi llena: resto suelto',c('data get entity @e[type=item,limit=1] Item'))
tira(33.5,152.2,30.5,'minecraft:apple',1); time.sleep(1.5); print('llena: sueltos',sueltos(),'manzana dentro','apple' in dat(p))
pon((34,151,30),'minecraft:comparator[facing=west]'); time.sleep(.6); print('comparador cesta llena (15)',es((34,151,30),'minecraft:comparator[powered=true]'),c('data get block 34 151 30 OutputSignal')[-4:])
cmd('fill 35 150 29 37 152 31 minecraft:glass'); p=(36,151,30); pon(p,F+'wooden_basket[facing=up,waterlogged=true]'); cmd('setblock 36 152 30 water'); cmd('kill @e[type=item]'); tira(36.5,152.2,30.5,'minecraft:apple',3); time.sleep(1.5); print('bajo el agua coge','apple' in dat(p),estado(p))
p=(39,151,30); pon((39,152,30),'minecraft:hopper'); pon(p,F+'wooden_basket[facing=up]'); mete((39,152,30),0,'minecraft:stone 3'); pon((39,150,30),'minecraft:hopper'); time.sleep(3.5); print('tolvas cesta: dentro',dat(p)[-60:],'| abajo',dat((39,150,30))[-90:])
mete(p,3,'minecraft:emerald 4'); cmd('kill @e[type=item]'); cmd('setblock 39 151 30 air destroy'); time.sleep(.8); print('cesta rota suelta esmeraldas',c('execute if entity @e[type=item,nbt={Item:{id:"minecraft:emerald",count:4}}]')[-20:]); cmd('kill @e[type=item]')
# foto: armarios cerrados y abiertos, cestas en sus seis caras
cmd('fill 24 150 30 42 156 50 air'); 
for i,m in enumerate(M):
    pon((25+i,151,45),F+m+'_cabinet[facing=north,open=false]'); pon((25+i,152,45),F+m+'_cabinet[facing=north,open=true]')
for i,d in enumerate(('down','up','north','south','west','east')): pon((28+i*2,150,43),F+('wooden' if i%2 else 'bamboo')+f'_basket[facing={d}]')
for m,p in P.items(): pon(p,F+m+'_cabinet[facing=north]'); mete(p,26,'minecraft:diamond 7')
pon((27,150,34),F+'wooden_basket[facing=up]'); mete((27,150,34),0,'minecraft:apple 9')
cmd('tp @s 31.5 150.6 37.5 0 8'); time.sleep(4); foto('fd_armarios')
cmd('tp @s 33 151.5 40.5 0 35'); time.sleep(2); foto('fd_cestas'); cmd('save-all')
