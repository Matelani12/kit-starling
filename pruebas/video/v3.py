import sys,time,json; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
from PIL import Image
g=G('VIc'); V='/home/user/lab/vid/'; hechas=[]
def con(*x):
    open('/home/user/lab/VI/consola','a').write(''.join(l+'\n' for l in x)); g('wait 8')
def foto(n,w=6): g(f'wait {w}'); g(f'screenshot {V}{n}.png'); hechas.append(n)
def toca(x,y): g(f'click-at {x/1.5:.0f} {y/1.5:.0f}'); g('wait 4')   # x,y en la hoja de 800 de ancho
def hoja():
    b=Image.new('RGB',(1600,450*((len(hechas)+1)//2)))
    for i,n in enumerate(hechas): b.paste(Image.open(V+n+'.png').convert('RGB').resize((800,450)),(i%2*800,i//2*450))
    b.save(V+'hoja.png')
