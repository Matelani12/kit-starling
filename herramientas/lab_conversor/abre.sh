# abre.sh MUNDO CARPETA : cierra el juego anterior, abre uno nuevo y dice si entró
cd /home/user/lab; timeout 5 python3 -I scripts/c.py quit >/dev/null 2>&1; for i in $(seq 12); do [ -S xdg/p.sock ] || break; sleep 1; done
ANCHO=${ANCHO:-320} ALTO=${ALTO:-180} timeout 80 bash scripts/abrir.sh puerta $1 $2; [ -S xdg/p.sock ] || { grep -E '^Sunrise: (data|integrated)|error' logs/puerta.log | tail -3 | cut -c1-300; exit 1; }
timeout 5 python3 -I scripts/c.py "render-distance ${3:-3}" | cut -c1-40
