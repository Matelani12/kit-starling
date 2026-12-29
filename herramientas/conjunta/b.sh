#!/bin/bash
cd /home/user/lab
for n in "$@"; do d=$(python3 -I conv/tools/union.py fin/src/$n $n); scripts/build.sh $d $n > logs/bm-$n.txt 2>&1; e=$?; echo "$n exit=$e $(date +%T)"; [ $e = 0 ] && scripts/preparar_apps.sh $n; done
echo DONE
