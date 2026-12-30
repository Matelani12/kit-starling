t=open('/home/user/lab/scripts/conv.py').read(); exec(t)
from PIL import Image
n=0
def ui():
    global n; n+=1; g('wait 4'); g(f'screenshot {L}m{n}.png')
N=(175,224); O=(358,224); R='/home/user/lab/JU/game/sunrise-mods/puente-reglas.json'
def reglas(): return open(R).read().replace('\n','').replace(' ','')
con=lambda x: (open('/home/user/lab/JU/consola','a').write(x+'\n'), g('wait 6'))
g('options mods'); g('click-at 100 16')
for l in 'puente': g('type '+l)
g('click-at 100 47'); g('click-at 430 192'); toca((175,220)); g('wait 60')
toca(N); toca(N); toca((200,102)); toca(N); toca((200,82)); toca(N); g('wait 25'); print('creada',reglas()) # aura -> sed
toca((423,73)); g('wait 25'); print('no',reglas()); toca((423,73)); g('wait 25'); print('si',reglas()); 
toca((365,73)); ui(); toca((365,73)); g('wait 25'); print('quitada',reglas())
toca(O); g('wait 8'); ui(); toca((358,220)); g('wait 5')
g('key escape') if 0 else None
for i in range(4): g('click-button Atrás'); g('click-button Hecho'); g('wait 2')
print(str(g('screen'))[-60:]); c('tp @s 0.5 200 3.5 180 20') 
for z in ('fill -3 199 -3 5 199 6 stone','setblock 1 200 1 puente:conversor[facing=east]','setblock 0 200 1 chest','setblock 2 200 1 chest','item replace block 0 200 1 container.0 with coal 64','give Jugador diamond 1'): con(z)
c('tp @s 1.5 200 3.5 180 30'); g('wait 10'); g('interact 1 200 1'); g('wait 25'); ui()
toca((425,63)); g('wait 25'); ui()
b=Image.new('RGB',(1600,720))
for i in range(n): b.paste(Image.open(f'{L}m{i+1}.png').convert('RGB').resize((800,360)),(i%2*800,i//2*360))
b.save(L+'n.png')
