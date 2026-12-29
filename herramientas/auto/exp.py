# Fundidora de Tinkers' 1.1.2 montada con órdenes: melter sobre tanque de lava, grifo y mesa.
# Lo ejecuta melt.py (exec) con sys.argv[1] = partida. Define g, setup, lava, melt, cast y tank.
import re, sys, time
from g import G
g = G(sys.argv[1])

def c(x):
    r = g('command ' + x)
    return ' '.join(r.get('chat', [])) or str(r)

def setup():
    g('wait-for loaded --timeout 300'); c('tp @s 0.5 198 -2.5'); time.sleep(3)
    c('fill -3 198 -3 4 203 3 air'); c('fill -3 197 -3 4 197 3 stone'); c('tp @s 0.5 198 -2.5'); c('kill @e[type=item]')
    c('setblock 0 199 0 tconstruct:seared_fuel_tank'); c('setblock 0 200 0 tconstruct:seared_melter'); lava()

def lava():
    c('data merge block 0 199 0 {tank:[{id:"minecraft:lava",amount:4000}]}')

def tank():
    d = c('data get block 0 200 0').split('tank: [', 1)[-1].split(']', 1)[0]
    return [(int(a or d_), b or cc) for a, b, cc, d_ in re.findall(r'amount: (\d+), id: "([^"]+)"|id: "([^"]+)", amount: (\d+)', d)]

def melt(item, espera=120):
    """Los mB que salen, o ('no se funde',)."""
    c('data merge block 0 200 0 {tank:[],Items:[]}'); lava()
    r = c(f'item replace block 0 200 0 container.0 with {item}')
    if 'Replaced' not in r:
        return ('no se puede poner', r)
    for _ in range(espera):
        time.sleep(1)
        if tank() and f'"{item}"' not in c('data get block 0 200 0').split('Items:', 1)[-1]:
            return tank()[0][0]
    return ('no se funde',)

def cast(molde, donde='tconstruct:seared_table'):
    """(lo que sale o None, mB gastados)."""
    antes = sum(n for n, _ in tank())
    c('setblock 1 199 0 air'); c('setblock 1 200 0 air'); c('setblock 1 199 0 ' + donde)
    if molde:
        c(f'item replace block 1 199 0 container.0 with {molde}')
    c('setblock 1 200 0 tconstruct:seared_faucet[facing=east]'); time.sleep(0.5)
    r = g('interact 1 200 0')
    if not r.get('ok'):
        print(r)
    sale = None
    for _ in range(40):
        time.sleep(1)
        d = c('data get block 1 199 0').split('Items:', 1)[-1]
        m = re.search(r'Slot: 1b[^{}]*?id: "([^"]+)"|\{[^{}]*id: "([^"]+)"[^{}]*Slot: 1b', d)
        if m:
            sale = m.group(1) or m.group(2)
            break
        # Al hacer un molde, la mesa gasta la pieza y deja el molde en la ranura de entrada.
        m = re.search(r'Slot: 0b, id: "([^"]+_cast)"', d)
        if m and m.group(1) != molde:
            sale = m.group(1)
            break
    return (sale, antes - sum(n for n, _ in tank()))
