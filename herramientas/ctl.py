import socket, sys, time
s = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); f = s.makefile('rw')
for line in sys.argv[2:]:
    if line.startswith('sleep '): time.sleep(float(line[6:])); continue
    f.write(line+'\n'); f.flush(); print(line, '->', f.readline().strip()[:600])
