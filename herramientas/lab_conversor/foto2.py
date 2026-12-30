exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
time.sleep(12); do('look 0 8'); time.sleep(1); print(do('screenshot /home/user/lab/tmp/muebles.png').get('ok'))
