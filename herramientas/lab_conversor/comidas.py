# comidas.py : come y bebe cosas de Farmer's Delight convertido y mide hambre, saturación, efectos y lo que queda; luego
# comprueba lo que hacen nourishment (no se gasta hambre) y comfort (cura sin saturación).
import sys; sys.argv=['x','1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
num=lambda k: float((re.findall(r'data: (-?[\d.]+)',c(f'data get entity @s {k}')) or ['nan'])[0])
hambre=lambda: (int(num('foodLevel')),round(num('foodSaturationLevel'),2))
def efectos():
    r=raw(); return [(n,int(d)) for d,n in re.findall(r'duration: (\d+)[^{}]*?id: "(?:\w+):(\w+)"',r)] or [(n,int(d)) for n,d in re.findall(r'id: "(?:\w+):(\w+)"[^{}]*?duration: (\d+)',r)]
def baja(hasta=6):
    cmd('effect give @s minecraft:hunger 60 255')
    for _ in range(80):
        time.sleep(.1)
        if num('foodLevel')<=hasta: break
    cmd('effect clear @s'); time.sleep(.3)
def come(i,espera=4):
    cmd('clear @s'); item('weapon.mainhand','farmersdelight:'+i); time.sleep(.5); cmd('tp @s 28.5 150 38.5 0 -60'); time.sleep(.3)
    a=hambre(); t=time.time(); do('mouse right down'); tardo=None
    while time.time()-t<espera:
        if 'farmersdelight:'+i not in c('data get entity @s SelectedItem'): tardo=round(time.time()-t,1); break
    do('mouse right up'); time.sleep(.3)
    queda=re.findall(r'id: "([\w:]+)"',c('data get entity @s Inventory'))
    print(f'{i}: antes {a} después {hambre()} segundos {tardo} efectos {efectos()} queda {queda}')
sala(); cmd('difficulty easy'); cmd('gamerule spawn_mobs false'); cmd('gamerule natural_health_regeneration false'); cmd('kill @e[type=!player]')
for i in ('beef_stew','apple_cider','melon_popsicle','mutton_wrap','chicken_soup','pumpkin_slice','chicken_cuts','tree_bark'):
    cmd('effect clear @s'); baja(2); come(i,3 if i=='tree_bark' else 5)
cmd('effect clear @s'); cmd('effect give @s minecraft:saturation 2 20'); time.sleep(2.5); print('lleno',hambre())
come('mutton_wrap',3); cmd('effect give @s farmersdelight:nourishment 60'); come('mutton_wrap',4)
for con in (False,True):   # nourishment: el hambre no baja
    cmd('effect clear @s'); cmd('effect give @s minecraft:saturation 1 20'); time.sleep(1.5); a=hambre()
    if con: cmd('effect give @s farmersdelight:nourishment 60')
    cmd('effect give @s minecraft:hunger 6 100'); time.sleep(6.5); print('nourishment' if con else 'sin nada','6 s de hambre:',a,'->',hambre(),'cansancio',round(num('foodExhaustionLevel'),2))
for que in (None,'comfort'):
    cmd('effect clear @s'); baja(10); cmd('effect give @s minecraft:instant_health 1 5'); time.sleep(.5); cmd('damage @s 8 minecraft:generic'); time.sleep(1); a=num('Health'); h=hambre()
    if que: cmd('effect give @s farmersdelight:comfort 60')
    time.sleep(12.5); print(que or 'sin nada','vida en 12,5 s:',a,'->',num('Health'),'hambre',h)
foto('comidas'); cmd('effect clear @s'); cmd('gamerule natural_health_regeneration true'); cmd('difficulty peaceful')
