t=open('/home/user/lab/scripts/conv.py').read(); exec(t)
from PIL import Image
n=0
def ui():
    global n; n+=1; g('wait 4'); g(f'screenshot {L}m{n}.png')
N=(175,224); O=(358,224)
def reglas(): return open('/home/user/lab/JU/game/sunrise-mods/puente-reglas.json').read().replace('\n','').replace(' ','')
con=lambda x: (open('/home/user/lab/JU/consola','a').write(x+'\n'), g('wait 6'))
con('gamemode survival Jugador')
c('time set day'); con('fill ~ ~ ~ ~ ~ ~ air')
ef=lambda: g('command effect clear @s').get('chat',[])
g('command effect clear @s'); g('wait 130'); print('de pie',ef())
print(str(g('move forward 7 --sneak'))[:60]); print('agachado',ef())
g('options mods'); g('click-at 100 16')
for l in 'puente': g('type '+l)
g('click-at 100 47'); g('click-at 430 192'); ui()          # 1 menú
toca((175,220)); g('wait 25'); ui()                       # 2 jugador
toca((365,73)); ui(); toca((365,73)); g('wait 25'); ui(); print('quitada',reglas()) # 3,4
toca(O); g('wait 8'); ui()  # 5 de vuelta en la lista
g('drag-at 200 150 200 120 200 90 200 60')
toca((358,220)); g('wait 8'); ui(); print(str(g('screen'))[-60:]) # 6
b=Image.new('RGB',(1600,1080))
for i in range(6): b.paste(Image.open(f'{L}m{i+1}.png').convert('RGB').resize((800,360)),(i%2*800,i//2*360))
b.save(L+'n.png')
