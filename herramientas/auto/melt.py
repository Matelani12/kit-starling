import sys; NOMBRE = sys.argv[1]; sys.argv = ['', NOMBRE]
exec(open('/home/user/lab/fase2/exp.py').read())
def shot(name): g(f'screenshot /home/user/puente-starling/pruebas/fase2g-{name}.png')
g('close'); setup()
TB, BA, NC, IC = 'tconstruct:seared_table', 'tconstruct:seared_basin', 'tconstruct:nugget_cast', 'tconstruct:ingot_cast'
print('molde de lingote con oro:', melt('minecraft:gold_ingot'), end=' ')
molde_i = cast('minecraft:iron_ingot'); print(molde_i, flush=True)
def row(it, mold, blk, foto=None):
    lava(); m = melt(it, 150)
    if isinstance(m, tuple): print(it, m, flush=True); return
    r = cast(mold, blk); print(it, '| fundido', m, '| moldeado', r[0], 'gasta', r[1], '| queda', tank(), flush=True)
    if foto: g('look-at 1.5 200.9 0.5'); time.sleep(1); shot(foto)
V = 'prueba_veta:'
row(V+'tin_nugget', NC, TB)
row(V+'tin_ingot', IC, TB, 'funde-lingote')
row(V+'tin_block', None, BA, 'funde-bloque')
row(V+'raw_tin', IC, TB)
row(V+'tin_ore', IC, TB)
