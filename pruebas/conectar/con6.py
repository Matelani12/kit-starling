import sys,json; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
from PIL import Image
g=G('SUc'); L='/home/user/lab/logs/'; n=0
def ui():
    global n; n+=1; g('wait 6'); g(f'screenshot {L}k{n}.png')
con=lambda x: (open('/home/user/lab/SU/consola','a').write(x+'\n'), g('wait 6'))
def toca(x,y): g(f'click-at {x} {y}'); g('wait 5')
A='/home/user/lab/SU/game/sunrise-mods/puente-adaptadores.json'
def ve():
    try: return {k:(v['nombre'],v.get('de') or v['bloques'][0],v['dato'],v.get('max')) for k,v in json.load(open(A)).items()}
    except Exception as e: return str(e)



con('scoreboard players get Jugador mana'); con('data get entity Jugador NeoForgeData'); con('data get entity Jugador XpLevel'); con('puente')
g('options mods'); g('click-at 100 16')
for l in 'puente': g('type '+l)
g('click-at 100 47'); g('click-at 430 192'); ui()
b=Image.new('RGB',(1600,1080))
for i in range(n): b.paste(Image.open(f'{L}k{i+1}.png').convert('RGB').resize((800,360)),(i%2*800,i//2*360))
b.save(L+'k.png')
