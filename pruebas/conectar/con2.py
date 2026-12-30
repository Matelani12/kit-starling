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
g('look 0 35'); g('wait 5'); g('command puente connect'); g('wait 15'); ui()        # 1
con('execute at Jugador run data modify block ~ ~ ~2 Water set value 55'); g('key escape tap'); g('wait 5')
g('command puente connect'); g('wait 15'); ui()     # 2: agua arriba
toca(410,62); ui(); toca(275,73); toca(265,152); ui()  # 3 eligiendo; 4 otro nombre
toca(200,220); g('wait 15'); ui(); print(ve())
b=Image.new('RGB',(1600,1080))
for i in range(n): b.paste(Image.open(f'{L}k{i+1}.png').convert('RGB').resize((800,360)),(i%2*800,i//2*360))
b.save(L+'k.png')
