# fogon.py FASE [PROYECTO] : fogón y sartén de un mod convertido. FASE: fogon | sarten | mano | guarda | vuelve.
# Lee PROYECTO/fogones.json (lo que dice fogones.py) y lo comprueba en el juego, ya abierto (en un mundo sin restos de otras pruebas en 28 150 40, o falla sin culpa del mod).
import sys, json, re, time, collections
FASE = sys.argv[1]; PR = sys.argv[2] if len(sys.argv) > 2 else '/home/user/lab/tmp/t/f_fdfogon'; sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
D = json.load(open(PR + '/fogones.json')); F = D['fogon'][0]['bloque']; K = D['sarten'][0]['bloque']; ns = K.split(':')[0]
P = '28 150 40'; Q = '28 151 40'; mal = []
def vale(nombre, cond, *mas):
    print(('bien ' if cond else 'MAL  ') + nombre, *mas)
    if not cond: mal.append(nombre)
def si(x): return 'passed' in c('execute if ' + x).lower()
def es(x, p=P): return si(f'block {p} {x}')
def datos(p=P): return c(f'data get block {p}')
def entero(k, p=P):
    m = re.search(rf'\b{k}: (-?\d+)', datos(p)); return int(m[1]) if m else 0
def tiempos(p=P):
    m = re.search(r'\bT: \[I; ([^\]]*)\]', datos(p)); return [int(x) for x in m[1].split(',')] if m else []
def dentro(p=P): return re.findall(r'id: "([^"]+)"', (re.search(r'\bVer: \[(.*?)\]', datos(p)) or ['', ''])[1])
def suelo():
    n = collections.Counter()
    for i, k in re.findall(r'\{(?=[^{}]*id: "([^"]+)")[^{}]*?count: (\d+)', c('execute as @e[type=item] run data get entity @s Item')): n[i] += int(k)
    return n
def mano(m='SelectedItem'): return c('data get entity @s ' + m)
def cuantos(i):
    m = re.search(r'Found (\d+)', c(f'clear @s {i} 0')); return int(m[1]) if m else 0
def tic(): return int(re.findall(r'\d+', c('time query gametime'))[-1])
def da(i, donde='weapon.mainhand'): item(donde, i); time.sleep(.3)
def mira(y=151.0): do(f'look-at 28.5 {y} 40.5'); time.sleep(.2)
def clic(): do('mouse right click'); time.sleep(.45)
def agachado(y=151.0): do('key shift down'); time.sleep(.3); mira(y); clic(); do('key shift up'); time.sleep(.3)
def limpia():
    cmd('fill 27 150 39 29 151 41 minecraft:air'); cmd(f'setblock {Q} minecraft:air'); cmd(f'setblock {P} minecraft:air'); time.sleep(.2); cmd('kill @e[type=item]'); cmd('clear @s')
def prepara():
    sala(); cmd('gamemode survival'); cmd('gamerule entity_drops true'); cmd('gamerule random_tick_speed 0'); cmd('tp @s 28.5 150 38.6 0 38'); time.sleep(.6)
def pon_fogon(extra='lit=true'):
    limpia(); cmd(f'setblock {P} {F}[facing=north,{extra}]'); time.sleep(.3); mira()
def mide(n, p, tope=45):
    """Espera a que salgan n cosas del bloque p; devuelve los tics de cada aparición desde ahora."""
    t0 = tic(); fin = time.time() + tope; vistos = [];
    while time.time() < fin and len(vistos) < n:
        hay = sum(suelo().values())
        while len(vistos) < hay: vistos.append(tic() - t0)
        time.sleep(.1)
    return vistos

if FASE == 'fogon':
    prepara(); limpia()
    da(F); do('look-at 28.5 150.0 40.5'); time.sleep(.2); clic()
    vale('se coloca encendido mirando al jugador', es(f'{F}[lit=true,facing=north]'))
    mira(); da('minecraft:iron_shovel'); clic(); vale('pala apaga', es(f'{F}[lit=false]')); vale('pala gasta', 'damage": 1' in mano() or 'damage: 1' in mano(), mano()[-60:])
    da('minecraft:flint_and_steel'); clic(); vale('mechero enciende', es(f'{F}[lit=true]')); vale('mechero gasta', re.search(r'damage"?: 1\b', mano()) is not None, mano()[-80:])
    da('minecraft:water_bucket'); clic(); vale('cubo de agua apaga', es(f'{F}[lit=false]')); vale('queda el cubo vacío', '"minecraft:bucket"' in mano(), mano()[-60:])
    da('minecraft:fire_charge 2'); clic(); vale('carga de fuego enciende', es(f'{F}[lit=true]')); vale('gasta una carga', 'count: 1' in mano(), mano()[-60:])
    for cosa in ('minecraft:stone', 'minecraft:apple'):
        da(cosa); clic(); vale(f'no admite {cosa}', not dentro(), dentro())
        cmd(f'setblock 28 151 40 air')
    pon_fogon(); da('minecraft:beef 8')
    for _ in range(7): clic()
    vale('entran 6 y ni una más', len(dentro()) == 6 and cuantos('minecraft:beef') == 2, dentro(), cuantos('minecraft:beef'))
    cmd('clear @s'); do('screenshot ' + S + 'fogon_seis.png'); time.sleep(.5)
    # tiempo de una cosa (600 tics de la receta de hoguera)
    pon_fogon(); da('minecraft:beef'); clic(); t0 = tic(); T0 = tiempos()
    v = mide(1, P, 45); total = tic() - t0
    vale('filete hecho en 600 tics', bool(v) and abs(total - 600) <= 30, f'tics medidos {total} (T al empezar {T0})', dict(suelo()))
    # apagado no cuece y enfría
    pon_fogon(); da('minecraft:potato'); clic(); time.sleep(3); a = tiempos()[0]
    da('minecraft:iron_shovel'); clic(); t0 = tic(); time.sleep(1); b = tiempos()[0]; t1 = tic()
    time.sleep(6); vale('apagado enfría 2 por tic hasta 0', 0 < b < a + 20 and tiempos()[0] == 0 and not suelo(), a, b, tiempos(), t1 - t0)
    # sin fuego no cuece
    pon_fogon('lit=false'); da('minecraft:chicken'); clic(); time.sleep(3); vale('sin fuego no avanza', tiempos()[0] == 0 and len(dentro()) == 1, tiempos(), dentro())
    # romper suelta
    cmd('kill @e[type=item]'); cmd(f'setblock {P} air destroy'); time.sleep(.6); vale('al romper suelta la comida', suelo().get('minecraft:chicken', 0) + cuantos('minecraft:chicken') == 1, dict(suelo()))
    # tapado
    pon_fogon(); da('minecraft:beef'); clic(); cmd('kill @e[type=item]'); cmd(f'setblock {Q} stone'); time.sleep(.6)
    vale('tapado suelta', suelo().get('minecraft:beef', 0) + cuantos('minecraft:beef') == 1 and not dentro(), dict(suelo()), cuantos('minecraft:beef'), dentro())
    cmd(f'setblock {Q} air'); cmd(f'setblock {Q} stone'); da('minecraft:beef'); clic(); vale('tapado no admite', not dentro())
    # quema
    def cerdo(extra, mas=''):
        limpia(); cmd('kill @e[type=pig]'); cmd(f'setblock {P} {F}[facing=north,{extra}]'); cmd('summon pig 28.5 151 40.5 {Tags:["c"]%s}' % mas); time.sleep(1.5)
        m = re.search(r'([\d.]+)f', c('data get entity @e[tag=c,limit=1] Health')); v = float(m[1]) if m else 0; cmd('kill @e[type=pig]'); time.sleep(1); return v
    cmd('difficulty normal')
    a, b = cerdo('lit=true'), cerdo('lit=false')
    vale('encendido quema al pisarlo', a < 10, a); vale('apagado no quema', b == 10, b)
    cmd('difficulty peaceful')

    # Luz que da: a oscuras, encima debe haber 12 (emite 13) solo encendido.
    cmd('fill 38 149 38 42 153 42 minecraft:stone hollow')
    def luz():
        for k in range(15, -1, -1):
            if 'passed' in c('execute positioned 40.5 151 40.5 if predicate {type:"minecraft:location_check",predicate:{light:{light:{min:%d}}}}' % k): return k
    for lit, v in (('true', 12), ('false', 0)):
        cmd(f'setblock 40 150 40 {F}[lit={lit}]'); time.sleep(1); n = luz(); vale(f'luz encima con lit={lit}', n == v, n)
    cmd('fill 38 149 38 42 153 42 minecraft:air')

if FASE == 'sarten':
    prepara()
    def pon_sarten(base, extra='', pila=K):
        limpia(); cmd(f'setblock {P} {base}'); time.sleep(.2); da(pila); agachado(150.4 if 'campfire' in base else 151.0); time.sleep(.2)
        return es(K, Q)
    def llena(cosa='minecraft:beef 5'):
        da(cosa); mira(151.05); clic(); return dentro(Q)
    vale('agachado se coloca en el fogón', pon_sarten(f'{F}[lit=true,facing=north]'), datos(Q)[-200:])
    vale('mira como quien la pone', es(f'{K}[facing=south]', Q))
    vale('sobre el fogón sin bandeja', es(f'{K}[support=false]', Q))
    d = llena(); vale('guarda la pila de 5', len(d) == 1 and 'count: 5' in datos(Q), d, entero('TT', Q))
    vale('tiempo 120 tics', entero('TT', Q) == 120, entero('TT', Q))
    do('screenshot ' + S + 'fogon_sarten.png'); time.sleep(.5)
    pon_fogon(); da('minecraft:porkchop 6')
    for _ in range(6): clic()
    da(K); mira(); agachado(); da('minecraft:beef 16'); mira(151.05); clic()
    do('screenshot ' + S + 'fogon_y_sarten.png'); time.sleep(.5)
    for nombre, base in (('fogón encendido', f'{F}[lit=true,facing=north]'), ('hoguera', 'minecraft:campfire'), ('magma', 'minecraft:magma_block')):
        pon_sarten(base); llena(); v = mide(5, Q, 45)
        pasos = [y - x for x, y in zip(v, v[1:])]
        vale(f'5 filetes sobre {nombre}', len(v) == 5 and all(abs(p - 120) <= 15 for p in pasos), f'salen a los tics {v} ; pasos {pasos}', dict(suelo()))
    for nombre, base in (('piedra', 'minecraft:stone'), ('fogón apagado', f'{F}[lit=false,facing=north]'), ('hoguera apagada', 'minecraft:campfire[lit=false]')):
        pon_sarten(base); llena(); time.sleep(7)
        vale(f'sin calor ({nombre}) no cocina', entero('T', Q) == 0 and not suelo() and len(dentro(Q)) == 1, entero('T', Q), dict(suelo()))
    pon_sarten('minecraft:campfire'); llena(); time.sleep(2); vale('hoguera: soporte según etiqueta', True, 'bandeja' if es(f'{K}[support=true]', Q) else 'sin bandeja')
    da('minecraft:air'); mira(151.05); clic(); vale('mano vacía recoge la pila', not dentro(Q) and cuantos('minecraft:beef') >= 1, cuantos('minecraft:beef'))
    da('minecraft:stone'); mira(151.05); clic(); vale('lo que no se cocina no entra', not dentro(Q), dentro(Q))
    for nivel, tt in ((1, 80), (2, 60)):
        e = K + '[enchantments={"minecraft:fire_aspect":%d},damage=%d]' % (nivel, 10 * nivel)
        pon_sarten(f'{F}[lit=true,facing=north]', pila=e); llena()
        v = None; T = entero('TT', Q); v = mide(5, Q, 45); pasos = [y - x for x, y in zip(v, v[1:])]
        vale(f'aspecto ígneo {nivel}: {tt} tics', T == tt and len(v) == 5 and all(abs(p - tt) <= 12 for p in pasos), T, v, pasos)
        cmd('kill @e[type=item]'); cmd('clear @s'); cmd(f'setblock {Q} air destroy'); time.sleep(.6)
        t = c('data get entity @e[type=item,limit=1] Item')
        if 'skillet' not in t: t = c('data get entity @s Inventory')
        vale(f'rota conserva encanto {nivel} y desgaste', f'fire_aspect": {nivel}' in t and f'damage": {10*nivel}' in t, t[-200:])

if FASE == 'mano':
    prepara(); limpia(); cmd(f'setblock 29 150 39 {F}[facing=north,lit=true]')
    def manos(sart=K, comida='minecraft:beef 3'):
        cmd('clear @s'); cmd('kill @e[type=item]'); da(sart); da(comida, 'weapon.offhand'); do('look-at 28.5 153 45'); time.sleep(.3)
    manos(); t0 = tic(); do('mouse right down'); time.sleep(3)
    vale('empieza: saca un filete de la otra mano', 'count: 2' in mano('equipment.offhand') and 'Cooking' in mano(), mano()[-160:])
    while cuantos('minecraft:cooked_beef') == 0 and tic() - t0 < 300: time.sleep(.2)
    t = tic() - t0; do('mouse right up'); time.sleep(.8)
    vale('en la mano sale a los 120 tics', cuantos('minecraft:cooked_beef') == 1 and abs(t - 120) <= 30, t, mano()[-160:])
    vale('la sartén queda limpia', 'Cooking' not in mano(), mano()[-120:])
    vale('no se pierde ni un filete', cuantos('minecraft:beef') + cuantos('minecraft:cooked_beef') + sum(suelo().values()) == 3, cuantos('minecraft:beef'), cuantos('minecraft:cooked_beef'), dict(suelo()))
    time.sleep(.5); manos(); do('mouse right down'); time.sleep(2); do('mouse right up'); time.sleep(.6)
    vale('soltar antes devuelve', cuantos('minecraft:beef') == 3 and cuantos('minecraft:cooked_beef') == 0 and 'Cooking' not in mano(), cuantos('minecraft:beef'))
    cmd('setblock 29 150 39 air'); manos(); do('mouse right down'); time.sleep(1.5); do('mouse right up'); time.sleep(.3)
    vale('lejos del calor no cocina', 'count: 3' in mano('equipment.offhand') and 'Cooking' not in mano())
    da(K); da('minecraft:air', 'weapon.offhand'); do('look-at 28.5 150.0 40.5'); time.sleep(.2); clic()
    vale('sin agacharse no se coloca', es('minecraft:air', P))
    cmd('clear @s'); da(K); t = mano()
    vale('números del arma', True, c('attribute @s minecraft:attack_damage get')[-40:], c('attribute @s minecraft:attack_speed get')[-40:], c('attribute @s minecraft:attack_knockback get')[-40:])

if FASE == 'guarda':
    prepara(); pon_fogon(); da('minecraft:beef 3')
    for _ in range(3): clic()
    cmd('setblock 31 150 40 ' + F + '[facing=north,lit=true]'); cmd('setblock 31 151 40 ' + K)
    do('look-at 31.5 151.1 40.5'); cmd('tp @s 31.5 150 38.6 0 38'); time.sleep(.5); da('minecraft:chicken 4'); do('look-at 31.5 151.1 40.5'); time.sleep(.2); clic()
    print('guardado', dentro(P), tiempos(P), dentro('31 151 40'), entero('T', '31 151 40'))
    print('  datos', datos(P)[-600:])
if FASE == 'vuelve':
    time.sleep(2); a = dentro(P); b = dentro('31 151 40')
    print('al volver', a, tiempos(P), b, entero('T', '31 151 40'))
    print('  datos', datos(P)[-600:]); print('  datos2', datos('31 151 40')[-400:])
    vale('tras reabrir el fogón sigue con 3', len(a) == 3, a); vale('tras reabrir la sartén sigue', len(b) == 1 or suelo().get('minecraft:cooked_chicken'), b, dict(suelo()))
    cmd('tp @s 30 150 38.0 0 35'); do('look-at 30 151 40.5'); time.sleep(.6); do('screenshot ' + S + 'fogon_vuelve.png'); time.sleep(.5)

print('MAL:', mal if mal else 'nada')
