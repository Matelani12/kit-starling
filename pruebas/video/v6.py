exec(open('/home/user/lab/scripts/v3.py').read())
g('key escape tap'); con('fill -5 151 -2 -1 151 -2 air','setblock -5 151 -2 chest[facing=south]','setblock -4 151 -2 puente:conversor[facing=east]','setblock -3 151 -2 prueba_magia:cristal','setblock -2 151 -2 air','tp Jugador -3.5 151 1.5'); g('wait 5'); con('item replace block -5 151 -2 container.0 with coal 64')
g('look 180 25'); g('wait 4'); g('interact -4 151 -2')
for i in range(4): foto(f'conv{i}',12 if i==0 else 5)
g('key escape tap'); g('command puente jugador'); g('wait 15'); toca(262,427); toca(330,60); foto('jug2'); toca(200,123); foto('jug3'); toca(471,60); foto('jug4'); toca(200,183); foto('jug5'); toca(262,427); foto('jug6',15)
g('key escape tap'); g('wait 4'); g('options mods'); g('click-at 100 16')
for l in 'puente': g('type '+l)
g('click-at 100 47'); g('wait 3'); g('click-at 429 251'); foto('men0',10); toca(520,427); foto('bot0',8)
hoja(); 
