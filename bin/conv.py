#!/usr/bin/env python3
"""Convierte los recursos de Tinkers' Construct 1.20.1 al formato de Starling 0.9.3 (26.3).
uso: conv.py TINKERS SALIDA VANILLA   (assets/ y data/ de SALIDA se rehacen enteros)"""
import json, glob, math, os, re, shutil, sys, collections, itertools
TC, OUT, VAN = sys.argv[1:4]
ROOTS = [TC + '/src/generated/resources', TC + '/src/main/resources']   # main gana, como en Gradle
NS = 'tconstruct'
COMPAT = set()          # materiales que solo existen con otro mod
LOG = collections.Counter()

def rd(p): return json.load(open(p, encoding='utf8'))
def wr(p, o):
    p = f'{OUT}/{p}'; os.makedirs(os.path.dirname(p), exist_ok=True)
    json.dump(o, open(p, 'w', encoding='utf8'), ensure_ascii=False, separators=(',', ':'))
def each(sub, ext='.json'):
    seen = {}
    for r in ROOTS:
        b = f'{r}/{sub}'
        for d, _, fs in os.walk(b):
            for f in fs:
                if f.endswith(ext): seen[os.path.relpath(f'{d}/{f}', b)[:-len(ext)]] = f'{d}/{f}'
    return dict(sorted(seen.items()))

for d in ('assets', 'data'): shutil.rmtree(f'{OUT}/{d}', ignore_errors=True)
for k, p in each('data/tconstruct/tinkering/materials/definition').items():
    if 'condition' in rd(p): COMPAT.add(k)

# ---------------------------------------------------------------- ids
RENAME = {'minecraft:grass': 'minecraft:short_grass', 'minecraft:scute': 'minecraft:turtle_scute',
          'minecraft:chain': 'minecraft:iron_chain'}
FORGE = {'forge:': 'c:'}
def rid(s):
    if not isinstance(s, str): return s
    h = s.startswith('#'); t = s[1:] if h else s
    if t.startswith('forge:'): t = 'c:' + t[6:]
    if not h: t = RENAME.get(t, t)
    return ('#' if h else '') + t

# ---------------------------------------------------------------- bloques
def props_of(p):
    d = rd(p); out = collections.defaultdict(set)
    for k in d.get('variants', {}):
        for kv in k.split(','):
            if '=' in kv: a, b = kv.split('='); out[a].add(b)
    def w(o):
        for k, v in o.items():
            if k in ('OR', 'AND'): [w(x) for x in v]
            else: out[k].update(str(v).split('|'))
    for m in d.get('multipart', []): w(m.get('when', {}))
    return out
STATES = {k: props_of(p) for k, p in each('assets/tconstruct/blockstates').items()}
FACING4, FACING6 = ['north', 'south', 'west', 'east'], ['north', 'east', 'south', 'west', 'up', 'down']
def enum(v): return {'type': 'enum', 'values': v}
BOOL = {'type': 'boolean'}
WOODS = ('greenheart', 'skyroot', 'bloodshroom', 'enderbark')

def block(b):
    """(plantilla, extra) de un bloque; None si no se declara como bloque."""
    st, x = STATES[b], {}
    P = x.setdefault('properties', {})
    def add(name, spec, default):
        x.setdefault('state_properties', {})[name] = spec; x.setdefault('default_state', {})[name] = default
    metal = 'minecraft:iron_block'
    seared = b.startswith(('seared', 'scorched', 'smeltery', 'foundry'))
    if b.endswith('_fluid'): return None
    if seared: P.update(hardness=2.5 if b.startswith('scorched') or b.startswith('foundry') else 3.0, resistance=9.0)
    # formas de vanilla
    for suf, tpl in (('_stairs', 'stairs'), ('_slab', 'slab'), ('_wall', 'wall')):
        if b.endswith(suf):
            wood = b.startswith(WOODS) or b.startswith(('blazewood', 'nahuatl'))
            return (f'minecraft:oak_{tpl}' if wood and tpl != 'wall' else f'minecraft:cobblestone_{tpl}', x)
    if b.endswith('_fence'): return ('minecraft:nether_brick_fence' if seared else 'minecraft:oak_fence', x)
    for suf in ('fence_gate', 'door', 'trapdoor', 'pressure_plate', 'button'):
        if b.endswith('_' + suf): return ('minecraft:oak_' + suf, x)
    if b.endswith('_sign'):
        w = next(w for w in WOODS if b.startswith(w)); kind = b[len(w) + 1:]
        x['wood_type'] = f'{NS}:{w}'
        if 'wall' in kind: x['item'] = False
        else: x['wall_block'] = f'{NS}:{w}_' + ('wall_hanging_sign' if 'hanging' in kind else 'wall_sign')
        return ('minecraft:oak_' + kind, x)
    if b.endswith(('_log', '_wood')): return ('minecraft:' + ('stripped_' if b.startswith('stripped') else '') + 'oak_' + b.rsplit('_', 1)[1], x)
    if b.endswith('_planks'): return ('minecraft:oak_planks', x)
    if b in ('blazewood', 'nahuatl'): P.update(hardness=2.0, light=7 if b == 'blazewood' else 0); return ('minecraft:oak_planks', x)
    if b.endswith('_pane') or b == 'gold_bars': return ('minecraft:iron_bars' if b in ('gold_bars', 'obsidian_pane') else 'minecraft:glass_pane', x)
    if 'tinted_glass' in b: return ('minecraft:tinted_glass', x)
    if 'glass' in b and not b.startswith('potted'): return ('minecraft:glass', x)
    if b.endswith('_leaves'): return ('minecraft:oak_leaves', x)
    if b.startswith('potted_'): x['item'] = False; return ('minecraft:potted_fern', x)
    if b.endswith('_slime_fern'): return ('minecraft:fern', x)
    if b.endswith('_slime_tall_grass'): return ('minecraft:short_grass', x)
    if b.endswith('_sapling'):
        if 'hanging' in st: return ('minecraft:mangrove_propagule', x)
        return ('minecraft:oak_sapling', x)
    if b.endswith('_slime_grass'):
        if not st: add('snowy', BOOL, 'false'); LOG['hierba sin nieve'] += 1
        else: add('snowy', BOOL, 'false')
        P['random_ticks'] = True
        P.update(hardness=2.0, sounds='minecraft:slime_block'); return ('minecraft:dirt', x)
    if b.endswith('_slime_dirt'): P.update(hardness=1.9, sounds='minecraft:slime_block'); return ('minecraft:dirt', x)
    if b.endswith('_slime_vine'):
        add('stage', enum(['start', 'middle', 'end']), 'start'); return ('minecraft:vine', x)
    if b.endswith('_congealed_slime'):
        x['shapes'] = {'default': [[0, 0, 0, 1, 15 / 16, 1]]}; P.update(hardness=0.5, sounds='minecraft:slime_block', friction=0.5); return ('minecraft:clay', x)
    if b in ('sky_slime', 'ender_slime', 'ichor_slime', 'blood_slime'): return ('minecraft:slime_block', x)
    if b.endswith('_enderbark_roots') or b == 'enderbark_roots': return ('minecraft:mangrove_roots', x)
    if b.endswith(('_crystal_block',)): return ('minecraft:amethyst_block', x)
    if b.startswith('budding_'): x['random_ticks'] = True; return ('minecraft:amethyst_block', x)
    for size in ('small', 'medium', 'large'):
        if b.startswith(size + '_') and b.endswith('_bud'): return (f'minecraft:{size}_amethyst_bud', x)
    if b.endswith('_cluster'): return ('minecraft:amethyst_cluster', x)
    if b == 'ichor_cake': x['shapes'] = {'properties': ['bites'], 'default': [[1 / 16, .5, 1 / 16, 15 / 16, 1, 15 / 16]], 'values': {str(i): [[(1 + 2 * i) / 16, .5, 1 / 16, 15 / 16, 1, 15 / 16]] for i in range(1, 7)}}
    if b.endswith('_cake'): return ('minecraft:cake', x)
    if b.endswith('_wall_head'): x['item'] = False; return ('minecraft:zombie_wall_head', x)
    if b.endswith('_head'): return ('minecraft:zombie_head', x)
    if b.endswith('_frame'): return None            # solo modelos del marco
    if b == 'glow':
        x['item'] = False; add('facing', enum(FACING6), 'down'); P.update(hardness=0.0, light=14)
        x['shapes'] = {'default': []}; x['occludes'] = False; return ('minecraft:stone', x)
    if b == 'cobalt_ore': P.update(hardness=10.0, resistance=6.0); return ('minecraft:nether_gold_ore', x)
    if b in ('grout', 'nether_grout'): P.update(hardness=3.0, friction=0.8); return ('minecraft:clay' if b == 'grout' else 'minecraft:soul_soil', x)
    if b == 'cheese_block': P['hardness'] = 1.5; return ('minecraft:honeycomb_block', x)
    if b == 'raw_cobalt_block': P.update(hardness=6.0, resistance=7.0); return ('minecraft:raw_iron_block', x)
    if b.endswith('_platform'):
        for s in FACING4 + ['up', 'down']: add(s, BOOL, 'false')
        x['occludes'] = False; return ('minecraft:copper_grate' if 'copper' in b else metal, x)
    if b == 'punji':
        for s in ('north', 'east', 'northeast', 'northwest'): add(s, BOOL, 'false')
        add('facing', enum(FACING6), 'down'); add('waterlogged', BOOL, 'false')
        a, b_, c = 0.1875, 0.8125, 0.375
        x['collision_shapes'] = {'default': []}; x['occludes'] = False
        x['shapes'] = {'properties': ['facing'], 'default': [[a, 0, a, b_, c, b_]], 'values': {'up': [[a, 1 - c, a, b_, 1, b_]], 'north': [[a, a, 0, b_, b_, c]], 'south': [[a, a, 1 - c, b_, b_, 1]], 'east': [[1 - c, a, a, 1, b_, b_]], 'west': [[0, a, a, c, b_, b_]]}}
        P.update(hardness=3.0); return ('minecraft:oak_planks', x)
    # formas de la fundición (las del código de Java, en dieciseisavos)
    def sh(boxes): return [[v / 16 for v in q] for q in boxes]
    if b.endswith('_faucet'):
        def ring(a): return sh(a)
        x['shapes'] = {'properties': ['facing'], 'default': ring([[4, 4, 10, 12, 6, 16], [4, 6, 10, 6, 10, 16], [10, 6, 10, 12, 10, 16]]), 'values': {
            'north': ring([[4, 4, 10, 12, 6, 16], [4, 6, 10, 6, 10, 16], [10, 6, 10, 12, 10, 16]]), 'south': ring([[4, 4, 0, 12, 6, 6], [4, 6, 0, 6, 10, 6], [10, 6, 0, 12, 10, 6]]),
            'west': ring([[10, 4, 4, 16, 6, 12], [10, 6, 4, 16, 10, 6], [10, 6, 10, 16, 10, 12]]), 'east': ring([[0, 4, 4, 6, 6, 12], [0, 6, 4, 6, 10, 6], [0, 6, 10, 6, 10, 12]]),
            'down': ring([[4, 10, 4, 6, 16, 12], [10, 10, 4, 12, 16, 12], [6, 10, 4, 10, 16, 6], [6, 10, 10, 10, 16, 12]])}}
    if b.endswith('_channel'):
        import itertools
        vals = {}
        for dn, n_, s_, w_, e_ in itertools.product(('false', 'true'), *[('none', 'in', 'out')] * 4):
            q = [[4, 4, 4, 12, 6, 12], [4, 6, 4, 6, 9, 6], [10, 6, 4, 12, 9, 6], [4, 6, 10, 6, 9, 12], [10, 6, 10, 12, 9, 12]]
            if dn == 'true': q += [[4, 2, 4, 6, 4, 12], [10, 2, 4, 12, 4, 12], [6, 2, 4, 10, 4, 6], [6, 2, 10, 10, 4, 12]]
            q += [[6, 6, 4, 10, 9, 6]] if n_ == 'none' else [[4, 4, 0, 12, 6, 4], [4, 6, 0, 6, 9, 4], [10, 6, 0, 12, 9, 4]]
            q += [[6, 6, 10, 10, 9, 12]] if s_ == 'none' else [[4, 4, 12, 12, 6, 16], [4, 6, 12, 6, 9, 16], [10, 6, 12, 12, 9, 16]]
            q += [[4, 6, 6, 6, 9, 10]] if w_ == 'none' else [[0, 4, 4, 4, 6, 12], [0, 6, 4, 4, 9, 6], [0, 6, 10, 4, 9, 12]]
            q += [[10, 6, 6, 12, 9, 10]] if e_ == 'none' else [[12, 4, 4, 16, 6, 12], [12, 6, 4, 16, 9, 6], [12, 6, 10, 16, 9, 12]]
            vals[f'{dn},{n_},{s_},{w_},{e_}'] = sh(q)
        x['shapes'] = {'properties': ['down', 'north', 'south', 'west', 'east'], 'values': vals, 'default': vals['false,none,none,none,none']}
    if b in ('seared_table', 'scorched_table'):
        x['shapes'] = {'default': sh([[0, 0, 0, 4, 10, 4], [12, 0, 0, 16, 10, 4], [0, 0, 12, 4, 10, 16], [12, 0, 12, 16, 10, 16], [0, 10, 0, 16, 15, 16], [0, 15, 0, 16, 16, 1], [0, 15, 15, 16, 16, 16], [0, 15, 1, 1, 16, 15], [15, 15, 1, 16, 16, 15]])}
    if b in ('seared_basin', 'scorched_basin'):
        x['shapes'] = {'default': sh([[0, 0, 0, 5, 2, 5], [11, 0, 0, 16, 2, 5], [0, 0, 11, 5, 2, 16], [11, 0, 11, 16, 2, 16], [0, 2, 0, 16, 4, 16], [0, 4, 0, 16, 16, 2], [0, 4, 14, 16, 16, 16], [0, 4, 2, 2, 16, 14], [14, 4, 2, 16, 16, 14]])}
    if b.endswith(('_table', '_basin')) and seared: add('has_item', BOOL, 'false')
    # máquinas y mesas
    tables = ('crafting_station', 'tinker_station', 'part_builder', 'modifier_worktable', 'tinkers_chest', 'part_chest', 'cast_chest', 'tinkers_anvil', 'scorched_anvil')
    base = 'minecraft:stone' if seared else metal
    if b in tables:
        base = 'minecraft:oak_planks' if b not in ('tinkers_anvil', 'scorched_anvil', 'cast_chest', 'modifier_worktable') else metal if 'anvil' in b else 'minecraft:stone'
        x['occludes'] = False; add('waterlogged', BOOL, 'false')
    if st.get('axis'): return ('minecraft:polished_basalt', x)
    for name, vals in sorted(st.items()):
        if name == 'facing':
            f = FACING6 if vals & {'up', 'down'} else FACING4
            if 'faucet' in b: f = FACING4 + ['down']
            add('facing', enum([v for v in f if v in vals]), 'north')
        elif vals <= {'true', 'false'}: add(name, BOOL, 'false')
        else: add(name, enum(sorted(vals)), 'none' if 'none' in vals else sorted(vals)[0])
    if any(k in b for k in ('tank', 'gauge', 'lantern', 'faucet', 'channel', 'basin', 'table', 'melter', 'alloyer', 'cannon', 'ladder', 'chute', 'duct', 'drain')):
        x['occludes'] = b.split('_', 1)[-1] in ('chute', 'duct', 'drain')
    if 'lamp' in b: P['light'] = 15
    return (base, x)

# recursos de versiones viejas que el original 3.12 ya no registra
GHOSTS = {'blood_bottle', 'blood_congealed_slime', 'blood_slime', 'blood_slime_ball', 'hard_spaghetti', 'soggy_spaghetti', 'nahuatl_fence_gate'}
BLOCKS = {}
for b in STATES:
    if b in GHOSTS: continue
    r = block(b)
    if r is None: continue
    tpl, x = r
    # nada de repetir propiedades que la plantilla ya tiene
    P = x.setdefault('properties', {})
    for k in ('occludes', 'random_ticks'):
        if k in x: P[k] = x.pop(k)
    if 'resistance' in P: P['explosion_resistance'] = P.pop('resistance')
    BLOCKS[b] = {'template': tpl, **{k: v for k, v in x.items() if v not in ({}, None)}}
# una propiedad que la plantilla ya trae no se puede declarar otra vez
behav = rd(VAN + '/registries.json') if os.path.exists(VAN + '/registries.json') else {}
VSTATE = {}
for f in glob.glob(VAN + '/assets/minecraft/blockstates/*.json'):
    VSTATE['minecraft:' + os.path.basename(f)[:-5]] = props_of(f)
for b, d in BLOCKS.items():
    for k in list(d.get('state_properties', {})):
        if k in VSTATE.get(d['template'], {}) or (k == 'waterlogged' and 'waterlogged' in json.dumps(VSTATE.get(d['template'], {}).keys().__repr__())):
            del d['state_properties'][k]; d['default_state'].pop(k, None)
    for k in ('state_properties', 'default_state'):
        if not d.get(k): d.pop(k, None)
    if b == 'cheese_block': d['components'] = {'minecraft:food': {'nutrition': 3, 'saturation': 2.4}, 'minecraft:consumable': {}}
    wr(f'data/{NS}/sunrise/block/{b}.json', d)

# ---------------------------------------------------------------- texturas
def is_compat_tex(n):
    m = re.search(r'_tconstruct_(.+)$', n)
    return bool(m) and any(m[1] == c or m[1].startswith(c + '_') for c in COMPAT)
TEX = set()
for r in ROOTS:
    b = f'{r}/assets/{NS}/textures'
    for d, _, fs in os.walk(b):
        rel = os.path.relpath(d, b)
        if rel.startswith('generator'): continue
        for f in fs:
            stem = f.split('.')[0]
            if is_compat_tex(stem): LOG['texturas de otros mods'] += 1; continue
            os.makedirs(f'{OUT}/assets/{NS}/textures/{rel}', exist_ok=True)
            shutil.copyfile(f'{d}/{f}', f'{OUT}/assets/{NS}/textures/{rel}/{f}')
            if f.endswith('.png'): TEX.add(f'{NS}:{rel}/{stem}')
for r in ROOTS:
    for sub in ('sounds', 'particles'):
        if os.path.isdir(f'{r}/assets/{NS}/{sub}'): shutil.copytree(f'{r}/assets/{NS}/{sub}', f'{OUT}/assets/{NS}/{sub}', dirs_exist_ok=True)
    if os.path.exists(f'{r}/assets/{NS}/sounds.json'): shutil.copy(f'{r}/assets/{NS}/sounds.json', f'{OUT}/assets/{NS}/sounds.json')

# ---------------------------------------------------------------- modelos
MODELS = each(f'assets/{NS}/models')
TOOLMODELS, OVERRIDES = {}, {}
def kid(c):
    tx = dict(c.get('textures', {}))
    while 'elements' not in c:
        p = c.get('parent', '')
        if p.split(':')[-1] == 'block/cube_all': return [{'from': [0, 0, 0], 'to': [16, 16, 16], 'faces': {f: {'texture': 'all', 'cullface': f} for f in ('down', 'up', 'north', 'south', 'west', 'east')}}], tx
        if not p.startswith(NS + ':') or p.split(':')[1] not in MODELS or 'loader' in c: return None
        c = rd(MODELS[p.split(':')[1]]); tx = {**c.get('textures', {}), **tx}
    return c['elements'], tx
def fix_model(name, m):
    if isinstance(m.get('model'), dict) and 'loader' in m and 'elements' not in m:   # mantle:retextured y parecidos
        inner = dict(m['model']); inner.setdefault('textures', {}).update(m.get('textures', {})); m = {**{k: v for k, v in m.items() if k not in ('model', 'loader')}, **inner}
    if m.get('loader') == 'forge:composite' and all(kid(c) for c in m['children'].values()) and len(m['children']) > 1:
        # bloques con un cuerpo dentro de otro translúcido: todas las piezas en un solo modelo
        ch = m.pop('children'); m.pop('loader'); els = []
        for n, c in ch.items():
            e, tx = kid(c)
            m.setdefault('textures', {}).update({f'{n}_{k}': v if not v.startswith('#') else f'#{n}_{v[1:]}' for k, v in tx.items()})
            for x in e: x = json.loads(json.dumps(x)); [f.update(texture=f"#{n}_{f['texture'].lstrip('#')}") for f in x['faces'].values()]; els.append(x)
        m['elements'] = els
    ld = m.pop('loader', None)
    if ld:
        LOG['cargador ' + ld] += 1
        if ld == 'forge:composite' or 'children' in m:
            ch = m.pop('children', {}); els = []; tx = dict(m.get('textures', {})); first = None
            for i, (n, c) in enumerate(ch.items()):
                c = fix_model(name, dict(c)); first = first or c.get('parent'); tx.update(c.get('textures', {})); els += c.get('elements', [])
            m['textures'] = tx
            if els: m['elements'] = els
            elif first and 'parent' not in m: m['parent'] = first
        for k in ('connection', 'fluid', 'capacity', 'nbt_key', 'variants', 'retextured', 'material', 'index', 'color', 'colors', 'gui', 'increments', 'flip_gas', 'emissive', 'cover_is_mask', 'layers', 'modifier_maps', 'modifier_roots', 'parts', 'large', 'offset', 'textures_small'): m.pop(k, None)
    if 'overrides' in m: OVERRIDES[name] = m.pop('overrides')
    m.pop('render_type', None)
    if 'parent' in m: m['parent'] = rid(m['parent'])
    m['textures'] = {k: v for k, v in m.get('textures', {}).items() if isinstance(v, str)}
    m['textures'] = {k: ('minecraft:' + v if ':' not in v and not v.startswith('#') else v) for k, v in m['textures'].items()}
    if not m['textures']: del m['textures']
    disp = m.get('display')
    if disp: m['display'] = {{'thirdperson': 'thirdperson_righthand', 'firstperson': 'firstperson_righthand'}.get(k, k): v for k, v in disp.items()}
    if 'parent' in m: m['parent'] = base(m['parent'])
    return m
def base(p):
    """los padres de Forge no están: su equivalente en vanilla"""
    return 'minecraft:item/' + ('handheld' if 'tool' in p else 'generated') if p.startswith(('c:', 'forge:')) else p
DONE = {}
for n, p in MODELS.items():
    raw = rd(p)
    if raw.get('loader') in ('tconstruct:tool', 'tconstruct:material'): TOOLMODELS[n] = json.loads(json.dumps(raw))
    DONE[n] = fix_model(n, raw)
def closed(n, seen=()):
    """el padre existe hasta vanilla"""
    m = DONE.get(n)
    if m is None or n in seen: return False
    par = m.get('parent')
    if not par or not par.startswith(NS + ':'): return True
    return closed(par[len(NS) + 1:], seen + (n,))
for n, m in DONE.items():
    if not closed(n): LOG['modelo sin padre'] += 1; m['parent'] = 'minecraft:block/cube_all'
    wr(f'assets/{NS}/models/{n}.json', m)

# herramientas y piezas: un mini-modelo por textura de material, y la capa la elige el código
TEXBY = collections.defaultdict(list)
for t in sorted(TEX):
    m = re.match(r'(.+?)_(tconstruct)_(.+)$', t[len(NS) + 1:])
    if m and t.startswith(NS + ':item/'): TEXBY[m[1]].append(m[3])
def leaf(tex, parent):
    n = 'item/m/' + (tex[len(NS) + 6:] if tex.startswith(NS + ':item/') else tex.split(':')[1])
    p = f'{OUT}/assets/{NS}/models/{n}.json'
    if not os.path.exists(p): wr(f'assets/{NS}/models/{n}.json', {'parent': parent, 'textures': {'layer0': tex}})
    return f'{NS}:{n}'
def merged(k, all_):
    v = all_[k]; p = v.get('parent')
    if p: v = {**merged(p.split(':')[-1].replace('#', '/'), all_), **{a: b for a, b in v.items() if a != 'parent'}}
    return v
_r = {k: rd(p) for k, p in each(f'assets/{NS}/tinkering/materials').items()}
RENDER = {}
for k in _r:
    if k.split('/')[0] in COMPAT: continue
    v = merged(k, _r); t = v.get('texture')
    RENDER[k] = {'color': v.get('color', 'FFFFFFFF'), **({'fallbacks': v['fallbacks']} if v.get('fallbacks') else {}),
                 **({'texture': re.sub(r'[^a-z0-9_]', '_', t.split(':')[-1])} if isinstance(t, str) else {}), **({'glow': v['luminosity']} if v.get('luminosity') else {})}
FALLBACKS = tuple(sorted({x for v in RENDER.values() for x in v.get('fallbacks', [])}))
# dibujos de los modificadores encima del objeto: los listados del original, además de las carpetas de texturas
_SPR = {k: rd(p) for k, p in each(f'assets/{NS}/tinkering/modifiers/sprites').items()}
TRIM_COLORS = ('iron', 'copper', 'gold', 'lapis', 'emerald', 'diamond', 'netherite', 'redstone', 'amethyst', 'quartz', 'resin')
# materiales de adorno del mod: registro, paleta y objeto que los da
TRIM_OWN = {}
for k, p in each(f'data/{NS}/trim_material').items():
    if k in COMPAT: continue
    v = rd(p); TRIM_OWN[k] = v['ingredient'].split(':')[-1]
    wr(f'data/{NS}/trim_material/{k}.json', {'description': v['description'], 'palette_id': f'{NS}:trim/{k}'})
    _d = f'{OUT}/assets/{NS}/textures/palettes/trim'; os.makedirs(_d, exist_ok=True)
    shutil.copy(next(q for q in (f'{r}/assets/{NS}/textures/trims/color_palettes/{k}.png' for r in ROOTS) if os.path.exists(q)), f'{_d}/{k}.png')
TRIM_ART = {f'trims/items/{x}_trim' for x in ('helmet', 'chestplate', 'leggings', 'boots')}
def trims(root): return {**{c: f'{root}_{c}' for c in TRIM_COLORS}, **{c: f'{root}_{NS}_{c}' for c in TRIM_OWN}}
def sprite_layers(v, par, put):
    if isinstance(v, str): v = {'texture': v}
    if isinstance(v, list): return [l for x in v for l in sprite_layers(x, par, put)]
    k = v.get('type', '').split(':')[-1]
    one = lambda tex, tint=None: [{'k': put(tex, par, tint)}] if tex and tex in TEX else []
    if k in ('crafted', 'trait'): return sprite_layers(v['model'], par, put)
    if k == '': return one(v.get('texture'))
    if k in ('dyed', 'potion'): return one(v.get('texture'), {'key': k})
    if k == 'fluid': return one(v.get('mask'), {'key': 'fluid'})
    if k == 'tank': return [{**l, 'tank': w} for w in ('full', 'partial') for l in one(v.get(w), {'key': 'fluid'})]
    if k == 'material_has_fallback':
        f = v['fallback']; f = f if isinstance(f, list) else [f]
        return [{**l, 'if': [f, v['index'], w]} for w in (True, False) for l in sprite_layers(v.get('if_true' if w else 'if_false') or [], par, put)]
    if k == 'banner':
        return [{'pick': 'banner', 'm': {t[len(v['prefix']):]: put(t, par, {'key': 'banner', 'of': t[len(v['prefix']):]}) for t in sorted(TEX) if t.startswith(v['prefix'])}}]
    if k in ('armor_trim', 'custom_trim'):
        root = v.get('root') or f"minecraft:trims/items/{v['slot']}_trim"; TRIM_ART.add(root)
        return [{'pick': 'trim', 'm': {c: put(t, par, None) for c, t in trims(root).items()}}]
    if k in ('persistent_material', 'slimeskull'):
        t = v['texture']; m = {x: put(f'{t}_tconstruct_{x}', par, None) for x in TEXBY.get(t[len(NS) + 1:], [])}
        if k == 'persistent_material' and t in TEX: m[''] = put(t, par, {'key': 'embellishment'})
        return [{'pick': 'embellishment' if k == 'persistent_material' else 'skull', 'm': m}]
    LOG['dibujo de modificador ' + k] += 1
    return []
def tool_node(n):
    raw = TOOLMODELS[n]; par = base(rid(raw.get('parent', 'minecraft:item/generated'))); tx = dict(raw.get('textures', {}))
    if raw.get('loader') == 'tconstruct:material': parts = [{'name': 'texture' if 'texture' in tx else next(iter(tx), 'texture'), 'index': raw.get('index', 0)}]
    else: parts = raw.get('parts') or [{'name': 'tool', 'index': -1}]
    out = []; tinted = {}
    for q in parts:
        t = tx.get(q['name'])
        if not t: continue
        e = {'index': q.get('index', -1)}
        # sin textura propia del material: la de reserva (metal, roca…) o la base, teñidas con su color
        tint = [{'type': f'{NS}:material', 'index': q.get('index', -1)}]
        for suf in ('',) + FALLBACKS:
            x = t + ('_' + suf if suf else '')
            if x in TEX: tinted[f"{len(out)}/{suf}"] = {'type': 'minecraft:model', 'model': leaf(x, par), 'tints': tint}
        for mat in TEXBY.get(t[len(NS) + 1:], []): e.setdefault('mats', {})[mat] = leaf(f'{t}_tconstruct_{mat}', par)
        out.append(e)
    mods = {}; roots = raw.get('modifier_roots') or []
    for root in roots if isinstance(roots, list) else roots.get('small', []):
        for t in TEX:
            if t.startswith(root) and '/' not in t[len(root):]: mods.setdefault(t[len(root):], leaf(t, par))
    keys = {}
    def put(tex, par, tint):
        i = json.dumps([tex, tint])
        if i not in keys:
            keys[i] = f'x/{len(keys)}'
            tinted[keys[i]] = {'type': 'minecraft:model', 'model': leaf(tex, par), **({'tints': [{'type': f'{NS}:data', **tint}]} if tint else {})}
        return keys[i]
    first, own = {}, {}
    for f in raw.get('modifier_maps') or []:
        f = _SPR.get(f.split(':')[-1]) or {}
        for k, v in f.get('constant', {}).items():
            if k not in first and (l := sprite_layers(v, par, put)): first[k] = {'mod': v.get('modifier', ''), 'l': l}
        for k, v in f.get('modifiers', {}).items():
            if k not in own and (l := sprite_layers(v, par, put)): own[k] = l
    draw = {'first': [first[k] for k in sorted(first)], 'mods': own}
    # la textura es la del arma entera: el original centra la pieza suelta
    dx, dy = raw.get('offset', [0, 0]); move = {'type': 'minecraft:composite', 'transformation': {'translation': [dx / 16, -dy / 16, 0], 'left_rotation': [0, 0, 0, 1], 'scale': [1, 1, 1], 'right_rotation': [0, 0, 0, 1]}} if dx or dy else {}
    node = {'type': f'{NS}:tool', 'parts': out, 'tinted': tinted, **({'mods': mods} if mods else {}), **({'draw': draw} if first or own else {})}
    return {**move, 'models': [node]} if move else node

ITEMS = {}
def model_node(n): return {'type': 'minecraft:model', 'model': f'{NS}:{n}'}
for n in [m[5:] for m in DONE if m.startswith('item/') and '/' not in m[5:] and m[5:] not in GHOSTS]:
    key = 'item/' + n
    if key in TOOLMODELS:
        node = tool_node(key); states = {}
        for o in OVERRIDES.get(key, []):
            m = o['model'].split(':')[-1]
            pred = '+'.join(f'{k.split(":")[-1]}={v:g}' for k, v in sorted(o['predicate'].items()))
            if m in TOOLMODELS: states[pred] = tool_node(m)
        if states: node = {**node, 'states': states}
    else: node = model_node(key)
    ITEMS[n] = node
for b in BLOCKS:
    if b not in ITEMS and BLOCKS[b].get('item', True): LOG['bloque sin modelo de objeto'] += 1

# ---------------------------------------------------------------- fluidos
src = open(f'{TC}/src/main/java/slimeknights/tconstruct/fluids/TinkerFluids.java', encoding='utf8').read()
FLUIDS = {}
for line in src.splitlines():
    m = re.search(r'FLUIDS\.register(\w*)\("(\w+)"', line)
    if not m: continue
    n = m[2]; num = lambda k, d: int((re.search(k + r'\((-?\d+)\)', line) or [0, d])[1])
    hot = 'hot(' in line
    f = {'temperature': num('temperature', 1000 if hot else 300), 'density': num('density', 2000 if hot else 1600 if 'slime(' in line else 1000),
         'viscosity': 10000 if hot else 1600 if 'slime(' in line else 1000, 'light_level': num('lightLevel', 0)}
    tj = each(f'assets/{NS}/mantle/fluid_texture').get(n)
    if tj:
        t = rd(tj); f['sprite'] = rid(t['still']); c = int(t.get('color', 'FFFFFFFF'), 16)
        if c != 0xFFFFFFFF: f['tint'] = c
        FLUIDS[n] = {'flowing': rid(t['flowing']), 'color': c}
    else: FLUIDS[n] = {}
    if n not in ('powdered_snow', 'potion'):
        f['world'] = {'tick_delay': num('tickRate', 30 if hot else 5), 'block': f'{NS}:{n}_fluid', 'drop_off': 2 if hot else 1}
    burn = re.search(r'createBurning\(MapColor\.\w+, \d+, (\d+), ([\d.]+)f', line)
    eff = re.search(r'MobEffectInstance\((MobEffects|TinkerEffects)\.(\w+)', line)
    FLUIDS[n].update(temp=f['temperature'], **({'burn': [int(burn[1]), float(burn[2])]} if burn else {}), **({'effect': eff[2].lower()} if eff else {}))
    wr(f'data/{NS}/sunrise/fluid/{n}.json', f)
for n in list(ITEMS):       # el cubo: vanilla dibuja el metal y una capa teñida; aquí se hornea la imagen
    if n.endswith('_bucket') and n[:-7] in FLUIDS: ITEMS[n] = {'type': 'neoforge:fluid_container', 'fluid': f'{NS}:{n[:-7]}', 'textures': {'particle': 'minecraft:item/bucket', 'base': 'minecraft:item/bucket', 'fluid': f'{NS}:item/bucket_mask'}}

if 'copper_can' in ITEMS: ITEMS['copper_can'] = {'type': 'neoforge:fluid_container', 'fluid': 'minecraft:empty', 'textures': {'particle': f'{NS}:item/copper_can', 'base': f'{NS}:item/copper_can', 'fluid': f'{NS}:item/copper_can_fluid'}}
from PIL import Image
_m = Image.new('RGBA', (16, 16))
for y, r in ((2, (7, 11)), (3, (4, 13)), (4, (3, 13)), (5, (3, 12)), (6, (5, 11)), (7, (5, 6)), (8, (5, 6)), (7, (9, 10))):
    for x_ in range(*r): _m.putpixel((x_, y), (255, 255, 255, 255))
_m.save(f'{OUT}/assets/{NS}/textures/item/bucket_mask.png')

# ---------------------------------------------------------------- etiquetas
DIRS = {'blocks': 'block', 'items': 'item', 'fluids': 'fluid', 'entity_types': 'entity_type'}
KNOWN = {'item': set(ITEMS) | set(BLOCKS), 'block': set(BLOCKS), 'fluid': set(FLUIDS) | {'flowing_' + f for f in FLUIDS}}
TAGS = {}
VITEM = set(rd(VAN + '/items.json')) if isinstance(rd(VAN + '/items.json'), dict) else set()
for ns in ('forge', 'c', 'minecraft', NS):
    for k, p in each(f'data/{ns}/tags').items():
        kind, _, path = k.partition('/')
        if kind == 'worldgen': kind, _, path = 'worldgen/' + path.split('/')[0], 0, path.split('/', 1)[1]
        kind = DIRS.get(kind, kind)
        if kind not in ('item', 'block', 'fluid', 'entity_type', 'damage_type', 'worldgen/biome', 'worldgen/structure'): continue
        vals = []
        for v in rd(p).get('values', []):
            opt = isinstance(v, dict); i = rid(v['id'] if opt else v)
            nsv = i.lstrip('#').split(':')[0]
            if nsv not in ('minecraft', 'c', NS): LOG['valor de etiqueta de otro mod'] += 1; continue
            if nsv == NS and not i.startswith('#') and kind in KNOWN and i.split(':')[1] not in KNOWN[kind]: LOG[f'etiqueta {kind} a id desconocido'] += 1; continue
            # lo de vanilla y lo convencional puede haber cambiado de nombre: que falte no invalida la etiqueta
            vals.append(i if nsv == NS and not i.startswith('#') and kind in ('item', 'block', 'damage_type') else {'id': i, 'required': False})
        key = (kind, ('c' if ns == 'forge' else ns) + ':' + path); cur = TAGS.setdefault(key, [])
        cur += [v for v in vals if v not in cur]
for (kind, name), vals in TAGS.items():
    ns, path = name.split(':'); wr(f'data/{ns}/tags/{kind}/{path}.json', {'values': vals})

# ---------------------------------------------------------------- recetas
def cond(c):
    """True/False si se sabe ya; None si depende de las etiquetas que haya al jugar"""
    t = c['type']
    if t.endswith('mod_loaded'): return c.get('modid') in ('minecraft', NS)
    if t == 'forge:true' or t == 'tconstruct:config': return True
    if t == 'forge:false': return False
    if t in ('forge:not', 'mantle:inverted'):
        v = cond(c.get('value') or c.get('condition') or {'type': '?'}); return None if v is None else not v
    if t in ('forge:and', 'forge:or', 'mantle:and', 'mantle:or'):
        vs = [cond(x) for x in c.get('values', c.get('conditions', []))]
        a = t.endswith('and')
        if (not a) in vs: return not a
        return None if None in vs else a
    if t == 'forge:item_exists': n, i = c['item'].split(':'); return n == 'minecraft' or (n == NS and i in KNOWN['item'])
    return None
def members(o):
    """los objetos y etiquetas que caben en un ingrediente, sin combinaciones"""
    if isinstance(o, list): return [m for x in o for m in members(x)]
    t = o.get('type', '')
    if t == 'forge:difference':
        no = set(members(o['subtracted']))
        # la mesa de trabajo es la única de vanilla
        if o['base'].get('tag') == 'forge:workbenches': return ['minecraft:crafting_table']
        out = []
        def walk(tag):
            for v in TAGS.get(('item', tag), []):
                i = v['id'] if isinstance(v, dict) else v
                if i.startswith('#'): walk(i[1:])
                elif i not in no and i not in out: out.append(i)
        walk(rid(o['base']['tag'])); return out
    if t == 'tconstruct:no_container': return members(o['match'])
    return [ingr(o)]
def ingr(o):
    if 'forge:difference' in json.dumps(o) or 'no_container' in json.dumps(o): return members(o)
    if isinstance(o, list):
        l = [ingr(x) for x in o]; return l[0] if len(l) == 1 else [x for x in l if isinstance(x, str) and not x.startswith('#')] or l[0]
    if 'item' in o: return rid(o['item'])
    if 'tag' in o: return '#' + rid(o['tag'])
    raise KeyError('ingrediente ' + str(o)[:80])
CUSTOM = {}
def recipe(k, r):
    for key in ('conditions', 'forge:conditions'):
        cs = r.pop(key, None)
        if cs:
            vs = [cond(c) for c in cs]
            if False in vs: LOG['receta de otro mod'] += 1; return
            r['_cond'] = [c for c, v in zip(cs, vs) if v is None]
            if not r['_cond']: del r['_cond']
    # el lingote y el bloque genéricos son para metales de otros mods, y de ésos no hay ninguno
    if k.startswith(('tools/parts/casting/fake_', 'tools/parts/fake_')): LOG['receta de otro mod'] += 1; return
    t = r['type']
    if t == 'forge:conditional':
        for i, e in enumerate(r['recipes']):
            v = [cond(c) for c in e['conditions']]
            if False not in v: return recipe(k, dict(e['recipe']))
        return
    if t == 'mantle:crafting_shaped_retextured': t = 'minecraft:crafting_shaped'
    if t == f'{NS}:crafting_shaped_materials' and 'fake_storage_block' not in json.dumps(r):
        for a, b in r['key'].items():
            if isinstance(b, list): r['key'][a] = [x for x in b if 'fake_' not in x.get('item', '')]
        wr(f'data/{NS}/recipe/{k}.json', json.loads(re.sub(r'"tag": "(forge:[^"]+)"', lambda m: f'"tag": "{rid(m[1])}"', json.dumps({x: y for x, y in r.items() if x != 'show_notification'}))))
    if t in (f'{NS}:crafting_overslime_modifier', f'{NS}:crafting_modifier_repair', f'{NS}:crafting_table_repair'):
        wr(f'data/{NS}/recipe/{k}.json', {'type': f'{NS}:crafting_tool', 'ingredient': r.get('ingredient', {'item': f'{NS}:repair_kit'})})
    if t.startswith('minecraft:') and '_cond' not in r:
        try:
            o = {'type': t}
            for f in ('category', 'group', 'pattern', 'experience', 'cookingtime', 'show_notification'):
                if f in r: o[f] = r[f]
            if 'key' in r: o['key'] = {a: ingr(b) for a, b in r['key'].items()}
            if 'ingredients' in r: o['ingredients'] = [ingr(b) for b in r['ingredients']]
            if 'ingredient' in r: o['ingredient'] = ingr(r['ingredient'])
            res = r['result']; res = {'item': res} if isinstance(res, str) else res
            o['result'] = {'id': rid(res['item'])}; c = res.get('count', r.get('count', 1))
            if c != 1: o['result']['count'] = c
            if 'nbt' in res:
                if set(res['nbt']) != {'display'}: raise KeyError('nbt')
                o['result']['components'] = {'minecraft:item_name': json.loads(res['nbt']['display']['Name'])}
            wr(f'data/{NS}/recipe/{k}.json', o); LOG['recetas vanilla'] += 1; return
        except KeyError as e: LOG[f'receta al núcleo por {str(e)[:40]}'] += 1
    CUSTOM.setdefault(t, {})[k] = {a: b for a, b in r.items() if a not in ('type', 'show_notification')}
for k, p in each(f'data/{NS}/recipes').items(): recipe(k, rd(p))

# ---------------------------------------------------------------- botín
class Skip(Exception): pass
def loot(o):
    if isinstance(o, list):
        out = []
        for x in o:
            try: out.append(loot(x))
            except Skip as e: LOG[f'botín sin {e}'] += 1
        return out
    if not isinstance(o, dict): return rid(o) if isinstance(o, str) and ':' in o else o
    for k in ('function', 'condition', 'type'):
        v = str(o.get(k, ''))
        if v.startswith(('mantle:', 'forge:', 'tconstruct:')): raise Skip(v)
    if o.get('function') == 'minecraft:copy_nbt': return {'function': 'minecraft:copy_custom_data', 'source': 'block_entity', 'ops': [{'source': 'tank', 'target': 'tank', 'op': 'replace'}]}
    if o.get('function') == 'minecraft:copy_name': return {'function': 'minecraft:copy_components', 'source': 'block_entity', 'include': ['minecraft:custom_name']}
    if o.get('function') == 'minecraft:looting_enchant':
        return {'function': 'minecraft:enchanted_count_increase', 'enchantment': 'minecraft:looting', 'count': o['count'], **({'limit': o['limit']} if 'limit' in o else {})}
    if o.get('condition') == 'minecraft:match_tool' and 'enchantments' in o['predicate']:
        return {'condition': 'minecraft:match_tool', 'predicate': {'predicates': {'minecraft:enchantments': [{'enchantments': e['enchantment'], 'levels': e['levels']} for e in o['predicate']['enchantments']]}}}
    if o.get('condition') == 'minecraft:match_tool':
        p = o['predicate']
        if 'tag' in p: return {'condition': 'minecraft:match_tool', 'predicate': {'items': '#' + rid(p['tag'])}}
        if 'items' in p: return {'condition': 'minecraft:match_tool', 'predicate': {'items': [rid(i) for i in p['items']]}}
        raise Skip('match_tool ' + str(p)[:30])
    return {k: loot(v) for k, v in o.items()}
for k, p in each(f'data/{NS}/damage_type').items(): wr(f'data/{NS}/damage_type/{k}.json', rd(p))
for k, p in each(f'data/{NS}/loot_tables').items():
    if k.startswith('blocks/') and k[7:] not in BLOCKS: continue
    try: wr(f'data/{NS}/loot_table/{k}.json', loot(rd(p)))
    except Skip as e: LOG[f'tabla sin {e}'] += 1

# ---------------------------------------------------------------- datos para el núcleo
# la definición `slime_chestplate` es la del objeto `slimy_chestplate`
def tree(sub): return {'slimy_chestplate' if sub == 'tool_definitions' and k == 'slime_chestplate' else k: rd(p) for k, p in each(f'data/{NS}/tinkering/{sub}').items()}
os.makedirs(f'{OUT}/src/gen', exist_ok=True)
def core(n, o): json.dump(o, open(f'{OUT}/src/gen/{n}.json', 'w', encoding='utf8'), ensure_ascii=False, separators=(',', ':'))
mats = {k: v for k, v in tree('materials/definition').items() if k not in COMPAT}
core('materials', {k: {'def': v, 'stats': tree_s.get(k, {}).get('stats', {}), 'traits': tree_t.get(k, {})} for tree_s, tree_t in [(tree('materials/stats'), tree('materials/traits'))] for k, v in mats.items()})
for n in ('tool_definitions', 'station_layouts', 'fluid_effects'): core(n, tree(n))
# los modificadores que el original define en Java, con los módulos que ya sabe leer el núcleo;
# los que no tienen módulo los trata `src/effects` por su nombre
def _t(k, **o): return {'type': f'tconstruct:{k}', **o}
def _tag(t): return {'type': 'mantle:tag', 'tag': f'tconstruct:modifiable/{t}'}
_sad = {'type': 'mantle:inverted', 'inverted_type': 'tconstruct:has_modifier', 'modifier': {'type': 'tconstruct:tag', 'tag': 'tconstruct:overslime_friend'}}
def _alone(t): return {'type': 'mantle:and', 'predicates': [_sad, _tag(t)]}
def _boost(stat, op, tool=None, **v): return _t('stat_boost', stat=f'tconstruct:{stat}', operation=op, **v, **({'tool': tool} if tool else {}))
_broad = _tag('broad'); _small = {'type': 'mantle:inverted', 'inverted_type': 'mantle:tag', 'tag': 'tconstruct:modifiable/broad'}
JAVA = {
    'overslime': {'priority': 150, 'level_display': 'tconstruct:no_levels', 'modules': [
        _boost('overslime', 'add', flat=50.0), _boost('attack_damage', 'multiply_base', _alone('melee'), flat=-0.1), _boost('mining_speed', 'multiply_base', _alone('harvest'), flat=-0.1),
        _boost('armor', 'add', _alone('armor'), flat=-0.5), _boost('velocity', 'multiply_base', _alone('ranged'), flat=-0.1),
        _t('durability_shield', color='00A0FF', cause={'type': 'mantle:inverted', 'inverted_type': 'tconstruct:tag', 'tag': 'tconstruct:durability/bypass_overslime'})]},
    'dual_wielding': {'level_display': 'tconstruct:no_levels', 'modules': [_t('volatile_flag', flag='tconstruct:duel_wielding'),
        _boost('attack_damage', 'multiply_all', _broad, flat=-0.3), _boost('attack_speed', 'multiply_all', _broad, flat=-0.1),
        _boost('attack_damage', 'multiply_all', _small, flat=-0.2), _boost('attack_speed', 'multiply_all', _small, flat=-0.2)]},
    'offhand_attack': {'level_display': 'tconstruct:no_levels', 'modules': [_t('volatile_flag', flag='tconstruct:duel_wielding')]},
    'ambidextrous': {'level_display': 'tconstruct:no_levels', 'modules': [_t('volatile_flag', flag='tconstruct:duel_wielding')]},
    'parrying': {'level_display': 'tconstruct:no_levels', 'modules': [_t('volatile_flag', flag='tconstruct:duel_wielding')]},
    'piercing': {'modules': [_boost('attack_damage', 'add', each_level=-0.5)]},
    'dwarven': {'priority': 85}, 'momentum': {'priority': 75}, 'conducting': {'priority': 90}, 'enderporting': {'priority': 45, 'level_display': 'tconstruct:no_levels'},
    'exchanging': {'priority': -32788, 'level_display': 'tconstruct:no_levels'}, 'tank_handler': {'priority': 300, 'level_display': 'tconstruct:no_levels'},
    **{k: {'level_display': 'tconstruct:no_levels'} for k in ('plague', 'strong_bones', 'self_destructive', 'energy_handler', 'creative_slot', 'stat_override')},
    **{k: {} for k in ('sinistral', 'bursting', 'wetting', 'lacerating', 'overworked', 'insatiable', 'olympic', 'wildfire', 'breathtaking', 'firebreath')},
}
_m = tree('modifiers')
for k, v in JAVA.items(): _m.setdefault(k, {'modules': [], **v})
core('modifiers', _m)
# efectos de estado: (categoría, color, atributo)
def _mod(a, v, op): return [{'attribute': a, 'id': f'{NS}:effect/{a.split(":")[1]}', 'amount': v, 'operation': op}]
EFFECTS = {
    'carry': ('neutral', 0xFFFFFF, _mod('minecraft:movement_speed', -.05, 'add_multiplied_total')),
    'experienced': ('beneficial', 0x82c873, _mod('tconstruct:experience_multiplier', .25, 'add_multiplied_base')), 'ricochet': ('neutral', 0x01cbcd, _mod('tconstruct:knockback_multiplier', .5, 'add_multiplied_base')),
    'enderference': ('harmful', 0xD37CFF, []), 'bouncy': ('beneficial', 0x71AC63, _mod('tconstruct:bouncy', 1.0, 'add_value')), 'double_jump': ('beneficial', 0xA99B87, _mod('tconstruct:jump_count', 1.0, 'add_value')),
    'antigravity': ('harmful', 0xff970d, _mod('minecraft:gravity', -2.0, 'add_multiplied_total')), 'returning': ('neutral', 0xa92dff, []), 'bleeding': ('harmful', 0xa80000, []), 'magnetic': ('beneficial', 0x720000, []),
    'self_destructing': ('harmful', 0x59D24A, _mod('minecraft:movement_speed', -.9, 'add_multiplied_total')), 'repulsive': ('beneficial', 0x727272, []), 'pierce': ('harmful', 0xD1D37A, _mod('minecraft:armor', -1.0, 'add_value')),
    'conductive': ('harmful', 0xF2D500, []), 'venom': ('harmful', 0xA2935E, []), 'helmet_charging': ('neutral', 0xFFFFFF, []), 'teleport_cooldown': ('harmful', 0xCC00FA, []), 'fireball_cooldown': ('harmful', 0xFC9600, []),
    'calcified': ('beneficial', 0xFFFFFF, []), **{f'momentum_{t}': ('beneficial', 0x60496b, []) for t in ('harvest', 'ranged', 'armor')}, 'insatiable_melee': ('beneficial', 0x9261cc, []), 'insatiable_ranged': ('beneficial', 0x9261cc, []), 'insatiable_armor': ('beneficial', 0x9261cc, _mod('minecraft:attack_damage', 1.0, 'add_value')),
}
for k, (c, rgb, mods) in EFFECTS.items(): wr(f'data/{NS}/sunrise/mob_effect/{k}.json', {'category': c, 'color': rgb, **({'attribute_modifiers': mods} if mods else {})})
def conv_tags(v, key=''):
    # los `forge:` que quedan son etiquetas: en 26.3 son `c:`
    if isinstance(v, dict): return {k: conv_tags(x, k) for k, x in v.items()}
    if isinstance(v, list): return [conv_tags(x, key) for x in v]
    if isinstance(v, str) and (key in ('tag', 'items', 'blocks', 'fluid') and v.startswith('forge:') or v in RENAME): return rid(v)
    return v
CUSTOM = conv_tags(CUSTOM)
core('recipes', CUSTOM)
def mean_color(f):
    from PIL import Image
    t = f"{OUT}/assets/{NS}/textures/{f.get('flowing', '').split(':')[-1]}.png"
    if not f.get('flowing', '').startswith(NS) or not os.path.exists(t): return {}
    im = Image.open(t).convert('RGBA'); px = [x for x in im.getdata() if x[3]]; c = f.get('color', 0xFFFFFFFF)
    return {'mean': sum((sum(x[i] for x in px) // len(px) * (c >> s & 255) // 255) << s for i, s in ((0, 16), (1, 8), (2, 0)))} if px else {}
core('fluids', {k: {**v, **mean_color(v)} for k, v in FLUIDS.items()})
_en = rd(f'{TC}/src/main/resources/assets/{NS}/lang/en_us.json') if os.path.exists(f'{TC}/src/main/resources/assets/{NS}/lang/en_us.json') else {}
for k, v in RENDER.items():
    if f"material.{NS}.{k.replace('/', '.')}.format" in _en: v['format'] = True
core('material_render', RENDER)
# etiquetas propias de materiales y modificadores (no son registros del juego): ya resueltas
def flat(kind):
    raw = {f'{NS}:{k}': v['values'] for k, v in tree(f'tags/{kind}').items()}
    def go(t, seen):
        out = []
        for e in raw.get(t, []):
            i = e if isinstance(e, str) else e['id']
            if i.startswith('#'): out += go(i[1:], seen | {t}) if i[1:] not in seen else []
            else: out.append(i)
        return out
    return {t: sorted(set(go(t, set()))) for t in raw}
_en2 = rd(f'{TC}/src/generated/resources/data/{NS}/tinkering/enchantments_to_modifiers.json')
_ic = json.loads(re.sub(r'^\s*//.*$', '', open(f'{TC}/src/main/resources/assets/{NS}/tinkering/modifier_icons.json').read(), flags=re.M))
_ic = {k: [v] if isinstance(v, str) else v for k, v in _ic.items() if isinstance(v, (str, list))}
_cl = rd(f'{TC}/src/main/resources/assets/{NS}/mantle/colors.json')['modifier.tconstruct']
core('ui', {'bartered': rd(f'{TC}/src/generated/resources/data/{NS}/tags/items/parts/bartered.json')['values'], 'enchants': {k: v for k, v in _en2.items() if not k.startswith('#')}, 'icons': _ic, 'colors': {k: int(v.lstrip('#')[-6:], 16) for k, v in _cl.items() if isinstance(v, str)}})
core('own_tags', {'modifiers': flat('modifiers'), 'materials': flat('materials')})

# ---------------------------------------------------------------- objetos e idiomas
BLOCKITEMS = {b for b, d in BLOCKS.items() if d.get('item', True)}
# comida y tamaños de pila de los registros de Java (`TinkerFood`, `TinkerCommons`, `TinkerFluids`, `TinkerGadgets`)
def food(n, sat, *fx, always=False, drink=None):
    c = {'minecraft:food': {'nutrition': n, 'saturation': round(n * sat * 2, 3), **({'can_always_eat': True} if always else {})}, 'minecraft:consumable': {}}
    if fx: c['minecraft:consumable'] = {'on_consume_effects': [{'type': 'minecraft:apply_effects', 'effects': [{'id': i, 'duration': t, 'amplifier': a, 'show_icon': True} for i, t, a in fx]}]}
    if drink:
        c['minecraft:consumable'].update({'animation': 'drink', 'sound': 'minecraft:entity.generic.drink', 'has_consume_particles': False}); c['minecraft:use_remainder'] = {'id': drink}
    return c
def egg(n):
    # el huevo teñido de 1.20 ya no existe: uno propio con los dos colores del original
    from PIL import Image
    a, b = {'sky_slime': (0x47eff5, 0xacfff4), 'ender_slime': (0x6300B0, 0xD37CFF), 'terracube': (0xAFB9D6, 0xA1A7B1)}[n[:-10]]
    rows = ['......####......', '.....######.....', '....########....', '....########....', '...##########...', '...##########...', '..############..', '..############..', '..############..', '..############..', '..############..', '...##########...', '....########....', '.....######.....']
    im = Image.new('RGBA', (16, 16))
    for y, r in enumerate(rows, 1):
        for x, c in enumerate(r):
            if c == '.': continue
            edge = any(not (0 <= x + i < 16 and 0 <= y - 1 + j < 14) or rows[y - 1 + j][x + i] == '.' for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)))
            spot = (x * 7 + y * 11) % 13 < 3 or (x // 2 + y // 2) % 4 == 0 and (x + y) % 5 < 3
            col = b if spot else a; f = .55 if edge else 1.12 - (x + y) * .018
            im.putpixel((x, y), tuple(min(255, int((col >> s & 255) * f)) for s in (16, 8, 0)) + (255,))
    os.makedirs(f'{OUT}/assets/{NS}/textures/item', exist_ok=True); im.save(f'{OUT}/assets/{NS}/textures/item/{n}.png')
    wr(f'assets/{NS}/models/item/{n}.json', {'parent': 'minecraft:item/generated', 'textures': {'layer0': f'{NS}:item/{n}'}})
def bottle(*fx): return {'max_stack_size': 16, 'crafting_remainder': 'minecraft:glass_bottle', 'components': food(0, 0, *fx, always=True, drink='minecraft:glass_bottle')}
EXTRA = {
    'bacon': {'components': food(4, .6)}, 'cheese_ingot': {'components': food(3, .4)},
    'jeweled_apple': {'components': food(4, 1.2, ('minecraft:haste', 1200, 0), ('minecraft:resistance', 2400, 0), always=True)},
    'earth_slime_bottle': bottle((f'{NS}:experienced', 2400, 0), ('minecraft:slowness', 2400, 1)), 'sky_slime_bottle': bottle((f'{NS}:ricochet', 2400, 0), ('minecraft:slowness', 2400, 1)),
    'ichor_slime_bottle': bottle(('minecraft:levitation', 200, 0), ('minecraft:slowness', 200, 1)), 'ender_slime_bottle': bottle((f'{NS}:enderference', 1200, 0), ('minecraft:slowness', 1200, 1)),
    'venom_bottle': bottle(('minecraft:strength', 600, 0), ('minecraft:poison', 250, 0)), 'magma_bottle': bottle(), 'blood_bottle': bottle(),
    'meat_soup': {'max_stack_size': 1, 'crafting_remainder': 'minecraft:bowl', 'components': {**food(8, .6), 'minecraft:use_remainder': {'id': 'minecraft:bowl'}}},
    'copper_can': {'max_stack_size': 16}, 'dragon_scale': {'rarity': 'rare'}, 'modifier_crystal': {'max_stack_size': 16, 'components': {'minecraft:enchantment_glint_override': True}},
    'piggy_backpack': {'max_stack_size': 16, 'components': {'minecraft:equippable': {'slot': 'chest', 'swappable': False}}},
    **{n: {'max_stack_size': 16} for n in ('glow_ball', 'efln_ball', 'quartz_shuriken', 'flint_shuriken', 'bamboo_armor_stand', 'bone_armor_stand', 'necrotic_bone_armor_stand', 'clear_armor_stand')},
    **{n: {'max_stack_size': 1} for n in ('materials_and_you', 'puny_smelting', 'mighty_smelting', 'tinkers_gadgetry', 'fantastic_foundry', 'encyclopedia')},
}
GENBUCKET = {f + '_bucket' for f in FLUIDS if f not in ('powdered_snow', 'potion')}
TOOLS = set(tree('tool_definitions'))
for n, node in sorted(ITEMS.items()):
    if n.endswith('_fluid') : continue
    if n in BLOCKS and n not in BLOCKITEMS or n.startswith('slimy_mud') or n == 'earth_slime_spawn_egg': continue
    wr(f'assets/{NS}/items/{n}.json', {'model': node})
    if n in BLOCKS or n in GENBUCKET: continue
    d = {'template': 'minecraft:stick'}
    if n in TOOLS:
        d['max_stack_size'] = {'arrow': 64, 'shuriken': 16, 'throwing_axe': 16, 'dagger': 2}.get(n, 1)
        if n == 'fishing_rod': d['template'] = 'minecraft:fishing_rod'
    if n.endswith('_spawn_egg'): d['template'] = 'minecraft:slime_spawn_egg'; egg(n)
    d.update(EXTRA.get(n, {}))
    for _k, _i in TRIM_OWN.items():
        if _i == n: d['components'] = {**d.get('components', {}), 'minecraft:provides_trim_material': f'{NS}:{_k}'}
    # el juego mira la ranura del objeto sin parchear para ponérselo con clic derecho o con un dispensador
    _slot = {'helmet': 'head', 'chestplate': 'chest', 'wings': 'chest', 'leggings': 'legs', 'boots': 'feet'}.get(n.rsplit('_', 1)[-1]) if n.split('_')[0] in ('plate', 'travelers', 'slime', 'slimy') else None
    if _slot: d = {**d, 'components': {**d.get('components', {}), 'minecraft:equippable': {'slot': _slot, 'equip_sound': f"{NS}:equip.{'travelers' if n.startswith('travelers') else 'slime' if n.startswith('slim') else 'plate'}"}}}
    wr(f'data/{NS}/sunrise/item/{n}.json', d)
for b in BLOCKITEMS - set(ITEMS):
    if os.path.exists(f'{VAN}/assets/minecraft/models/block/cube_all.json'):
        m = f'block/{b}' if f'block/{b}' in DONE else None
        if m: wr(f'assets/{NS}/items/{b}.json', {'model': model_node(m)})
        else: LOG['objeto de bloque sin modelo'] += 1
for k, p in each(f'assets/{NS}/lang').items():
    if k in ('en_us',) or k.startswith('es_') or k in ('de_de', 'fr_fr', 'pt_br', 'ru_ru', 'zh_cn', 'ja_jp', 'ko_kr', 'it_it', 'pl_pl'):
        l = {a: b.replace('%d', '%s') for a, b in rd(p).items() if isinstance(b, str)}
        if k.startswith('es_') or k == 'pt_br': l[f'item.{NS}.tool.format'] = '%2$s de %1$s'   # «Pico de Hierro»
        es = k.startswith('es_')
        if es: l = {**rd('bin/es_extra.json'), **l, f'block.{NS}.modifier_worktable': 'Mesa de modificadores'}   # lo que el original deja sin traducir
        l[f'setting.{NS}.always_stats'] = 'Mostrar siempre las estadísticas' if es else 'Always show tool stats'
        l[f'setting.{NS}.always_stats.tooltip'] = 'Enseña las estadísticas de herramientas y piezas sin mantener Shift. Útil en el teléfono.' if es else 'Shows tool and part stats without holding Shift. Handy on a phone.'
        wr(f'assets/{NS}/lang/{k}.json', l)
for p in each(f'assets/{NS}/blockstates').items():
    if p[0] in BLOCKS: wr(f'assets/{NS}/blockstates/{p[0]}.json', rd(p[1]))
wr('assets/minecraft/atlases/blocks.json', {'sources': [{'type': 'minecraft:directory', 'source': 'fluid', 'prefix': 'fluid/'}]})
# pestañas: cada objeto va a la del archivo de Java que lo registra
_JAVA = {t: ''.join(open(f'{TC}/src/main/java/slimeknights/tconstruct/{p}', encoding='utf8').read() for p in ps) for t, ps in {
    'general': ['shared/TinkerCommons.java', 'shared/TinkerMaterials.java', 'gadgets/TinkerGadgets.java'], 'tables': ['tables/TinkerTables.java'], 'smeltery': ['smeltery/TinkerSmeltery.java'],
    'world': ['world/TinkerWorld.java'], 'fluids': ['fluids/TinkerFluids.java'], 'tool_parts': ['tools/TinkerToolParts.java'], 'tools': ['tools/TinkerTools.java', 'tools/TinkerModifiers.java']}.items()}
_WORDS = {t: set(re.findall(r'"([a-z_0-9/]+)"', s)) for t, s in _JAVA.items()}
TABS = {t: [] for t in _WORDS}
for n in list(BLOCKITEMS) + [n for n in ITEMS if n not in BLOCKS]:
    if n.endswith('_fluid') or n in GENBUCKET and n not in ITEMS: continue
    best = max(((len(w), t) for t, ws in _WORDS.items() for w in ws if len(w) > 3 and (n == w or n.startswith(w + '_') or n.endswith('_' + w) or f'_{w}_' in n)), default=(0, 'general'))
    if n.endswith('_bucket') or n in GENBUCKET: best = (0, 'fluids')
    if n.endswith('_cast') or n.endswith('_sand_cast'): best = (0, 'smeltery')
    if best[1] == 'fluids' and not n.endswith(('_bucket', '_bottle', '_can', '_bowl', 'bottle')): best = (0, 'world' if 'slime' in n or 'ichor' in n else 'general')
    TABS[best[1]].append(n)
ICON = {'general': 'materials_and_you', 'tables': 'tinkers_anvil', 'smeltery': 'smeltery_controller', 'world': 'cobalt_ore', 'fluids': 'molten_cobalt_bucket', 'tool_parts': 'pick_head', 'tools': 'pickaxe'}
for t, l in TABS.items():
    l = [n for n in l if not n.startswith(('slimy_mud', 'fake_')) and n not in ('earth_slime_spawn_egg', 'creative_slot', 'modifier_crystal')]
    l = [n for n in sorted(l) if not (n in TOOLS or t == 'tool_parts' and n not in BLOCKS and not n.endswith('_cast'))]  # herramientas y piezas las pone el código, con materiales
    wr(f'data/{NS}/sunrise/creative_tab/{t}.json', {'title': f'itemGroup.{NS}.{t}', 'icon': f'{NS}:{ICON[t]}', 'items': [f'{NS}:{n}' for n in l]})
print('pestañas', {t: len(l) for t, l in TABS.items()})
def cp(a, b):
    os.makedirs(os.path.dirname(f'{OUT}/{b}'), exist_ok=True)
    shutil.copyfile(a, f'{OUT}/{b}')
# pantallas: las hojas enteras pasan al atlas de la interfaz, y los menús se declaran
for d in ('', 'tinker_pattern/', 'jei/', 'modifiers/', *(f'modifiers/{x}/' for x in ('armor', 'harvest', 'held', 'melee', 'ranged'))):
    g = f'{TC}/src/main/resources/assets/{NS}/textures/gui/{d}'
    for n in sorted(os.listdir(g)) if os.path.isdir(g) else []:
        if n.endswith('.png') and n not in ('advancement_background.png', 'crosshair.png'): cp(f'{g}{n}', f'assets/{NS}/textures/gui/sprites/{d}{n}')
# los iconos hechos con texturas de objeto propias, también al atlas de la interfaz
for i in {i for l in _ic.values() for i in l if i.startswith(f'{NS}:') and not i.startswith(f'{NS}:gui/')}: cp(f"{TC}/src/main/resources/assets/{NS}/textures/{i.split(':')[1]}.png", f"assets/{NS}/textures/gui/sprites/{i.split(':')[1]}.png")
wr(f'assets/{NS}/items/creative_slot.json', {'model': {'type': 'minecraft:select', 'property': 'minecraft:custom_model_data', 'index': 0, 'cases': [{'when': k, 'model': {'type': 'minecraft:model', 'model': f'{NS}:item/creative_slot_{k}'}} for k in ('upgrades', 'abilities', 'defense', 'souls')], 'fallback': {'type': 'minecraft:model', 'model': f'{NS}:item/creative_slot'}}})
for k, t in (('', 'slot/default'), ('_upgrades', 'slot/upgrade'), ('_abilities', 'slot/ability'), ('_defense', 'slot/defense'), ('_souls', 'materials/hollow_gem')):
    wr(f'assets/{NS}/models/item/creative_slot{k}.json', {'parent': 'minecraft:item/generated', 'textures': {'layer0': f'{NS}:item/{t}'}})
    cp(f'{TC}/src/main/resources/assets/{NS}/textures/item/{t}.png', f'assets/{NS}/textures/item/{t}.png')
# botín en las tablas del juego; las condiciones de configuración valen lo que por defecto
_inj = [d for p in sorted(glob.glob(f'{TC}/src/generated/resources/data/{NS}/mantle/loot_injectors/*.json')) for d in [rd(p)] if not any(c['type'] == 'forge:mod_loaded' for c in d.get('conditions', []))]
json.dump([{k: v for k, v in d.items() if k != 'conditions'} for d in _inj], open('src/gen/loot_injectors.json', 'w'), separators=(',', ':'))
MENUS = {
    'modifier_worktable': {'slots': 4, 'results': [3], 'data_slots': 1, 'player_equipment': True},
    'part_builder': {'slots': 57, 'results': [2], 'data_slots': 2, 'links': {'from': 3, 'count': 54}},
    'crafting_station': {'slots': 64, 'crafting': {'grid': 0, 'result': 9}, 'data_slots': 1, 'links': {'from': 10, 'count': 54}},
    'tinker_station': {'slots': 5, 'results': [4], 'data_slots': 1, 'player_equipment': True},
    'tinkers_anvil': {'slots': 7, 'results': [6], 'data_slots': 1, 'player_equipment': True},
    'melter': {'slots': 4, 'data_slots': 8, 'links': {'from': 3, 'count': 1}}, 'alloyer': {'slots': 0, 'data_slots': 5}, 'heater': {'slots': 1}, 'duct': {'slots': 1},
    'smeltery': {'slots': 252, 'results': [251], 'data_slots': 255}, 'foundry': {'slots': 252, 'results': [251], 'data_slots': 255},
    'tool_inventory': {'slots': 54, 'owned_slots': [64] * 54},
    'tool_crafting': {'slots': 10, 'owned_slots': [64] * 10, 'results': [9]},
    'tinkers_chest': {'slots': 64}, 'part_chest': {'slots': 256}, 'cast_chest': {'slots': 256},
}
for n, m in MENUS.items(): wr(f'data/{NS}/sunrise/menu/{n}.json', m)
# nombres de Forge 1.20 que en 26.3 se llaman de otro modo: alias, para no tocar las recetas
ALIAS = {'string': 'strings', 'leather': 'leathers', 'gunpowder': 'gunpowders', 'obsidian': 'obsidians', 'stone': 'stones', 'cobblestone': 'cobblestones',
         'sand/colorless': 'sands/colorless', 'sand/red': 'sands/red', 'dusts/prismarine': 'gems/prismarine', 'feather': 'feathers', 'gravel': 'gravels', 'netherrack': 'netherracks'}
for k in ('item', 'block'):
    for a, b in ALIAS.items():
        if k == 'item' or a in ('stone', 'cobblestone', 'obsidian', 'sand/colorless', 'sand/red', 'gravel', 'netherrack'):
            p = f'data/c/tags/{k}/{a}.json'
            if not os.path.exists(f'{OUT}/{p}'): wr(p, {'values': [{'id': '#c:' + b, 'required': False}]})
# `forge:glass` incluía el cristal de vanilla; en 26.3 es `c:glass_blocks`: se suma a lo del mod
for k in ('item', 'block'):
    for a in ('glass', 'glass/colorless', 'glass/tinted'):
        p = f'{OUT}/data/c/tags/{k}/{a}.json'
        if os.path.exists(p):
            with open(p) as fh: vals = json.load(fh)['values']
            v = {'id': '#c:glass_blocks' + a[5:], 'required': False}
            if v not in vals: wr(f'data/c/tags/{k}/{a}.json', {'values': vals + [v]})
for t, l in {'c/tags/item/storage_blocks/amethyst': ['amethyst_block'], 'c/tags/item/storage_blocks/quartz': ['quartz_block'], 'minecraft/tags/item/convertable_to_mud': ['dirt', 'coarse_dirt', 'rooted_dirt'],
             'minecraft/tags/item/music_discs': ['#c:music_discs'], 'minecraft/tags/item/trim_templates': sorted(n[:-5] for n in os.listdir(f'{VAN}/assets/minecraft/items') if n.endswith('_armor_trim_smithing_template.json'))}.items():
    if not os.path.exists(f'{OUT}/data/{t}.json'): wr(f'data/{t}.json', {'values': [v if v[0] == '#' else f'minecraft:{v}' for v in l]})
# ---------------------------------------------------------------- mundo: menas, geodas, árboles e islas
import gzip, struct, io
def bstate(o):
    if not isinstance(o, dict) or 'Name' not in o: return o
    pr = {k: v for k, v in (o.get('Properties') or {}).items()}
    return {'id': rid(o['Name']), 'properties': pr} if pr else rid(o['Name'])
def wg(o):
    """Formato 1.20.1 → 26.3 de una característica: sin `config`, estados en corto, uniformes planos."""
    if isinstance(o, list): return [wg(x) for x in o]
    if not isinstance(o, dict): return rid(o) if isinstance(o, str) and ':' in o else o
    if 'Name' in o: return bstate(o)
    t = o.get('type', '')
    if t == 'minecraft:simple_state_provider': b = bstate(o['state']); return {'id': b} if isinstance(b, str) else b
    if t == 'minecraft:randomized_int_state_provider': return {'type': 'minecraft:randomized_int', 'property': o['property'], 'source': wg(o['source']), 'values': wg(o['values'])}
    if t == 'minecraft:uniform' and isinstance(o.get('value'), dict): return {'type': t, **wg(o['value'])}
    return {k: wg(v) for k, v in o.items()}
def feature(o):
    c, t = o['config'], o['type']
    if t == f'{NS}:slime_tree':
        return {'type': t, 'leaves': c['leaves_provider']['state']['Name'], 'log': c['trunk_provider']['state']['Name'], 'vines': c['vines_provider']['state']['Name'] if c['has_vines'] else 'minecraft:air',
                'base_height': c['base_height'], 'random_height': c['random_height'], 'double': c['can_double_height']}
    if t == f'{NS}:slime_fungus':
        return {'type': t, 'hat': c['hat_state']['Name'], 'stem': c['stem_state']['Name'], 'decor': c['decor_state']['Name'], 'planted': c['planted'], 'base': c['valid_base'], 'through': c['replaceable_blocks']['tag']}
    c = wg(c)
    if t == 'minecraft:tree':
        c['decorators'] = [d for d in c['decorators'] if d['type'].startswith('minecraft:')]   # los decoradores propios no existen en 26.3
        for k in ('force_dirt', 'dirt_provider'): c.pop(k, None)
        c['below_trunk_provider'] = {'id': f'{NS}:ender_slime_dirt'}
        r = c.get('root_placer')
        if r: r.pop('root_variants', None); r['type'] = 'minecraft:mangrove_root_placer'
    return {'type': t, **c}
for k, p in each(f'data/{NS}/worldgen/configured_feature').items(): wr(f'data/{NS}/worldgen/feature/{k}.json', feature(rd(p)))
for k, p in each(f'data/{NS}/worldgen/placed_feature').items(): wr(f'data/{NS}/worldgen/placed_feature/{k}.json', rd(p))
for k, p in each(f'data/{NS}/worldgen/structure_set').items(): wr(f'data/{NS}/worldgen/structure_set/{k}.json', rd(p))
def neo(o):
    if isinstance(o, dict): return {k: neo(v) for k, v in o.items()}
    if isinstance(o, list): return [neo(x) for x in o]
    return o.replace('forge:', 'neoforge:', 1) if isinstance(o, str) and o.startswith('forge:') else rid(o) if isinstance(o, str) and o[:1] == '#' else o
for k, p in each(f'data/{NS}/forge/biome_modifier').items():
    if not k.startswith('spawn_'): wr(f'data/{NS}/neoforge/biome_modifier/{k}.json', neo(rd(p)))   # de los limos se encarga el código
def nbt_read(f):
    b = io.BytesIO(gzip.open(f).read())
    def u(s): return struct.unpack('>' + s, b.read(struct.calcsize('>' + s)))[0]
    def st(): return b.read(u('H')).decode()
    def t(k):
        if k in (1, 2, 3, 4, 5, 6): return u('bhiqfd'[k - 1])
        if k == 7: return b.read(u('i'))
        if k == 8: return st()
        if k == 9: e = u('b'); return [t(e) for _ in range(u('i'))]
        if k == 10:
            o = {}
            while (e := u('b')): n = st(); o[n] = t(e)
            return o
        return [u('iq'[k - 11]) for _ in range(u('i'))]
    k = u('b'); st(); return t(k)
# el molde es el de las islas de tierra; una letra por bloque: Tierra, césPed, arCilla, arEna, Agua, y las marcas Vid, Hierba, Árbol
LETTER = {'dirt': 'T', 'grass_block': 'P', 'clay': 'C', 'sand': 'E', 'water': 'A', f'{NS}:slime_vine': 'v', f'{NS}:slime_tall_grass': 'h', f'{NS}:slime_tree': 'a'}
SHAPES = []
for f in ('0x1x0', '2x2x4', '4x1x6', '8x1x11', '11x1x11'):
    d = nbt_read(f'{TC}/src/main/resources/data/{NS}/structures/islands/dirt/{f}.nbt'); sx, sy, sz = d['size']; g = ['.'] * (sx * sy * sz)
    for b in d['blocks']:
        n = d['palette'][b['state']]['Name'].split(':')[1]; x, y, z = b['pos']
        g[(y * sz + z) * sx + x] = LETTER[b['nbt']['metadata'] if n == 'structure_block' else n]
    SHAPES.append({'size': [sx, sy, sz], 'blocks': re.sub(r'(.)\1+', lambda m: f'{len(m[0])}{m[1]}', ''.join(g))})
S, D = f'{NS}:%s_congealed_slime', f'{NS}:%s_slime_dirt'
def pal(dirt, grass, clay, sand, water): return {'T': dirt, 'P': grass, 'C': clay, 'E': sand, 'A': water}
PALS = {'earth': [pal(D % x, f'{NS}:earth_{x}_slime_grass', D % 'earth', S % 'earth', f'{NS}:earth_slime_fluid') for x in ('earth', 'sky')],
        'sky': [pal(D % x, f'{NS}:sky_{x}_slime_grass', D % 'sky', S % 'sky', f'{NS}:sky_slime_fluid') for x in ('earth', 'sky')],
        'blood': [pal(D % 'ichor', f'{NS}:blood_ichor_slime_grass', 'minecraft:magma_block', S % 'ichor', f'{NS}:magma_fluid')],
        'ender': [pal(D % x, f'{NS}:ender_{x}_slime_grass', D % 'ender', S % 'ender', f'{NS}:ender_slime_fluid') for x in ('ichor', 'ender')],
        'dirt': [pal('minecraft:dirt', 'minecraft:grass_block', 'minecraft:clay', 'minecraft:sand', 'minecraft:water')]}
KIND = {}
for k, p in each(f'data/{NS}/worldgen/structure').items():
    o = rd(p); look = o['templates'][0]['data'].split('/')[1]; w = lambda l: [[rid(x['data']), x['weight']] for x in l]
    KIND[k] = {'sea': o['placement'] == 'sea', 'palettes': PALS[look], 'trees': w(o['trees']), 'grasses': w(o['grasses']), 'vines': o.get('vines')}
    wr(f'data/{NS}/worldgen/structure/{k}.json', {'type': o['type'], 'biomes': o['biomes'], 'spawn_overrides': {c: {**v, 'spawns': [{'type': {'sky_slime': 'minecraft:slime', 'ender_slime': 'minecraft:slime', 'terracube': 'minecraft:magma_cube'}.get(x['type'].split(':')[1], x['type']), 'weight': x['weight'], 'count': {'type': 'minecraft:uniform', 'min_inclusive': x['minCount'], 'max_inclusive': x['maxCount']}} for x in v['spawns']]} for c, v in o['spawn_overrides'].items()}, 'step': o['step'], 'island': k})
core('islands', {'shapes': SHAPES, 'kinds': KIND})
# ---------------------------------------------------------------- cómo se coloca cada herramienta al volar (contexto «thrown», que vanilla no tiene)
_TK = '/home/user/src/tinkers/src'
def thrown(p):
    f = next((x for x in (f'{_TK}/{s}/resources/assets/{NS}/models/{p}.json' for s in ('main', 'generated')) if os.path.exists(x)), None)
    if not f: return None
    d = rd(f); x = d.get('display', {}).get('tconstruct:thrown'); up = d.get('parent', '')
    return x['rotation'] + x['translation'] if x else thrown(up.split(':')[1]) if up.startswith('tconstruct:') else None
core('thrown', {k: x for k in sorted(tree('tool_definitions')) if (x := thrown(f'item/{k}'))})
# ---------------------------------------------------------------- armadura puesta: un aspecto por combinación de materiales
_ren = json.load(open(f'{OUT}/src/gen/material_render.json')); _mat = json.load(open(f'{OUT}/src/gen/materials.json')); _def = json.load(open(f'{OUT}/src/gen/tool_definitions.json'))
WORN = {  # grupo: capas (prefijo, índice de material); la primera va debajo
    'plate': [('plate/plating_', 0), ('plate/maille_', 1)], 'travelers': [('travelers/base_', None), ('travelers/cuirass_', 1), ('travelers/metal_', 0)],
    'slime': [('slime/', 1), ('slime/overlay_', 0)], 'slimeskull': [('slime/', 1)], 'slime_wings': [('slime/', 0)]}
# teñida: (capa que cambia, prefijo, final si el material es de tela o metal, final si no)
DYED = {'plate': (1, 'plate/maille_', '_metal', '_cloth'), 'travelers': (1, 'travelers/cuirass_', '_tconstruct_wool_white', ''), 'slime': (0, 'slime/overlay_', '_bone', '')}
def group_of(t): return 'slimeskull' if t == 'slime_helmet' else 'slime_wings' if t == 'slime_wings' else 'slime' if t.startswith('slim') else t.split('_')[0]
KINDS = {'armor': 'humanoid', 'leggings': 'humanoid_leggings', 'wings': 'wings'}
_T = f'{OUT}/assets/{NS}/textures'; WORN_USED = set()
def worn_layer(pre, mat, part):
    src, tint = f'tinker_armor/{pre}{part}', None
    if mat:
        r = _ren.get(mat.replace('#', '/')) or _ren.get(mat.split('#')[0]) or {}
        name = r.get('texture', f"{NS}_{re.sub(r'[^a-z0-9_]', '_', mat)}")
        opts = [(f'{src}_{name}', None)] + [(f'{src}_{x}', r.get('color')) for x in r.get('fallbacks', [])] + [(src, r.get('color'))]
        src, tint = next(((s, c) for s, c in opts if os.path.exists(f'{_T}/{s}.png')), (None, None))
    if not src or not os.path.exists(f'{_T}/{src}.png'): return None
    WORN_USED.add((src, KINDS[part]))
    # el color del material se mezcla en la textura: la capa teñible de vanilla queda para los tintes
    if tint and int(tint, 16) & 0xFFFFFF != 0xFFFFFF:
        from PIL import Image, ImageChops
        to = f"{src}_as_{re.sub(r'[^a-z0-9_]', '_', mat)}"; WORN_USED.discard((src, KINDS[part])); WORN_USED.add((to, KINDS[part]))
        if not os.path.exists(f'{_T}/{to}.png'):
            im = Image.open(f'{_T}/{src}.png').convert('RGBA'); c = int(tint, 16)
            ImageChops.multiply(im, Image.new('RGBA', im.size, (c >> 16 & 255, c >> 8 & 255, c & 255, 255))).save(f'{_T}/{to}.png')
        src = to
    return {'texture': f'{NS}:{src[13:]}'}
def dyed_layer(pre, end, part):
    src = f'tinker_armor/{pre}{part}{end}'
    if not os.path.exists(f'{_T}/{src}.png'): return None
    WORN_USED.add((src, KINDS[part]))
    return {'texture': f'{NS}:{src[13:]}', 'dyeable': {}}
def worn_files(name, base):
    wings = base.pop('wings'); base = {k: v for k, v in base.items() if v}
    if base: wr(f'assets/{NS}/equipment/{name}.json', {'layers': base})
    if wings: wr(f'assets/{NS}/equipment/wings/{name}.json', {'layers': {**base, 'wings': wings}})
_slots = collections.defaultdict(lambda: collections.defaultdict(set))
for t, d in _def.items():
    if t.rsplit('_', 1)[-1] not in ('helmet', 'chestplate', 'leggings', 'boots', 'wings'): continue
    for m in d['modules']:
        st = m.get('stat_types') or ([f'{NS}:plating_' + t.split('_')[1], f'{NS}:maille'] if m['type'].endswith('part_stats') else [])
        for i, s in enumerate(st):
            s = s['stat'] if isinstance(s, dict) else s
            for k, v in _mat.items():
                if s in v['stats']: _slots[group_of(t)][i].update([k] + [k + '#' + r.split('/')[1] for r in _ren if r.startswith(k + '/')])
for g, layers in WORN.items():
    for combo in itertools.product(*[sorted(_slots[g][i]) for i in sorted(_slots[g])]):
        base = {KINDS[p]: [x for x in (worn_layer(pre, combo[i] if i is not None else None, p) for pre, i in layers) if x] for p in KINDS}
        worn_files(f'{g}/' + '__'.join(c.replace('#', '_') for c in combo), base)
    if g not in DYED: continue
    at, pre, over, plain = DYED[g]
    for combo in itertools.product(*[[('over', over), ('plain', plain)] if i == at else [(x, x) for x in sorted(_slots[g][i])] for i in sorted(_slots[g])]):
        base = {KINDS[p]: [x for x in (dyed_layer(pre, combo[at][1], p) if i == at else worn_layer(q, combo[i][0] if i is not None else None, p) for q, i in layers) if x] for p in KINDS}
        worn_files(f'dyed/{g}/' + '__'.join(c[0].replace('#', '_') for c in combo), base)
_pal = {c: f'minecraft:trim/{c}' for c in TRIM_COLORS}; _own = {f'{NS}_{c}': f'{NS}:trim/{c}' for c in TRIM_OWN}
_src = lambda t, p: {'type': 'minecraft:paletted_permutations', 'palette_key': 'minecraft:trim_base', 'permutations': p, 'textures': sorted(t)}
ATLAS_TRIMS = [_src({x if ':' in x else 'minecraft:' + x for x in TRIM_ART}, _own), _src({x for x in TRIM_ART if x.startswith(NS)}, _pal)]
wr('assets/minecraft/atlases/items.json', {'sources': ATLAS_TRIMS})
for s, k in WORN_USED:
    os.makedirs(os.path.dirname(f'{_T}/entity/equipment/{k}/{s[13:]}'), exist_ok=True)
    shutil.copyfile(f'{_T}/{s}.png', f'{_T}/entity/equipment/{k}/{s[13:]}.png')
shutil.rmtree(f'{_T}/tinker_armor')
LOG['aspectos de armadura'] = sum(len(f) for _, _, f in os.walk(f'{OUT}/assets/{NS}/equipment'))
# ---- color de las plantas de limo: el mapa de 256×256 reducido a 64×64 y el tono de los objetos
from PIL import Image as _Img
FOLIAGE = {'earth': 0x8CD782, 'sky': 0x00F4DA, 'ichor': 0xd09800, 'ender': 0xa92dff, 'blood': 0xb80000}
with open(f'{OUT}/src/gen/foliage.bin', 'wb') as _f:
    for t in FOLIAGE:
        m = _Img.open(f'/home/user/src/tinkers/src/main/resources/assets/{NS}/textures/colormap/{t}_grass_color.png').convert('RGB')
        for y in range(64):
            for x in range(64): _f.write(bytes(m.getpixel((x * 4 + 2, y * 4 + 2))))
for n in sorted(os.listdir(f'{OUT}/data/{NS}/sunrise/block')):
    n = n[:-5]; q = f'{OUT}/assets/{NS}/items/{n}.json'
    if n.endswith(('_slime_grass', '_slime_leaves', '_slime_fern', '_slime_tall_grass', '_slime_vine')) and n.split('_')[0] in FOLIAGE and os.path.exists(q):
        j = json.load(open(q)); j['model']['tints'] = [{'type': 'minecraft:constant', 'value': FOLIAGE[n.split('_')[0]]}]
        json.dump(j, open(q, 'w'), separators=(',', ':'))
exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'books.py'), encoding='utf8').read(), 'books.py', 'exec'))
print(len(BLOCKS), 'bloques', len(ITEMS), 'objetos', len(FLUIDS), 'fluidos', {k: len(v) for k, v in CUSTOM.items()})
for k, v in LOG.most_common(): print(f'{v:6} {k}')

# ---------------------------------------------------------------- logros
_adv, _tools, _drop = {}, [], []
def _nbt(s):
    m = re.search(r'tank:\{Amount:(\d+),FluidName:"([^"]+)"', s)
    if m: return {'tank': [{'id': m[2], 'amount': int(m[1])}]}
    m = re.search(r'tic_materials:\[([^\]]*)\]', s)
    if m: return {'tc_materials': re.findall(r'"([^"]+)"', m[1])}
    return {}
def _have(i): return not i.startswith(f'{NS}:') or i.split(':')[1] in ITEMS or i.split(':')[1] in BLOCKS
def _stack(o):
    if 'type' in o: raise Skip(o['type'])
    out = {}
    if 'items' in o:
        l = [i for i in o['items'] if _have(i)]
        if not l: raise Skip('sin objeto')
        out['items'] = l[0] if len(l) == 1 else l
    if 'tag' in o: out['items'] = '#' + rid(o['tag'])
    if 'count' in o: out['count'] = o['count']
    if 'nbt' in o: out['predicates'] = {'minecraft:custom_data': _nbt(o['nbt'])}
    return out
def _pred(o):
    if o.get('type') == 'tconstruct:tool_stack': return o['predicate']
    if 'type' in o: return o
    if 'tag' in o: return {'type': 'mantle:tag', 'tag': rid(o['tag'])}
    return {'type': 'mantle:set', 'items': o['items']}
def _crit(adv, name, c):
    t, k = c['trigger'], c.get('conditions', {})
    if t == 'minecraft:inventory_changed' and any('type' in i for i in k['items']):
        _tools.append({'a': adv, 'c': name, 'i': [_pred(i) for i in k['items']]}); return {'trigger': 'minecraft:impossible'}
    if t == 'minecraft:inventory_changed': return {'trigger': t, 'conditions': {'items': [_stack(i) for i in k['items']]}}
    if t == 'minecraft:placed_block':
        b = k['location'][0]['block']
        if b.split(':')[1] not in BLOCKS: raise Skip(b)
        return {'trigger': t, 'conditions': {'location': {'type': 'minecraft:match_block', 'blocks': b}}}
    if t == 'minecraft:location': return {'trigger': t, 'conditions': {'player': {'type': 'minecraft:entity_properties', 'entity': 'this', 'predicate': {'minecraft:location': {'structures': k['player'][0]['predicate']['location']['structure']}}}}}
    if t == 'minecraft:player_interacted_with_entity': return {'trigger': t, 'conditions': {'entity': {'type': 'minecraft:entity_properties', 'entity': 'this', 'predicate': {'minecraft:entity_type': k['entity'][0]['predicate']['type']}}, 'item': _stack(k['item'])}}
    if t == 'minecraft:recipe_unlocked': return {'trigger': t, 'conditions': {'recipes': k['recipe']}}
    if t == 'minecraft:tick': return {'trigger': t}
    if t == f'{NS}:block_container_opened': return {'trigger': 'minecraft:impossible'}
    raise Skip(t)
_ab = f'{TC}/src/generated/resources/data/{NS}/advancements'
for p in sorted(glob.glob(f'{_ab}/**/*.json', recursive=True)):
    n = os.path.relpath(p, _ab)[:-5]; a = rd(p)
    if 'advancements' in a:
        a = next((x['advancement'] for x in a['advancements'] if all(cond(c) is not False for c in x.get('conditions', []))), None)
        if not a: continue
    fn = (a.get('rewards') or {}).get('function')
    if n.startswith('internal/') and fn:   # las herramientas valen para los logros del juego
        for l in open(f"{_ab}/../functions/{fn.split(':')[1]}.mcfunction"):
            m = re.match(r'advancement grant @s only (\S+)', l)
            for c in a['criteria'].values():
                if m and c['trigger'] == 'minecraft:inventory_changed': _tools.append({'a': m[1], 'i': [_pred(i) for i in c['conditions']['items']]})
        continue
    if n.startswith('recipes/') and any(not os.path.exists(f"{OUT}/data/{NS}/recipe/{r.split(':')[1]}.json") for r in a['rewards']['recipes']): continue
    o = {k: v for k, v in a.items() if k in ('parent', 'rewards', 'sends_telemetry_event')}
    if n.startswith('recipes/'): o.pop('sends_telemetry_event', None)
    cr, had = {}, len(_tools)
    for k, c in a['criteria'].items():
        try: cr[k] = _crit(f'{NS}:{n}', k, c)
        except Skip as e: _drop.append(f'{n}/{k}: {e}')
    rq = [[k for k in g if k in cr] for g in a.get('requirements') or [[k] for k in a['criteria']]]
    if not cr or not all(rq) and not any(rq): del _tools[had:]; continue
    o['criteria'], o['requirements'] = cr, [g for g in rq if g]
    if 'display' in a:
        d = dict(a['display']); i = d['icon']; ic = {'id': i['item']}
        if i.get('nbt') and _nbt(i['nbt']): ic['components'] = {'minecraft:custom_data': _nbt(i['nbt'])}
        d['icon'] = ic
        if 'background' in d: d['background'] = d['background'].replace('textures/', '').replace('.png', '')
        o['display'] = d
    wr(f'data/{NS}/advancement/{n}.json', o); _adv[n] = 1
json.dump(_tools, open('src/gen/advancements.json', 'w'), separators=(',', ':'))
print('logros', len(_adv), 'criterios de herramienta', len(_tools), 'quitados', len(_drop), _drop[:12])

# ---------------------------------------------------------------- cabezas
# modelos de cubos con la misma división de la textura que el modelo de entidad del original
def _box(at, size, uv, tex, wh, grow=0, rot=None):
    (x, y, z), (w, h, d), (u, v) = at, size, uv; W, H = wh
    f = lambda a, b, c, e: [round(a * 16 / W, 4), round(b * 16 / H, 4), round(c * 16 / W, 4), round(e * 16 / H, 4)]
    e = {'from': [x - grow, y - grow, z - grow], 'to': [x + w + grow, y + h + grow, z + d + grow], 'faces': {k: {'uv': q, 'texture': tex} for k, q in {
        'east': f(u, v + d, u + d, v + d + h), 'north': f(u + d, v + d, u + d + w, v + d + h), 'west': f(u + d + w, v + d, u + 2 * d + w, v + d + h), 'south': f(u + 2 * d + w, v + d, u + 2 * d + 2 * w, v + d + h),
        'up': f(u + d + w, v + d, u + d, v), 'down': f(u + d + w, v, u + d + 2 * w, v + d)}.items()}}
    if rot: e['rotation'] = rot
    return e
_HEADS = {'blaze': ('minecraft:entity/blaze/blaze', (64, 32), (0, 0), 0), 'husk': ('minecraft:entity/zombie/husk', (64, 64), (0, 0), 0),
    'spider': ('minecraft:entity/spider/spider', (64, 32), (32, 4), 0), 'cave_spider': ('minecraft:entity/spider/cave_spider', (64, 32), (32, 4), 0),
    'enderman': (f'{NS}:entity/skull/enderman', (32, 16), (0, 0), 0), 'stray': (f'{NS}:entity/skull/stray', (32, 32), (0, 0), 1), 'drowned': (f'{NS}:entity/skull/drowned', (32, 32), (0, 0), 1),
    'piglin_brute': ('minecraft:entity/piglin/piglin_brute', (64, 64), (0, 0), 2), 'zombified_piglin': ('minecraft:entity/piglin/zombified_piglin', (64, 64), (0, 0), 2)}
_single = []
for h, (tex, wh, uv, kind) in _HEADS.items():
    _single.append(tex)
    def els(wall):
        dy, dz = (4, 4) if wall else (0, 0); t = '#skin'
        if kind == 2:
            r = lambda a, x: {'angle': a, 'axis': 'z', 'origin': [x, 6 + dy, 8 + dz]}
            l = [_box((3, dy, 4 + dz), (10, 8, 8), (0, 0), t, wh), _box((6, dy, 3 + dz), (4, 4, 1), (31, 1), t, wh), _box((5, dy, 3 + dz), (1, 2, 1), (2, 4), t, wh), _box((10, dy, 3 + dz), (1, 2, 1), (2, 0), t, wh),
                 _box((2.5, 1 + dy, 6 + dz), (1, 5, 4), (51, 6), t, wh, 0, r(-22.5, 3.5)), _box((12.5, 1 + dy, 6 + dz), (1, 5, 4), (39, 6), t, wh, 0, r(22.5, 12.5))]
        else:
            l = [_box((4, dy, 4 + dz), (8, 8, 8), uv, t, wh)] + ([_box((4, dy, 4 + dz), (8, 8, 8), (0, 16), t, wh, .25)] if kind == 1 else [])
        return l
    tx = {'skin': tex, 'particle': 'minecraft:block/soul_sand'}
    dsp = {'gui': {'rotation': [30, 225, 0], 'translation': [0, 3, 0], 'scale': [1, 1, 1]}, 'fixed': {'rotation': [0, 180, 0], 'translation': [0, 4, 0], 'scale': [1, 1, 1]}, 'on_shelf': {'rotation': [0, 180, 0], 'translation': [0, 8, 0], 'scale': [2, 2, 2]},
        'ground': {'translation': [0, 3, 0], 'scale': [.5, .5, .5]}, 'thirdperson_righthand': {'rotation': [45, 225, 0], 'translation': [0, 3, 0], 'scale': [.5, .5, .5]}, 'firstperson_righthand': {'rotation': [0, 225, 0], 'translation': [0, 2, 0], 'scale': [.6, .6, .6]}, 'head': {'translation': [0, 7.6, 0], 'scale': [1.9, 1.9, 1.9]}}
    vs = {}
    for k, a in enumerate((0, -22.5, -45, 22.5)):
        l = els(False)
        if a:
            for e in l:
                if 'rotation' in e: e.pop('rotation')   # las orejas giradas con la cabeza quedan rectas
                e['rotation'] = {'angle': a, 'axis': 'y', 'origin': [8, 0, 8]}
        n = f'block/{h}_head' + (f'_{k}' if k else '')
        wr(f'assets/{NS}/models/{n}.json', {'textures': tx, 'display': dsp, 'elements': l})
        for q in range(4): vs[f'rotation={(q * 4 + k) % 16 if k < 3 else (q * 4 + 3) % 16}'] = {'model': f'{NS}:{n}', **({'y': y} if (y := (q + (k == 3)) % 4 * 90) else {})}
    wr(f'assets/{NS}/blockstates/{h}_head.json', {'variants': vs})
    wr(f'assets/{NS}/models/block/{h}_wall_head.json', {'textures': tx, 'elements': els(True)})
    wr(f'assets/{NS}/blockstates/{h}_wall_head.json', {'variants': {f'facing={f}': {'model': f'{NS}:block/{h}_wall_head', **({'y': y} if y else {})} for f, y in (('north', 0), ('east', 90), ('south', 180), ('west', 270))}})
    wr(f'assets/{NS}/items/{h}_head.json', {'model': {'type': 'minecraft:model', 'model': f'{NS}:block/{h}_head'}})
    if tex.startswith(NS): cp(f"{TC}/src/main/resources/assets/{NS}/textures/{tex.split(':')[1]}.png", f"assets/{NS}/textures/{tex.split(':')[1]}.png")
wr('assets/minecraft/atlases/blocks.json', {'sources': [{'type': 'minecraft:directory', 'source': 'fluid', 'prefix': 'fluid/'}] + [{'type': 'minecraft:single', 'resource': t} for t in _single]})

# ---------------------------------------------------------------- carteles
# 26.3 los dibuja con modelos de bloque y otra textura (32×32): se recolocan los trozos de la del original
from PIL import Image as _I
_SIGN = [((2, 0, 24, 2), (0, 0)), ((26, 0, 24, 2), (0, 28)), ((2, 2, 24, 12), (0, 2)), ((26, 2, 2, 12), (24, 2)), ((28, 2, 24, 12), (0, 16)), ((0, 2, 2, 12), (24, 16)),
    ((2, 16, 2, 14), (28, 0)), ((4, 16, 2, 14), (30, 0)), ((6, 16, 2, 14), (28, 16)), ((0, 16, 2, 14), (30, 16)), ((4, 14, 2, 2), (28, 30))]
_HANG = [((4, 0, 16, 4), (0, 0)), ((20, 0, 16, 4), (0, 9)), ((4, 4, 16, 2), (0, 4)), ((20, 4, 4, 2), (16, 4)), ((24, 4, 16, 2), (0, 7)), ((0, 4, 4, 2), (16, 7)),
    ((14, 6, 12, 6), (20, 0)), ((0, 6, 3, 6), (22, 7)), ((6, 7, 3, 4), (28, 8)), ((2, 12, 14, 2), (2, 14)), ((0, 14, 32, 10), (0, 16)), ((16, 12, 14, 2), (2, 26))]
for w in ('greenheart', 'skyroot', 'bloodshroom', 'enderbark'):
    for sub, k, cuts in (('', 'sign', _SIGN), ('hanging/', 'hanging_sign', _HANG)):
        a = _I.open(f'{TC}/src/main/resources/assets/{NS}/textures/entity/signs/{sub}{w}.png').convert('RGBA'); b = _I.new('RGBA', (32, 32))
        for (x, y, dx, dy), at in cuts: b.paste(a.crop((x, y, x + dx, y + dy)), at)
        p = os.path.join(OUT, f'assets/{NS}/textures/block/{w}_{k}.png'); os.makedirs(os.path.dirname(p), exist_ok=True); b.save(p)
        tx = {'all': f'{NS}:block/{w}_{k}', 'particle': f'{NS}:block/wood/{w}/planks'}
        for t in ([f'template_{k}_rot_{i}' for i in range(4)] + [f'template_wall_{k}'] + ([f'template_attached_{k}_rot_{i}' for i in range(4)] if sub else [])):
            wr(f'assets/{NS}/models/block/{t.replace("template", w)}.json', {'parent': f'minecraft:block/{t}', 'textures': tx})
        def turn(i, pre): q, r = divmod(i, 4); return {'model': f'{NS}:block/{w}_{pre}{k}_rot_{r}', **({'y': q * 90} if q else {})}
        vs = {f'rotation={i}': turn(i, '') for i in range(16)} if not sub else {f'attached={str(s).lower()},rotation={i}': turn(i, 'attached_' if s else '') for s in (False, True) for i in range(16)}
        wr(f'assets/{NS}/blockstates/{w}_{k}.json', {'variants': vs})
        wr(f'assets/{NS}/blockstates/{w}_wall_{k}.json', {'variants': {f'facing={f}': {'model': f'{NS}:block/{w}_wall_{k}', **({'y': y} if y else {})} for f, y in (('south', 0), ('west', 90), ('north', 180), ('east', 270))}})
