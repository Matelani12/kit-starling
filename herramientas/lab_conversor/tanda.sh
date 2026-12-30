cd /tmp/claude-0/s/232115658983/scratchpad; source /home/user/lab/env.sh; export SUNRISE_SDK_BASE=$LAB/sdk
for m in "$@"; do rm -rf t/f_$m; timeout 100 bash /home/user/kit-starling/herramientas/jar/convertir.sh $PWD/mods/$m/mod.jar $PWD/t/f_$m $PWD/starling > f_$m.log 2>&1 & done; wait
for m in "$@"; do echo "=== $m $(grep -c '^Built' f_$m.log)"; grep -E 'con material|^error|Error|modelo que|AVISO|PARADO|comportam|^  - |QUÉ FALTA' f_$m.log | cut -c1-260; done
