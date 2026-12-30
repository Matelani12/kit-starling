t=open('/home/user/lab/scripts/conv.py').read(); exec(t)
from PIL import Image
n=0
def ui():
    global n; n+=1; g('wait 4'); g(f'screenshot {L}k{n}.png')
N=(175,224); O=(358,224); fila=lambda i:(200,62+20*i); mas=(427,179); menos=(107,179); tab=lambda i:(130+91*i,40)
toca(N); ui()
toca(N); toca(fila(2)); toca(mas); toca(mas); toca(mas); toca(mas); ui()   # gasta 5 aura
toca(N); toca(fila(1)); ui()     # da 1 sed
toca(tab(3)); toca(fila(1)); ui() # solo si sed 10 o menos
toca((267,179)); ui(); toca((267,179))
toca(N); g('wait 25'); ui()
g('wait 120'); ui()
b=Image.new('RGB',(1600,1080))
for i in range(6): b.paste(Image.open(f'{L}k{i+1}.png').convert('RGB').resize((800,360)),(i%2*800,i//2*360))
b.save(L+'n.png')
