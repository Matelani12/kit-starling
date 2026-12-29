#!/usr/bin/env python3
# run.py DIR "mods en orden" : arranca, 17 OK, informe, dos /reload, guarda listas en fin/out/DIR
import os, sys, subprocess, time, shutil, glob, pathlib
LAB='/home/user/lab'; os.environ['XDG_RUNTIME_DIR']=LAB+'/xdg'
sys.path.insert(0,'/home/user/kit-starling/herramientas/auto'); sys.dont_write_bytecode=True
from g import G
D,mods=sys.argv[1],sys.argv[2]
def start(D,mods,world=None):
    s=f'{LAB}/xdg/{D}.sock'
    if os.path.exists(s): os.remove(s)
    env=dict(os.environ,SOCK=s,MODS=mods,ORDEN=os.environ.get('IDS',mods))
    p=subprocess.Popen(['timeout','900',LAB+'/scripts/juntos.sh',D,'--world',world or D,'--creative'],env=env,stdout=open(f'{LAB}/logs/{D}.log','w'),stderr=subprocess.STDOUT)
    g=G(D); print('loaded',g('wait-for loaded --timeout 300'),flush=True); time.sleep(8); return p,g
def chat(g,x):
    r=g('command '+x); return ' | '.join(r.get('chat',[])) or str(r)
def files(D,tag):
    out=pathlib.Path(f'{LAB}/fin/out/{D}'); out.mkdir(parents=True,exist_ok=True)
    for f in glob.glob(f'{LAB}/{D}/**/*.txt',recursive=True):
        n=os.path.basename(f)
        if n in ('puente-conexiones.txt','thaumcraft-aspectos-calculados.txt'): shutil.copy(f,out/(tag+'.'+n))
def stop(p,g):
    print(g('quit'),flush=True)
    try: p.wait(90)
    except Exception: p.kill(); print('killed')
if __name__=='__main__':
    shutil.rmtree(f'{LAB}/{D}',ignore_errors=True)
    t=time.time(); p,g=start(D,mods); print('secs',round(time.time()-t-8))
    for tag in ('t0','r1','r2'):
        if tag!='t0': print(chat(g,'reload')[:300]); time.sleep(20)
        print(tag,'17:',chat(g,'puente_prueba')[-200:]); print(tag,chat(g,'puente')[:600],flush=True)
        files(D,tag)
    stop(p,g)
