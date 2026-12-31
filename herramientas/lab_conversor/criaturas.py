# criaturas.py PROYECTO [fase] : prueba en el juego cada criatura propia contra la ficha criaturas.json del conversor.
# Fases: todo (por defecto) y vuelve (después de cerrar y reabrir el mundo).
import json, pathlib, re, sys, time
PRO = pathlib.Path(sys.argv[1]); FASE = sys.argv[2] if len(sys.argv) > 2 else 'todo'; sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
F = json.loads((PRO/'criaturas.json').read_text())['criaturas']
def n(sel): return int((re.findall(r'[Cc]ount: (\d+)', c('execute if entity ' + sel)) or [1 if 'passed' in c('execute if entity ' + sel) else 0])[0])
def dato(sel, k): return re.sub(r'.*?data: ?', '', c(f'data get entity {sel} {k}'))
def num(t): return float((re.findall(r'-?\d+\.?\d*(?=[fd]?$)', t.strip().strip('"}')) or ['nan'])[-1])
def vida(s): return num(dato(s, 'Health'))
def mide(i, w, h):   # la caja toca justo hasta ancho/2 y alto
    s = lambda f: n(f'@e[type={i},{f},dx=0,dy=0,dz=0]') > 0
    return s(f'x={30.5 + w / 2 - 0.015 },y=150,z=40') and not s(f'x={30.5 + w / 2 + 0.015},y=150,z=40') and s(f'x=30,y={150 + h - 0.015},z=40') and not s(f'x=30,y={150 + h + 0.015},z=40')
if FASE == 'vuelve':
    cmd('tp @s 28.5 150 38.5'); time.sleep(3)
    for t in F: print('vuelve', t['id'], n(f'@e[type={t["id"]},tag=g]'), dato(f'@e[type={t["id"]},tag=g,limit=1]', 'Tags'), 'vida', vida(f'@e[type={t["id"]},tag=g,limit=1]'))
    # Tamaño tras recargar y botín del trofeo (más de uno) frente al normal (uno).
    for t in F:
        sel = f'@e[type={t["id"]},tag=g,limit=1]'; tro = 'trofeo' in dato(sel, 'Tags')
        cmd(f'execute as {sel} run tp @s 30.5 150 40.5'); time.sleep(.3)
        tam = t['tam_trofeo'] if tro else t['tam']
        print('recarga', t['id'].split(':')[1], 'trofeo' if tro else 'normal', 'caja', tam[:2], 'ok' if mide(t['id'], *tam[:2]) else 'MAL')
        cmd('kill @e[type=item]'); cmd(f'damage {sel} 100 minecraft:player_attack by @s'); time.sleep(.6)
        print('  suelta', c('data get entity @e[type=item,limit=1,sort=nearest,nbt={Item:{id:"' + t['id'] + '"}}] Item')[-150:]); cmd(f'execute as {sel} run tp @s 40 150 40')
    # Aparición natural: se va a biomas donde el mod las pone y se cuenta lo que hay.
    cmd('difficulty easy'); cmd('gamemode creative'); cmd('gamerule spawn_mobs true')
    for b in ('minecraft:warm_ocean', 'minecraft:ocean', 'minecraft:river'):
        r = c(f'locate biome {b}'); m = re.search(r'\[(-?\d+), (-?\d+|~), (-?\d+)\]', r)
        if not m: print(b, 'no se encuentra', r[:100]); continue
        cmd(f'tp @s {m[1]} 70 {m[3]} 0 45'); time.sleep(8); cmd('tick rate 200'); time.sleep(25); cmd('tick rate 20'); time.sleep(3)
        print('natural', b, {t['id'].split(':')[1]: k for t in F if (k := n(f'@e[type={t["id"]},distance=..160,tag=!g]'))}, 'peces de Minecraft', n('@e[type=minecraft:cod,distance=..160]') + n('@e[type=minecraft:salmon,distance=..160]') + n('@e[type=minecraft:tropical_fish,distance=..160]'), 'criaturas', n('@e[type=minecraft:cow,distance=..160]') + n('@e[type=minecraft:sheep,distance=..160]') + n('@e[type=minecraft:pig,distance=..160]'))
    raise SystemExit
sala(); cmd('gamerule mob_drops true'); cmd('gamerule random_tick_speed 0')
print('TABLA id vida(obj) normal trofeo variante')
for t in F:
    i = t['id']; uno = f'@e[type={i},tag=a,limit=1]'
    cmd(f'kill @e[type=!player]'); r = c(f'summon {i} 30.5 150 40.5 {{NoAI:1b,Tags:["a"]}}')
    if not n(uno): print(i, 'NO SALE', r[:150]); continue
    time.sleep(.3); tags = dato(uno, 'Tags'); tro = 'trofeo' in tags
    tam = t['tam_trofeo'] if tro else t['tam']; bien = mide(i, *tam[:2])
    print(i, 'vida', vida(uno), '(', t['atributos'].get('minecraft:max_health'), ')', 'caja', tam[:2], 'ok' if bien else 'MAL', re.findall(r'v\.[\w.]+|trofeo', tags))
# Trofeo: se fuerza con la etiqueta y la marca de escala, como lo deja al nacer.
i = F[0]['id']; uno = f'@e[type={i},tag=a,limit=1]'; cmd('kill @e[type=!player]')
for k in range(150):
    cmd(f'summon {i} 30.5 150 40.5 {{NoAI:1b,Tags:["a"]}}')
    if n(f'@e[type={i},tag=trofeo]'): break
    cmd('kill @e[type=!player]')
t = F[0]; sel = f'@e[type={i},tag=trofeo,limit=1]'
print('trofeo tras', k + 1, 'veces', n(sel), 'vida', vida(sel), '(', t['trofeo'], ') caja', t['tam_trofeo'][:2], 'ok' if n(sel) and mide(i, *t['tam_trofeo'][:2]) else 'MAL')
# Agua: nada y no sufre. Fuera: se ahoga.
cmd('kill @e[type=!player]'); cmd('fill 25 150 41 35 155 49 minecraft:glass'); cmd('fill 26 150 42 34 154 48 minecraft:water')
for k, t in enumerate(F): cmd(f'summon {t["id"]} {27 + k % 5 * 1.5} 152 {44 + k // 5 * 2} {{Tags:["w"],PersistenceRequired:1b}}')
pos = lambda t: dato(f'@e[type={t["id"]},tag=w,limit=1]', 'Pos')
antes = [pos(t) for t in F]; time.sleep(4)
print('nadan', sum(a != pos(t) for a, t in zip(antes, F)), '/', len(F)); time.sleep(18)
print('sanos en agua tras 22 s', sum(vida(f'@e[type={t["id"]},tag=w,limit=1]') >= 3 for t in F), 'en el agua', n('@e[tag=w,x=26,y=150,z=42,dx=8,dy=5,dz=6]'))
foto('pz_agua')
cmd('kill @e[type=!player]'); cmd('fill 25 150 41 35 155 49 air')
for k, t in enumerate(F): cmd(f'summon {t["id"]} {26.5 + k * 1.5} 150 44.5 {{Tags:["s"],PersistenceRequired:1b}}')
time.sleep(12); a = n('@e[tag=s]'); time.sleep(16); print('en seco: a 12 s', a, 'a 28 s quedan', n('@e[tag=s]'), '/', len(F), [vida(f'@e[type={t["id"]},tag=s,limit=1]') for t in F])
# Huevo, cubo (coger y soltar) y botín.
cmd('kill @e[type=!player]'); huevos = cubos = 0; botines = []
for t in F:
    i = t['id']; cmd('kill @e[type=!player]'); cmd('clear @s'); cmd('fill 27 150 40 33 152 46 air'); cmd('gamemode survival'); cmd('tp @s 28.5 150 38.5 0 0')
    if t['huevo']:
        item('weapon.mainhand', t['huevo']); do('look-at 28.5 150.0 41.5'); time.sleep(.3); do('mouse right click'); time.sleep(.6)
        ok = n(f'@e[type={i}]') == 1; huevos += ok
        if not ok: print(i, 'huevo MAL', n(f'@e[type={i}]'))
        cmd('kill @e[type=!player]')
    if t['cubo']:
        v = t['variantes'][-1]['id']
        cmd(f'summon {i} 28.5 150 40.5 {{NoAI:1b,Tags:["c"]}}'); time.sleep(.3)
        antes_v = re.findall(r'v\.[\w.]+', dato('@e[tag=c,limit=1]', 'Tags'))
        cmd('clear @s'); item('weapon.mainhand', 'minecraft:water_bucket'); do(f'look-at 28.5 150.1 40.5'); time.sleep(.3); do('mouse right click'); time.sleep(.6)
        cogido = n(f'@e[type={i}]') == 0; inv = c('data get entity @s Inventory')
        cmd('tp @s 28.5 150 38.5 0 0'); do('look-at 28.5 150.0 41.5'); time.sleep(.3); do('mouse right click'); time.sleep(.8)
        fuera = n(f'@e[type={i}]') == 1; despues = re.findall(r'v\.[\w.]+', dato(f'@e[type={i},limit=1]', 'Tags'))
        vacio = 'minecraft:bucket' in c('data get entity @s Inventory')
        ok = cogido and t['cubo'] in inv and fuera and despues == antes_v and vacio; cubos += ok
        if not ok: print(i, 'cubo MAL cogido', cogido, t['cubo'] in inv, 'suelto', fuera, antes_v, despues, 'vacío', vacio, inv[-160:])
        cmd('fill 27 150 40 33 152 46 air')
    cmd('kill @e[type=!player]'); cmd(f'summon {i} 28.5 150 44.5 {{NoAI:1b}}'); time.sleep(.2); cmd(f'damage @e[type={i},limit=1] 100 minecraft:player_attack by @s'); time.sleep(.5)
    botines.append((i.split(':')[1], sorted(set(re.findall(r'id: "([\w:]+)"', ' '.join(dato(f'@e[type=item,limit=1,sort={s}]', 'Item') for s in ('nearest', 'furthest')))))))
print('huevos', huevos, 'cubos', cubos, 'de', len(F)); print('botín', botines)
# Uno de cada para volver a mirarlos tras cerrar.
cmd('kill @e[type=!player]')
for k, t in enumerate(F): cmd(f'summon {t["id"]} {26.5 + k * 1.5} 150 44.5 {{NoAI:1b,Tags:["g"],PersistenceRequired:1b}}')
time.sleep(1)
for t in F: print('guarda', t['id'], dato(f'@e[type={t["id"]},tag=g,limit=1]', 'Tags'), 'vida', vida(f'@e[type={t["id"]},tag=g,limit=1]'))
