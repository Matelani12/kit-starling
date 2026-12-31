# pestanas.py NOMBRE x,y|escribe:texto … : abre el inventario creativo y hace una foto tras cada pulsación (x,y en píxeles
# de la interfaz, con `click-at`: la mitad que en la foto a 960x540).
import sys; NOMBRE, P = sys.argv[1], sys.argv[2:]; sys.argv = ['x', '1']
exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
cmd('gamemode creative'); time.sleep(1); do('key e tap'); time.sleep(1.5)
def foto(n): time.sleep(1.5); do(f'screenshot /home/user/lab/tmp/pest/{NOMBRE}_{n}.png')
foto(0)
for n, a in enumerate(P, 1):
    if a.startswith('escribe:'): do('type ' + a[8:])
    else: print(a, str(do('click-at ' + a.replace(',', ' ')))[:150])
    foto(n)
