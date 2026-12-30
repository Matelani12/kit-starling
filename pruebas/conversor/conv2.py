exec(open('/home/user/lab/scripts/conv.py').read())
import time
def con(x):
    n=len(open('CV/sv.log').readlines()); open('CV/consola','a').write(x+'\n'); time.sleep(.7)
    return ''.join(open('CV/sv.log').readlines()[n:])
def hay(z=1):
    r=[]
    for x in (0,2):
        t=con(f'data get block {x} 200 {z} Items')
        r.append({m[1].split(':')[1]:int(m[0]) for m in re.findall(r'count: (\d+), Slot: \d+b, id: "([^"]+)"',t)})
    return r
def coal(): con('item replace block 0 200 1 container.0 with coal 40')
print('en CV, apagada quedó de antes?', con('data get block 1 200 1')[-260:].strip())
g('interact 1 200 1'); g('wait 10'); ui=lambda n: g('screenshot '+L+n)
ui('d0.png'); coal(); time.sleep(2.5); print('A',hay()); toca((415,47)); time.sleep(2.5); print('B',hay())
toca((415,47)); time.sleep(1); coal(); time.sleep(2.5); print('C',hay()); toca((355,215))
# al reves: detras diamante, delante carbon
con('setblock 1 200 4 puente:conversor[facing=east]'); con('setblock 0 200 4 chest'); con('setblock 2 200 4 chest')
con('item replace block 0 200 4 container.0 with diamond 5'); con('item replace block 2 200 4 container.0 with coal 1')
c('tp @s 1.5 200 2.5 0 50'); g('wait 10'); g('interact 1 200 4'); g('wait 10'); toca((180,215)); g('wait 25'); toca((130,52),(320,52))
for _ in range(9): toca((429,187))
ui('d1.png'); toca((180,215)); g('wait 20'); ui('d2.png'); print(open('CV/game/sunrise-mods/puente-reglas.json').read().count('convierte'),'regla(s)'); print(hay(4))
