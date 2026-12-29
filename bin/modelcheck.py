# modelos sin geometría, sin textura o sin padre: en el juego no se dibujan
import json,os,glob
from collections import Counter
A='assets'; V='/home/user/src/starling/.local/sunrise-client/26.3/assets'
def path(kind,i,ext):
    ns,p=i.split(':') if ':' in i else ('minecraft',i)
    for b in ([A] if ns!='minecraft' else [V,A]):
        q=f'{b}/{ns}/{kind}/{p}.{ext}'
        if os.path.exists(q): return q
def refs(o):
    if isinstance(o,dict):
        for k,v in o.items():
            if k in('model','parent') and isinstance(v,str): yield v
            else: yield from refs(v)
    elif isinstance(o,list):
        for v in o: yield from refs(v)
def chk(i,kid=None):
    if i.split(':')[-1] in ('builtin/generated','builtin/entity','item/generated','item/handheld') and not kid and not path('models',i,'json'): return set()
    q=path('models',i,'json')
    if i.endswith('builtin/generated'): return set()
    if not q: return {f'falta modelo {i}'}
    d=json.load(open(q)); tx=dict(d.get('textures') or {}); tx.update(kid or {}); out=set()
    for t in (d.get('textures') or {}).values():
        if isinstance(t,dict): t=t.get('sprite','')
        if t and not t.startswith('#') and not path('textures',t,'png'): out.add(f'textura {t}')
    if d.get('loader'): return out|{f'loader {d["loader"]}'}
    if 'elements' in d:
        for e in d['elements']:
            for f in e.get('faces',{}).values():
                k=f['texture'].lstrip('#'); n=0
                while n<9:
                    v=tx.get(k); v=v.get('sprite') if isinstance(v,dict) else v
                    if v is None: out.add(f'sin textura #{k} ({i})'); break
                    if not v.startswith('#'): break
                    k=v[1:]; n+=1
        return out
    return out|chk(d['parent'],tx) if d.get('parent') else out|{f'sin geometría {i}'}
bad={}
for f in glob.glob('assets/tconstruct/items/*.json')+glob.glob('assets/tconstruct/blockstates/*.json'):
    s=set()
    for r in refs(json.load(open(f))): s|=chk(r)
    if s: bad[f.split('/')[-2][:5]+' '+os.path.basename(f)[:-5]]=sorted(s)
c=Counter(x for v in bad.values() for x in v)
print(len(bad)); [print(v,k,[n for n,l in bad.items() if k in l][:4]) for k,v in c.most_common(50)]
