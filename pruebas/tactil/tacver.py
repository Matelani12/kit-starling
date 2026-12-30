import subprocess,sys
from PIL import Image,ImageDraw,ImageFont
A,H=2200,1000; o=subprocess.run(['/home/user/lab/tactil/target/debug/tactil','ver',sys.argv[1],'x'],capture_output=True,text=True).stdout
im=Image.open('/home/user/lab/logs/t3.png').convert('RGB').resize((A,H)).point(lambda v:v//3); d=ImageDraw.Draw(im); f=ImageFont.load_default(24)
for l in o.splitlines():
    if not l.startswith('0 '): continue
    r=eval(l[l.index('] [')+2:l.rindex(']')+1]) if '] [' in l else eval(l[l.index('['):])
    x,y,w,h=r[0]*A,r[1]*H,r[2]*A,r[3]*H; mio='] [' in l
    d.rectangle([x,y,x+w,y+h],outline=(80,255,80) if mio else (200,200,200),width=3)
    if mio: d.text((x+4,y+h/2-12),l.split()[1].replace('_',' ')[:16],fill='white',font=f)
im.resize((1100,500)).save('/home/user/lab/logs/t4.png')
