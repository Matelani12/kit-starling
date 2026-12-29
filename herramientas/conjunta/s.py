import sys; sys.path.insert(0,'/home/user/lab/fin'); sys.dont_write_bytecode=True
from run import *
p,g=start(sys.argv[1],sys.argv[2])
import time
while p.poll() is None: time.sleep(5)
