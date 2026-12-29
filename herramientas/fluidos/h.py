import socket,time,re,sys,json
class G:
    def __init__(s,d):
        for _ in range(600):
            try: k=socket.socket(socket.AF_UNIX); k.connect(f'/home/user/lab/xdg/{d}.sock'); break
            except OSError: k.close(); time.sleep(.5)
        s.f=k.makefile('rw'); s.log=open(f'/home/user/lab/{d}/home/logs/latest.log',errors='replace')
    def raw(s,l):
        s.f.write(l+'\n'); s.f.flush(); return s.f.readline()
    def c(s,x,wait=.25):
        s.log.read(); s.raw('command '+x); time.sleep(wait)
        return [l.split('[CHAT] ',1)[1].strip() for l in s.log.read().split('\n') if '[CHAT] ' in l]
    def data(s,p,path):
        for t in range(3):
            r=' '.join(s.c(f'data get block {p[0]} {p[1]} {p[2]} {path}'))
            if 'following block data' in r: return r.split('following block data: ',1)[1]
            if 'Found no elements' in r or 'not a block entity' in r: return ''
        return '?'+r
    def tank(s,p):
        out={}
        for e in re.findall(r'\{([^{}]*)\}',s.data(p,'tank')):
            i=re.search(r'id: "([^"]+)"',e); a=re.search(r'amount: (\d+)',e)
            if i and a: out[i[1].split(':')[1]]=out.get(i[1].split(':')[1],0)+int(a[1])
        return out
    def items(s,p): return [x.split(':')[1] for x in re.findall(r'id: "([^"]+)"',s.data(p,'Items'))]
    def held(s): 
        r=' '.join(s.c('data get entity @s SelectedItem.id')); m=re.findall(r'"([^"]+)"',r); return m[-1].split(':')[1] if m else '-'
    def set(s,p,b): s.c(f'setblock {p[0]} {p[1]} {p[2]} {b}')
    def fill_tank(s,p,f,n):
        ns='minecraft' if f in('lava','water') else 'tconstruct'
        s.c(f'data merge block {p[0]} {p[1]} {p[2]} {{tank:[{{id:"{ns}:{f}",amount:{n}}}]}}')
    def put(s,p,i,item): s.c(f'item replace block {p[0]} {p[1]} {p[2]} container.{i} with {item}')
    def near(s,p): s.c(f'tp @s {p[0]+.5} {p[1]} {p[2]-1.8} 0 30',.6)
    def click(s,p,wait=.3): s.raw(f'interact {p[0]} {p[1]} {p[2]}'); time.sleep(wait)
    def hand(s,item): s.c(f'item replace entity @s weapon.mainhand with {item}',.6)
def total(*ds):
    out={}
    for d in ds:
        for k,v in d.items(): out[k]=out.get(k,0)+v
    return out
