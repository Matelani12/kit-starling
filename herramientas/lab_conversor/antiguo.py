# antiguo.py PROYECTO : prueba en el juego un mod de 1.20 convertido: criaturas (vida, caja, huevo), comidas y recetas.
# Los valores esperados salen de lo que escribió el conversor; compararlos con el mod original se hace aparte.
import json, pathlib, re, sys, time
PRO = pathlib.Path(sys.argv[1]); sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0])
F = json.loads((PRO/'criaturas.json').read_text())['criaturas']; ns = F[0]['id'].split(':')[0]
def hay(sel): return 'passed' in c('execute if entity ' + sel)
def num(k, s='@s'): return float((re.findall(r'data: (-?[\d.]+)', c(f'data get entity {s} {k}')) or ['nan'])[0])
def mide(i, w, h):
    s = lambda f: hay(f'@e[type={i},{f},dx=0,dy=0,dz=0]')
    return s(f'x={30.5+w/2-0.015},y=150,z=40') and not s(f'x={30.5+w/2+0.015},y=150,z=40') and s(f'x=30,y={150+h-0.015},z=40') and not s(f'x=30,y={150+h+0.015},z=40')
SOLO = len(sys.argv) > 0 and __import__('os').environ.get('SOLO_COMIDA')
sala(); cmd('gamemode creative'); cmd('difficulty easy'); cmd('gamerule spawn_mobs false'); cmd('gamerule natural_health_regeneration false')
bien = 0
for k in [] if SOLO else F:
    i = k['id']; cmd('kill @e[type=!player]'); cmd(f'summon {i} 30.5 150 40 {{NoAI:1b,Rotation:[0f,0f]}}'); time.sleep(.6)
    v = num('Health', f'@e[type={i},limit=1]'); t = mide(i, *k['tam'][:2]); ok = v == k['atributos']['minecraft:max_health'] and t
    # el huevo, usado sobre el suelo
    cmd('kill @e[type=!player]'); cmd('clear @s'); item('weapon.mainhand', k['huevo']); time.sleep(.3); cmd('tp @s 28.5 150 40.5 -90 60'); time.sleep(.3)
    do('mouse right click'); time.sleep(.7); h = hay(f'@e[type={i}]'); bien += ok and h
    print(i.split(':')[1], 'vida', v, 'caja', 'ok' if t else 'MAL', 'huevo', 'ok' if h else 'MAL')
print('criaturas bien', bien, 'de', len(F))
cmd('kill @e[type=!player]'); cmd('tp @s 28.5 150 38.5 0 0'); foto('antiguo_sala')
cmd('gamemode survival')
for n in ('cooked_brown_crab', 'brown_crab', 'crab_cake', 'clam_chowder', 'marinated_crab'):
    fi = json.loads((PRO/f'carry/data/{ns}/sunrise/item/{n}.json').read_text())['components']['minecraft:food']
    cmd('clear @s'); cmd('effect clear @s'); cmd('effect give @s minecraft:hunger 60 255')
    for _ in range(120):
        time.sleep(.1)
        if num('foodLevel') <= 4: break
    cmd('effect clear @s'); time.sleep(.3); a, sa = num('foodLevel'), num('foodSaturationLevel'); item('weapon.mainhand', f'{ns}:{n}'); time.sleep(.4)
    do('mouse right down'); time.sleep(2.6); do('mouse right up'); time.sleep(.3)
    b, sb = num('foodLevel'), num('foodSaturationLevel'); ef = re.findall(r'id: "(?:\w+):(\w+)"', c('data get entity @s active_effects'))
    print(n, 'comida', a, '->', b, 'esperado +', fi['nutrition'], 'saturación', round(sa, 1), '->', round(sb, 1), 'esperado +', fi['saturation'], 'efectos', ef)
cmd('effect clear @s'); cmd('clear @s'); cmd('gamemode creative'); cmd('kill @e[type=!player]')
# recetas: horno, ahumador y autoensamblador (mesa de trabajo)
def pon(p, h, o): cmd(f'item replace block {p} container.{h} with {o}')
cmd('setblock 26 150 42 minecraft:furnace'); pon('26 150 42', 0, f'{ns}:brown_crab'); pon('26 150 42', 1, 'minecraft:coal')
cmd('setblock 27 150 42 minecraft:smoker'); pon('27 150 42', 0, f'{ns}:prawn'); pon('27 150 42', 1, 'minecraft:coal')
cmd('setblock 30 150 42 minecraft:crafter')
for h, o in enumerate((f'{ns}:brown_crab', 'minecraft:egg', 'minecraft:bread', 'minecraft:milk_bucket')): pon('30 150 42', h, o)
cmd('setblock 30 151 42 minecraft:redstone_block'); time.sleep(12)
for p, q in (('26 150 42', 'horno'), ('27 150 42', 'ahumador')): print(q, c(f'data get block {p} Items')[-200:])
print('mesa', c('data get entity @e[type=item,limit=1,nbt={Item:{id:"' + ns + ':crab_cake"}}] Item')[-120:])
