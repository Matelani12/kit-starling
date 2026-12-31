# silvestres.py botin|poner|mundo|mira MUNDO : plantas silvestres de un mod convertido (Farmer's Delight): su botín, `place
# feature`, generar trozos en varios biomas y, con el juego cerrado, mirar en los archivos de región dónde han salido solas.
import sys, re, time, json, zlib, struct, pathlib, collections
q = sys.argv[1]; MOD = 'farmersdelight'; PLANTAS = 'brown_mushroom_colony red_mushroom_colony sandy_shrub wild_beetroots wild_cabbages wild_carrots wild_onions wild_potatoes wild_rice wild_tomatoes'.split()

def mira(mundo):   # sin juego: se leen los .mca
    def nbt(b):
        i = [0]
        def lee(f): v = struct.unpack_from('>' + f, b, i[0]); i[0] += struct.calcsize(f); return v[0]
        def texto(): n = lee('H'); i[0] += n; return b[i[0] - n:i[0]].decode('utf-8', 'replace')
        def valor(t):
            if t in (1, 2, 3, 4, 5, 6): return lee(' bhiqfd'[t])
            if t == 7: n = lee('i'); i[0] += n; return None
            if t == 8: return texto()
            if t == 9: s, n = lee('b'), lee('i'); return [valor(s) for _ in range(n)]
            if t == 10:
                d = {}
                while (s := lee('b')): k = texto(); d[k] = valor(s)
                return d
            n = lee('i')
            if t == 11: i[0] += 4 * n; return None
            return [lee('Q') for _ in range(n)]
        lee('b'); texto(); return valor(10)
    hay, biomas, trozos = collections.defaultdict(collections.Counter), collections.Counter(), 0
    for f in pathlib.Path(mundo).glob('dimensions/minecraft/overworld/region/*.mca'):
        d = f.read_bytes()
        for k in range(1024):
            off = int.from_bytes(d[4 * k:4 * k + 3], 'big') * 4096
            if not off: continue
            n = int.from_bytes(d[off:off + 4], 'big'); t = nbt(zlib.decompress(d[off + 5:off + 4 + n]))
            if not str(t.get('Status', '')).endswith('full'): continue
            trozos += 1
            def abre(x, lado, minimo):   # los índices de una paleta, en una sección de lado³
                pal = x.get('palette', []); b = max(minimo, (len(pal) - 1).bit_length())
                if len(pal) < 2 or not x.get('data'): return pal, lambda i: 0
                return pal, lambda i: x['data'][i // (64 // b)] >> (i % (64 // b) * b) & ((1 << b) - 1)
            vistos = set()
            for sec in t.get('sections', []):
                bios, bio = abre(sec.get('biomes', {}), 4, 1); biomas.update(x.split(':')[1] for x in bios)
                pal, bl = abre(sec.get('block_states', {}), 16, 4)
                nombres = [p if isinstance(p, str) else p.get('Name') or p.get('id') or '' for p in pal]
                if not any(x.startswith(MOD + ':') for x in nombres): continue
                for i in range(4096):
                    nom = nombres[bl(i)]
                    if not nom.startswith(MOD + ':'): continue
                    x, y_, z = i & 15, i >> 8, i >> 4 & 15; p = nom.split(':')[1]
                    hay[p][bios[bio((y_ // 4) * 16 + (z // 4) * 4 + x // 4)].split(':')[1]] += 1; vistos.add(p)
            for p in vistos: hay[p]['*trozos'] += 1
    print('trozos', trozos, 'biomas', len(biomas), dict(biomas.most_common(14)))
    for p in PLANTAS: print(p, hay[p]['*trozos'], 'trozos; bloques por bioma donde está cada uno:', {k: v for k, v in hay[p].most_common() if k != '*trozos'})

if q == 'mira': mira(sys.argv[2]); sys.exit()
MODO, BIOMAS, SEGUNDOS, ESPERA = q, sys.argv[2:], 420, 12
sys.argv = ['x', '1']; exec(open('/home/user/lab/scripts/sim.py').read().split("if q=='cubo':")[0]); q = MODO
def cuenta(caja, b): return int((re.findall(r'filled (\d+)', c(f'fill {caja} minecraft:air replace {MOD}:{b}')) or [0])[0])
def cosas(): return sorted(re.findall(r'id: "([\w:]+)"', c('execute as @e[type=item] run data get entity @s Item')))
def tira(mano):
    cmd('kill @e[type=item]'); r = c(f'loot spawn 28.5 151 38.5 mine 28 150 42 {mano}'); time.sleep(.2)
    return re.findall(r'id: "([\w:]+)"', c('data get entity @e[type=item,limit=1] Item')) , r[-90:]
if q == 'botin':
    sala(); cmd('gamerule random_tick_speed 0')
    for p in ('wild_cabbages', 'wild_beetroots', 'wild_carrots', 'wild_onions', 'wild_potatoes', 'wild_tomatoes', 'sandy_shrub'):
        cmd('setblock 28 149 42 ' + ('minecraft:sand' if p in ('wild_cabbages', 'wild_beetroots', 'sandy_shrub') else 'minecraft:grass_block'))
        print(p, c(f'setblock 28 150 42 {MOD}:{p}')[-40:])
        for mano in ('minecraft:shears', 'minecraft:stick'):
            tot = collections.Counter()
            for _ in range(8):
                cmd('kill @e[type=item]'); cmd(f'loot spawn 28.5 151 38.5 mine 28 150 42 {mano}'); tot.update(cosas())
            print('  ', mano.split(':')[1], dict(tot))
if q == 'poner':
    sala(); cmd('gamerule random_tick_speed 0'); caja = '18 148 36 38 153 56'
    for p in PLANTAS:
        suelo = 'minecraft:sand' if p in ('wild_cabbages', 'wild_beetroots', 'sandy_shrub', 'wild_rice') else 'minecraft:mycelium' if 'mushroom' in p else 'minecraft:grass_block'
        cmd('fill 18 147 36 38 147 56 minecraft:stone'); cmd(f'fill 18 148 36 38 148 56 {suelo}'); cmd('fill 18 149 36 38 153 56 air')
        if p == 'wild_rice': cmd('fill 18 149 36 38 149 56 minecraft:water')
        y = 149; r = []
        for n in range(12): r.append(c(f'place feature {MOD}:{p} {22 + 4 * (n % 4)} {y} {40 + 4 * (n // 4)}')[-60:])
        print(p, 'colocadas', sum('Placed' in x or 'placed' in x.lower() for x in r), 'bloques', cuenta(caja, p), '' if any('lace' in x for x in r) else r[0])
if q == 'mundo':
    do('click-button Respawn'); time.sleep(.6); do('close'); cmd('gamemode spectator'); time.sleep(1)
    fin = time.time() + SEGUNDOS
    for bio in BIOMAS:
        cmd('execute in minecraft:overworld run tp @s 0 120 0'); r = c(f'locate biome minecraft:{bio}'); m = re.search(r'\[(-?\d+), (?:-?\d+|~), (-?\d+)\]', r)
        if not m: print(bio, 'no localizado', r[-80:]); continue
        x, z = int(m[1]), int(m[2])
        for dx, dz in ((0, 0), (384, 0), (0, 384), (384, 384)):
            if time.time() > fin: break
            cmd(f'tp @s {x + dx} 130 {z + dz}'); time.sleep(ESPERA)
        print(bio, x, z, flush=True)
        if time.time() > fin: break
    c('save-all')
