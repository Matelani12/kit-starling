# Cómo continuar en otra sesión

Para el usuario: abre una sesión nueva con el repositorio `kit-starling` y escribe:

> Lee CONTINUAR.md y sigue con el mod puente. Usa las skills context-efficiency y
> delegate-reading, y Graphify.

## Para quien continúe

1. Lee `ESTADO.md` si existe (qué está hecho y el paso siguiente) `CONTRATO.md` y luego `PLAN.md`.
   Si falta `ESTADO.md`, la fase 0 no llegó a guardarse: empieza por ella.
2. Notas de memoria útiles, si la sesión las tiene: starling-forge-bridge,
   starling-test-kit, starling-android-check, starling-porting-pitfalls.
3. El laboratorio (Starling v0.9.3, juego, NDK) no se guarda: hay que montarlo.

## Decisiones tomadas con el usuario

- Conectar los mods con registros compartidos, sin enlazar el código de otro mod.
- `puente_prueba` es idea del usuario: examina el puente y escribe OK o FALLO en el chat.
- Reparto: el modelo principal diseña y revisa; un agente Sonnet escribe y prueba;
  Haiku solo para buscar y resumir.
- Guardar aquí el avance al final de cada fase.
- No usar el conector Starling para enviar el puente a la biblioteca pública.
  Publicar solo si el usuario lo pide.
- Responder en español, con palabras sencillas.

## Herramientas que el usuario quiere usar

- Graphify: `uv tool install graphifyy`, luego `graphify update <carpeta>`.
- Skills context-efficiency y delegate-reading, de
  github.com/faizanOckto/claude-token-skills (revisadas el 28-12-2026, commit 8a66947:
  solo texto). Ya están en `.claude/skills/` de este repositorio.

## Falta del usuario

- `.smod` de JEI (`jei_starling-26.3.4`) y de mods de otros autores: no se guardan aquí.
- Fase 3: envió `thaumcraft-0.110.0_3.smod`, que ya lleva todo el código. En marcha (29-12-2026): los
  objetos sin aspectos los reciben de `puente:receta` y `puente:familia`; la lista hecha a mano manda.
  El usuario confirma que la 0.110.0 es su versión más nueva: la 0.110.1 sale de ella. No guardar ese código aquí sin preguntar.
- Probar en el teléfono los `.smod` de cada fase.

## Confirmado en el teléfono del usuario

- Fase 0 (0.1.0): 3 OK. Fase 1 (0.2.0): 17 OK, 0 FALLO, 29-12-2026. Capturas `pruebas/telefono-*`.
- También se contiene allí el `panic` de otro mod, que era una duda abierta.

- 0.4.0 con Tinkers' 1.1.2, `prueba_veta` y `prueba_taller` (29-12-2026, capturas `pruebas/telefono-040-*`):
  funciona. 8 objetos conectados, 31 dudosos sin tocar, 0 fallos, 55 ms. La junta del taller se fabrica
  con el estaño de la veta; un lingote se funde en Tinkers' y vuelve a salir 1 a 1.
  `puente_prueba` no estaba instalado: las 17 pruebas no se repitieron con la 0.4.0 en el teléfono.
- Por mejorar: `/puente porque` sin texto da el error rojo del juego; debería explicar cómo se usa.

- 0.5.0 con Tinkers' 1.1.3 y Thaumcraft 0.110.1 (29-12-2026, capturas `pruebas/telefono-050-*`): carga y
  funciona, con JEI, Create y `prueba_veta` puestos. 0 fallos anotados, 14 objetos conectados, 42 dudosos sin
  tocar, 6 recetas calculadas, 33 etiquetas madre, 160 ms. `/puente porque` sin texto ya explica su uso.
  Aspectos en objetos ajenos: estaño de la veta (Metallum 10), madera Skyroot (Herba 20), melter de Tinkers'.
  El melter funde un lingote y la mesa saca un lingote. No se ve en las capturas: las recetas calculadas
  usadas en máquinas de Create, tuberías con líquidos de Tinkers', ni las 17 pruebas.
- Twilight Forest: el usuario dijo que lo mandaba el 29-12-2026, pero solo llegaron las 10 capturas.

## Mod de un amigo del usuario: Create (29-12-2026)
- `create-mod-1_1_0.smod` (id `create`, 6.0.11-0.2.0, MIT): enviado por el usuario para probarlo con el
  puente. No se guarda aquí; si hace falta en otra sesión, pedirlo. Resultado (Linux): el paquete tal cual NO compila
  contra 0.9.3 (`src/glue/states.rs:543`, falta el campo `rotation`; en copia de laboratorio se añadió `..`).
  Así carga con el puente; zinc y latón se funden y vuelven 1 a 1 en Tinkers'; el molino no toca el estaño ajeno.
- Leído en su código: 515 de sus 1.884 archivos de receta están apagados por el propio mod (condición
  `mod_loaded: create_horizon_left_out`); entre ellos, los de metales de otros mods. Pide `FLUIDS` a los
  bloques vecinos: sus tuberías deberían ver los tanques de Tinkers' 1.1.3 (sin probar).
- Graphify: `graphify update <carpeta>`, luego `query`, `affected` y `explain` con `--graph`.

## Puente 0.4.0 con mods reales (Linux, 29-12-2026)
- 11 mods de otros autores + Create + Tinkers' cargan juntos (copias de laboratorio convertidas; ninguno
  carga tal como se descarga). No cargan: actuallyadditions y rangedpumps (datos rechazados por el juego).
- El puente no etiquetó mal nada, pero tampoco conectó nada nuevo en ellos: ya traen etiquetas, o sus
  recetas están en el código. Plomo, estaño, osmio y uranio de Mekanism se funden sin necesitar reglas.
- Puente 0.5.0 (hecho, Linux y Android OK; detalles en `ESTADO.md` y `CONTRATO.md`): polvos con material
  conocido, etiquetas madre, recetas de máquina calculadas por plantilla y ayuda en `/puente porque`.
  Con él, Create tritura, funde y lava el estaño ajeno igual que su zinc; se funden los polvos de Mekanism.
  En el teléfono: carga y calcula (ver arriba).
- Prueba conjunta (Linux): puente 0.5.0, Tinkers' 1.1.3, Thaumcraft 0.110.1 y los de prueba; y lo mismo con
  Create y Mekanism. 17 OK, dos órdenes, mundo de las versiones anteriores intacto, sin aspectos de más.
  Aviso sin aclarar al cargar: recetas con `c:nuggets|plates|storage_blocks/tin` «cannot be placed».

## Fase 3: Thaumcraft 0.110.1 (Linux, 29-12-2026)
- `parches/thaumcraft-0.110.1-aspectos.patch`: se aplica con `git apply` sobre el paquete 0.110.0
  descomprimido. Android: OK, ACEPTADO, 0 símbolos faltan. Confirmado en su teléfono (ver arriba).
- 225 objetos ganan aspectos con Tinkers' y los mods de prueba (65-280 ms); 358 con Create y Mekanism
  (337 ms). Mismo resultado en dos órdenes de carga; sin el puente, igual que antes. 192 pruebas de unidad.
- El usuario corrige a mano en `sunrise-mods/thaumcraft-aspectos.json`; la lista calculada queda en
  `sunrise-mods/thaumcraft-aspectos-calculados.txt`.
- Límites: los metales desconocidos salen todos iguales; menas y brutos desconocidos, sin aspectos; en
  multijugador el cliente no vería los nuevos (deducido, sin probar).

## Líquidos: Tinkers' 1.1.3 (Linux, 29-12-2026)
- `parches/tconstruct-1.1.3-liquidos.patch`: se aplica con `git am` sobre la rama `tconstruct` (ecf81f9b),
  que sigue en la 1.1.2.
- Sus tanques, fundición y moldes ofrecen `FLUIDS`. Create y Enderstorage meten y sacan metal o lava con
  cantidades exactas; rangedpumps llena un tanque de agua (copia de laboratorio con una receta corregida).
- Mod de prueba: `pruebas/fluidos/prueba_tubo`. Android: OK, ACEPTADO, 0 símbolos faltan.
- Grifos, canales, aleador, fundición abrasada y mundo de la 1.1.2: igual que en la 1.1.2, sin pérdidas.
- Enviados al usuario juntos: puente 0.5.0, Tinkers' 1.1.3 y Thaumcraft 0.110.1. Cargan en su teléfono (ver arriba).

## Fase 2, decisiones (29-12-2026)

- Tinkers' 1.1.1 ya funde y moldea metales ajenos por etiqueta `c:` (visto en el juego, en Linux).
- Tinkers' 1.1.2: quitar `serde` con `derive` (en Linux impide cargar otros mods a la vez),
  elegir siempre el mismo objeto cuando dos mods tienen el mismo metal, y conectarse al
  puente para la preferencia y los metales anunciados. Sin el puente debe funcionar igual.
- Un metal desconocido trae su propio fluido (ver el final de `CONTRATO.md`).
- El usuario confirma (29-12-2026) que Tinkers' 1.1.1 le carga bien en el teléfono junto a
  otros mods: el choque de `serde` se ha visto solo en Linux.
- El código de Tinkers' 1.1.2 está en la rama `tconstruct` de este repositorio (primer commit:
  la 1.1.1 que envió el usuario).
- El mod preferido sale de `preferencia` en las excepciones del puente (0.2.2).

## Estado al 29-12-2026 (escrito con el puente 0.4.0; lo nuevo está arriba)
- Hecho en Linux: núcleo, metales, Tinkers' 1.1.2, JEI (0.3.0) y conexión automática (0.4.0).
- Probado por el usuario en el teléfono (ver arriba; `puente_prueba(_b)` sin confirmar con la 0.4.0): puente 0.4.0, Tinkers' 1.1.2,
  `puente_prueba`, `puente_prueba_b`, `prueba_veta` y `prueba_taller`.
- Sigue: 1) corregir lo que falle en el teléfono; 2) probar con mods reales de otros autores (en curso;
  ya no hay que pedir `.smod`: catálogo https://horizon-rust.github.io/horizon-mods/index.json, se
  convierten con `mod_lib.py` de starling-client/mod-builds; no guardarlos aquí); 3) fluidos entre mods (Tinkers' no ofrece `FLUIDS`); 4) Thaumcraft
  (pedir su código, 0.111.0 o posterior); 5) Twilight Forest; 6) guía para autores.
- El orden lo pidió el usuario: el puente es para todos los mods, no solo los suyos.

## Cómo quiere trabajar el usuario
- Juega en un teléfono Android y puede que no programe: español, corto y sencillo, sin jerga.
- **Ideal:** cualquier mod se conecta solo, sin modificarlo cada vez (el ejemplo es JEI). Todos los
  mods usan la API de mods de Starling: el puente lee de ahí. Los nombres solo proponen.
- Quiere que se usen las skills y Graphify "sin limitarse", agentes con modelos más baratos para
  gastar menos, y que se le avise cuando convenga cambiar de sesión (guardando todo antes).
- A veces pregunta "del 1 al 100": responder con un número y qué falta. El último fue 70.
- Dio permiso general para el proyecto **en la sesión anterior**. Consultar siempre antes de borrar
  archivos suyos, publicar o usar sus cuentas. Su correo es privado.
- Sus mods de Twilight Forest y Telekinesis son de uso personal. El Twilight Forest no debe llevar
  biomas, árboles ni menas de Thaumcraft.

## Encargos a los agentes (lo que funcionó)
Uno cada vez, con: objetivo, archivos que leer, pruebas dentro del juego, "nunca debilitar una prueba",
`cargo sunrise-mod` solo en copias, parar solo sus procesos, commits locales sin push ni nombre de
modelo, nada del juego en el repo, informe corto. La sesión principal revisa el código, mira las
capturas y hace el push.
