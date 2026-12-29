# Fabrica en una mesa de trabajo de verdad, clic a clic. uso: craft.py NOMBRE [--foto prefijo] caso...
import sys, time, json
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from g import G
g = G(sys.argv[1]); foto = None; args = sys.argv[2:]
if args and args[0] == '--foto': foto, args = args[1], args[2:]
def c(x): return g('command ' + x)
V = 'prueba_veta:'; S = 'minecraft:stick'
CASOS = {
    'junta': [V+'tin_ingot', 'minecraft:leather'], 'clavo': [V+'tin_nugget', S], 'remache': [V+'tin_block', S],
    'malla': [V+'tin_plate', 'minecraft:string'], 'marco': [V+'sauco_planks', V+'tin_ingot'], 'tabla': [V+'sauco_log', 'minecraft:flint'],
    'palos': [V+'sauco_planks', None, None, V+'sauco_planks'],
    'o': [V+'tin_ore', 'minecraft:bone'], 'i': [V+'tin_ingot', 'minecraft:bone'], 'b': [V+'tin_block', 'minecraft:bone'],
    'mesa': [V+'sauco_planks', V+'sauco_planks', None, V+'sauco_planks', V+'sauco_planks'],
}
def preparar():
    g('close'); c('fill -3 199 -3 3 202 3 minecraft:air'); c('fill -3 199 -3 3 199 3 minecraft:stone')
    c('tp @s 0.5 200 -1.5'); c('setblock 0 200 0 minecraft:crafting_table'); c('gamemode survival'); c('kill @e[type=item]')
preparar()
for nombre in args:
    celdas = CASOS[nombre]; g('close'); c('clear @s'); tipos = []
    for i in celdas:
        if i and i not in tipos: tipos.append(i)
    for i in tipos: c(f'give @s {i} {celdas.count(i)}')
    time.sleep(1.2)
    for intento in range(5):
        r = g('interact 0 200 0'); time.sleep(0.8)
        if 'slots' in g('screen'): break
        print('reintento', r, flush=True); g('close'); preparar() if intento else time.sleep(3)
    hot = {s['item']: s['slot'] for s in g('screen')['slots'] if s.get('item') and s['slot'] < 9}
    for i in tipos:
        g(f'click-slot {hot[i]}')
        for n, x in enumerate(celdas):
            if x == i: g(f'click-slot {100+n} right')
        g(f'click-slot {hot[i]}')
    time.sleep(1.5)
    res = next((s for s in g('screen')['slots'] if s.get('slot') == 200), {})
    if foto: g(f'screenshot {foto}-{nombre}.png'); time.sleep(0.5)
    if res.get('item'):
        g('click-slot 200 shift'); time.sleep(1.2)
    g('close'); time.sleep(0.5)
    inv = g('inventory').get('counts', {})
    print(f"{nombre}: resultado={res.get('item')} x{res.get('count', 0)} inventario={json.dumps(inv)}", flush=True)
