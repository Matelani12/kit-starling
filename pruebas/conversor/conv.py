import sys,re; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
g=G(sys.argv[1]); L='/home/user/lab/logs/'
def c(x): return ' '.join(g('command '+x).get('chat',[]))
def cuenta(x,i):
    t=c(f'data get block {x} 200 1 Items'); return sum(int(m.group(1) or m.group(2)) for m in re.finditer(r'\{[^{}]*count: (\d+)[^{}]*id: "minecraft:%s"[^{}]*\}|\{[^{}]*id: "minecraft:%s"[^{}]*count: (\d+)[^{}]*\}'%(i,i),t))
def hay(): return {'carbon':cuenta(0,'coal'),'diamante':cuenta(2,'diamond')}
def toca(*p):
    for x,y in p: g(f'click-at {x} {y}')
