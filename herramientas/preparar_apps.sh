#!/bin/bash
# preparar_apps.sh NOMBRE... : monta la carpeta app de cada mod ya compilado (arranca y sale).
for m in "$@"; do timeout 300 /home/user/lab/scripts/run.sh $m --help > /home/user/lab/logs/r-$m.log 2>&1 || echo "FALLO $m"; done
