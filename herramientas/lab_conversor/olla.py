# olla.py FASE [PROYECTO] : olla de un mod convertido. FASE: recetas | basico | guarda | vuelve | fotos.
# Lee PROYECTO/ollas.json (lo que dice ollas.py), lo compara con el .jar y lo comprueba en el juego, ya abierto.
import sys, json, re, time, collections, zipfile
FASE = sys.argv[1]; PR = sys.argv[2] if len(sys.argv) > 2 else '/home/user/lab/tmp/t/f_fdolla'; JAR = '/home/user/lab/tmp/mods/fdolla/mod.jar'; sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
D = json.load(open(PR + '/ollas.json')); O = D['ollas'][0]; B = O['bloque']; ns, nombre = B.split(':'); mal = []
def vale(n, cond, *mas):
    print(('bien ' if cond else 'MAL  ') + n, *([] if cond else mas))
    if not cond: mal.append(n)
def si(x): return 'passed' in c('execute if ' + x).lower()
def datos(p): return c(f'data get block {p}')
def huecos(p):
    """{hueco: (objeto, cuántos)} de lo que hay dentro."""
    t = datos(p); m = re.search(r'Items: \[(.*?)\](?:, [a-zA-Z_:"]+:|\}$)', t); r = {}
    for x in re.findall(r'\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}', m[1] if m else ''):
        s = re.search(r'Slot: (\d+)', x); i = re.search(r'id: "([^"]+)"', x); n = re.search(r'count: (\d+)', x)
        if s and i: r[int(s[1])] = (i[1], int(n[1]) if n else 1)
    return r
def num(p, k):
    m = re.search(rf'\b{k}: (\d+)', datos(p)); return int(m[1]) if m else 0
def pon(p, h, i, n=1): return cmd(f'item replace block {p} container.{h} with {i} {n}')
def suelo():
    n = collections.Counter()
    for i, k in re.findall(r'\{(?=[^{}]*id: "([^"]+)")[^{}]*?count: (\d+)', c('execute as @e[type=item] run data get entity @s Item')): n[i] += int(k)
    return n
def cuantos(i):
    m = re.search(r'Found (\d+)', c(f'clear @s {i} 0')); return int(m[1]) if m else 0
def tic():
    return int(re.findall(r'(\d+)', c('time query gametime'))[-1])
def mira(y=150.3): do(f'look-at 28.5 {y} 40.1'); time.sleep(.2)
def clic(t=.6): do('mouse right click'); time.sleep(t)
def agachado(y=150.3): do('key shift down'); time.sleep(.5); mira(y); clic()   # agachado los ojos bajan: se vuelve a apuntar; do('key shift up'); time.sleep(.3)
def da(i, n=1): item('weapon.mainhand', f'{i} {n}'); time.sleep(.4)
P = '28 150 40'
def nueva(facing='north', abajo='minecraft:campfire', p=P):
    x, y, z = p.split(); cmd(f'setblock {p} minecraft:air'); cmd(f'setblock {x} {int(y)-1} {z} {abajo}'); cmd('kill @e[type=item]'); cmd(f'setblock {p} {B}[facing={facing}]')
def prepara():
    sala(); cmd('gamemode survival'); cmd('gamerule entity_drops true'); cmd('tp @s 28.5 150 38.4 0 25'); time.sleep(.8)

# ---- el .jar, leído aparte de ollas.py
z = zipfile.ZipFile(JAR)
def del_jar():
    r = {}
    for n in z.namelist():
        if re.fullmatch(r'data/[^/]+/recipe/.+\.json', n):
            d = json.loads(z.read(n))
            if d.get('type') == D['tipo']: r[n[5:-5]] = d
    return r
def etiqueta(e, visto=()):
    a, b = e.split(':'); f = f'data/{a}/tags/item/{b}.json'
    if f not in z.namelist() or e in visto: return []
    vs = [v if isinstance(v, str) else v['id'] for v in json.loads(z.read(f))['values']]
    return [y for v in vs for y in (etiqueta(v[1:], (*visto, e)) if v[0] == '#' else [v])]
# Lo que hay en el juego de las etiquetas que el mod no llena él solo.
DE_FUERA = 'egg bone cod salmon chicken porkchop beef mutton rabbit potato carrot beetroot brown_mushroom red_mushroom wheat milk_bucket sugar cocoa_beans apple kelp dried_kelp bread pumpkin ink_sac glow_berries sweet_berries honey_bottle'.split()
def planas(x):
    if isinstance(x, list): return [z_ for y in x for z_ in planas(y)]
    if isinstance(x, dict): return planas(x['ingredients'])
    return [x]
def candidatos(x):
    r = []
    for y in planas(x):
        r += [y] if y[0] != '#' else etiqueta(y[1:]) + ['@' + y]
    return r
_vale = {}
def uno(x):
    """Un objeto que sirva de ingrediente, comprobado en el juego."""
    propios = {f'{ns}:{p}' for p in PROPIOS}
    for y in candidatos(x):
        if y[0] == '@':
            e = y[1:]
            for v in [f'minecraft:{a}' for a in DE_FUERA] + sorted(propios):
                if (e, v) not in _vale:
                    item('weapon.offhand', v); _vale[e, v] = si(f'items entity @s weapon.offhand {e}')
                if _vale[e, v]: return v
        elif y.startswith('minecraft:') or y in propios: return y
    return None
PROPIOS = [n.split('/')[-1][:-5] for n in __import__('glob').glob(f'{PR}/carry/data/{ns}/sunrise/*/*.json')]
JUEGO = {f'minecraft:{a}': f'minecraft:{b}' for a, b in (('water_bucket', 'bucket'), ('lava_bucket', 'bucket'), ('milk_bucket', 'bucket'), ('honey_bottle', 'glass_bottle'), ('dragon_breath', 'glass_bottle'))}
def resto(i):
    f = f'{PR}/carry/data/{ns}/sunrise/item/{i.split(":")[1]}.json'
    try: r = json.load(open(f)).get('crafting_remainder') if i.startswith(ns + ':') else None
    except OSError: r = None
    return (r.get('id') if isinstance(r, dict) else r) or JUEGO.get(i)

def tabla():
    jar = del_jar(); mias = {r['id']: r for r in D['recetas']}; bien = 0
    for k, d in sorted(jar.items()):
        r = mias.get(k); res = d['result']
        if not r: print('MAL  falta', k, D['fuera'].get(k)); mal.append(k); continue
        esperado = d.get('container', {}).get('id') if isinstance(d.get('container'), dict) else d.get('container')
        mio = (len(r['entra']), r['sale'], r['cuantos'], r['tiempo'], r['exp'])
        suyo = (len(d['ingredients']), res['id'], res.get('count', 1), d.get('cookingtime', 200), d.get('experience', 0.0))
        ings = all(set(planas(a)) >= set(b) and b for a, b in zip(d['ingredients'], r['entra']))
        ok = mio == suyo and ings and (esperado is None or r['envase'] == esperado)
        bien += ok
        if not ok: print('MAL ', k, mio, suyo); mal.append(k)
    print(f'tabla: {bien} de {len(jar)} recetas iguales al .jar ({len(mias)} cargadas)')

if FASE == 'recetas':
    prepara(); tabla()
    lista = []
    for i, r in enumerate(D['recetas']):
        entra = [uno(x) for x in del_jar()[r['id']]['ingredients']]
        if None in entra: print('MAL  sin ingrediente para', r['id'], entra); mal.append(r['id']); continue
        p = f'{25 + 2 * (i % 7)} 150 {40 + 2 * (i // 7)}'; lista.append((p, r, entra))
    cmd('tp @s 31 156 38 0 60'); cmd('gamemode spectator'); time.sleep(.5)
    for p, r, entra in lista: nueva(abajo='minecraft:campfire', p=p)
    cmd('kill @e[type=item]'); ini = {}
    for p, r, entra in lista:
        for h, x in enumerate(entra): pon(p, h, x)
        ini[p] = tic()
    hecho = {}; fin = time.time() + 70
    while len(hecho) < len(lista) and time.time() < fin:
        for p, r, entra in lista:
            if p in hecho: continue
            h = huecos(p)
            if 6 in h or 8 in h: hecho[p] = (tic() - ini[p], h)
    bien = 0; restos = collections.Counter()
    for p, r, entra in lista:
        t, h = hecho.get(p, (None, {}))
        donde = 6 if r['envase'] else 8
        ok = t is not None and h.get(donde) == (r['sale'], r['cuantos']) and not any(i < 6 for i in h) and r['tiempo'] - 2 <= t <= r['tiempo'] + 45
        bien += ok
        for x in entra:
            if resto(x): restos[resto(x)] += 1
        print(('bien ' if ok else 'MAL  ') + r['id'].split('/')[-1], f'{t} tics (pide {r["tiempo"]})', f'{len(entra)} ingr', f'envase {r["envase"].split(":")[-1] or "-"}', '' if ok else f'{entra} -> {h}')
        if not ok: mal.append(r['id'])
    hay = suelo()
    print(f'cocinadas {bien} de {len(lista)}')
    print(f'     devuelto en el suelo {dict(hay)} de {dict(restos)} (el resto puede haber caído en una fogata)')

if FASE == 'basico':
    prepara()
    R = {r['id'].split('/')[-1]: r for r in D['recetas']}; J = del_jar()
    def mete(n, p=P):
        for h, x in enumerate(uno(x) for x in J[R[n]['id']]['ingredients']): pon(p, h, x)
    # sin calor
    for abajo in ('minecraft:smooth_stone', 'minecraft:campfire[lit=false]'):
        nueva(abajo=abajo); mete('mushroom_stew'); time.sleep(3)
        vale(f'sin calor no cocina ({abajo})', num(P, 'coccion') == 0 and 6 not in huecos(P), datos(P)[-200:])
    # pierde avance de 2 en 2 al quitar el fuego
    nueva(); mete('mushroom_stew'); time.sleep(4); a = num(P, 'coccion'); t0 = tic(); cmd('setblock 28 149 40 minecraft:smooth_stone'); b_ = num(P, 'coccion'); t1 = tic(); time.sleep(1.5); c_ = num(P, 'coccion'); t2 = tic()
    print(f'     avance {a} -> {b_} -> {c_} en {t2 - t1} tics')
    vale('sin fuego el avance baja de 2 en 2', a > 40 and abs((b_ - c_) - 2 * (t2 - t1)) <= 6 or (c_ == 0 and b_ < 2 * (t2 - t1) + 4), a, b_, c_)
    # conductor (tolva) sobre fuego, y magma
    for abajo, mas, si_ in (('minecraft:hopper', 'minecraft:campfire', True), ('minecraft:hopper', 'minecraft:smooth_stone', False), ('minecraft:magma_block', None, True)):
        cmd('setblock 28 148 40 ' + (mas or 'minecraft:smooth_stone')); nueva(abajo=abajo); mete('mushroom_stew'); time.sleep(1.5)
        vale(f'calor a través de {abajo} sobre {mas}: {si_}', (num(P, 'coccion') > 0 or 6 in huecos(P)) == si_, datos(P)[-200:])
    cmd('setblock 28 148 40 minecraft:smooth_stone')
    # servir con el cuenco en la mano
    nueva(); mete('mushroom_stew'); time.sleep(11); plato = R['mushroom_stew']['sale']
    vale('el plato espera dentro sin envase puesto', huecos(P).get(6) == (plato, 1) and 8 not in huecos(P), huecos(P))
    cmd('tp @s 28.5 150 38.4 0 25'); time.sleep(.5); da('minecraft:bowl', 2); mira(); clic()
    vale('con un cuenco en la mano se sirve', cuantos(plato) == 1 and cuantos('minecraft:bowl') == 1 and 6 not in huecos(P), huecos(P), cuantos(plato), cuantos('minecraft:bowl'), do('screen'))
    do('close'); cmd('clear @s')
    # cuenco en su hueco
    nueva(); mete('mushroom_stew'); pon(P, 7, 'minecraft:bowl', 3); time.sleep(11)
    vale('con cuencos en su hueco pasa a la salida', huecos(P).get(8) == (plato, 1) and huecos(P).get(7) == ('minecraft:bowl', 2), huecos(P))
    
    cmd('setblock 29 150 40 minecraft:comparator[facing=west]'); pon(P, 7, 'minecraft:bowl', 2); time.sleep(.8); vale('comparador', si('block 29 150 40 minecraft:comparator[powered=true]'), do('block 29 150 40'))
    cmd('setblock 29 150 40 minecraft:air')
    # ventana y mayús-clic
    do('click-button Respawn'); cmd('clear @s'); nueva(abajo='minecraft:smooth_stone'); cmd('item replace entity @s container.9 with minecraft:brown_mushroom 2'); cmd('item replace entity @s container.10 with minecraft:bowl 4')
    cmd('item replace entity @s container.11 with minecraft:red_mushroom 1'); time.sleep(.4); mira(); clic(1)
    print('     pantalla', str(do('screen'))[:200])
    for s in (9, 10, 11): do(f'click-slot {s} shift'); time.sleep(.4)
    h = huecos(P); vale('mayús-clic: ingredientes a sus huecos y cuencos al suyo', h == {0: ('minecraft:brown_mushroom', 2), 7: ('minecraft:bowl', 4), 1: ('minecraft:red_mushroom', 1)}, h)
    do('click-slot 307 shift'); time.sleep(.4); vale('mayús-clic desde la olla devuelve', 7 not in huecos(P) and cuantos('minecraft:bowl') == 4, huecos(P))
    cmd('setblock 28 149 40 minecraft:campfire'); time.sleep(11)
    vale('cocina con la ventana abierta', huecos(P).get(6) == (plato, 1), huecos(P))
    do('click-slot 306'); time.sleep(.4); vale('el hueco que enseña no se puede coger', huecos(P).get(6) == (plato, 1), huecos(P))
    pon(P, 7, 'minecraft:bowl'); time.sleep(.6); xp0 = c('experience query @s points'); do('click-slot 308 shift'); time.sleep(2); xp1 = c('experience query @s points')
    vale('sacar de la salida da experiencia', cuantos(plato) == 1 and int(re.findall(r'(\d+) exp', xp1)[0]) > int(re.findall(r'(\d+) exp', xp0)[0]), xp0, xp1, huecos(P))
    do('close')
    # lo que devuelven los ingredientes: se cuenta en cuanto salen, antes de que caigan al fuego
    for n, ing, deja in (('hot_cocoa', 'minecraft:milk_bucket', 'minecraft:bucket'), ('apple_cider', None, None)):
        nueva(); mete(n)
        if ing:
            i = next(k for k, x in enumerate(J[R[n]['id']]['ingredients']) if 'milk' in str(x)); pon(P, i, ing)
            cmd('gamerule entity_drops true'); time.sleep(10.6); hay = suelo(); vale(f'{ing} devuelve {deja}', hay[deja] == 1, dict(hay), huecos(P))
    cmd('setblock 28 149 40 minecraft:smooth_stone'); cmd('kill @e[type=item]')
    # agachado y sin nada: el asa
    nueva(); cmd('clear @s'); time.sleep(.4); mira(); agachado(); vale('agachado sin nada pone el asa', si(f'block {P} {B}[support=handle]'), do('block 28 150 40'))
    agachado(); vale('y la quita: queda la bandeja sobre fuego', si(f'block {P} {B}[support=tray]'), do('block 28 150 40'))
    nueva(abajo='minecraft:smooth_stone'); vale('sobre piedra, sin apoyo', si(f'block {P} {B}[support=none]'), do('block 28 150 40'))
    # colocarla a mano: bandeja sobre fogata, asa bajo un bloque, agua
    cmd(f'setblock {P} minecraft:air'); cmd('setblock 28 149 40 minecraft:campfire'); cmd('tp @s 28.5 150 39.6 0 45'); time.sleep(.6); da(B); do('look-at 28.5 149.44 40.5'); time.sleep(.2); clic()
    vale('puesta sobre fogata lleva bandeja', si(f'block {P} {B}[support=tray]'), do('block 28 150 40'))
    cmd('tp @s 28.5 150 38.4 0 25'); time.sleep(.5); cmd(f'setblock {P} minecraft:water'); cmd('setblock 28 150 41 minecraft:smooth_stone'); da(B); do('look-at 28.5 150.5 41.0'); time.sleep(.2); clic()
    vale('puesta en agua queda con agua', si(f'block {P} {B}[waterlogged=true]'), do('block 28 150 40'))
    cmd('setblock 28 150 41 minecraft:air'); cmd(f'setblock {P} minecraft:air')
    # tolvas
    nueva(); cmd('setblock 28 151 40 minecraft:hopper'); cmd('item replace block 28 151 40 container.0 with minecraft:brown_mushroom 1'); cmd('item replace block 28 151 40 container.1 with minecraft:red_mushroom 1')
    time.sleep(1.5); h = huecos(P); vale('la tolva de arriba mete ingredientes', {h.get(0), h.get(1)} == {('minecraft:brown_mushroom', 1), ('minecraft:red_mushroom', 1)}, h)
    cmd('setblock 28 151 40 minecraft:air'); cmd('setblock 27 150 40 minecraft:hopper[facing=east]'); cmd('item replace block 27 150 40 container.0 with minecraft:bowl 2'); time.sleep(1.5)
    vale('la tolva del lado mete el cuenco', huecos(P).get(7, ('', 0))[0] == 'minecraft:bowl', huecos(P))
    cmd('setblock 27 150 40 minecraft:air'); time.sleep(10); cmd('setblock 28 149 40 minecraft:hopper'); time.sleep(1.5)
    t = c('data get block 28 149 40'); vale('la tolva de abajo saca lo servido y nada más', plato in t and 'minecraft:bowl' not in t, t[-200:], huecos(P))
    cmd('setblock 28 149 40 minecraft:campfire')

if FASE == 'guarda':
    prepara(); cmd('gamemode survival'); plato = f'{ns}:beef_stew'
    nueva(); cmd(f'data merge block {P} {{envase:"minecraft:bowl",usadas:{{"{ns}/recipe/cooking/beef_stew":3}},Items:[{{Slot:6b,id:"{plato}",count:3}}]}}'); pon(P, 0, 'minecraft:carrot', 5); cmd('setblock 28 149 40 minecraft:smooth_stone'); time.sleep(.6)
    cmd('kill @e[type=experience_orb]'); cmd('experience set @s 0 points'); cmd('tp @s 28.5 150 35 0 20'); cmd(f'setblock {P} minecraft:air destroy'); time.sleep(.8)
    s = collections.Counter(x for x in (B, 'minecraft:carrot', plato) if 'passed' in c(f'execute if entity @e[type=item,nbt={{Item:{{id:"{x}"}}}}]').lower()); time.sleep(2.5); xp = c('experience query @s points')
    vale('al romper caen la olla y los ingredientes, no la comida', s == collections.Counter([B, 'minecraft:carrot']), dict(s))
    vale('y la experiencia pendiente', int(re.findall(r'(\d+) exp', xp)[0]) > 0, xp)
    it = c(f'data get entity @e[type=item,nbt={{Item:{{id:"{B}"}}}},limit=1] Item'); print('     objeto', it[-200:])
    vale('la olla lleva la comida y el envase', 'comida' in it and plato in it and 'envase' in it, it)
    cmd(f'item replace entity @s weapon.mainhand from entity @e[type=item,nbt={{Item:{{id:"{B}"}}}},limit=1] contents'); cmd('kill @e[type=item]'); time.sleep(.5)
    cmd('tp @s 28.5 150 39.6 0 45'); time.sleep(.6); print('     en la mano', c('data get entity @s SelectedItem')[-160:]); do('look-at 28.5 149.44 40.5'); time.sleep(.3); clic()
    h = huecos(P); vale('al colocarla vuelve la comida', h.get(6) == (plato, 3) and 'minecraft:bowl' in datos(P), h, datos(P)[-200:])
    cmd(f'setblock 28 149 40 minecraft:campfire'); pon(P, 7, 'minecraft:bowl', 2); time.sleep(.6); h = huecos(P)
    vale('y se sirve con los cuencos', h.get(8) == (plato, 2) and h.get(6) == (plato, 1), h)
    # para volver a abrir el mundo
    nueva(); pon(P, 0, 'minecraft:brown_mushroom'); pon(P, 1, 'minecraft:red_mushroom'); nueva(p='30 150 40'); cmd(f'data merge block 30 150 40 {{envase:"minecraft:bowl",Items:[{{Slot:6b,id:"{plato}",count:2}}]}}')
    time.sleep(11); print('     guardado', huecos(P), huecos('30 150 40'))

if FASE == 'vuelve':
    time.sleep(2); a, b_ = huecos(P), huecos('30 150 40')
    vale('al volver siguen la comida y el envase', a.get(6) == (f'{ns}:mushroom_stew', 1) or a.get(6, ('', 0))[0].endswith('mushroom_stew'), a)
    vale('la segunda también', b_.get(6) == (f'{ns}:beef_stew', 2) and 'minecraft:bowl' in datos('30 150 40'), b_)
    pon('30 150 40', 7, 'minecraft:bowl', 2); time.sleep(.8); vale('y se sirve', huecos('30 150 40').get(8) == (f'{ns}:beef_stew', 2), huecos('30 150 40'))

if FASE == 'fotos':
    prepara(); nueva(); cmd(f'setblock 30 150 40 {B}[facing=north]'); cmd('setblock 30 149 40 minecraft:campfire')
    cmd('tp @s 29.5 150 37.6 0 25'); time.sleep(4); do('key f1 tap'); time.sleep(.5); foto('fdolla_mundo'); do('key f1 tap')
    nueva(); cmd('tp @s 28.5 150 38.4 0 25'); time.sleep(.6); cmd('clear @s'); R = next(r for r in D['recetas'] if r['id'].endswith('/beef_stew')); cmd('setblock 30 150 40 minecraft:air')
    for h, x in enumerate(uno(x) for x in del_jar()[R['id']]['ingredients']): pon(P, h, x, 3)
    mira(); clic(1); time.sleep(6); foto('fdolla_ventana'); do('close')

print('fallos:', len(mal), mal[:12])
