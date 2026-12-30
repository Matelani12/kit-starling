# Estado de la fase 0

## Hecho
- Laboratorio en /home/user/lab (fuera del repo): Starling v0.9.3 clonado en lab/starling,
  Rust 1.99.1, JDK 25 en lab/jdk, archivos del juego en lab/mc (verificados por sha1),
  NDK r28c en lab/ndk, mod-builds en lab/mod-builds.
- SDK local, sunrise-prepare y recursos listos.
- `puente/` y `puente_prueba/` compilan en Linux, cada uno solo (.smod en lab/build).
- En el juego: juntos (compilados por separado) las 3 pruebas dan OK; solo, el mod de prueba
  dice que el puente no está; con un puente alterado las 3 dan FALLO. Capturas en `pruebas/`.

## Comandos que funcionaron
    git clone --depth 1 --branch v0.9.3 https://github.com/starling-client/starling /home/user/lab/starling
    rustup toolchain install 1.99.1 --profile minimal -c clippy,rust-src
    python3 -I lab/scripts/minecraft.py /home/user/lab/mc /home/user/lab/starling/research-lock.json
    source /home/user/lab/env.sh; cd lab/starling; tools/developer_sdk.sh /home/user/lab/sdk

## Diseño
- puente declara `puente:servicios_v1`; el mod de prueba declara `puente_prueba:puente_v1`.
  Cada uno lee el registro del otro, sin dependencias.

## Android y paquetes
- `comprobar.py --build`: los dos, por separado, ANDROID OK (lab/logs/and-*.log).
- `modcheck.py` (mod-builds dbc2953): los dos ACEPTADO; una copia con un crate inventado, RECHAZADO.
- `simbolos.py`: contra una base Android compilada con el mod plantilla, faltan 0 símbolos.
  Contra el APK oficial no sirve comparar: nuestra base local tiene otros hashes (hasta std).
- Paquetes en `entrega/`.
- NADA probado en un teléfono.

## Problemas abiertos
- El JSON de la versión que publica Mojang hoy no es el fijado: usar el de `manifest_sha1`
  de research-lock.json (minecraft.py ya lo hace).
- `cargo sunrise-mod build` no puede bajar el Cargo.lock del juego (404): copiar
  lab/starling/Cargo.lock a la ruta que indica el error y repetir.
- libsunrise_patch.so sale distinto en cada compilación; al juntar se usa el del primero
  (probado en los dos órdenes).

- La build Android sin red pide `wasip1`: hacer antes el cargo fetch que ya incluye
  preparar_android.sh.

## Cómo repetir (scripts en `herramientas/`, se copian a lab/scripts; env.sh a lab/)
    for m in puente puente_prueba puente_prueba_b; do lab/scripts/build.sh $PWD/$m $m; done   # desde el repo
    lab/scripts/preparar_apps.sh puente puente_prueba puente_prueba_b
    Xvfb :77 -screen 0 1280x720x24 &
    MODS="puente puente_prueba puente_prueba_b" lab/scripts/partida.sh T1 W1 "command puente_prueba" "command puente"
    # resultado: lab/logs/T1.puente.txt; el orden de MODS es el orden de carga
    lab/scripts/unidad.sh; lab/scripts/nucleo_limpio.sh
    bash lab/scripts/preparar_android.sh    # una vez
    lab/scripts/android.sh                  # los tres .smod de entrega/
    python3 -I lab/scripts/sabotaje.py $PWD lab/sab   # copias estropeadas (puente_sab, puente_prueba_b_sab)

## Fase 0 cerrada (29-12-2026)
El usuario instaló los dos .smod en su teléfono: las tres pruebas dan OK (`pruebas/telefono-fase0.jpg`).
Siguiente: fase 1, según `CONTRATO.md` y `PLAN.md`.

# Fase 1

## Paso 0 (experimentos en el juego, Linux, dos mods compilados por separado; lab/exp, lab/logs/jexp*)
- (a) `host.registry` con otro tipo Rust y el mismo nombre: devuelve `None`, sin panic.
- (b) `catch_unwind` contiene el panic de una clausura de otro mod; el juego sigue y la puerta
  vuelve a responder.
- (c) Un `Arc<dyn Fn>` guardado sigue valiendo tras `/reload` y tras salir y entrar al mundo
  (los `static` del otro mod conservan su valor).
- (d) Se leen con `std::fs` `config_dir()/...`, `instance_dir()/sunrise-mods/...` y `datapacks/`.
  En Android, `config/` solo se ve en Archivos si la app tiene acceso a todo el almacenamiento;
  `sunrise-mods/` se ve siempre (GameFolder.java). El puente lee los dos sitios.
- Etiquetas: `tags().registry_tag_names/registry_tag("minecraft:item", ...)` dan las `c:ingots/*`.

## Fase 1, versión 0.2.0: hecha y probada en Linux (29-12-2026)
- Núcleo en `puente/src/nucleo/` (sin nombrar mecánicas ni mods), materiales en `material.rs`,
  `/puente`, excepciones; `puente_prueba` (17 pruebas) y `puente_prueba_b`.
- Pruebas de unidad 6/6; núcleo limpio.
- En el juego, compilados por separado: 17 OK en los dos órdenes de carga (misma lista de metales),
  al entrar, con el comando, tras `/reload` y tras salir y volver; puente solo; pruebas sin puente;
  sin Pruebas B (5 OK); excepciones; anuncio roto (JSON, contrato 2.0, panic, error).
- Con copias estropeadas, cada una de las 17 pruebas da FALLO al menos una vez.
- Android: los tres ANDROID OK, ACEPTADO por las reglas del servidor, 0 símbolos faltan frente a
  la base del mod plantilla. Paquetes 0.2.0 en `entrega/`. Capturas `pruebas/fase1-*.png`.

## Sin probar / puntos débiles
- Nada de 0.2.0 probado en un teléfono. Ni servidor dedicado ni varios jugadores.
- Un mod con la puerta de otro tipo Rust no se ve y tampoco se avisa.
- El límite de 8 solo cuenta llamadas que pasan por el puente, por hilo. Una puerta que no
  vuelve (bucle propio) cuelga el juego: no se puede cortar.
- Los avisos y datos van en el hilo que llama; no hay cola.
- `puente_prueba` añade dos objetos (se llaman como el lingote de hierro); al quitarlo, un mundo
  donde se usó avisará de mods que faltan.

## Siguiente paso
- El usuario instala los tres .smod 0.2.0 de `entrega/` (abrirlos con la app Starling, quitar los
  0.1.0), Compile y reiniciar, entrar a un mundo: deben salir 17 OK. `/puente` para el informe.
- Después, fase 2 (`PLAN.md`).

## Revisión de la fase 1 (29-12-2026)
- Código y capturas revisados. Entregado al usuario; falta su prueba en el teléfono (0.2.0).
- Por corregir en 0.2.1: el límite de 8 niveles no limita la anchura. Con N mods que se
  avisan entre todos puede haber unas (N-1)^8 llamadas. Poner también un máximo de llamadas
  por petición inicial, con prueba.
- Siguiente: fase 2, paso 1 (Tinkers' 1.1.1 sin cambios con el estaño de `puente_prueba`).
  El código de Tinkers' lo tiene el usuario (`tconstruct-1.1.1-codigo.tgz`); no está en este repositorio.

## Versión 0.2.1 (29-12-2026)
- Máximo de 1000 llamadas a otros mods por petición inicial (`puro.rs`: `LLAMADAS`, `Peticion`),
  prueba de unidad (7/7), en `CONTRATO.md`. 17 OK en los dos órdenes; Android, ACEPTADO, 0 símbolos.
  `entrega/puente-0.2.1.smod` sustituye al 0.2.0. Sin probar en teléfono.

## Fase 2, paso 1: Tinkers' 1.1.1 sin cambios (29-12-2026)
- Arranque: compilado por separado en Linux, Tinkers' NO convive con otros mods: el juego se niega
  («undefined symbol ... serde_json»). Causa: `Cargo.toml:9` de Tinkers' (`serde` con `derive`)
  compila de otra forma `libsunrise_registry_shared.so`. Solo arranca bien. En Android la
  librería de Tinkers' pide 580 símbolos y faltan 0 en la base local (no probado en teléfono).
- Para el experimento, los OTROS mods se compilaron en lab/var/s con esa misma línea `serde`
  (copias de laboratorio). Tinkers' sin tocar.
- Con una fundidora (bloques, objetos y lava puestos con comandos): estaño de otros mods se funde
  y moldea solo. Pepita 10, lingote 90, bloque 810, bruto 120, mena 240 mB; vuelve 1:1.
  Cobre (control): 10/90/810/120/720. Sin otros mods el estaño no moldea nada.
- Lo que sale al moldear depende del orden de carga (primer miembro de la etiqueta):
  `tables.rs:46` y `stack.rs:36-39`. Arreglo propuesto, sin aplicar: elegir por id fijo
  (minecraft, tconstruct, alfabético) o por la preferencia del puente.
- Ciclos: ninguna etiqueta `c:` de `recipes.json` da más al fundir que lo que cuesta moldear (217).
- Mods de prueba `metales_prueba(_b)` en lab/metales; guion del experimento en lab/fase2.
- Sin probar: fundición grande y de ladrillo abrasado, a mano en supervivencia, teléfono.
- Siguiente: decidir los dos arreglos en Tinkers' (serde y objeto preferido).

## Fase 2, paso 2: Tinkers' 1.1.2, A MEDIAS (29-12-2026)
- Bloqueado: el modo automático denegó un comando que (1) copiaba la prueba de igualdad de serde a
  `herramientas/`, (2) hacía el commit del paso serde en tinkers2 y (3) aplicaba la elección fija
  del objeto cuando una etiqueta tiene varios (`core::pick`, `tables::output_stack`,
  `stack::item_of/fluid_of`) y con ella la preferencia del puente. No se rehízo de otra forma:
  falta el permiso del usuario. Por eso lo que sale al moldear estaño SIGUE dependiendo del orden
  de carga, y en `/home/user/tinkers2` todo está SIN COMMIT.
- Hecho en tinkers2: sin `serde` con `derive` (`core/shapes.rs`); puerta y metales nuevos
  (`puente.rs`, `core/foreign.rs`); versión 1.1.2 y LEEME. 25 pruebas de unidad OK (24 + 1).
- Igualdad de serde (host): 232 nodos de modelo e `islands.json` iguales; en 33.000 copias
  estropeadas la única diferencia es que `derive` admitía un objeto escrito como lista.
- `puente_prueba_b` 0.2.1: lunarium (pepita, lingote, bloque, fluido). En `entrega/`.
- El paquete de Tinkers' NO está en `entrega/`; el provisional, en `lab/fase2b/entrega/`.
- En el juego, sin parchear: 17 OK; fundidora y fundición real con lunarium y estaño a 10/90/810;
  /reload y excepciones; anuncios saboteados sin caídas; Tinkers' solo; mundo de 1.1.1 abre.
- Android: ANDROID OK, ACEPTADO, 0 símbolos faltan (los dos). Nada probado en teléfono.
- Un fluido sin forma en el mundo (`world`) se dibuja como textura que falta: aclarado en `CONTRATO.md`.
- La preferencia del usuario solo puede valer para mods que anuncian por el puente: las entradas
  por etiqueta salen con origen `puente`. Para los demás haría falta cambiar el núcleo.
- Sin hacer: pasada a mano en supervivencia, mismo estaño en los dos órdenes.

## Fase 2, paso 2 cerrado: Tinkers' 1.1.2 y puente 0.2.2 (29-12-2026)
Sustituye al «A MEDIAS» de arriba: el usuario dio permiso y se terminó.
- Corregido al compilar: `core::pick` chocaba con `stack::pick`; ahora se llama `represent`.
- Dos fallos hallados jugando en supervivencia (ya venían de antes):
  - `#c:glass` solo tenía el cristal de Tinkers' (en 26.3 el de vanilla es `c:glass_blocks`): no se podían
    fabricar medidores, melter ni tanque. Arreglado en `bin/conv.py` y en `data/c/tags` (no se regeneró:
    falta el clon del original).
  - El calentador chamuscado no abría su pantalla: no se le podía poner combustible a mano.
- En el juego, compilados por separado: 17 OK todos juntos; Tinkers' solo sin avisos; mismo estaño en dos
  órdenes = mismo lingote y bloque (metales_prueba); preferencia, /reload y borrado, bien; puente 0.2.1
  ignora la preferencia; lunarium y estaño 10/90/810; anuncios saboteados (22 ignorados); mundo de 1.1.1 abre.
- Supervivencia (puente + metales_prueba + Tinkers'): de cero a lingote de cobre y de estaño con melter y
  moldes de arena. Órdenes usadas: `tp`, `spreadplayers`, `execute ... run tp` (teletransporte, también para
  recuperar objetos tras morir y ponerse sobre bloques), `time set day`, `locate biome` y un
  `give metales_prueba:raw_tin 1` (ese estaño de prueba no aparece en el mundo). Hubo varias muertes del
  guion (caída, ahogo, asfixia tras teletransporte).
- El melter admite un solo fluido (como el original): con restos de cobre, el estaño no se funde hasta vaciarlo.
- Pruebas de unidad: Tinkers' 26/26 (necesitan `/home/user/lab/tags.json`, de `bin/tagcheck.py`, y un enlace
  `/home/user/tconstruct` al código), puente 7/7. Android: ANDROID OK, ACEPTADO, 0 símbolos faltan (los dos).
- `entrega/`: `puente-0.2.2.smod` y `tconstruct-1.1.2.smod`. Capturas `pruebas/fase2c-*.png`.
- Sin probar: fundición grande en supervivencia, moldes de oro, teléfono, servidor dedicado.

## Fase 2J: JEI entiende mods nuevos (29-12-2026)
- Sin el puente, «JEI para Starling» 26.3.4 (sin modificar) enseña las recetas vanilla y las
  de un tipo nuevo (etiquetas, cantidades, fluidos, tiempo, estación por el nombre; recetas y
  usos). Le falta: una receta cuyos campos no reconoce (`consumes`/`gives`), un `fuel` de
  entrada, una salida metida en `secondary`, las notas a partir de la tercera; y enseña
  `Chance: 0.5` en bruto y el título «Crafting» para un tipo ajeno llamado `…:crafting`.
- En Linux JEI choca con los otros mods por `serde`: los **otros** (también el puente) se
  compilaron en copias de laboratorio con su misma línea (`herramientas/jei/compilar.sh`). JEI no
  se tocó. En Android cada mod va aparte y el paquete entregado no lleva ese cambio.
- Puente 0.3.0: `<mod>:recetas_v1` y `puente:jei_plugin_v1` en `puente/src/jei/` (fuera del
  núcleo). Los tipos de `jei/tipos.rs` repiten la forma que pide JEI (MIT), sin su código.
- En el juego (Linux): dos recetas de código salen (recetas y usos, 25 %), la mal escrita y las
  dos repetidas se saltan con su motivo; dos órdenes de carga; sin JEI y sin puente, sin errores;
  excepción de una entrada; 17 OK con y sin JEI. Capturas `pruebas/fase2j-*.png`.
- Pruebas de unidad 10/10, núcleo limpio; puente y cuatro mods de prueba: ANDROID OK,
  ACEPTADO, 0 símbolos faltan. `entrega/puente-0.3.0.smod` sustituye al 0.2.2.
- Paso C: se pueden añadir recetas y etiquetas al cargar (`AUTOMATICO.md`); no está en el puente.
- Sin probar: teléfono, servidor dedicado, varios jugadores, puente 0.3.0 con Tinkers' 1.1.2.
- Los guiones de las partidas están en `herramientas/jei/` (usan `lab/jj`).

## Fase 2G: puente 0.4.0, conexión automática (29-12-2026)
- `puente/src/auto/`: `puro.rs` (lógica sin juego, pruebas en `pruebas.rs`) y `mod.rs` (lee el juego).
  Reglas en `CONTRATO.md`. Etiquetas por `data_pack_files`; recetas y etiquetas de objetos también por
  lectores de recarga (así un datapack nuevo se ve en la misma recarga).
- Mods inventados en `pruebas/auto/` (`generar.py`): `prueba_veta` (metal y madera sin etiquetas),
  `prueba_taller` (recetas con etiquetas comunes) y `prueba_trampa`.
- En el juego (Linux, compilados por separado): sin puente, 8 de 8 recetas fallan; con puente, las 8 se
  fabrican en la mesa clic a clic. Tinkers' 1.1.2 sin cambios funde y devuelve las piezas de la veta:
  10/90/810/120/240 mB (sin puente no se funden). Trampas: nada mal etiquetado. Con todos los mods: 10
  etiquetas, todas correctas; 43 dudosos. Dos órdenes de carga y dos `/reload`: mismo resultado. 17 OK con
  Tinkers' y con JEI; JEI enseña las recetas nuevas y las de código. Capturas `pruebas/fase2g-*.png`.
- Tiempo: 20-35 ms de cálculo; 41-50 ms leyendo también los archivos, con Tinkers' (PC del laboratorio).
- Hallado: Starling 0.9.3 no arranca si una receta pide una etiqueta que ningún archivo declara; y
  `/clear` y `/execute` no ven en la etiqueta madre lo sumado al cargar (las recetas sí).
- 21 pruebas de unidad, núcleo limpio, ANDROID OK, ACEPTADO, 0 símbolos faltan (puente, Tinkers' y los
  dos mods de prueba). `entrega/`: `puente-0.4.0.smod` sustituye al 0.3.0.
- Guiones: `herramientas/auto/` (usan `lab/auto` y `lab/fase2`). Para juntar en Linux, `prueba_prensa`,
  `prueba_mezcla` y `prueba_codigo` se compilaron en copias con `serde_json`; con JEI, todos con las
  líneas `serde` de `herramientas/jei/compilar.sh`.
- Sin probar: teléfono, servidor dedicado, varios jugadores, mods reales de otras personas, apagado de
  un mod desde la pantalla de mods, tuberías entre dos mods (ver `AUTOMATICO.md`).

## Mods reales de otras personas, puente 0.4.0 (29-12-2026, Linux)
Conversión (solo en copias, ninguno carga tal como se baja): parche del port o cambio de
nombre, `sunrise =` de v0.9.3, `data/<mod>/horizon/` → `sunrise/` (sin eso no se registra nada)
y mismas líneas log/serde_json/flate2 en todos (choque de serde). Guiones: `herramientas/reales/`.

| Mod | Compila | Carga |
|---|---|---|
| mekanism, modern_industrialization, theurgy, powah, industrialforegoing, oritech, enderio, enderstorage, functionalstorage, moderndynamics, techreborn | sí | sí, todos juntos |
| actuallyadditions | sí | NO: receta pide `actuallyadditions:iron_casing`, que no existe |
| rangedpumps | sí | NO: `pump.json` con ingrediente en formato viejo |
| Create (de un amigo) | con 1 línea (`..` en `glue/states.rs:543`) | sí |

Con 0.4.0 no etiquetó nada de esos 12 (27 dudosos); nada mal etiquetado. Tinkers' 1.1.2 ya
fundía y devolvía 1:1 (10/90/810) plomo, estaño, osmio, uranio, zinc y latón de esos mods.
Create no tiene triturado de estaño (sus 515 recetas de compatibilidad están apagadas).

## Puente 0.5.0 (29-12-2026)
- Polvos por material conocido, etiquetas madre y recetas calculadas (`CONTRATO.md`);
  `/puente porque` sin texto y «1 mod». 25 pruebas de unidad, núcleo limpio.
- En el juego: 17 OK en los dos órdenes; prueba_taller igual que antes; trampas nuevas (polvo
  doble, polvo de arena, familia incoherente, de 2, sin objeto) sin nada mal.
- 11 reales + Create + Tinkers' + veta: 21 etiquetas (13 polvos + 8 de la veta), 25 madres,
  4 recetas (estaño: triturar → `crushed_raw_tin` → alto horno/horno `mekanism:ingot_tin`,
  lavar → 9 pepitas). Ruedas: 16 estaño → 16 triturado, igual que 16 zinc; 8 → 8 lingotes;
  lavado 1 → 9. Polvos de Mekanism y MI funden a 90 mB. La prensa NO se calculó para el
  estaño: la placa de la veta ya cuesta 2 lingotes.
- Los 11 reales + Create sin veta: 13 polvos y 24 madres, 0 recetas. Revisados a mano: bien.
- Apagados y dos `/reload` bien; mismo resultado en orden inverso. 44-59 ms con todo (con la
  máquina cargada llegó a 170 ms; la primera versión, 439 ms).
- Fallos hallados al hacerlo: memoria del laboratorio agotada con varios juegos y
  compilaciones a la vez (una partida murió).
- Sin probar: teléfono, supervivencia, servidor dedicado, JEI con las recetas calculadas,
  otras máquinas que no sean las de Create.

## Tinkers' 1.1.3: líquidos con otros mods (29-12-2026)
- Commit `4b8697ac` (rama `tconstruct`, sin subir). Paquete `entrega/tconstruct-1.1.3.smod`.
- Tanques, fundidora, aleadora, tanque de moldeo, desagüe, conducto, canal, mesa y cuenca usan la
  capacidad `FLUIDS` (`src/fluidos.rs`, cuentas en `src/core/fluidos.rs`). Moldes y canales solo reciben.
  Si se aborta una transacción, el juego deshace la escritura del bloque.
- «poción» y «nieve en polvo» ahora son líquidos del juego (antes ningún otro mod los veía).
- `save` avisa si no guardó; entonces no se da el líquido por movido.
- En el juego: mod de prueba `pruebas/fluidos/prueba_tubo`, rangedpumps, Enderstorage y Create, sin
  perder ni crear mB. Grifo, canal, cuenca, tanque de moldeo, aleadora, horno de fundición y cubos en
  la mano dan lo mismo que en 1.1.2. Un mundo de 1.1.2 abre en 1.1.3 con las mismas cantidades
  (27 bloques, 30753 mB). Unidad 30/30. Android: ANDROID OK, ACEPTADO, faltan 0 símbolos.
- Ojo: rangedpumps convertido no carga (receta en formato viejo); se arregló solo en la copia de
  laboratorio. En Linux, los mods compilados aparte necesitan las mismas dependencias (`flate2`).
  `minecraft:milk` no es un líquido del juego.
- Sin probar: teléfono, servidor dedicado, varios jugadores, mesa a medio llenar al pasar de versión,
  pruebas de unidad de abortar/confirmar (solo en el juego).
- Guiones de estas pruebas: no se guardaron en el kit (estaban en la carpeta temporal).

## Puente 0.6.0: formas comunes y reglas (29-12-2026)
Mecánicas distintas unidas por reglas en datos. Código en `puente/src/formas`; el núcleo sigue sin nombrar ninguna.
Guiones en `herramientas/formas/`. En Linux, con mods compilados por separado que no se conocen:

- Magia, clima y máquinas (`pruebas/formas/`): un hechizo de fuego calienta y da sed, el escape de vapor calienta, el calor
  gasta aura. Mismo resultado en los dos órdenes de carga. Quitar uno cualquiera: 0 fallos y sus reglas «esperan».
  Sin puente, cada mod sigue solo.
- Conversor: 1015 de presión → 100 de maná y sobran 15; lava de un tanque de Tinkers' → 50 de maná; carbón de un
  cofre y energía de una batería normal del juego.
- Sucesos del juego: matar (también un ciervo de Twilight Forest), romper, comer y fabricar.
- Cobros: no cobra si falta el otro mod, si no cabe todo o si no alcanza. `prueba_tramposa` ensaya bien y luego no cumple:
  ni regala ni pierde; si falla al dar sus datos, se le pregunta otra vez a los 30 s.
- Reglas mal escritas, efectos que no existen, vueltas que regalan recursos y vueltas sin fin: avisan y no rompen nada.
- Con Tinkers', Thaumcraft y Twilight Forest: 17 OK en los dos órdenes, con las mismas conexiones que el 0.5.0. Un mundo
  del 0.5.0 abre bien.
- Unidad: 36 pasan. Una revisión del código halló 7 posibles fallos (cobrar entero dando una parte, cobrar por un efecto mal
  escrito, un límite con texto que se callaba…): corregidos.

Teléfono: probado por el usuario (29-12-2026), sin capturas. 

Multijugador en red local (`herramientas/formas/red.sh`, dos juegos en Linux): el invitado entra; aura, sed y niveles van
por separado; solo gana quien rompe; el conversor funciona y le habla al invitado; sin permisos no puede crear reglas. También
con Tinkers', Thaumcraft y Twilight Forest: 0 fallos. Todos deben llevar los mismos mods: lo exige Starling.

Servidor dedicado: funciona desde la 0.8.2 y no necesita `sunrise-launcher` (abajo, al final).

Plantilla de la guía: añade una cantidad (`calma`), un suceso (`susto`) y una regla. Con el puente salen en `/puente mecanicas` y
`/puente reglas`. Compila para Android.

## Puente 0.7.0: recetas calculadas con varios ingredientes (29-12-2026)
Código en `puente/src/auto/varias.rs`; mods de prueba en `pruebas/varias/`; guion `herramientas/formas/varias.sh`.

- En el juego: `prueba_fundicion` tiene prensa (lingote + molde) y aleador; `prueba_mezcladora` hace 3 de sus 4 aleaciones; el
  estaño es de `prueba_veta`. Salen justo dos recetas, la placa de estaño y el bronce de la mezcladora, y las máquinas las
  reciben. Igual en dos órdenes de carga y tras `/reload`.
- Con Tinkers', Thaumcraft y Twilight Forest: 17 OK, ninguna receta inventada, mismas conexiones que antes.
- **Fallo hallado:** Starling lleva las etiquetas `c:` de los objetos del juego en su código y no salen como archivo. El puente
  creía vacía `c:ingots/copper` si ningún mod la ampliaba. Corregido con `comunes.json`.
- Unidad: 41 pasan. Una revisión del código dio 7 avisos (envoltorios que se callaban, salidas tomadas por entradas…): corregidos.
- Laboratorio: para juntar mods compilados por separado, todos deben depender de `log` y `serde_json` si alguno lo hace, y el
  primero también; si no, falta `sunrise_registry_shared`. En el teléfono los junta el propio Starling.

Sin probar: el teléfono y máquinas de mods reales con varios ingredientes (Create no está en el laboratorio).

## Puente 0.7.1: las recetas calculadas llegan a la pantalla y a JEI (29-12-2026)
- **Fallo hallado:** las máquinas hacían las recetas calculadas, pero la pantalla de los jugadores (y JEI) no las recibía: Starling
  no envía lo añadido al abrir el mundo. Corregido con el gancho `datapack_sync` (`puente/src/lib.rs`): solo se envían los tipos
  de receta con alguna calculada.
- En el juego: las ven el anfitrión y un invitado por red local; apagarlas (`puente:recetas_calculadas`) y `/reload` las quita, y
  vuelven al encenderlas.
- Con «JEI para Starling» 26.3.4 del usuario (no está en el repositorio): el bronce sale en «Mezclar»
  (`pruebas/linux-071-jei-bronce.png`) y la placa de estaño en «Prensa».
- Mods reales: 17 OK y mismas conexiones. Unidad 41/41, núcleo limpio, ANDROID OK, 0 símbolos faltan.
- El usuario probó la 0.7.0 en su teléfono: «funciona bien». Sin probar: 0.7.1 con JEI en el teléfono; recetas calculadas de horno
  normal (`minecraft:smelting`) en JEI.

## JEI táctil 26.3.5 (29-12-2026)
Encargo del usuario sobre su «JEI para Starling» 26.3.4 (MIT). En el repositorio solo van los cambios: `jei/tactil-26.3.5.patch`
(se aplica con `patch -p1` sobre el 26.3.4 descomprimido). El JEI entero no se guarda aquí.

- `src/touch.rs`: ficha con botones al tocar, fila de botones (mods, catalejo, borrar; «atrás» en las recetas), arrastrar pasa una
  página cada vez, botones pequeños con margen. `src/mods.rs`: lista de mods en marcha. Opción «Modo táctil»: activa en Android.
- Por qué: el toque directo de Starling solo manda clic izquierdo, no avisa a los mods de los huecos tocados y parte el arrastre en
  trocitos de rueda. Por eso la ficha nunca tapa el inventario y la llave abre los ajustes completos.
- Linux: ficha, recetas, atrás, catalejo, mods, filtro y ajustes, con ratón simulado (`pruebas/linux-jei-*.png`). 52 pruebas de unidad.
  ANDROID OK, ACEPTADO, 0 símbolos faltan.
- El usuario lo probó en su teléfono: «funciona bien». El catalejo no puede leer lo tomado en creativo (avisa).

## Puente 0.8.0: las conexiones se ven en JEI (29-12-2026)
Antes las reglas solo se leían en el chat. Ahora «usos» del conversor las enseña, con nombres traducidos, y cada valor
de objeto tiene su página. Código: `jei/conexiones.rs`, `jei/textos.rs`, `formas::para_pantalla`.
- El servidor lo manda por el canal opcional `puente:conexiones`, a trozos, al entrar (`player_logged_in`) y en cada
  `/reload` (`datapack_sync`). En `datapack_sync` de la entrada el jugador aún no está puesto (`StaleEpoch`): por eso las dos.
- JEI lo lee al llegar las recetas, justo después. Una regla puesta desde el chat no sale en JEI hasta `/reload` o volver a entrar.
- Linux: 44/44 de unidad; núcleo limpio; 6 reglas y 25 valores vistos; anfitrión e invitado, igual (30 más con 5
  reglas); apagado, desaparecen y las reglas siguen; `/reload` no las duplica. Capturas `pruebas/linux-080-jei-*`.
- Mods reales (Tinkers', Thaumcraft, Bosque): 17 OK, 0 FALLO y las mismas cuentas que la 0.7.1 con los mismos mods. ANDROID OK, ACEPTADO, 0 símbolos faltan.
- Desde un objeto que gasta una regla (carbón) se llega a ella.
- El usuario lo probó en su teléfono: «funciona bien».
- Sin probar: un invitado sin el puente; mundo con más de 5000 valores.

## Puente 0.8.1: valor para menas y metales en bruto (29-12-2026)
`completar_valores` hace una vuelta más, hacia atrás, solo para menas y brutos (`auto::crudos`). Así fundir ni gana ni pierde.
- Linux: 45/45 de unidad; de 25 a 34 objetos con valor en `prueba_magia`; hierro en bruto y mena 50, bloque de oro en bruto 720.
- Mods reales: 17 OK, 0 FALLO, mismas cuentas que la 0.8.0. ANDROID OK, ACEPTADO, 0 símbolos faltan.
- Límite: una mena que al picarla da varias unidades (lapislázuli) vale como una, que es lo que da el horno.
- Los aspectos de Thaumcraft no cambian: los calcula él, no el puente. Falta el teléfono.

## Puente 0.8.2: servidor dedicado (29-12-2026)
`sunrise-client --dedicated` carga los mods tal cual; lo anotado antes (que hacía falta exportarlo) era falso.
- Arreglado: la consola del servidor no recibía respuesta a `/puente …`. Ahora sí (bloques de comandos, no).
- Visto en Linux con un jugador que entra por red: reglas, valores y JEI le llegan; 17 OK, 0 FALLO; la consola pone y
  quita reglas; un jugador sin permisos no puede.
- Con Tinkers', Thaumcraft y Bosque: 14 objetos y 18 etiquetas madre, como en un jugador.
- 45/45 de unidad, ANDROID OK, ACEPTADO, 0 símbolos faltan. Sin probar: dos jugadores a la vez; servidor de alquiler.
- Guiones: `herramientas/servidor/` (`serv.sh` arranca; `entra.sh` mete un jugador). Traen lista blanca apagada y
  solo escuchan en 127.0.0.1.

## Create 1.1.0 (del amigo) con el puente 0.8.2, en servidor dedicado (Linux, 29-12-2026)
Con Tinkers', Thaumcraft, veta y los dos mods de aleaciones (todos recompilados con `herramientas/reales/union.py` y
`build --update-lock`; Create, además, con `..` en `glue/states.rs:543` y el `sunrise =` de la 0.9.3).
- 8 recetas calculadas, todas correctas, sin repetirse con `/reload`: estaño triturar, lavar, horno y alto horno; placas de
  taumio y vacío en la prensa; y las 2 de los mods de aleaciones. Placa de estaño, no: saldría más barata.
- Ruedas de verdad (`herramientas/servidor/ruedas.sh`): 1 estaño en bruto → 1 triturado, como el zinc y el hierro del juego.
- La mezcladora de Create no recibe el bronce: solo tiene una aleación (latón) y hacen falta tres iguales para fiarse.
- Sin probar: en el teléfono.

## Puente 0.8.3: los extras de las recetas calculadas (29-12-2026)
Al triturar estaño no salía la pepita de experiencia de Create: el oro da 2 y los demás 1, y al no coincidir se quitaba.
Ahora, si todos dan el mismo extra y solo cambia cuánto, se copia el menor (`extra_comun`).
- Ruedas en servidor, 8 piezas de cada: estaño 8 trituradas y 8 pepitas; zinc 8 y 7; hierro 8 y 4 (azar del 75 %).
- 46/46 de unidad (se cambió a propósito la que fijaba el descarte); mismas 8 recetas con Create; mods reales 17 OK, 0 FALLO.
  ANDROID OK, ACEPTADO, 0 símbolos faltan. El usuario lo probó en su teléfono: «funciona bien».

## Thaumcraft 0.110.2 y puente 0.8.4 (Linux, 30-12-2026)
- **Thaumcraft 0.110.2** (`parches/thaumcraft-0.110.2-menas.patch`, `git apply` sobre el paquete 0.110.1): menas y brutos de
  otros mods valen lo de su lingote o gema y Terra 5, como el hierro. El servidor manda su lista a cada jugador (antes
  solo la tenía él). Visto en pantalla con un jugador en servidor: estaño en bruto, Terra 5 y Metallum 10.
  Con los mods reales: 499 → 505 cosas, 6 nuevas y ninguna cambiada. 194/194 de unidad.
- **Puente 0.8.4**: con muchas reglas, JEI se quedaba sin **ninguna** conexión. El juego no deja mandar textos de más de
  4096 bytes, y partido en varios mensajes JEI leía a medias. Ahora va en un mensaje con el texto partido por dentro.
  Con 82 reglas en vez de 2, páginas de JEI: 5238 con la vieja (sin las 41 de conexiones), 5359 con la 0.8.4 (5279 + 80),
  en un jugador y en servidor.
- 47/47 de unidad; mods reales 17 OK, 0 FALLO; los dos ANDROID OK, ACEPTADO, 0 símbolos faltan. El usuario, tras recibirlos: «Funciona correctamente».
- Laboratorio: si se llena el disco se cae la pantalla virtual (`Xvfb :77`); hay que levantarla a 1600x720.

## Puente 0.9.0: español e inglés (Linux, 30-12-2026)
- El puente sigue pensando en español; `idioma.rs` traduce al enseñar, según el idioma que manda cada jugador.
- Visto en `en_us` y `es_mx`: chat, archivo de conexiones y JEI (`pruebas/linux-090-idiomas.png`). 49/49 de unidad, una de
  ellas falla si algún texto queda sin traducir. Mods reales 17 OK, 0 FALLO, mismas cuentas; ANDROID OK, ACEPTADO, 0 símbolos.
- Sin probar: dos jugadores con idiomas distintos en el mismo servidor. El usuario lo probó en su teléfono: «funciona bien».

## Prueba de adaptadores (Linux, 30-12-2026): SALE BIEN
- `data/<mod>/puente/adaptadores/x.json` = `{"nombre", "bloques", "dato": "a.b", "max", "si_falta"}`: el dato numérico de un bloque ajeno
  pasa a ser una cantidad para las reglas, el conversor y JEI. Código: `puente/src/formas/adaptador.rs`. Aún sin publicar (el repositorio
  público sigue en la 0.9.0) ni probado en el teléfono; la versión no se ha subido.
- **Hay que leer y escribir con la orden `/data`.** `merge_data` de la API no avisa al mod dueño (documentado en
  `block_entity_load_additional`) y `data()` puede ser de hace un segundo: con Create se perdía el cambio o salían recursos gratis.
- Vigilante: si un bloque vuelve a poner su número 3 veces seguidas, el adaptador se apaga hasta recargar y sale en `/puente`.
- Servidor, sin cambiar los mods: crisol de Thaumcraft (`Heat`, `Water`) ↔ quemador de Create (`BurnerState.Remaining`), cuentas exactas en los
  dos sentidos; destino casi lleno, sin dato, sin bloque, Nether y bloque terco (`pruebas/adaptadores/`). Mods reales 17 OK, 0 FALLO.
- Un nombre de dato equivocado no se nota: el bloque lo guarda y lo ignora. Falta una orden que enseñe los datos del bloque que miras.
- Órdenes para operadores: `/puente mira`, `adapta <dato> <nombre> <máximo>`, `desadapta` (en inglés `look`, `adapt`, `unadapt`).
- Falta: adaptadores para mecánicas del jugador.

## Puente 0.10.0 (30-12-2026): adaptadores y menú

- Menú en Opciones → Mods → Puente → Config (`puente/src/menu/`): mods con objetos o que hablan con el puente, con quién se une
  cada uno e interruptor. Al cerrarlo recarga el mundo. En el servidor de otro solo se mira.
- Probado en Linux a tamaño de teléfono, español e inglés: tocar, deslizar, apagar, encender, archivo mal escrito, servidor ajeno.
- Un mod apagado al abrir el mundo entra de verdad al encenderlo en el menú, sin salir (`nucleo::pulso`).
- Unidad 57/57, exactitud 213/214/998, crisol ↔ quemador de Create, mods reales 17 OK y 0 FALLO, Android OK, examen oficial de publicación.
- `entrega/puente-0.10.0.smod`. Probada por él en su teléfono. Subida a `Matelani12/puente` (`main`), sin etiqueta: se pone cuando acepten el registro.

## Puente 0.11.0 (30-12-2026): pantalla del conversor

- Tocar el conversor abre su pantalla: `puente/src/formas/panel.rs` (servidor, lo comprueba todo) y `puente/src/menu/conversor.rs`
  (dibujo y toques). Interruptor por conversor, crear y quitar conversiones (con trucos), cantidades al día cada segundo.
- Probado en Linux con servidor y jugador (`pruebas/conversor/`): 40 carbón → 10 diamantes, 1000 lava → 50 de maná de otro mod,
  apagado que se recuerda tras reiniciar, sin trucos solo se mira, y la trampa de ida y vuelta se rechaza sin guardarla.
- Unidad 59/59, adaptadores exactos, mods reales 17 OK y 0 FALLO, Android OK, examen de publicación bien.
- `entrega/puente-0.11.0.smod`. Probada por él en su teléfono y subida a `Matelani12/puente` `main` (`7186aeb`), sin etiqueta.

## Puente 0.12.0 (30-12-2026): sugerencias en el conversor

- `puente/src/formas/precio.rs`: valor de cada cosa en puntos y el cambio más redondo. `formas/panel.rs` propone hasta 6; la pantalla
  las enseña con «Usar» y, al elegir a mano, pone el precio justo.
- Precio de venta más bajo que el de compra en lava, energía, metal fundido y recursos de mods sin precio; lo que arde cuesta al
  menos su fuego; el cortapiedras cuenta. Así no se gana yendo y volviendo por hornos y mesas.
- Unidad 67/67, adaptadores exactos, mods reales 17 OK y 0 FALLO, Android OK, examen bien, visto en el juego (`pruebas/conversor/sug*.py`).
- Si la máquina se reinicia, falta `Xvfb :77 -screen 0 1600x900x24` y el jugador de prueba no entra.
- `entrega/puente-0.12.0.smod`. Probada por él y subida a `Matelani12/puente` `main` (`4bea877`), sin etiqueta.

## Puente 0.13.0 (30-12-2026): las máquinas de otros mods cuentan para el precio

- `auto/puro.rs` `leer_proceso` lee recetas de cualquier tipo; `formas/precio.rs` `Cuentas` las resuelve: comprar algo cuesta al menos lo
  que se saca de ello y nada se vende por más de lo que cuesta sacarlo. Con Create: 3019 recetas en 25 ms.
- Con Create la piedra se compra cara (unos 135 puntos, un carbón): moliendo y lavando sale cuarzo. Es a propósito.
- Límite conocido: no se ven las máquinas que un mod hace solo por código (la fundición de este Tinkers').
- Unidad 76/76 (una con 200 juegos de máquinas al azar), adaptadores exactos, mods reales 17 OK y 0 FALLO, Android OK, examen bien.
- Create solo entra en el laboratorio con `scripts/reales/union.py` + `build_u.sh` (mods `puente_u create_u`).
- `entrega/puente-0.13.0.smod`. Probada por él y subida a `Matelani12/puente` `main` (`cce7186`), sin etiqueta.

## Puente 0.14.0 (30-12-2026): pantalla de las mecánicas del jugador

- `formas/jugador.rs` (servidor) y `menu/jugador.rs` (pantalla); lo táctil común con el conversor está en `menu/tactil.rs`.
  Canales `puente:jugador` y `puente:jugador_orden`. Las reglas van a `puente-reglas.json`; apagarlas usa su lista `apagar`.
- El juego no reabre una pantalla del mismo mod si ya hay una suya: el menú (`Raiz`) cambia de contenido él mismo.
- Unidad 78/78, adaptadores exactos, mods reales 17 OK y 0 FALLO, Android OK, examen bien. En el juego: `pruebas/jugador/` (carpeta `JU` del
  laboratorio, mods `puente prueba_magia prueba_clima`). Lo revisó un agente Sonnet: 5 fallos, corregidos.
- `entrega/puente-0.14.0.smod`. Falta que él la pruebe; el repositorio público sigue en la 0.13.0.

## Puente 0.15.0 (30-12-2026): botones táctiles para las teclas de los mods

- `menu/teclas.rs` (pantalla) y `menu/tactil_puro.rs` (cálculo). Escribe `controls/<mcpe|goycontrol>/puente.json`, copia de la distribución activa
  (`sunrise-touch.json`, que nunca se escribe) con un botón por tecla; el jugador la elige en el menú táctil del juego. Lo elegido: `config/puente-tactil.json`.
- El juego no da la lista de teclas de los mods: se sacan los nombres de sus `lang/en_us.json` y de `sunrise-mods.txt`, y se prueba cada uno con `mod_key_mapping`.
- `pruebas/tactil/`: `comprobador/` compila el `layout.rs` y `custom.rs` reales de Starling para leer lo que escribe el puente (los botones táctiles solo se dibujan en Android).
- El disco del laboratorio se llena con `*/home/.sunrise-cache` de las partidas de prueba: se pueden borrar.
- Cada botón del puente lleva una marca en `shadow_color` (transparente, `9E` y resumen de `mod:tecla`): el juego la conserva en los dos estilos (`third_key` lo borra en MCPE).
- Unidad 84/84, reales 17 OK y 0 FALLO, adaptadores exactos, Android OK, examen bien. Revisado por un agente Sonnet (5 fallos, corregidos).

## Puente 0.16.0 (30-12-2026): conectar datos tocando

- Pantalla «Conectar datos» (menú del puente o `/puente conecta`, con trucos): `formas/conectar.rs` (servidor, lo comprueba todo) y
  `menu/conectar.rs`. Enseña los números del bloque que miras y los del jugador; los que cambiaron desde la última vez suben, en amarillo.
  Tocando se elige nombre y máximo; crea y quita entradas de `puente-adaptadores.json`.
- Los adaptadores valen también para el jugador: `NeoForgeData` y marcadores, para leer y escribir. Con el mismo vigilante.
- **Las fichas propias de un mod (`attachments`) no se pueden leer desde otro:** no salen en `/data` ni hay forma común en la API
  (comprobado en el juego con `prueba_suelta`). Esos mods tienen que hablar con el puente.
- Un mod que copie su número al marcador cada mucho rato puede burlar al vigilante, que mira solo los dos turnos siguientes.
- `pruebas/formas/prueba_suelta`: mod inventado que no conoce el puente y deja maná, cansancio y un dato terco en el jugador.
- Visto en el juego: agua del crisol de Thaumcraft, un marcador y los datos de `prueba_suelta`; 4 de maná dieron 8 de cansancio; el terco se apagó solo.
- Revisión aparte: siete detalles corregidos (mod apagado, tope en números grandes, respuesta perdida, desplazamiento…).
- Unidad 86/86, núcleo limpio, mods reales 17 OK y 0 FALLO, adaptadores exactos, Android OK, examen de publicación bien.
- `entrega/puente-0.16.0.smod`. Probada por él y subida a `Matelani12/puente` (`e728203`).
- Vídeo promocional (44 s), en español y en inglés (`v9en.py` saca todas las pantallas en inglés; `graba.js en`; los mods de prueba llevan nombres en español y para el inglés se compilaron copias traducidas en el laboratorio): se rehace con `pruebas/video/` (planos fotograma a fotograma, música propia). El `.mp4` no va al repositorio.
- El Replay Mod 2.1.3 cambia el propio juego (`native.mixin`): aquí no se probó, haría falta recompilar Starling, y no graba pantallas.
- **Sunrise de PC (30-12-2026, probado en Linux):** el último publicado (`nightly-2026-11-19`, build `9425651`) NO puede usar Puente: no hay SDK firmado de `e8f7d15` y, cambiando el pin en una copia, `cargo sunrise-mod build` da 13 errores porque faltan `HostRegistries`, `AttachmentKey`, `TagMembers`, `TransactionContext`, `ScreenWidget`… (tampoco conoce `page.toml`). No es cosa de Puente: hay que esperar a que publiquen un Sunrise más nuevo. Para repetirlo: herramienta oficial de `install-tool.md`, bajar con curl `sdk-<build>` a una carpeta y usar `SUNRISE_SDK_BASE` (la herramienta sola no pasa por el proxy).
- (Superado: con la versión del 2-12-2026 sí funciona, ver la última sección.) **Portarlo hacia atrás al `nightly-2026-11-19`: intentado y dejado (30-12-2026).** Arreglados los 13 primeros errores salen 99 más, y faltan piezas de base: registro común entre mods (`puerta_v1`, `recetas_v1`, JEI), `list_resources`/`resource_stack`/`open_resource` (recetas y etiquetas), `config_dir`, `register_config_screen`, `set_persistent_data_key`, `visit_objectives`. No repetir.
- **Puente PC** (nombre que pidió el usuario): cuando Sunrise publique una versión nueva para PC, `herramientas/puente_pc.sh CARPETA BUILD` saca la copia con ese nombre y versión (el id sigue siendo `puente`). Con BUILD pone también el cambio del PR 8317.
- **Cambio grande de Sunrise (PR 8317, avisado el 30-12-2026):** quita `PlayerRef::entity` y `LevelRef::in_place`. A Puente le daba 11 errores; ahora todo pasa por `formas::juego::cuerpo` (una sola línea distinta, que pone `puente_pc.sh`) y `host.level(host.dimension())`. Con eso **compila contra el `main` de Sunrise** (`e53dbdc`): `herramientas/api_nueva.sh MOD CARPETA` lo comprueba sin el juego. Falta probarlo en el juego: aún no hay versión publicada. En Starling 0.9.3 sigue igual: 86/86, reales 17 OK, adaptadores exactos, conversor bien en el mundo normal y en el Nether. Este arreglo interno va en `puente/` pero no en `entrega/puente-0.16.0.smod` ni en el repositorio público: saldrá con la próxima versión.
- Al salir un Starling o Sunrise nuevo: `puente_pc.sh` con su BUILD, compilar con su SDK, y probar muerte, reaparición y cambio de dimensión (lo pide la guía `migrating-entity-handles.md`). Los demás mods (Tinkers', Thaumcraft, Bosque, JEI) también habrá que pasarlos por la guía; sin mirar aún.

## Puente 0.17.0 y Tinkers' 1.1.4: materiales de otros mods (30-12-2026)
- Lo pidió el usuario: hacer herramientas con metales nuevos, desde Puente y para cualquier mod, solo si la mecánica lo permite.
- Puente: `puente/src/propiedades/` (`puente:propiedades`, `/puente materiales`, color por `puente:color_v1`); PNG leído con código propio, sin dependencias. No nombra a Tinkers'. Contrato: última sección de `CONTRATO.md`.
- Tinkers' (`parches/tconstruct-1.1.4-materiales.patch`): cabezal, mango (neutro) y unión. Sin fluido se tallan; con fluido se moldean y se refunden. Hojacero, madera de hierro y ardiente usan las recetas que el original ya traía. Lo de `minecraft:` y lo que Tinkers' ya tiene no se toca. Arreglado un fallo antiguo: el tinte de los materiales no se aplicaba (el índice llega como `Byte`).
- Visto en el juego (Linux): taumio, vacío, hojacero, madera de hierro y ardiente, con color; mesa de piezas; salir y entrar; sin Puente las herramientas guardan sus números. Pruebas: Puente 92, Tinkers' 31, reales 17 OK, adaptadores exactos, examen 0.
- El servidor no tiene dibujos ni en un mundo propio: el color siempre lo pone el cliente.
- Un mundo con Thaumcraft no se abre sin él (faltan sus biomas): es de Starling.
- Con JEI (variantes de laboratorio con `serde` derive) arrancan sin fallos, pero sin mods con metales nuevos: no se ha visto si JEI los enseña.
- Sin probar: teléfono, moldear en el juego (solo en pruebas de unidad), dos ordenadores. No hay armaduras, arcos ni rasgos especiales de esos materiales.
- Pruebas de Tinkers': `lab/unidad-tc` + `lab/tags.json` + enlace `/home/user/tconstruct`.

## Los demás mods con el Sunrise nuevo (PR 8317, `e53dbdc`; 30-12-2026)
- Puente 0.17.0 (con `puente_pc.sh`) compila. JEI 26.3.5 compila sin cambios.
- Tinkers' 1.1.4, Twilight Forest 4.17.2 y Thaumcraft 0.110.2 no compilaban (104, unos 300 y unos 360 errores). Adaptados: `parches/sunrise-nuevo/` (`git apply` sobre el código de esas versiones). Compilan los tres; pruebas Tinkers' 31 y Thaumcraft 194 bien; el Bosque no tiene pruebas.
- **No aplicarlos al Starling 0.9.3**: con esos cambios ya no compilan ahí. Son para la próxima versión.
- Ninguno probado en el juego. Al salir la versión, mirar sobre todo: morir y reaparecer (mochila y bloque en brazos de Tinkers', focos y sellos de Thaumcraft, planeador y escudos del Bosque), cambiar de dimensión con criaturas, y romper partes del dragón con armas de Tinkers' (`effects/melee.rs:53`).
- `herramientas/revisa_nueva.sh PAQUETE`: errores cortos, con las copias en `lab/NV/mod_{tc,tf,th}` ya montadas.

## Puente PC funciona en un Sunrise de PC publicado (30-12-2026)
- SDK firmado `sdk-814d486a73…` (código del 2-12-2026, después del nightly del 19-11 y antes de Starling 0.9.3) y juego `dev-2026-12-02-814d486` (Windows, Mac, Linux). Es anterior al PR 8317.
- Puente 0.17.0 compila ahí **sin cambios**, solo con el pin: `SIN8317=1 herramientas/puente_pc.sh CARPETA 814d486a73389a36d02a4e5b1e04e43edd13a439`, quitar `Cargo.lock` y compilar con la herramienta del propio SDK (`tool-*.tar.xz`, `SUNRISE_SDK_BASE`, sin clave propia).
- Probado en Linux con ese SDK: entra al mundo, `/puente` y `/puente materiales` bien; con `puente_prueba` y `_b`, 17 OK 0 FALLO. Sin probar: Windows, Mac, el lanzador, las pantallas, el servidor.
- `cargo sunrise-mod run --with` solo carga bibliotecas declaradas; para juntar mods sin declarar, `juntar.py` con sus carpetas `run/app`.
- Entregados en `entrega/pc/`. Un `.smod` sirve solo para su versión exacta de Sunrise; el de Starling sigue siendo `entrega/puente-0.17.0.smod`.
- Tinkers' 1.1.4 y Thaumcraft 0.110.2 adaptados a esa versión: `parches/sunrise-dev-2026-12-02/` (más el pin en `sunrise-mod.toml`, sin `Cargo.lock`). Sin `Host`, los nombres de objetos salen de `CodecContext::empty()` (público, mismo registro). El `.smod` de Thaumcraft no se guarda aquí; el de Tinkers' se rehace con el parche.
- Visto en el juego (Linux, los tres juntos): picos y martillo de taumio y vacío con color; botas de viajero fabricadas con un fabricador; el pedestal suelta el objeto con su daño; los pinchos hacen daño. 0 panics. No repetidas ahí las pruebas de unidad de Tinkers' y Thaumcraft.
- Subido (lo pidió el usuario): rama `sunrise-pc` de `Matelani12/puente`, solo Puente. `main` sigue siendo la de Starling, la de la tienda. No subir ahí Thaumcraft (All-Rights-Reserved) ni Tinkers'.
- Bosque sin mirar con esa versión. Los pasos del lanzador (`add-github … --mod puente`) salen de su documentación, sin probar.

## Puente 0.17.1: el menú no se podía abrir desde la lista de mods de Starling (30-12-2026)
- El usuario lo vio en su teléfono (Starling 0.9.4): Puente salía sin botón al lado. La lista de Starling (`options_ui/starling.rs`) solo pone «Ajustes» a los mods con `register_setting`; no mira `register_config_screen`. Con el SDK de Sunrise para PC sí hay «Config».
- Arreglo: un ajuste `menu` (dos opciones con el mismo texto; tocarlo lo cambia y `setting_changed` pide abrir el menú en el turno siguiente con `mod_screen_open_child`) y la orden `/puente menu`.
- Visto en Linux con la misma lista: abre, vuelve a abrir, al cerrar regresa a Ajustes, 0 panics. El laboratorio de Starling en Linux enseña esa misma lista.
- Starling 0.9.4 (`3cf55a42`) no cambia nada de los mods respecto a la 0.9.3: solo lanzador, tienda y APK.
