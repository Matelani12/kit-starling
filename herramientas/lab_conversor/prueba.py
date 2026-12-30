import socket,json,time,sys,re
s=socket.socket(socket.AF_UNIX); s.connect('/home/user/lab/xdg/p.sock'); f=s.makefile('rw')
def do(l):
    f.write(l+'\n'); f.flush(); return json.loads(f.readline())
def cmd(c): return do('command '+c)
blocks=open('/home/user/lab/blocks.txt').read().split()
cmd('gamemode spectator'); cmd('tp @s 24 160 -30'); time.sleep(3)
print(cmd('fill 0 149 -48 47 149 -1 minecraft:smooth_stone')['chat'])
# 1) every block: place in a grid, read back
ok=[];bad=[]
pos={b:(1+(i%15)*3, -46+(i//15)*4) for i,b in enumerate(blocks)}
said={b:cmd(f'setblock {x} 150 {z} mcwfences:{b}').get('chat') for b,(x,z) in pos.items()}
time.sleep(5)
for b,(x,z) in pos.items():
    g=do(f'block {x} 150 {z}')
    (ok if g.get('block')=='mcwfences:'+b else bad).append((b,said[b],g.get('state')))
print('PLACED',len(ok),'FAILED',len(bad)); print(bad[:10])
json.dump(ok,open('/home/user/lab/placed.json','w'))
# 2) names as the game renders them in chat
names={};raw=[]
for b in blocks:
    r=cmd(f'give @s mcwfences:{b}'); m=re.search(r'Gave 1 \[(.*?)\] to',' '.join(r.get('chat') or []))
    names[b]=m.group(1) if m else str(r.get('chat'))
    if not m or 'mcwfences' in m.group(1): raw.append((b,names[b]))
    cmd('clear @s')
print('NAMES',len(names),'RAW',len(raw),raw[:5]); print(list(names.values())[::17])
