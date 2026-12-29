import socket,sys,time,os
def main():
    d=sys.argv[1]
    for _ in range(600):
        try:
            s=socket.socket(socket.AF_UNIX); s.connect(f'/home/user/lab/xdg/{d}.sock'); break
        except OSError: s.close(); time.sleep(0.5)
    f=s.makefile('rw'); log=open(f'/home/user/lab/{d}/home/logs/latest.log',errors='replace'); log.seek(0,2)
    def show():
        time.sleep(0.4)
        for l in log.readlines():
            if '[tubo]' in l or ('[CHAT]' in l and 'following' in l) or 'panicked' in l or '[mod_tconstruct' in l and ('WARN' in l or 'ERROR' in l): print(l.split('[tubo] ')[-1].rstrip()[:220])
    for line in sys.argv[2:]:
        if line.startswith('sleep '): time.sleep(float(line[6:])); continue
        f.write(line+'\n'); f.flush(); r=f.readline().strip()
        if not line.startswith('command ') or '"ok":true' not in r.replace(' ',''): print(line,'->',r[:int(os.environ.get('N','300'))])
        show()
main()
