# Pruebas del conversor en el laboratorio

Montar: `bash herramientas/lab_conversor/montar.sh` en segundo plano (algo más de una hora; al acabar deja `/home/user/lab/LISTO`).
Los guiones se copian solos a `/home/user/lab/scripts` y trabajan en `/home/user/lab/tmp`: los mods en `tmp/mods/NOMBRE/mod.jar`
(se bajan de Modrinth por la huella de `MODS.md`) y lo convertido en `tmp/t/f_NOMBRE`.
Las pruebas de ventanas (`maq.py`) piden `ANCHO=960 ALTO=540` delante de `abre.sh`.
Android: bajar el NDK r28c a `lab/ndk`, `preparar_android.sh` una vez y luego `comprobar.py`.

- `botin.py CARPETA [TIRADAS]`: cuenta lo que sale en los cofres a los que el mod añade cosas y lo compara con lo que toca.
- `encanto.py ID ESPADA [NIVELES]`: pega a una vaca con ese encantamiento y cuenta rayos, dinamita y bloques rotos.
- `mesa.py`: qué ofrece la mesa de encantamientos para una espada y un pico (con `ANCHO=960 ALTO=540`).
- `tabla.py` (tarda unos minutos) y `cuchillos.py NS:CUCHILLO…`: tabla de cortar y cuchillos.
- `armarios.py [todo|mira]`, `bloques_fd.py [suelo|fuego]` y `tierras.py`: armarios, cestas, tatamis, cuerdas, combustibles y tierras de
  Farmer's Delight. Cada una en un mundo nuevo y sin compilar nada a la vez: con el ordenador cargado cuentan antes de tiempo.
- `olla.py recetas|basico|guarda|vuelve|fotos [PROYECTO]` y `fogon.py fogon|sarten|mano|guarda|vuelve [PROYECTO]`: olla, fogón y sartén.
  `fogon.py` necesita un mundo nuevo (los restos de otra prueba lo hacen fallar); `guarda` y, tras reabrir el mismo mundo, `vuelve`.
- `comidas.py` y `tartas.py`: Farmer's Delight (comer, efectos, mordiscos, raciones, comparador). El juego hereda el candado `flock`: ciérralo con `c.py quit` en la misma orden.
- `cultivos.py` y `silvestres.py botin|poner|mundo|mira MUNDO`: Farmer's Delight (siembra, crecer, abono, cosecha, plantas en el mundo).
- `abren.py CARPETA door|trapdoor`: abre y cierra las puertas o trampillas de un mod (las de garaje no: se enrollan).
- `abre.sh MUNDO CARPETA`: abre el juego con el mod convertido (`SALIDA/carry`). SimpleOres usa el mundo `SO1`.
- `sim.py CASO`: SimpleOres. Casos: hornos, placas, soporte, abre, pistas, cofres, tijeras, arcos, cubo, cubo2, calabaza. Necesita `tra.py` y los que él carga.
- `mas.py`, `bea.py`, `maq.py`, `arco.py`: MoreOres+ y Beautify.
- `tanda.sh NOMBRES…`: convierte varios mods. `sincubo.sh` ya no hace falta.
- `comprobar.py LAB MOD.smod --build`: comprobación de Android; nunca dos a la vez.
- `MODS.md`: los mods de prueba, con versión y licencia.
- `ENCARGO.md`: reglas comunes para los agentes; va en la raíz del laboratorio y cada encargo empieza por leerlo.
- `jp.sh CARPETA CLASE [MÉTODO]` (código de una clase, limpio) y `tanda.sh NOMBRES` (convierte varios mods a la vez).
- Pruebas sueltas de Farmer's Delight: `caida.py`, `esteras.py`, `come1.py`, `pollo.py`, `verfd.py`, `fotofd.py`.
- `criaturas.py`, `variantes.py`, `modelos.py` (criaturas propias) y `pestanas.py` (pestañas de creativo).
