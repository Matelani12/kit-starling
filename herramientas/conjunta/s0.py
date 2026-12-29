import sys; sys.path.insert(0,'/home/user/lab/fin'); sys.dont_write_bytecode=True
from run import *
import time
p,g=start(sys.argv[1],sys.argv[2],'Mundo')
while p.poll() is None: time.sleep(5)
