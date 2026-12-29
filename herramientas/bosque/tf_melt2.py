import sys; NOMBRE = sys.argv[1]; sys.argv = ['', NOMBRE]
import os; AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, AQUI)
exec(open(AQUI + '/exp.py').read())
LAB = os.environ.get('LAB', '/home/user/lab')
def shot(name): g(f'screenshot {LAB}/logs/{name}.png')
g('close'); setup()
TB, BA, NC, IC = 'tconstruct:seared_table', 'tconstruct:seared_basin', 'tconstruct:nugget_cast', 'tconstruct:ingot_cast'
print('molde de lingote con oro:', melt('minecraft:gold_ingot'), end=' ')
molde_i = cast('minecraft:iron_ingot'); print(molde_i, flush=True)
def row(it, mold, blk, foto=None):
    lava(); m = melt(it, 150)
    if isinstance(m, tuple): print(it, m, flush=True); return
    r = cast(mold, blk); print(it, '| fundido', m, '| moldeado', r[0], 'gasta', r[1], '| queda', tank(), flush=True)
    if foto: g('look-at 1.5 200.9 0.5'); time.sleep(1); shot(foto)

def lava(): c('data merge block 0 199 0 {tank:[{id:"tconstruct:blazing_blood",amount:4000}]}')
T='twilightforest:'
molde_i='x'
for it,m,b in [('knightmetal_ingot',IC,TB),('fiery_ingot','minecraft:iron_ingot',TB),('knightmetal_block',None,BA)]:
    lava(); mm=melt(T+it,40); q=tank(); print(it,mm,q,cast(m,b),tank(),flush=True)
g('quit')
