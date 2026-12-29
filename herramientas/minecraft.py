import json, sys, hashlib, urllib.request, concurrent.futures as cf
from pathlib import Path
mc = Path(sys.argv[1]); pins = json.load(open(sys.argv[2]))['minecraft']; ver = pins['version']
def get(url, dest, sha1=None):
    if dest.exists() and (sha1 is None or hashlib.sha1(dest.read_bytes()).hexdigest()==sha1): return dest
    dest.parent.mkdir(parents=True, exist_ok=True)
    for i in range(4):
        try:
            data = urllib.request.urlopen(url, timeout=120).read(); break
        except Exception:
            if i==3: raise
    if sha1 and hashlib.sha1(data).hexdigest()!=sha1: raise SystemExit('sha1 mismatch '+url)
    dest.write_bytes(data); return dest
man = json.load(urllib.request.urlopen('https://piston-meta.mojang.com/mc/game/version_manifest_v2.json'))
entry = next(v for v in man['versions'] if v['id']==ver)
vj = get("https://piston-meta.mojang.com/v1/packages/%s/%s.json" % (pins["manifest_sha1"], ver), mc/'versions'/ver/f'{ver}.json', pins["manifest_sha1"])
v = json.loads(vj.read_text())
jobs = [(v['downloads']['client']['url'], mc/'versions'/ver/f'{ver}.jar', pins['client_sha1']),
        (v['downloads']['server']['url'], mc/'server.jar', pins['server_sha1'])]
for lib in v['libraries']:
    d = lib.get('downloads', {})
    for a in [d.get('artifact')] + list(d.get('classifiers', {}).values()):
        if a: jobs.append((a['url'], mc/'libraries'/a['path'], a['sha1']))
ai = v['assetIndex']
idx = get(ai['url'], mc/'assets/indexes'/f"{ai['id']}.json", ai['sha1'])
for o in json.loads(idx.read_text())['objects'].values():
    h = o['hash']; jobs.append((f'https://resources.download.minecraft.net/{h[:2]}/{h}', mc/'assets/objects'/h[:2]/h, h))
with cf.ThreadPoolExecutor(16) as ex: list(ex.map(lambda j: get(*j), jobs))
print('OK', len(jobs))
