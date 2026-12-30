import json,sys
P=json.load(open('/home/user/lab/logs/procesos.json')); V0={ 'objeto:'+l.split()[0]:float(l.split()[1]) for l in open('/home/user/lab/logs/valores.txt')}
V0['fluido:minecraft:lava']=.064; V0['fluido:minecraft:water']=0.
V=dict(V0)
def cost(e,pr):
    s=0
    for o,n in e:
        c=[pr[x] for x in o if x in pr]
        if not c: return None
        s+=min(c)*n
    return s
ap=set()
def completar():
    sab=set(V)
    for _ in range(100):
        ig=True
        for e,s in P:
            un=[(o,n) for o,n in s if o not in sab]
            if not un: continue
            c=cost(e,V)
            if not c: continue
            q=c-sum(V[o]*n for o,n in s if o in sab)
            if q<=c*.05: continue
            v=q/sum(n for _,n in un)
            for o,n in un:
                if o not in V or v<V[o]*(1-1e-9): V[o]=v; ig=False
        if ig: break
completar()
for x in ('objeto:create:raw_zinc','objeto:create:zinc_ore','objeto:create:deepslate_zinc_ore','objeto:create:zinc_ingot'):
    if x not in V: V[x]=256.; ap.add(x)
completar()
B=dict(V); why={}
for r in range(100):
    ig=True
    for e,s in P:
        if len(e)!=1: continue
        o,n=e[0]; g=sum(B[x]*m for x,m in s if x in B)/n
        for i in o:
            nv=min(g,V[i]*10000) if i in V else g
            if nv>0 and nv>B.get(i,0)*(1+1e-9): B[i]=nv; why[i]=(r,s); ig=False
    if ig: break
print('subir rondas',r)
S=dict(B); wy={}
for r in range(100):
    ig=True
    for e,s in P:
        c=cost(e,S)
        if c is None: continue
        g=sum(S[x]*m for x,m in s if x in S)
        if g>c*(1+1e-9):
            for x,_ in s:
                if x in S: S[x]*=c/g; wy[x]=(e,c,g)
            ig=False
    if ig: break
print('bajar rondas',r)
sh=lambda x:x.replace('objeto:','').replace('minecraft:','')
big=sorted((x for x in V if V[x]>0 and B[x]>V[x]*3),key=lambda x:-B[x]/V[x])
print('suben x3:',len(big)); 
for x in big[:22]: print(' +',sh(x),V[x],round(B[x],1),'<-',sh(str(why[x][1]))[:130])
low=sorted((x for x in V0 if V[x]>0 and S[x]<V[x]*.9),key=lambda x:S[x]/V[x])
print('bajan:',len(low))
for x in low[:14]+[y for y in low if any(y.endswith(k) for k in('gold_ingot','iron_ingot','copper_ingot','coal','redstone','diamond'))][:12]: print(' -',sh(x),V[x],round(S[x],2),'<-',sh(str(wy[x][0]))[:150],round(wy[x][1],2),round(wy[x][2],2))
for k in sys.argv[1:]:
    print('==',k,V.get(k),B.get(k),S.get(k),why.get(k),str(wy.get(k))[:300])
