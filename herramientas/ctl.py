import socket, sys, time
for _ in range(240):
    try:
        s = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); break
    except OSError:
        time.sleep(0.5)
f = s.makefile('rw')
for line in sys.argv[2:]:
    if line.startswith('sh '): __import__('subprocess').run(line[3:], shell=True, check=True); continue
    if line.startswith('sleep '): time.sleep(float(line[6:])); continue
    f.write(line+'\n'); f.flush(); print(line, '->', f.readline().strip()[:int(__import__('os').environ.get('ANCHO','600'))])
