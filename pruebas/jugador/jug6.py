t=open('/home/user/lab/scripts/conv.py').read(); exec(t)
from PIL import Image
n=0
def ui():
    global n; n+=1; g('wait 4'); g(f'screenshot {L}m{n}.png')
g('click-button Volver al juego'); g('close'); g('wait 3')
print(str(g('screen'))[-40:]); print(str(g('interact 1 200 1'))[:100]); g('wait 25'); ui()
toca((425,63)); g('wait 25'); ui()   # usar sugerencia
toca((370,63)); ui(); toca((175,224)); g('wait 5'); ui()
b=Image.new('RGB',(1600,720))
for i in range(n): b.paste(Image.open(f'{L}m{i+1}.png').convert('RGB').resize((800,360)),(i%2*800,i//2*360))
b.save(L+'n.png')
