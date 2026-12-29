#!/bin/bash
# partida.sh (en lab/jj/run.sh) DIR "mods" WORLD ordenes... : arranca, entra, hace las órdenes y sale.
cd /home/user/lab; D=$1; jj/start.sh $D "$2" $3; shift 3
python3 -I fase2/g.py $D 'wait-for loaded --timeout 250' 'sleep 8' "$@" 'quit' | cut -c1-200
