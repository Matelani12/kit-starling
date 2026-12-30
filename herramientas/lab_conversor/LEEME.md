# Pruebas del conversor en el laboratorio

Copia de los scripts de `/home/user/lab/scripts` (más `env.sh`, que va en `/home/user/lab/`). El laboratorio no se
guarda: se monta como dice `ESTADO.md` y se copian estos archivos encima de los de `herramientas/`.
Llevan escrita la carpeta temporal de la sesión del 30-12-2026 (`/tmp/claude-0/s/232115658983/scratchpad`): cámbiala por la nueva.

- `abre.sh MUNDO CARPETA`: abre el juego con el mod convertido (`SALIDA/carry`). SimpleOres usa el mundo `SO1`.
- `sim.py CASO`: SimpleOres. Casos: hornos, placas, soporte, abre, pistas, cofres, tijeras, arcos. Necesita `tra.py` y los que él carga.
- `mas.py`, `bea.py`, `maq.py`, `arco.py`: MoreOres+ y Beautify.
- `tanda.sh NOMBRES…`: convierte varios mods. `sincubo.sh` ya no hace falta.
- `comprobar.py LAB MOD.smod --build`: comprobación de Android; nunca dos a la vez.
- `MODS.md`: los mods de prueba, con versión y licencia.
