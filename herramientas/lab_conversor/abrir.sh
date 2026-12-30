cd /home/user/lab; setsid nohup scripts/conrust.sh ${3:-/tmp/claude-0/s/232115658983/scratchpad/g/conv/carry} $1 $2 > logs/puerta.log 2>&1 &
sleep 4; cd /home/user/lab; for i in $(seq 60); do [ -S xdg/p.sock ] && break; sleep 1; done; timeout 60 python3 -I scripts/c.py "wait-for loaded --timeout 50" | cut -c1-120
