# tabla.py FASE [PROYECTO] : tabla de cortar de un mod convertido. FASE: basico | recetas | guarda | vuelve | fotos.
# Lee PROYECTO/tablas.json (lo que dice tablas.py) y lo comprueba en el juego, ya abierto.
import sys, json, re, time, collections
FASE = sys.argv[1]; PR = sys.argv[2] if len(sys.argv) > 2 else '/home/user/lab/tmp/t/f_fdtabla'; sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
D = json.load(open(PR + '/tablas.json')); T = D['tablas'][0]; B = T['bloque']; ns = B.split(':')[0]; P = '28 150 40'; mal = []
def etiqueta(e):
    a, b = e.split(':')
    try: vs = json.load(open(f'{PR}/carry/data/{a}/tags/item/{b}.json'))['values']
    except OSError: return []
    return [v if isinstance(v, str) else v['id'] for v in vs]
UNO = {'#minecraft:axes': 'minecraft:iron_axe', '#minecraft:hoes': 'minecraft:iron_hoe', '#minecraft:pickaxes': 'minecraft:iron_pickaxe',
       '#minecraft:shovels': 'minecraft:iron_shovel', '#c:tools/shear': 'minecraft:shears', '#c:tools/knife': ns + ':iron_knife'}
def uno(lista):
    x = lista[0]
    if not x.startswith('#'): return x
    return UNO.get(x) or uno([v for v in etiqueta(x[1:]) if not v.startswith('#')] or ['#' + v[1:] for v in etiqueta(x[1:])] or [x.replace('#c:', 'minecraft:').replace('#', '')])
def si(x): return 'passed' in c('execute if ' + x).lower()
def datos(p=P): return c(f'data get block {p}')
def dentro(p=P):
    m = re.search(r'Items: \[(.*?)\]', datos(p))
    x = m and re.search(r'id: "([^"]+)"', m[1]); n = m and re.search(r'count: (\d+)', m[1])
    return (x[1], int(n[1]) if n else 1) if x else None
def suelo():
    n = collections.Counter()
    for i, k in re.findall(r'\{(?=[^{}]*id: "([^"]+)")[^{}]*?count: (\d+)', c('execute as @e[type=item] run data get entity @s Item')): n[i] += int(k)
    return n
def mano(): return c('data get entity @s SelectedItem')
def cuantos(i): return int((re.findall(r'(\d+)', c(f'clear @s {i} 0').split('Found')[-1]) or [0])[0])
def mira(): do('look-at 28.5 150.05 40.5'); time.sleep(.15)
def clic(): do('mouse right click'); time.sleep(.45)
def agachado(): do('key shift down'); time.sleep(.3); clic(); do('key shift up'); time.sleep(.3)
def da(i): item('weapon.mainhand', i); time.sleep(.3)
def nueva(facing='north'):
    cmd(f'setblock {P} minecraft:air'); cmd('kill @e[type=item]'); cmd(f'setblock {P} {B}[facing={facing}]'); time.sleep(.2); mira()
def pon(cosa): da(cosa); clic()
def vale(nombre, cond, *mas):
    print(('bien ' if cond else 'MAL  ') + nombre, *([] if cond else mas))
    if not cond: mal.append(nombre)
def prepara():
    sala(); cmd('gamemode survival'); cmd('gamerule entity_drops true'); cmd('tp @s 28.5 150 38.6 0 30'); time.sleep(.6)
CUCHILLO = ns + ':iron_knife'

if FASE == 'recetas':
    prepara(); bien = 0
    for r in D['recetas']:
        entra, util = uno(r['entra']), uno(r['util'])
        def vez():
            nueva(); pon(entra)
            if dentro() != (entra, 1): return None, f'no se deja: {dentro()}'
            da(util); clic(); time.sleep(.25); return suelo(), dentro()
        sale, queda = vez()
        if sale is None or queda: sale, queda = vez()
        fijo = collections.Counter(); todo = collections.Counter()
        for i, n, p in r['sale']:
            todo[i] += n
            if p >= 1: fijo[i] += n
        ok = sale is not None and not queda and not (fijo - sale) and not (sale - todo)
        bien += ok
        if not ok: mal.append(r['id']); print('MAL', r['id'], entra, util, 'sale', dict(sale or {}), 'queda', queda)
    print('recetas', bien, 'de', len(D['recetas']))
    # Probabilidades y fortuna: la receta con la probabilidad más baja, muchas veces.
    r = min((r for r in D['recetas'] if any(p < 1 for *_, p in r['sale'])), key=lambda r: min(p for *_, p in r['sale']))
    i, n, p = min(r['sale'], key=lambda x: x[2]); entra, util = uno(r['entra']), uno(r['util'])
    for nivel in (0, 3):
        veces = 80; total = 0
        nueva(); da(util + (f'[enchantments={{"minecraft:fortune":{nivel}}}]' if nivel else ''))
        for k in range(veces):
            cmd(f'kill @e[type=item]'); cmd(f'data merge block {P} {{Items:[{{Slot:0b,id:"{entra}",count:1}}]}}'); time.sleep(.1); clic(); total += suelo()[i] // n
        esperado = min(1, p + T['fortuna'] * nivel)
        print(f"probabilidad {r['id'].split('/')[-1]} {i} fortuna {nivel}: {total}/{veces} (esperado {esperado:.2f})")

if FASE == 'basico':
    prepara()
    nueva(); vale('mano vacía y tabla vacía: nada', dentro() is None and (clic() or dentro() is None))
    pon('minecraft:oak_log 5')
    vale('dejar la pila entera', dentro() == ('minecraft:oak_log', 5) and 'oak_log' not in mano(), dentro(), mano())
    cmd(f'setblock 29 150 40 minecraft:comparator[facing=west]'); cmd('setblock 30 150 40 minecraft:redstone_wire'); time.sleep(.6)
    sig = re.search(r'OutputSignal: (\d+)', c('data get block 29 150 40'))
    vale('comparador con 5 de 64 = 2', sig and sig[1] == '2', sig and sig[1])
    mira(); da(CUCHILLO); clic(); vale('herramienta equivocada no hace nada', dentro() == ('minecraft:oak_log', 5) and not suelo(), dentro(), suelo())
    da('minecraft:stick'); clic(); vale('otro objeto no hace nada', dentro() == ('minecraft:oak_log', 5) and 'stick' in mano(), dentro(), mano())
    da('minecraft:iron_axe'); clic()
    vale('hacha: corta de uno en uno y se gasta', dentro() == ('minecraft:oak_log', 4) and suelo()['minecraft:stripped_oak_log'] == 1 and 'damage": 1' in mano().replace("'", '"'), dentro(), suelo(), mano()[-120:])
    da('minecraft:oak_log 64'); clic()
    vale('rellenar hasta 64 y sobra en la mano', dentro() == ('minecraft:oak_log', 64) and re.search(r'count: 4\b', mano()), dentro(), mano())
    time.sleep(.4); sig = re.search(r'OutputSignal: (\d+)', c('data get block 29 150 40')); vale('comparador lleno = 15', sig and sig[1] == '15', sig and sig[1])
    mira(); cmd('clear @s'); time.sleep(.3); clic()
    vale('mano vacía recoge', dentro() is None and cuantos('minecraft:oak_log') == 64, dentro(), cuantos('minecraft:oak_log'))
    cmd('clear @s'); nueva(); da('minecraft:iron_axe'); agachado()
    vale('agachado clava la herramienta', dentro() == ('minecraft:iron_axe', 1) and 'Carved: 1b' in datos() and 'iron_axe' not in mano(), datos()[-200:], mano())
    da('minecraft:iron_hoe'); clic(); vale('clavada no admite nada', dentro() == ('minecraft:iron_axe', 1), dentro())
    cmd('clear @s'); time.sleep(.3); clic(); vale('clavada se recoge', dentro() is None and cuantos('minecraft:iron_axe') == 1, dentro())
    cmd('clear @s'); nueva(); da('minecraft:apple 3'); agachado(); vale('agachado sin herramienta no clava', 'Carved: 1b' not in datos(), datos()[-200:])
    nueva(); pon('minecraft:oak_log 7'); cmd('kill @e[type=item]'); cmd(f'setblock {P} minecraft:air destroy'); time.sleep(.6)
    vale('al romperla caen la tabla y lo guardado', suelo() == {B: 1, 'minecraft:oak_log': 7}, suelo())
    nueva(); pon('minecraft:oak_log 3'); cmd('kill @e[type=item]'); cmd('setblock 28 149 40 minecraft:air'); time.sleep(.8)
    print('  debajo/encima:', c(f'execute if block {P} minecraft:air')[-20:], c('execute as @e[type=item] run data get entity @s Pos'))
    vale('sin apoyo se suelta', si(f'block {P} minecraft:air') and suelo() == {B: 1, 'minecraft:oak_log': 3}, suelo())
    cmd('setblock 28 149 40 minecraft:smooth_stone'); cmd('clear @s')
    # colocarla en agua y sin apoyo
    cmd(f'setblock {P} minecraft:water'); da(B); do('look-at 28.5 150.0 40.5'); time.sleep(.3); clic(); time.sleep(.5)
    vale('colocada en agua queda inundada', si(f'block {P} {B}[waterlogged=true]'), c(f'execute if block {P} minecraft:water'))
    cmd(f'setblock {P} minecraft:air'); cmd('clear @s'); cmd('kill @e[type=item]')
    # tolvas: una mete y otra saca
    nueva(); cmd('setblock 28 151 40 minecraft:hopper[facing=down]{Items:[{Slot:0b,id:"minecraft:oak_log",count:2}]}'); time.sleep(2)
    vale('una tolva mete', dentro() == ('minecraft:oak_log', 2) and 'oak_log' in c(f'data get block {P} Item'), datos()[-200:])
    cmd('setblock 28 151 40 minecraft:air'); cmd('setblock 28 149 40 minecraft:hopper'); time.sleep(2)
    vale('una tolva saca', dentro() is None and 'oak_log' not in datos(), datos()[-200:])
    cmd('setblock 28 149 40 minecraft:smooth_stone')

PUESTOS = [('28 150 44', 'minecraft:oak_log', 9, False), ('30 150 44', 'minecraft:iron_axe', 1, True)]
if FASE == 'una':
    prepara()
    for i in range(3):
        nueva(); pon('minecraft:cooked_cod'); da(CUCHILLO); clic(); time.sleep(.4); print('cooked_cod', dict(suelo()))
if FASE == 'guarda':
    prepara()
    for p, i, n, clav in PUESTOS:
        cmd(f'setblock {p} {B}'); x, y, z = map(int, p.split()); cmd(f'tp @s {x+.5} 150 {z-1.4} 0 30'); time.sleep(.6); da(f'{i} {n}'); do(f'look-at {x+.5} 150.05 {z+.5}'); time.sleep(.3)
        agachado() if clav else clic()
        print('guardado', dentro(p), 'Carved: 1b' in datos(p))
    cmd('save-all flush'); time.sleep(2)
if FASE == 'vuelve':
    time.sleep(3)
    for p, i, n, clav in PUESTOS: vale(f'tras reabrir {i}', dentro(p) == (i, n) and ('Carved: 1b' in datos(p)) == clav, datos(p)[-200:])

if FASE == 'fotos':
    prepara(); cmd('gamemode creative'); do('key f1 tap')
    ver = [(29, ns + ':cabbage', 1, False), (28, 'minecraft:oak_log', 40, False), (27, CUCHILLO, 1, True), (26, 'minecraft:stone', 1, False)]
    for x, i, n, clav in ver:
        p = f'{x} 150 41'; cmd(f'setblock {p} {B}'); cmd(f'tp @s {x+.5} 150 39.6 0 30'); time.sleep(.5); da(f'{i} {n}'); do(f'look-at {x+.5} 150.05 41.5'); time.sleep(.3)
        agachado() if clav else clic()
        print(i, dentro(p))
    cmd('clear @s'); cmd('tp @s 28.0 150.2 39.5 0 38'); time.sleep(1.5); foto('tabla')
    cmd('tp @s 28.0 150.2 40.1 0 55'); time.sleep(1); foto('tabla2'); do('key f1 tap')
if mal: print('fallos:', mal)
