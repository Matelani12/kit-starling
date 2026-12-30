exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
G=sorted(set(re.findall(r'"mcwfences:(\w+gate)"',open('/tmp/claude-0/s/232115658983/scratchpad/g/conv/carry/src/lib.rs').read())))
st=lambda x,y,z:str(do(f'block {x} {y} {z}').get('state'))
def espera(p,bien):
    for _ in range(25):
        s=[st(p[0],150+k,p[1]) for k in (0,1)]
        if bien(s): return True,s
        time.sleep(.1)
    return False,s
cmd('gamemode creative'); cmd('clear @s'); cmd('fill 0 150 20 40 156 40 air'); mal=[]
for i,g in enumerate(G):
    x,z=1+(i%9)*3,30+(i//9)*4; cmd(f'tp @s {x+.5} 150 {z-2.5} 0 30')
    for y in (150,151): cmd(f'setblock {x} {y} {z} mcwfences:{g}[facing=south]')
    forma=lambda o:lambda s:g in s[0] and 'fencepart=bottom' in s[0] and 'fencepart=top' in s[1] and all(f'open={o}' in v for v in s)
    r=[espera((x,z),forma('false'))]; time.sleep(.5)
    for o in ('true','false'): q=do(f'interact {x} 150 {z}'); r.append(espera((x,z),forma(o))+(q,))
    if not all(v[0] for v in r): mal.append((g,r))
print('BIEN',len(G)-len(mal),'de',len(G)); [print(str(m)[:700]) for m in mal[:3]]
