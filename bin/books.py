# Los seis libros, aplanados: se ejecuta desde conv.py, con sus variables.
from PIL import Image as _I
BK = f'{TC}/src/main/resources/assets/{NS}/book'
BOOKS = ['materials_and_you', 'puny_smelting', 'mighty_smelting', 'tinkers_gadgetry', 'fantastic_foundry', 'encyclopedia']
T = f'{NS}:'
def lax(p): return json.loads(re.sub(r',(\s*[}\]])', r'\1', re.sub(r':\s*(0x[0-9A-Fa-f]+)', lambda m: ': ' + str(int(m[1], 16)), open(p, encoding='utf8').read())), strict=False)
def _merge(sub):
    out = {}
    for base in (f'{VAN}/data', f'{OUT}/data'):
        for ns in os.listdir(base) if os.path.isdir(base) else []:
            b = f'{base}/{ns}/tags/{sub}'
            for d, _, fs in os.walk(b):
                for f in fs:
                    if f.endswith('.json'): out.setdefault(ns + ':' + os.path.relpath(f'{d}/{f}', b)[:-5], []).extend(e if isinstance(e, str) else e['id'] for e in rd(f'{d}/{f}').get('values', []))
    return out
ITAGS = _merge('item')
VITEMS = {f'minecraft:{n[:-5]}' for n in os.listdir(f'{VAN}/assets/minecraft/items')}
OWN = {f'{NS}:{n[:-5]}' for n in os.listdir(f'{OUT}/assets/{NS}/items')}
KNOWN = VITEMS | OWN
def guess(t):
    p = t.split(':', 1)[1]; a, _, b = p.partition('/')
    names = {'ingots': [f'{b}_ingot'], 'nuggets': [f'{b}_nugget'], 'storage_blocks': [f'{b}_block'], 'gems': [b, f'{b}_shard'], 'dusts': [b, f'{b}_dust'], 'dyes': [f'{b}_dye'], 'rods': [f'{b}_rod', 'stick']}.get(a, [p, p.rstrip('s'), a.rstrip('s')])
    return [f'{n}:{x}' for x in names for n in ('minecraft', NS) if f'{n}:{x}' in KNOWN][:1]
def tag_items(t, seen=()):
    t = rid('#' + t)[1:]; out = []
    for e in ITAGS.get(t, []):
        if e[0] == '#': out += tag_items(e[1:], seen + (t,)) if e[1:] not in seen else []
        elif rid(e) in KNOWN and rid(e) not in out: out.append(rid(e))
    return out or guess(t)
def stacks(v, top=12):
    """Los objetos de una casilla: «id», o «id|material,material» para piezas y herramientas."""
    if v is None: return []
    if isinstance(v, list): return [y for x in v for y in stacks(x, top)][:top]
    if isinstance(v, str): return stacks({'tag': v[1:]}) if v[0] == '#' else [rid(v)] if rid(v) in KNOWN else []
    n = v.get('amount_needed') or v.get('count') or 1
    if 'tag' in v: l = tag_items(v['tag'])[:top]
    elif 'base' in v: l = [x for x in stacks(v['base'], top) if x not in stacks(v.get('subtracted'))]
    elif 'display' in v: l = stacks(v['display'])
    elif 'match' in v: l = stacks(v['match'])
    elif 'item' in v or 'id' in v:
        i = v.get('item') or v.get('id')
        if isinstance(i, (dict, list)): return stacks(i)
        i = rid(i); nb = v.get('nbt') or {}
        if i not in KNOWN: return []
        m = nb.get('tic_materials') or ([nb['Material']] if 'Material' in nb else [])
        l = [i + ('|' + ','.join(x.replace(T, '') for x in m) if m else f'|slot={nb["slot"]}' if 'slot' in nb else '')]
    else: l = [y for x in v.values() if isinstance(x, (dict, list)) for y in stacks(x)]
    return [f'{x}*{n}' for x in l] if n > 1 else l
RECIPES = {}
for k, p in {os.path.relpath(f'{d}/{f}', f'{OUT}/data/{NS}/recipe')[:-5]: f'{d}/{f}' for d, _, fs in os.walk(f'{OUT}/data/{NS}/recipe') for f in fs}.items(): RECIPES[k] = rd(p)
for t, l in CUSTOM.items():
    for k, v in (l if isinstance(l, list) else l.items()):
        if t in ('minecraft:crafting_shaped', 'mantle:crafting_shaped_retextured', f'{NS}:crafting_shaped_materials'): RECIPES[k] = v
def grid_of(r):
    if 'pattern' in r:
        w = max(len(x) for x in r['pattern'])
        return w, [stacks(r['key'].get(c)) if c != ' ' else [] for x in r['pattern'] for c in x.ljust(w)], stacks(r.get('result'))
    l = [stacks(x) for x in r.get('ingredients', [])]
    return (3 if len(l) > 4 or len(l) == 3 else min(len(l), 2)), l, stacks(r.get('result'))
BY_RESULT = {}
for k, r in RECIPES.items():
    if 'pattern' in r or 'ingredients' in r:
        for s in stacks(r.get('result')): BY_RESULT.setdefault(re.split(r'[|*]', s)[0], k)
# modificador → sus recetas en la estación
MODREC = collections.defaultdict(list)
for t in ('modifier', 'swappable_modifier', 'multilevel_modifier', 'incremental_modifier', 'multilevel_incremental_modifier'):
    for k, r in CUSTOM.get(f'{NS}:{t}', {}).items():
        n = r['result'] if isinstance(r['result'], str) else r['result'].get('name') or r['result'].get('id')
        i = r.get('inputs') if 'inputs' in r else [r.get('input')]
        i = [stacks(x) for x in (i if isinstance(i, list) else [i])]
        if t.endswith('incremental_modifier'):
            need = r.get('needed_per_level', 1); per = r.get('amount_per_item', 1); left = math.ceil(need / per); i = [[f"{re.split('[*]', s)[0]}*{min(left, 64)}" for s in i[0]]] if i and left > 1 else i
        tools = tag_items(r['tools']['tag']) if isinstance(r.get('tools'), dict) and 'tag' in r['tools'] else stacks(r.get('tools'), 200)
        if all(i): MODREC[n].append({'i': i[:5], 't': tools})
OWNT = {k: flat(k) for k in ('modifiers', 'materials')}
IMGS = {}
def image(f, lang):
    f = f.split('book/')[-1] if 'book/' in f else f
    for q in ([f.replace('images/', f'images/{lang}/')] if lang != 'en_us' else []) + [f]:
        if os.path.exists(f'{BK}/{q}'): break
    else: return None
    n = re.sub(r'\W', '_', q[7:-4]).lower()
    if n not in IMGS:
        im = _I.open(f'{BK}/{q}').convert('RGBA'); w, h = im.size
        if w > 364: im = im.resize((364, round(h * 364 / w)), _I.LANCZOS)
        IMGS[n] = [w, h]; p = f'{OUT}/assets/{NS}/textures/book/{n}.png'; os.makedirs(os.path.dirname(p), exist_ok=True); im.save(p, optimize=True)
    return [n, *IMGS[n]]
def cover(f, lang, pages):
    q = f.replace('covers/', f'covers/{lang}/')
    if lang == 'en_us' or not os.path.exists(f'{BK}/{q}'): q = f
    n = re.sub(r'\W', '_', q[7:-4]).lower(); w = 412 if pages else 206
    im = _I.open(f'{BK}/{q}').convert('RGBA'); s = im.size[0] / 512
    cut = lambda y: im.crop((0, round(y * s), round(w * s), round((y + 200) * s))).resize((w, 200), _I.NEAREST)
    a = cut(0)
    if pages: a.alpha_composite(cut(200))
    p = f'{OUT}/assets/{NS}/textures/book/{n}.png'; os.makedirs(os.path.dirname(p), exist_ok=True); a.save(p, optimize=True); return n
def para(t):
    """El texto, en párrafos: «¶» delante deja aire por encima."""
    if t is None: return []
    if isinstance(t, str): t = [{'text': t}]
    out = ['']
    for r in t:
        if isinstance(r, str): r = {'text': r}
        s = r.get('text', '')
        if r.get('paragraph') and out[-1].strip('¶'): out.append('¶')
        a = s.split('\n'); out[-1] += a[0]; out += a[1:]
        if r.get('linebreak'): out.append('')
    return [x for x in out if x.strip('¶ ')]
SETS = {'melee_harvest': ['head', 'handle', 'binding'], 'ranged': ['limb', 'grip', 'bowstring'], 'ammo': ['arrow_head', 'arrow_shaft', 'fletching'],
        'armor': ['plating_helmet', 'plating_chestplate', 'plating_leggings', 'plating_boots', 'plating_shield', 'maille', 'cuirass', 'shield_core']}
MST = tree('materials/stats')
def mats_of(o):
    ty = o['type'].split(':')[1]; ss = SETS.get(ty, [ty]); tr = o.get('tier', {}); lo, hi = (tr, tr) if isinstance(tr, int) else (tr.get('min', 0), tr.get('max', 99))
    has = lambda k, s: f'{NS}:{s}' in MST.get(k, {}).get('stats', {})
    def ok(p, k):
        if not p: return True
        y = p['type'].split(':')[1]
        if y == 'inverted': return not ok({**p, 'type': p['inverted_type']}, k)
        if y == 'tag': return T + k in OWNT['materials'].get(p['tag'], [])
        if y == 'or': return any(ok(x, k) for x in p['predicates'])
        if y == 'and': return all(ok(x, k) for x in p['predicates'])
        if y == 'id': return p['id'] == T + k
        if y == 'load_condition': return ok(p.get('if_true'), k)
        return True
    pred = o.get('predicate') or ({'type': 'mantle:tag', 'tag': o['tag']} if 'tag' in o else None)
    l = [k for k, d in mats.items() if not d.get('hidden') and lo <= d.get('tier', 0) <= hi and any(has(k, s) for s in ss) and ok(pred, k)]
    l.sort(key=lambda k: (mats[k].get('tier', 0), mats[k].get('sortOrder', mats[k].get('sort_order', 100)), k))
    key = {'melee_harvest': lambda k: not has(k, 'head'), 'ranged': lambda k: (not has(k, 'bowstring'), has(k, 'limb')), 'ammo': lambda k: (not has(k, 'arrow_head'), has(k, 'fletching'), has(k, 'arrow_shaft')),
           'armor': lambda k: (2 if has(k, 'maille') else 1) if has(k, 'cuirass') else 4 if has(k, 'plating_chestplate') else 3 if has(k, 'maille') else 5}.get(ty)
    if key: l.sort(key=key)
    icon = {'head': 'pick_head', 'handle': 'tool_handle', 'binding': 'tool_binding', 'limb': 'bow_limb', 'grip': 'bow_grip', 'bowstring': 'bowstring', 'arrow_head': 'arrow_head', 'arrow_shaft': 'arrow_shaft', 'fletching': 'fletching',
            'plating_helmet': 'helmet_plating', 'plating_shield': 'plate_shield', 'maille': 'maille', 'shield_core': 'shield_core'}
    out = []
    for k in l:
        rep = [s for _, r in CUSTOM[f'{NS}:material'].items() if r['material'] in (T + k,) or r['material'].startswith(T + k + '#') for s in stacks(r['ingredient'])][:8]
        own = next((f"{T}{icon[s]}|{k}" for s in ss if s in icon and has(k, s) and T + icon[s] in KNOWN), f'{T}repair_kit|{k}')
        pg = {'k': 'mat', 'm': k, 'g': ty, 'st': [s for s in ss if has(k, s)], 'ic': rep or [own]}
        if o.get('detailed'): pg['d'] = 1
        if o.get('suffix'): pg['suf'] = o['suffix']
        out.append((k, pg))
    return out
FE = tree('fluid_effects')
def build(book, lang):
    LG = {}
    for l in ('en_us', lang):
        p = f'{BK}/{book}/{l}/language.lang'
        if os.path.exists(p):
            for x in re.sub(r' (?=[a-z_]+(\.[a-z_]+)*=)', '\n', open(p, encoding='utf8').read()).split('\n'):
                a, e, b = x.strip().partition('=')
                if e: LG[a] = b
    def load(f):
        for l in (lang, 'en_us'):
            p = f'{BK}/{book}/{l}/{f}'
            if os.path.exists(p):
                try: return lax(p)
                except ValueError: LOG[f'libro: {book}/{l}/{f} mal escrito'] += 1
        return None
    def page(ty, d, name):
        ty = ty.split(':')[1]; d = d or {}
        if ':' in d.get('type', ''): ty = d['type'].split(':')[1]
        o = {'t': d.get('title')}; x = para(d.get('text') or d.get('description'))
        if x: o['x'] = x
        if ty in ('blank', 'right_padding', 'left_padding'): return None
        if ty in ('text', 'left_text'): return {'k': 'text', **o}
        if ty in ('image_text', 'text_image', 'image', 'image_with_text_below'): im = image((d.get('image') or {}).get('file', ''), lang); return {'k': 'image' if im else 'text', **o, **({'im': im} if im else {})}
        if ty == 'showcase': return {'k': 'show', **o, 'i': stacks(d.get('item')), **({'tip': d['tooltip']} if d.get('tooltip') else {})}
        if ty == 'crafting':
            if 'grid' in d: g = [c for r in d['grid'] for c in r]; return {'k': 'craft', **o, 'w': max(map(len, d['grid'])), 'i': [stacks(c) for c in g], 'r': stacks(d.get('result'))}
            r = RECIPES.get(d.get('recipe', '').split(':')[-1])
            if r is None: LOG[f"libro: receta {d.get('recipe')} no está"] += 1; return {'k': 'text', **o}
            w, i, s = grid_of(r); return {'k': 'craft', **o, 'w': w, 'i': i, 'r': s}
        if ty == 'tool':
            i = d.get('tool', name); o = {'k': 'tool', **o, 'i': i, 'p': d.get('properties', [])}
            if i in BY_RESULT: o['w'], o['c'], _ = grid_of(RECIPES[BY_RESULT[i]])
            return o
        if ty == 'modifier':
            i = d.get('modifier_id', name); flt = set(tag_items(d['tool_filter'])) if 'tool_filter' in d else None; rs = []
            for r in MODREC.get(i, []):
                ts = [t for t in r['t'] if flt is None or t in flt][:10]
                if ts or not r['t']: rs.append({'i': r['i'], 't': ts})
            return {'k': 'mod', **o, 'm': i, 'p': d.get('effects', []), 'r': rs[:8], **({'big': 1} if d.get('more_text_space') else {})}
        if ty.endswith('_material'): g = ty[:-9]; k = d['material'].split(':')[1]; return {'k': 'mat', **o, 'm': k, 'g': g, 'd': 1, 'st': [s for s in SETS[g] if f'{NS}:{s}' in MST[k]['stats']], 'ic': [f'{T}repair_kit|{k}']}
        if ty == 'structure':
            s = nbt_read(f"{BK}/structures/{d['data'].split('/')[-1]}") if os.path.exists(f"{BK}/structures/{d['data'].split('/')[-1]}") else None
            if not s: return {'k': 'text', **o}
            sx, sy, sz = s['size']; pal = [rid(b['Name']) for b in s['palette']]; pal = [b if b in KNOWN else '' for b in pal]; g = [-1] * (sx * sy * sz)
            for b in s['blocks']:
                a, y, z = b['pos']; g[(y * sz + z) * sx + a] = b['state']
            return {'k': 'struct', **o, 's': [sx, sy, sz], 'pal': pal, 'g': g}
        LOG[f'libro: página {ty}'] += 1; return {'k': 'text', **o}
    def inject(x, out):
        """Las páginas que salen de una etiqueta de herramientas o de modificadores."""
        for key, kind in (('load_tools', 'tool'), ('load_modifiers', 'modifier')):
            e = x.get(f'{NS}:{key}')
            for o in e if isinstance(e, list) else [e] if e else []:
                ids = tag_items(o['tag']) if kind == 'tool' else OWNT['modifiers'].get(o['tag'], [])
                l = []
                for i in ids:
                    if i.startswith('fake'): continue
                    d = load(f"{o['path']}/{i.replace(':', '_')}.json"); p = page('t:' + kind, d or {}, i)
                    if d is None: p['fb'] = 1
                    l.append(p)
                if o.get('sort', True): l.sort(key=lambda p: LANGN(p, lang))
                out += l
    secs = []
    for s in lax(f'{BK}/{book}/index.json'):
        x = s.get('extraData') or {}; out = []; head = {}
        inject(x, out)
        d = s.get('data', 'no-load')
        if d != 'no-load':
            for p in lax(f'{BK}/{book}/{d}'):
                ex = p.get('extraData') or {}; n = p.get('name') or p.get('data', '?'); c = load(p['data']) if p.get('data', 'no-load') != 'no-load' else None
                if p.get('type') == 'mantle:index': head = c or {}; continue
                if n.startswith('group_'):
                    out.append({'h': LG.get(f"{s['name']}.{n}") or (c or {}).get('title') or n[6:]})
                if c is not None:
                    q = page(p['type'], c, n)
                    if q: q['n'] = n; q['skip'] = n in head.get('hidden', []) or n.startswith('group_') ; out.append(q)
                inject(ex, out)
        mt = x.get(f'{NS}:material_tier'); icons = False
        for o in mt if isinstance(mt, list) else [mt] if mt else []: out += [p for _, p in mats_of(o)]; icons = True
        fe = x.get(f'{NS}:fluid_effects') or next((v for k, v in x.items() if 'fluid' in k), None)
        if fe:
            icons = True; order = fe.get('order', []); ks = [k for k in order if k in FE] + sorted(k for k in FE if k not in order)
            for k in ks:
                e = FE[k]
                if e.get('hidden') or 'conditions' in e: continue
                fl = [T + n for n in (e.get('fluid', {}).get('fluid') or e.get('fluid', {}).get('tag', '')).split(':')[-1:]]
                c = load(f"{fe['path']}/{NS}_{k}.json") or {}
                bucket = [b for b in (f'{fl[0]}_bucket', f'{T}{k}_bucket', f'minecraft:{k}_bucket', f'{T}molten_{k}_bucket') if b in KNOWN][:1]
                if not bucket: continue
                out.append({'k': 'fluid', 't': c.get('title'), 'x': para(c.get('text')), 'm': k, 'i': bucket or ['minecraft:bucket'], 'b': c.get('block', []), 'e': c.get('entity', [])})
        for op in head.get('operations', []):
            at = next((i for i, p in enumerate(out) if p.get('n') == op.get('before')), None)
            if at is not None and op['action'] == 'add_group': out.insert(at, {'h': op['data']})
        if s['name'] == 'intro' and not any(p.get('n') == 'index' for p in out): head['none'] = 1
        ti = LG.get(s['name']) or head.get('title') or s['name']
        o = {'t': ti, 'ic': stacks((s.get('icon') or {}).get('item')), 'p': out}
        if icons: o['icons'] = 1
        if head.get('none'): o['noidx'] = 1
        sub = LG.get(s['name'] + '.subtext') or head.get('subText')
        if sub: o['sub'] = sub
        if any('k' in p for p in out): secs.append(o)
        else: LOG[f"libro: sección vacía {book}/{s['name']}"] += 1
    a = lax(f'{BK}/{book}/appearance.json')
    for l in ('en_us', lang):
        if os.path.exists(f'{BK}/{book}/{l}/appearance.json'): a.update(lax(f'{BK}/{book}/{l}/appearance.json'))
    f = lambda k: 'images/covers/' + lax(f'{BK}/{book}/appearance.json')[k].split('/')[-1]
    return {'cover': cover(f('coverTexture'), lang, False), 'pages': cover(f('bookTexture'), lang, True), 'slot': int(str(a.get('slotColor', '16777215')), 0), 's': secs}
NAMES = {l: rd(f'{OUT}/assets/{NS}/lang/{l}.json') if os.path.exists(f'{OUT}/assets/{NS}/lang/{l}.json') else {} for l in ('en_us', 'es_mx')}
def LANGN(p, lang):
    k = f"item.{p['i'].replace(':', '.')}" if p['k'] == 'tool' else f"modifier.{p.get('m', '').replace(':', '.')}"
    return NAMES[lang].get(k) or NAMES['en_us'].get(k) or k
def lean(o):
    if isinstance(o, dict): return {k: lean(v) for k, v in o.items() if v not in (None, False, [], '')}
    return [lean(x) for x in o] if isinstance(o, list) else o
for old in glob.glob(f'{OUT}/src/gen/book_*.json'): os.remove(old)
import gzip as _g
for l in ('en_us', 'es_mx'):
    b = {n: lean(build(n, l)) for n in BOOKS}; core('book_' + l, b)
    print('libros', l, {n: sum('k' in p for s in v['s'] for p in s['p']) for n, v in b.items()})
