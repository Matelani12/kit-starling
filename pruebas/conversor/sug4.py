t=open('/home/user/lab/scripts/conv.py').read(); exec(t+open('/home/user/lab/scripts/conv2.py').read().split("print('en CV")[0].split('\n',1)[1].replace('CV/','CV2/'))
ui=lambda n: g('screenshot '+L+n)
c('gamemode creative'); 
for z in ('fill -3 199 -3 12 206 6 air','fill -3 199 -3 12 199 6 stone','setblock 1 200 1 puente:conversor[facing=east]','setblock 0 200 1 chest','setblock 2 200 1 chest','clear Jugador'): con(z)
def lote(n,det,llevo):
    con('clear Jugador'); con('data merge block 0 200 1 {Items:[]}')
    for i,o in enumerate(det): con(f'item replace block 0 200 1 container.{i} with {o} 64')
    for o in llevo: con(f'give Jugador {o} 1')
    g('wait 5'); g('interact 1 200 1'); g('wait 20'); ui(n); toca((355,215))
c('tp @s 1.5 200 3.5 180 30'); g('wait 10')
lote('g0.png',['iron_ingot','gold_ingot','cobblestone'],['diamond','red_sand','raw_iron'])
lote('g1.png',['create:iron_sheet','create:brass_ingot','create:crushed_raw_iron'],['iron_ingot','diamond'])
lote('g2.png',['coal','create:zinc_ingot','gold_ingot'],['iron_ingot','create:andesite_alloy'])
