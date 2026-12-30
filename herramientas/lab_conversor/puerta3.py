exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import glob,os
G=re.findall(r'"mcwfences:(\w+)"',open('/tmp/claude-0/s/232115658983/scratchpad/g/conv/carry/src/lib.rs').read()); print(len(G))
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state'))
P={g:(1+(i%9)*3,150,30+(i//9)*4) for i,g in enumerate(G)}
if sys.argv[1]=='1':
    cmd('gamemode creative'); cmd('fill 0 150 20 40 156 40 air'); ok=[];mal=[]
    for g,(x,y,z) in P.items():
        cmd(f'tp @s {x+.5} 150 {z-2.5} 0 30'); time.sleep(.35)
        cmd(f'setblock {x} {y} {z} mcwfences:{g}[facing=south]'); cmd(f'setblock {x} {y+1} {z} mcwfences:{g}[facing=south]'); time.sleep(.2)
        a=st(x,y,z); do(f'interact {x} {y} {z}'); time.sleep(.35); b=[st(x,y+k,z) for k in (0,1)]
        (ok if 'fencepart=bottom' in a and all('open=true' in s and g in s for s in b) else mal).append((g,a,b))
    print('ABREN',len(ok),'MAL',len(mal),mal[:3])
    # los otros lados, a mano
    cmd('item replace entity @s weapon.mainhand with mcwfences:oak_curved_gate 9')
    for yaw,lado,dx,dz in ((90,'west',-2,0),(180,'north',0,-2),(-90,'east',2,0)):
        cmd(f'tp @s 30.5 150 25.5 {yaw} 40'); time.sleep(.4); do(f'interact {30+dx} 149 {25+dz} up'); time.sleep(.4); s=st(30+dx,150,25+dz); print(lado,lado in s,s)
json.dump({g:[st(x,y+k,z) for k in (0,1)] for g,(x,y,z) in P.items()},open(f'/home/user/lab/est{sys.argv[1]}.json','w'))
if sys.argv[1]=='2': print('IGUAL TRAS REINICIAR',json.load(open('/home/user/lab/est1.json'))==json.load(open('/home/user/lab/est2.json')))
