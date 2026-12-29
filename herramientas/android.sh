#!/bin/bash
# Los .smod de entrega/: comprobación de Android (compilando cada uno solo), reglas del servidor de
# mods y símbolos contra la base Android del mod plantilla. Requiere preparar_android.sh.
LAB=/home/user/lab; R=/home/user/puente-starling
for m in puente-0.4.0 tconstruct-1.1.2 prueba_veta-1.0.0 prueba_taller-1.0.0; do
  python3 $LAB/scripts/comprobar.py $LAB $R/entrega/$m.smod --build > $LAB/logs/and-${m%-*}.log 2>&1
  echo "$m exit $?: $(grep -c 'ANDROID OK' $LAB/logs/and-${m%-*}.log) ANDROID OK"
done
source $LAB/env.sh
python3 -I $LAB/scripts/modcheck.py $LAB $R/entrega/*.smod
python3 -I $LAB/scripts/simbolos.py $LAB/base-tpl $LAB/andr/out/{puente-0.4.0,tconstruct-1.1.2,prueba_veta-1.0.0,prueba_taller-1.0.0}/lib*.so
echo FIN
