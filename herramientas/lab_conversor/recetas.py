exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
import glob,os
base,ns=sys.argv[1:]; I=sorted(os.path.relpath(p,f'{base}/data/{ns}/recipe')[:-5] for p in glob.glob(f'{base}/data/{ns}/recipe/**/*.json',recursive=True))
cmd('gamemode survival'); cmd('recipe take @s *'); ok=0; mal=[]
for i in I:
    cmd(f'recipe take @s {ns}:{i}'); c=' '.join(cmd(f'recipe give @s {ns}:{i}').get('chat') or [])
    if 'Unlocked' in c: ok+=1
    else: mal.append((i,c[:90]))
print(ns,'recetas aceptadas por el juego',ok,'de',len(I),mal[:3])
print('control inventada:',cmd('recipe give @s minecraft:no_existe').get('chat'))
