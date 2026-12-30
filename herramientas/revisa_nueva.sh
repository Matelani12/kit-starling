#!/bin/bash
# revisa.sh PAQUETE [N] : cargo check de un mod; enseña cuántos errores hay y los N primeros, cortos
source /home/user/lab/env.sh; unset RUSTC_WRAPPER; cd /home/user/lab/NV
timeout 115 cargo check --message-format short -p $1 > $1.log 2>&1; echo "salida $? · errores: $(grep -cE ': error' $1.log)"
grep -E ': error' $1.log | cut -c1-230 | head -${2:-40}
