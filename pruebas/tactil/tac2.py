import sys,json,subprocess; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
g=G(sys.argv[1]); H='/home/user/lab/%s/game'%sys.argv[1]; L='/home/user/lab/logs/'
T=lambda *a: subprocess.run(['/home/user/lab/tactil/target/debug/tactil',*a],capture_output=True,text=True).stdout
bot=lambda f: [(b['key'][13:],b.get('custom_label'),b['layouts'][0]['center']) for b in json.load(open(f))['custom_buttons']]
P=H+'/controls/mcpe/puente.json'; A=H+'/sunrise-touch.json'
guarda=lambda: (g('click-at 266 224'), g('wait 3'), print(bot(P)))
if json.load(open(A))['preset_id']!='puente': T('elige',H,'mcpe','puente')
# el jugador mueve «f» y añade uno suyo con la tecla b
v=json.load(open(A)); 
for x in v['custom_buttons'][0]['layouts']: x['center']=[0.5,0.5]
m=json.loads(json.dumps(v['custom_buttons'][1])); m['custom_label']='mio'
for x in m['layouts']: x['shadow_color']=0x96000000
v['custom_buttons'].append(m); json.dump(v,open(A,'w'))
g('click-at 200 61'); guarda()            # quita baubles: queda el suyo
g('click-at 200 61'); guarda()            # vuelve
g('click-at 134 224'); guarda(); g(f'screenshot {L}t5.png'); print(T('elige',H,'mcpe','puente'))
print(json.load(open(H+'/config/puente-tactil.json')))
g('click-at 134 224'); guarda()
g('click-at 400 224'); g('wait 3'); g(f'screenshot {L}t6.png')
