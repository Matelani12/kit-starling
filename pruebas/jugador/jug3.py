t=open('/home/user/lab/scripts/conv.py').read(); exec(t)
from PIL import Image
import time
n=0
def ui():
    global n; n+=1; g('wait 4'); g(f'screenshot {L}m{n}.png')
N=(175,224); O=(358,224); fila=lambda i:(200,62+20*i); mas=(427,179); tab=lambda i:(130+91*i,40)
def reglas(): return open('/home/user/lab/JU/game/sunrise-mods/puente-reglas.json').read().replace('\n','').replace(' ','')
ui()                       # 1: la regla lleva ya un rato
toca((423,76)); g('wait 25'); ui(); print('apagada',reglas())   # 2
toca((423,76)); g('wait 25'); print('encendida',reglas())
toca((396,76)); g('wait 4'); toca((396,76)); g('wait 25'); ui(); print('quitada',reglas()) # 3
# agachado: da un efecto
toca(N); toca(fila(1)); toca(tab(2)); g('scroll-at 200 100 -3'); ui()  # 4
for i in range(6): g('drag-at 200 140 200 120 200 90 200 60')
ui()  # 5 fondo de la lista
g('click-at 200 62'); ui(); toca(N); g('wait 25'); print('agachado',reglas())
toca(O); g('wait 5'); print(str(g('screen'))[:80])
ef=lambda: c('data get entity @s active_effects')
print('de pie',ef()); print(g('sneak on') ); g('wait 45'); print('agachado',ef()); print(g('sneak off')); ui()
b=Image.new('RGB',(1600,1440))
for i in range(n): b.paste(Image.open(f'{L}m{i+1}.png').convert('RGB').resize((800,360)),(i%2*800,i//2*360))
b.save(L+'n.png')
