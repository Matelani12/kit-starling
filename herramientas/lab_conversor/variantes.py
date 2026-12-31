# Variantes, botín del trofeo y desaparición: `python3 -I -u scripts/variantes.py PROYECTO` con el mundo abierto.
import sys, re, json, random, time
F = json.load(open(sys.argv[1] + '/criaturas.json'))['criaturas']
SOLO = sys.argv[2:]; sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
def n(sel): r = c('execute if entity ' + sel); return int((re.findall(r'[Cc]ount: (\d+)', r) or [1 if 'passed' in r else 0])[0])
def arbol(s):
    s = s.replace('criatura::Condicion::', '').replace('&', '').replace('true', 'True')
    return re.sub(r'(Cerca|Colmena) \{(.*?)\}', lambda m: f'{m[1]}(' + re.sub(r'(\w+): ', r'\1=', m[2]) + ')', s)
# Probabilidad de que se cumpla en un sitio `s`.
def evalua(txt, s):
    def todas(v): r = 1.0; [r := r * x for x in v]; return r
    atomo = lambda k: float(bool(s.get(k)))
    g = {'Todas': todas, 'Alguna': lambda v: 1 - todas([1 - x for x in v]), 'No': lambda x: 1 - x, 'Probabilidad': float, 'UnoDe': lambda k: 1 / k,
         'Bioma': lambda v: float(s['bioma'] in v or any(t in v for t in s['etiquetas'])), 'Luna': lambda a, b: float(a <= s['luna'] <= b),
         'Dia': atomo('dia'), 'Noche': float(not s['dia']), 'Cielo': atomo('cielo'), 'Some': lambda x: x, 'True': True,
         'Lluvia': lambda t: float(s['lluvia'] and (t is None or t == s['trueno'])), 'Altura': lambda a, b: float(a <= s['y'] <= b),
         'Oscurecido': lambda a, b: float(a <= s['oscuro'] <= b), 'LuzCielo': lambda a, b: float(a <= s['luz'] <= b),
         'Cerca': lambda bloques, fluidos, radio, cuantos: float(s.get('cerca') in [*bloques, *fluidos] and s['hay'] >= cuantos),
         'Colmena': lambda distancia, miel: atomo('colmena')}
    return eval(arbol(txt), g)
def esperado(t, s):
    azar = random.Random(1); cuenta = {}
    for _ in range(20000):
        hay = {}
        for v in t['variantes']:
            for cnd, pr in v['sale']:
                if azar.random() < evalua(cnd, s): hay[v['id']] = max(pr, hay.get(v['id'], -99))
        m = max(hay.values()); q = [k for k, p in hay.items() if p == m]; k = azar.choice(q); cuenta[k] = cuenta.get(k, 0) + 1
    return {k: v / 20000 for k, v in cuenta.items()}
BASE = dict(dia=True, cielo=True, lluvia=False, trueno=False, y=150, oscuro=0, luz=15, luna=1.0, bioma='minecraft:plains', etiquetas=[], hay=0)
NOCHE = dict(dia=False, oscuro=11)
def bio(b, *e): return dict(bioma=b, etiquetas=list(e))
SITIOS = {
 'dia': ({}, []), 'noche': (NOCHE, []), 'luna_nueva': (NOCHE | {'luna': 0.0}, ['time set 114000']),
 'lluvia': (dict(lluvia=True, oscuro=3), ['weather rain']), 'tormenta': (dict(lluvia=True, trueno=True, oscuro=5, dia=False), ['weather thunder']),
 'techo': (dict(cielo=False, luz=0), ['fill 27 148 37 33 154 43 minecraft:stone hollow']),
 'desierto': (bio('minecraft:desert'), []), 'pantano': (bio('minecraft:swamp'), []), 'jungla': (bio('minecraft:sparse_jungle', '#minecraft:is_jungle'), []),
 'helado': (bio('minecraft:frozen_ocean', '#minecraft:is_ocean'), []), 'isla': (bio('fishofthieves:tropical_island'), []),
 'coral': (NOCHE | bio('minecraft:warm_ocean', '#minecraft:is_ocean') | dict(cerca='#fishofthieves:coral_wildsplash_spawnable_on', hay=25), ['fill 28 148 38 32 148 42 minecraft:tube_coral_block']),
 'lava': (dict(cerca='#minecraft:lava', hay=1), ['setblock 33 149 40 minecraft:stone', 'setblock 33 150 40 minecraft:lava']),
 'magma': (NOCHE | dict(cerca='#fishofthieves:firelight_devilfish_warm_blocks', hay=1), ['setblock 32 149 40 minecraft:magma_block']),
 'amatista': (dict(cerca='#fishofthieves:amethyst_islehopper_spawnable_on', hay=25), ['fill 28 148 38 32 148 42 minecraft:amethyst_block']),
 'colmena': (dict(colmena=True), ['setblock 36 150 40 minecraft:bee_nest[honey_level=5]']),
 'hondo': (dict(y=-10, cielo=True), []),
}
PARES = [('dia', 'battlegill splashtail wrecker pondie'), ('noche', 'battlegill splashtail pondie plentifin stormfish wrecker ancientscale'), ('luna_nueva', 'ancientscale'),
    ('lluvia', 'plentifin'), ('tormenta', 'wrecker'), ('techo', 'stormfish battlegill'), ('desierto', 'battlegill'), ('pantano', 'wildsplash islehopper'),
    ('jungla', 'islehopper stormfish'), ('helado', 'wrecker wildsplash'), ('isla', 'wildsplash stormfish'), ('coral', 'wildsplash'), ('lava', 'devilfish'),
    ('magma', 'devilfish'), ('amatista', 'islehopper'), ('colmena', 'islehopper'), ('hondo', 'islehopper')]
def limpia():
    cmd('kill @e[type=!player]'); cmd('fill 26 147 36 36 155 44 minecraft:air'); cmd('fill 26 147 36 36 147 44 minecraft:stone')
sala(); cmd('gamerule max_entity_cramming 0'); cmd('gamerule spawn_mobs false'); cmd('gamerule advance_time false'); cmd('gamerule advance_weather false'); cmd('difficulty easy')
cmd('forceload add 0 0 63 63')
mal = 0; vistas = set()
for sitio, quienes in [p for p in PARES if not SOLO or p[0] in SOLO]:
    dif, pasos = SITIOS[sitio]; s = BASE | dif; y = s['y']
    limpia(); cmd('time set 6000' if s['dia'] or s['lluvia'] else 'time set 18000'); cmd('weather clear')
    cmd(f'fillbiome 16 {y-10} 24 47 {y+20} 55 {s["bioma"]}')
    if y < 0: cmd(f'fill 26 {y-2} 36 36 {y+4} 44 minecraft:air'); cmd(f'fill 26 {y-3} 36 36 {y-3} 44 minecraft:stone')
    for p in pasos: cmd(p)
    if y < 0: cmd('gamemode spectator'); cmd(f'tp @s 30 {y + 2} 36'); cmd('gamemode creative'); cmd(f'setblock 30 {y + 1} 36 minecraft:stone')  # cerca, para que no desaparezcan
    time.sleep(6 if sitio in ('lluvia', 'tormenta') else 1.5)
    for q in quienes.split():
        t = next(t for t in F if t['id'].endswith(':' + q)); cmd(f'kill @e[type={t["id"]}]')
        for _ in range(40): r = c(f'summon {t["id"]} 30.5 {y} 40.5 {{NoAI:1b}}')
        real = {v['id']: k for v in t['variantes'] if (k := n(f'@e[type={t["id"]},tag=v.{v["id"].replace(":", ".")}]'))}
        esp = esperado(t, s); vivos = n(f'@e[type={t["id"]}]'); cmd(f'kill @e[type={t["id"]}]')
        fuera = [k for k in real if k not in esp] + [k for k, p in esp.items() if abs(real.get(k, 0) - 40 * p) > 3.2 * (40 * p * (1 - p)) ** .5 + 1]
        mal += bool(fuera); vistas |= set(real)
        print(sitio, q, 'MAL' if fuera else 'ok', f'[{vivos}]', ' '.join(f'{k.split(":")[1]} {real.get(k, 0)}/{40 * p:.0f}' for k, p in sorted(esp.items())), fuera or '')
    cmd(f'fillbiome 16 {y-10} 24 47 {y+20} 55 minecraft:plains')
todas = {v['id'] for t in F for v in t['variantes'] if v['sale']}
print('parejas mal', mal, 'variantes vistas', len(vistas), 'de', len(todas), 'faltan', sorted(todas - vistas))
# Botín: 20 trofeos muertos a manos del jugador.
limpia(); cmd('time set 6000'); cmd('weather clear'); cmd('gamerule mob_drops true')
cuentas = []; normales = []
def muere(i, trofeo):
    for _ in range(80):
        cmd('kill @e[type=!player]'); cmd(f'summon {i} 30.5 148 40.5 {{NoAI:1b}}')
        if n(f'@e[type={i},tag=trofeo]') == trofeo: break
    cmd('kill @e[type=item]'); cmd(f'damage @e[type={i},limit=1] 100 minecraft:player_attack by @s'); time.sleep(.3)
    r = c('data get entity @e[type=item,limit=1,nbt={Item:{id:"' + i + '"}}] Item'); m = re.search(r'count: (\d+)', r); return int(m[1]) if m else 0
for k in range(20): cuentas.append(muere(F[k % len(F)]['id'], 1))
for k in range(5): normales.append(muere(F[k]['id'], 0))
print('botin trofeo', cuentas, 'normal', normales)
# Desaparición: a más de 64 bloques se van los sueltos y quedan los nombrados, persistentes o de cubo.
limpia(); i = next(t for t in F if t['nada'])['id']
def pon():
    cmd('kill @e[type=!player]')
    for k in range(6): cmd(f'summon {i} 30.5 148 40.5 {{Tags:["suelto"]}}')
    cmd(f'summon {i} 30.5 148 40.5 {{Tags:["nom"],CustomName:"Pepe"}}'); cmd(f'summon {i} 30.5 148 40.5 {{Tags:["pers"],PersistenceRequired:1b}}'); cmd(f'summon {i} 30.5 148 40.5 {{Tags:["de_cubo"]}}')
def quedan(): return {k: n(f'@e[type={i},tag={k}]') for k in ('suelto', 'nom', 'pers', 'de_cubo')}
cmd('gamemode creative'); cmd('tp @s 30 150 30'); pon(); time.sleep(3); print('cerca', quedan())
cmd('tp @s 30 150 140'); time.sleep(3); print('a 100', quedan())
cmd('forceload remove all')
