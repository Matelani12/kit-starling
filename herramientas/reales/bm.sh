#!/bin/bash
# bm.sh NOMBRE:CARPETA... : compila en serie; una línea por mod en lab/logs/builds.txt
for p in "$@"; do n=${p%%:*}; s=${p#*:}; t=$(date +%s); /home/user/lab/scripts/build.sh $s $n > /home/user/lab/logs/bm-$n.txt 2>&1; echo "$n exit=$? secs=$(($(date +%s)-t))" >> /home/user/lab/logs/builds.txt; done
