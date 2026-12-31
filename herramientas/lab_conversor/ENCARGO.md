# Reglas comunes para los agentes (leer entero, es corto)
- Usa primero la skill `context-efficiency` (herramienta Skill; si no la tienes, lee /home/user/kit-starling/.claude/skills/context-efficiency/SKILL.md). Lecturas grandes: mismas ideas de `delegate-reading` (buscar antes de leer, offset/limit). No lances otros agentes.
- Consulta Graphify ANTES de grep o de abrir un archivo:
  `graphify query "words" --graph G --budget 600 | grep NODE | cut -c1-140`, `graphify explain "name" --graph G | head -20`
  G conversor = /home/user/kit-starling/herramientas/jar/graphify-out/graph.json  (al cambiar código: `graphify update herramientas/jar`)
  G API de mods de Starling = /home/user/lab/starling/crates/sunrise-mod-vocab/src/graphify-out/graph.json
- Conversor: /home/user/kit-starling/herramientas/jar. Cómo funciona: CONVERTIDOR.md (busca la sección, no lo leas entero).
- Convertir y compilar: `cd /home/user/lab; bash scripts/tanda.sh NAME | grep -E '===|^error|Error|AVISO|^  -' | cut -c1-200` (registro completo en tmp/f_NAME.log, proyecto en tmp/t/f_NAME/carry). Tarda ~1 min.
- Código Java del mod: `bash scripts/jp.sh tmp/mods/granja/c CLASE.CON.PUNTOS [METODO]` (javap limpio).
- Juego: solo cabe UNO. Abre y prueba siempre dentro del mismo candado:
  `flock -w 500 /home/user/lab/juego.lock bash -c 'cd /home/user/lab; timeout 90 bash scripts/abre.sh WORLD /home/user/lab/tmp/t/f_NAME/carry 2>&1 | tail -1; timeout 100 python3 -I -u scripts/TEST.py; python3 -I scripts/c.py quit'`
  Registro: logs/puerta.log. Ayudas do/cmd/c/item/foto/sala: ver cómo las carga scripts/encanto.py. No cierres un juego que no abriste tú.
- Todo arreglo va en el conversor y debe valer para cualquier mod: nada de nombres de Farmer's Delight en el conversor. Lo que no se entienda se deja fuera entero y se dice en el informe; no se inventa ni se cambia una prueba para que pase.
- Código y comentarios en español, compactos, en el estilo de los archivos vecinos. No hagas commit ni push. No publiques nada. No toques archivos que no sean los de tu encargo. Nada de dibujos ni sonidos de Minecraft en el repositorio.
- Órdenes de ~1 min, salidas recortadas. No más de una compilación a la vez por agente.
- Gasta poco: junta varias órdenes en un paso, no releas archivos, salidas de menos de 60 líneas. Si algo se atasca tras 3 intentos, déjalo, sigue con lo demás y dilo. Meta: menos de 60 llamadas a herramientas.
- Si hay otra IA trabajando a la vez, puede haber archivos a medio cambiar (traduce.py, objetos.py): si una conversión falla por un archivo que no es tuyo, espera un minuto y repite. Para no pisar carpetas, usa el nombre de mod que te den.
- Los nombres de Rust/JSON de Starling se comprueban en su código, no se adivinan. `sunrise` = nombre interno de Starling.
- OJO candado: el juego hereda el candado `flock` mientras está abierto; termina SIEMPRE la orden con `python3 -I scripts/c.py quit`. Si una prueba pasa de 90 s, lánzala en segundo plano escribiendo en tmp/NOMBRE.txt y mira ese archivo (no la cortes con `timeout | head`).
- Compara SIEMPRE todos los valores con el código original (una tabla de todos los objetos/recetas), no solo los que pruebas en el juego: en encargos anteriores se colaron una cebolla que no se comía y una saturación de 288.
- Todo mod convertido sale con sus pestañas de creativo y sus objetos dentro (`pestanas.py`): si añades objetos, comprueba que están en ellas.
- Dónde hace Starling lo mismo que un método de Minecraft: `cd /home/user/lab/starling; python3 tools/port_ledger.py where Clase.metodo | head -8 | cut -c1-200` (si dice "No ledger yet": `build --jar .local/minecraft/26.3/jars/client.jar`, unos minutos, de fondo).
