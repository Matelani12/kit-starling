#!/usr/bin/env python3
"""Aplana las etiquetas de objeto (mod + convención + vanilla) para las pruebas y dice cuáles de las recetas quedan vacías."""
import json, os, sys
mod, van, conv, out = sys.argv[1:5]
raw = {}
def add(tag, vals): raw.setdefault(tag, []).extend(v if isinstance(v, str) else v['id'] for v in vals)
for root, ns in [(f'{van}/data/minecraft', 'minecraft')] + [(f'{mod}/data/{n}', n) for n in os.listdir(f'{mod}/data')]:
    base = f'{root}/tags/item'
    for d, _, fs in os.walk(base):
        for f in fs: add(f'{ns}:' + os.path.relpath(f'{d}/{f}', base)[:-5], json.load(open(f'{d}/{f}'))['values'])
for r in json.load(open(conv))['registries']:
    if r['registry'] == 'item':
        for t in r['tags']: add(t['id'], t.get('values', []))
def flat(t, seen=()):
    s = set()
    for v in raw.get(t, []):
        if v.startswith('#'):
            if v[1:] not in seen: s |= flat(v[1:], seen + (t,))
        else: s.add(v)
    return s
F = {t: sorted(flat(t)) for t in raw}
json.dump(F, open(out, 'w'))
used = {}
def walk(v, at):
    if isinstance(v, dict):
        if isinstance(v.get('tag'), str) and not v.get('type', '').startswith(('mantle:tag', 'tconstruct:tag', 'mantle:inv', 'mantle:fluid', 'tconstruct:block')): used.setdefault(v['tag'], []).append(at)
        for k, x in v.items():
            if k != '_cond': walk(x, at)
    elif isinstance(v, list):
        for x in v: walk(x, at)
for k, rs in json.load(open(f'{mod}/src/gen/recipes.json')).items():
    for i, r in rs.items(): walk(r, i)
bad = {t: a for t, a in used.items() if not F.get(t)}
print(len(used), 'usadas;', len(bad), 'vacías')
for t, a in sorted(bad.items()): print(' ', t, len(a), a[0])
