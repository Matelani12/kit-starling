# metas.py PROYECTO [fase]: cada criatura con objetivos propios (criaturas.json) caza lo que cazaba su original y nada más,
# no hace caso al hueso, pega o huye como el original, conserva la vida al recargar, respira bajo el agua y aparece sola.
# Fases: todo (por defecto) y vuelve (después de cerrar y reabrir el mundo).
import json, pathlib, re, sys, time
PRO = pathlib.Path(sys.argv[1]); FASE = sys.argv[2] if len(sys.argv) > 2 else 'todo'; sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
F = [t for t in json.loads((PRO/'criaturas.json').read_text())['criaturas'] if 'metas' in t]
corto = lambda i: i.split(':')[1]
def dato(sel, k): return re.sub(r'.*?data: ?', '', c(f'data get entity {sel} {k}'))
def num(t):
    m = re.findall(r'(-?\d+(?:\.\d+)?)[fdbs]?(?:"|\}|$| )', t.strip())
    return float(m[-1]) if m else float('nan')
def vida(s): return num(dato(s, 'Health'))
def maxima(s): return num(c(f'attribute {s} minecraft:max_health get'))
def pos(s): return [float(x) for x in re.findall(r'(-?\d+\.\d+)d', dato(s, 'Pos'))] or [float('nan')] * 3
def lejos(a, b): return ((a[0] - b[0]) ** 2 + (a[2] - b[2]) ** 2) ** .5
def limpia_(): cmd('kill @e[type=!player]'); time.sleep(.4); cmd('kill @e[type=!player]')
CELDA = {t['id']: (36 * (i % 4), 36 * (i // 4)) for i, t in enumerate(F)}
cmd('gamemode creative'); cmd('difficulty easy'); cmd('gamerule spawn_mobs false'); cmd('gamerule mob_griefing false'); cmd('time set midnight'); cmd('gamerule advance_time false')
cmd('forceload add -4 -4 124 92')
if FASE == 'vuelve':
    cmd('tp @s 40 170 36'); time.sleep(4)
    for t in F:
        s = f'@e[type={t["id"]},tag=g,limit=1]'; print('vuelve', corto(t['id']), 'vida', vida(s), 'max', maxima(s), 'de', t['metas']['vida'])
    limpia_()
    cmd('gamerule spawn_mobs true'); cmd('gamemode creative')   # aparición natural (mirando no cuenta)
    for b_ in ('minecraft:warm_ocean', 'minecraft:river', 'minecraft:ocean', 'minecraft:beach'):
        r = c(f'locate biome {b_}'); m = re.search(r'\[(-?\d+), (-?\d+|~), (-?\d+)\]', r)
        if not m: print(b_, 'no se encuentra', r[-80:]); continue
        cmd(f'tp @s {m[1]} 63 {m[3]} 0 45'); time.sleep(10); cmd('tick rate 500'); time.sleep(25); cmd('tick rate 20'); time.sleep(2)
        hay = {corto(t['id']): (re.findall(r'[Cc]ount: (\d+)', c(f'execute if entity @e[type={t["id"]}]')) or ['0'])[0] for t in json.loads((PRO/'criaturas.json').read_text())['criaturas']}
        print('aparece', b_, {k: v for k, v in hay.items() if v != '0'} or 'ninguna')
    sys.exit()
# Celdas: suelo y paredes de piedra.
cmd('tp @s 40 170 36'); time.sleep(5); limpia_()
for i, (x, z) in CELDA.items():
    cmd(f'fill {x} 149 {z} {x+6} 153 {z+6} minecraft:stone'); cmd(f'fill {x+1} 150 {z+1} {x+5} 154 {z+5} minecraft:air')
cmd('fill 38 165 34 42 165 38 minecraft:glass')
PRESAS = {'oveja': ('sheep', ''), 'tortuga': ('turtle', ''), 'tortuguita': ('turtle', 'Age:-24000,'), 'zombi': ('zombie', ''),
    'ahogado': ('drowned', ''), 'ahogadito': ('drowned', 'IsBaby:1b,'), 'slime': ('slime', 'Size:0,'), 'araña': ('spider', ''),
    **{corto(p): (p, '') for t in F for m in t['metas']['caza'] if m[1] == 'Presa' for p in m[2] if not p.startswith('minecraft:')}}
def espera(t, nombre):
    especie, extra = PRESAS[nombre]; especie = especie if ':' in especie else 'minecraft:' + especie
    q = any(m[1] == 'Presa' and especie in m[2] for m in t['metas']['caza'])
    return q and (especie not in t['metas']['crias'] or nombre in ('tortuguita', 'ahogadito'))
tabla = {t['id']: [] for t in F}
for nombre, (especie, extra) in PRESAS.items():
    limpia_()
    for t in F:
        x, z = CELDA[t['id']]
        if corto(t['id']) == nombre: continue
        cmd(f'summon {t["id"]} {x+2.0} 150 {z+3.5} {{PersistenceRequired:1b}}')
        cmd(f'summon {especie} {x+4.5} 150 {z+3.5} {{{extra}NoAI:1b,Silent:1b,PersistenceRequired:1b,Tags:["p"],attributes:[{{id:"minecraft:max_health",base:200}}],Health:200f}}')
    time.sleep(12)
    for t in F:
        x, z = CELDA[t['id']]
        if corto(t['id']) == nombre: continue
        h = vida(f'@e[tag=p,x={x+3},y=150,z={z+3},distance=..4,limit=1]'); tope = next((x['metas']['vida'] for x in F if corto(x['id']) == nombre), 200)
        herida = not h >= tope
        if herida != espera(t, nombre): tabla[t['id']].append(f'{nombre}: {"la ataca" if herida else "no la ataca"} ({h}) MAL')
        elif herida: tabla[t['id']].append(f'{nombre}: caza')
    print('ronda', nombre, flush=True)
for t in F: print('presas', corto(t['id']), ', '.join(tabla[t['id']]) or 'no caza nada')
# Hueso, pelea, huida y huida de herido, de una en una.
limpia_(); cmd('fill 0 149 110 40 154 150 minecraft:stone'); cmd('fill 1 150 111 39 156 149 minecraft:air')
for t in F:
    s = f'@e[type={t["id"]},limit=1]'
    limpia_(); cmd('gamemode survival'); cmd('clear @s'); cmd('tp @s 20.5 150 128.5 0 40'); item('weapon.mainhand', 'minecraft:bone 16'); time.sleep(.3)
    cmd(f'summon {t["id"]} 20.5 150 130.0 {{NoAI:1b}}'); time.sleep(.5)
    for _ in range(6): do('look-at 20.5 150.2 130.0'); do('mouse right click'); time.sleep(.15)
    res = f'hueso {num(dato("@s", "SelectedItem.count")):.0f}/16 dueño {"sí" if "[I;" in dato(s, "Owner") else "no"} sentado {"sí" if "1b" in dato(s, "Sitting") else "no"}'
    limpia_(); cmd('clear @s'); cmd('effect give @s minecraft:instant_health 1 5'); cmd('tp @s 20.5 150 124.5 0 30')   # sin provocar, a 6
    cmd(f'summon {t["id"]} 20.5 150 130.5'); time.sleep(5); res += f' | quieto: a {lejos(pos(s), [20.5, 0, 124.5]):.1f} (6) jugador {vida("@s")}'
    for etiqueta, parte in (('sano', 1.0), ('herido', 0.3)):
        limpia_(); cmd('effect give @s minecraft:instant_health 1 5'); time.sleep(.3); cmd('tp @s 20.5 150 128.5 0 30')
        cmd(f'summon {t["id"]} 20.5 150 130.5'); time.sleep(.6)
        if parte < 1: cmd(f'data merge entity {s} {{Health:{t["metas"]["vida"] * parte}f}}')
        cmd(f'damage {s} 1 minecraft:player_attack by @s'); time.sleep(4)
        res += f' | {etiqueta}: a {lejos(pos(s), [20.5, 0, 128.5]):.1f} jugador {vida("@s")} max {maxima(s)}'
    print('pelea', corto(t['id']), res, flush=True)
# Bajo el agua, y una de cada para recargar.
limpia_(); cmd('gamemode creative'); cmd('tp @s 40 170 36')
for t in F:
    x, z = CELDA[t['id']]; cmd(f'fill {x+1} 150 {z+1} {x+5} 153 {z+5} minecraft:water'); cmd(f'summon {t["id"]} {x+3.5} 150 {z+3.5} {{Tags:["g"],PersistenceRequired:1b}}')
time.sleep(22)
for t in F:
    s = f'@e[type={t["id"]},tag=g,limit=1]'; print('agua', corto(t['id']), 'vida', vida(s), 'max', maxima(s), 'de', t['metas']['vida'])
