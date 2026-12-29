"""red.py DIR : anfitrión DIR (mundo abierto a la red) e invitado DIR-b, ya arrancados."""
import sys,time; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
D=sys.argv[1]; a=G(D); b=G(D+'b'); PUERTO=int(sys.argv[2]) if len(sys.argv)>2 else 25571
def h(x,s=.4): r=a('command '+x); time.sleep(s); return r
def i(x,s=.6): r=b('command '+x); time.sleep(s); return r
for _ in range(60):
    if a('wait-for loaded --timeout 5').get('ok'): break
time.sleep(2); print('lan',str(a(f'lan open {PUERTO}'))[:160])
for _ in range(20):
    r=b(f'connect 127.0.0.1:{PUERTO} Invitado')
    if r.get('ok'): break
    time.sleep(1)
print('entrar',str(r)[:200])
for _ in range(12):
    r=b('wait-for loaded --timeout 5')
    if r.get('ok'): break
print('dentro',str(r)[:120]); time.sleep(2)
h('tp @a 1000.5 201 1008.5',2); h('fill 995 199 995 1012 199 1012 minecraft:stone'); h('fill 995 200 1000 1012 203 1007 minecraft:air'); h('tp Invitado 1003.5 200 1008.5',1); h('tp @s 1008.5 200 1009.5',1)
h('gamemode survival Invitado'); h('xp set @a 0 levels'); h('puente une puente:romper puente:niveles 1')
print('regla del invitado',str(i('puente une puente:matar puente:niveles 50'))[:200])
i('magia lanza fuego minecraft:iron_block'); i('magia ver'); i('clima ver'); h('magia ver'); h('clima ver')
h('setblock 1003 200 1007 minecraft:dirt'); h('item replace entity Invitado weapon.mainhand with minecraft:iron_shovel',1.5)
b('look-at 1003 200 1007'); print('romper',str(b('break 1003 200 1007'))[:120]); time.sleep(1.5)
print(h('xp query Invitado levels').get('chat'), h('xp query @s levels').get('chat'))
h('setblock 1003 200 1006 prueba_maquinas:compresor'); h('maquinas pon 1003 200 1006 100'); h('setblock 1004 200 1006 puente:conversor[facing=east]'); h('setblock 1005 200 1006 prueba_magia:cristal',4)
b('look-at 1004 200 1006'); h('clear Invitado',1); print('tocar',str(b('interact 1004 200 1006'))[:90]); time.sleep(1)
h('magia cristal 1005 200 1006'); b('screenshot /home/user/lab/%sb.png'%D); h('gamemode survival'); print(str(a('kill 0'))[:0],end=''); h('summon minecraft:chicken 1003.5 200 1006.8 {NoAI:1b,Health:1f}')
h('puente')
print(b('quit'),a('quit'))
