# Convertir mods `.jar` a `.smod` (30-12-2026)

Starling no ejecuta Java, pero su código (0.9.3) trae `sunrise-port-pack`, que pasa el **contenido** de un `.jar`.
No traduce código: criaturas, mixins y las máquinas que no conozca se quedan fuera. Diseño de sus autores para lo demás
(una IA por mod y comparar con el original): `docs/modpacks.md` de Starling.

## Pasos (en el código de Starling, etiqueta v0.9.3)
    cargo build --release -p sunrise-port-pack -p cargo-sunrise-mod     # unos 15 minutos, una vez
    # recursos del juego en .local/sunrise-client/26.3: `sunrise-prepare` (herramientas/montar.sh, otra rama)
    herramientas/jar/convertir.sh MOD.jar SALIDA CARPETA_DE_STARLING    # segundos; deja el .smod

`convertir.sh` llama en orden a `sunrise-port-pack check`, `propios.py` (declara los bloques con propiedades propias),
`limpiar.py` (referencias sueltas, nombres) y `materiales.py` (dureza, sonido, herramienta), y pasa el examen.
`aldeas.py` (casas y oficios), `objetos.py` (números de herramientas y armaduras), `mundo.py` (vetas y criaturas por
bioma) y `ambiente.py` (partículas) leen lo que el mod añade por código. `informe.py` deja `QUE_FALTA.md`: míralo siempre.
`codigo.py` añade código Rust si reconoce un comportamiento de `comportamientos/`; ese mod necesita además el SDK. No hay que
montarlo: sin `SUNRISE_SDK_BASE`, `cargo sunrise-mod` baja el que publica Sunrise (`SDK_PUBLICADO`: su versión, la etiqueta
`sdk-…` de https://github.com/sunrise-org/sunrise/releases) y comprueba su firma. Para usar uno propio:

    # unos 75 minutos, una vez; sin RUSTC_WRAPPER=herramientas/rustc-wrap.sh falla (aviso tratado como error)
    bash tools/developer_sdk.sh CARPETA_SDK && cargo build -p cargo-sunrise-mod   # el SDK propio exige la versión debug
    export SUNRISE_SDK_BASE=CARPETA_SDK

## Primera prueba (antes de `propios.py`): Macaw's Fences and Walls 1.2.1 (NeoForge, 26.3, MIT)
- 166 de 198 bloques, 208 recetas, 59 texturas, 14 idiomas. El examen de paquetes pasa.
- Fuera, 32: puertas dobles y vallas metálicas apilables. Usan la propiedad propia `fencepart`: es código.
- Sin su comportamiento: 5 clases de bloque (p. ej. el daño del alambre) y 3 de objeto (combustible, textos de ayuda).
- **En el juego (Linux, 30-12-2026):** los 166 se colocan; unión, puertas, una receta, 6 botines y salir y volver, bien.
  Aspecto mirado en una muestra de cada familia. Sin probar: teléfono, español, menú creativo, redstone, varios jugadores.
- **Material (arreglado con `materiales.py`):** el convertidor elige la plantilla por la forma (`carry.rs:238`) y la piedra
  quedaba como roble. El script lee en las clases `ofFullCopy(Blocks.X)`: 166 de 166. En el juego: muro de andesita a
  mano 8,2 s y no suelta nada, con pico 2,2 s y se suelta, casi igual que la andesita normal; caballo de frisia de
  hierro, 25,6 s y 2,1 s; roble y seto se sueltan a mano. Los 166 se vuelven a colocar.
- El `.smod` no se guarda aquí (es de otro autor); se rehace con estos pasos.

## Con `propios.py` (30-12-2026)
| Mod | Antes | Ahora |
|---|---|---|
| Macaw's Fences 1.2.1 (NeoForge) | 166 de 198 | 198 de 198 |
| Beautify 3.7.6 (Fabric, MIT) | 2 de 66, rechazado | 66 de 66, aceptado |

- **En el juego (Linux), los dos a la vez:** 264 de 264 colocados y con nombre, sin errores. Vistos en captura 5 de los
  bloques nuevos de Macaw's y 16 estados de Beautify. A mano: puerta doble y persianas se abren y cierran; la valla
  metálica no se suelta sin pico; el candelabro alumbra. Sin probar: teléfono y varios jugadores.
- **Límites (son código del mod):** no se puede poner flores en celosías y macetas ni elegir
  cuadro o libros; las lámparas no se apagan (por eso salen encendidas); nada cuelga del techo al colocarlo.
- Las formas salen de las cajas del modelo: aproximadas si hay giros raros o más de 10 cajas.
- Siete mods probados, todos de decoración. Siguiente: más comportamientos, en Rust.

## Primer comportamiento en Rust: la puerta doble (30-12-2026)
`comportamientos/puerta_doble.rs`, portado leyendo el `DoubleGate` de Macaw's (MIT). El original también se coloca
pieza a pieza; lo que faltaba es que cada pieza elija sola su parte y bisagra y que un toque las mueva todas.
- En el juego (Linux): 18 de 18 se abren y cierran con un toque, las dos alturas a la vez. A mano, 2x2 de roble:
  bisagras opuestas, la de arriba hereda la de abajo, al quitar la de arriba la de abajo pasa a `top`, la vecina que
  mira a otro lado no se mueve, los cuatro lados bien. Tras salir y entrar, igual. Sin errores en el registro.
- En una pasada con el equipo cargado, 2 de 18 no respondieron al toque; repetidas (4 toques cada una y otra vez las
  18) fueron bien. Parece cosa de la prueba (tocar antes de llegar), sin confirmar.
- Android: compila para arm64 (`comprobar.py --build`, rama del puente) y `modcheck.py` lo acepta. Falta el teléfono.
- Distinto del original: tope de 1024 hojas por toque. Sin probar: teléfono, varios jugadores, pistón, sonido.

## Segundo: las vallas apilables (30-12-2026)
`comportamientos/valla_apilable.rs`, portado de `MetalFence` y `MetalFenceMiddle` (MIT). Parte `top` sin otra igual
encima; `middle` (si la tiene) con otra encima y debajo; si no, `bottom`. Se une a toda valla, muro y puerta de valla.
- En el juego (Linux): 14 de 14, con tres alturas, quitando la de arriba, quitando la de abajo y reponiéndola. A mano,
  2 vallas distintas en tres alturas. Se une a valla de roble, muro, las dos clases de puerta, otra valla metálica y
  piedra; no a hojas, cristal ni antorcha. Tras salir y entrar, igual. Las 18 puertas siguen bien.
- Android: compila para arm64. Distinto del original: admite agua dentro. Sin probar: teléfono y varios jugadores.

## Tercer mod: Macaw's Doors 1.1.5 (NeoForge, 26.3, MIT; 30-12-2026)
301 de 301 bloques. Al principio el examen lo rechazaba. Todo se arregló en el conversor, no en el mod:
- **Tipo de puerta** (`propios.py`): se lee el `BlockSetType` de cada alta. Antes todas eran de roble: sonido
  equivocado, y las 6 de tipo hierro se abrían a mano. Deja clase, tipo y sonido de cada bloque en `altas.json`.
- **Forma** de las 54 con clase propia: la caja entera de la hoja (con las piezas sueltas, el papel era un hueco y se
  atravesaba cerrada). Si la clase lo dice, abierta no choca con nada.
- **Modelos que ya faltan en el mod** (`limpiar.py`): fuera los que nadie usa; si se usan, el más parecido.
  `cherry_waffle_door` se ve de acacia y no tiene nombre ni receta: en el original tampoco están.
- `puerta_enrollable.rs`: las 6 de garaje y rastrillo. `puerta_con_sonido.rs`: 53 con sonido propio al tocarlas
  (con redstone suena la de Minecraft).
- **Botín en 26.3:** la condición es `"condition": {"type": "minecraft:match_block", ...}`. El formato viejo
  (`conditions`) no da error, se ignora: la pieza de en medio soltaba puertas infinitas.

En el juego (Linux): 295 de 295 puestas y abiertas (6 solo con redstone, como en el original); las 6 de garaje se
recogen y despliegan en tres columnas a la vez, paran en el suelo y siguen la redstone. Andando contra 7 clases:
cerradas paran, abiertas dejan pasar. Botín de garaje y de 4 puertas, bien. Tras salir y entrar, igual (590 de 590).
Android: compila para arm64. Sin probar: teléfono, sonido y varios jugadores. Macaw's Fences y Beautify salen igual.

## Licencias
Mirar la licencia en Modrinth y en `neoforge.mods.toml` **antes** de convertir. De Macaw's solo son MIT: Fences and
Walls, Doors, Trapdoors y Paths and Pavings. Windows, Bridges, Roofs, Stairs, Furniture, Paintings, Holidays y Lights
and Lamps son «todos los derechos reservados»: no se convierten sin permiso del autor.

## Cuarto mod: Macaw's Trapdoors 1.1.5 (NeoForge, 26.3, MIT; 30-12-2026)
224 de 224 a la primera, sin tocar el conversor y sin código propio. En el juego: puestas y abiertas las 224 (3 de
hierro, solo con redstone), nombres y botín bien.

## Quinto mod: Macaw's Paths and Pavings 1.1.1 (NeoForge, 26.3, MIT; 30-12-2026)
317 de 317 bloques. Compiló a la primera, pero con fallos que el examen no ve:
- **El juego se cerraba al arrancar:** el mod trae 52 tablas de botín con `block_state_property`, que ya no existe.
  `limpiar.py` las pasa a `match_block`; `materiales.py` avisa si queda algún tipo de botín desconocido.
- **Material:** los bloques declarados que copian otro (`ofFullCopy`) quedaban de madera. Ahora reciben el suyo.
- **Forma fija:** si la clase devuelve siempre la misma caja (`Block.box`), se usa esa y no las piezas del dibujo.
- **Giro al colocar:** si el mod gira `facing` de otro modo que la base, se giran los dibujos (26 bloques).
- `cambia_con_herramienta.rs`: 57 bloques que se graban con el pico o se alisan con la pala.

En el juego: 317 puestos; 114 de 114 cambios con herramienta (ida y vuelta), un palo o la herramienta equivocada no
hacen nada, el pico se gasta y se rompe; botín bien (losa doble suelta 2); tras salir y entrar siguen los 317.
Macaw's Fences, Doors y Beautify salen idénticos con el conversor nuevo. Sin probar: teléfono y sonido.

## Mods de otros autores (30-12-2026)
Cada autor da de alta los bloques a su manera. `altas.py` lee los métodos en orden, con las lambdas en su sitio, y
entiende las tres vistas: copia y luego nombre, nombre y luego copia, y `getValue("minecraft", "x")`. Si el mod arma
los nombres al arrancar, usa sus familias (`stoneFamily(Blocks.ANDESITE, "andesite")`).

| Mod (MIT) | Bloques | Con su material | En el juego |
|---|---|---|---|
| Moar Concrete 2.1.1 | 160 | 160 | probado |
| Stacked Blocks | 56 | 56 | no |
| Storage Delight | 185 | 184 | probado, ver el final |
| Crate Delight | 33 | 29 | no |
| Chalk | 32 | 0 (forma y dibujado sin portar) | no |
| Elevator | 16 | 0 (no sube ni baja) | no |

**Moar Concrete:** 160 puestos y 160 tras reiniciar; 32 de 32 puertas y botones; paneles, vallas y muros se unen; botín
bien. Los 16 `*_concrete_texture` no tienen nombre ni sueltan nada: el mod original tampoco los trae.

## Dibujos cerrados: por referencia (`REFERENCIA=1`)
`licencia.py` para la conversión si el código o los dibujos no son libres. Si solo están cerrados los dibujos,
`REFERENCIA=1 convertir.sh ...` hace un `.smod` **sin ningún archivo del original** (`referencia.py`): lleva nuestras
declaraciones y una entrada `[[jar]]` (`cargo sunrise-mod use-jar`) con la huella del `.jar` exacto, y el juego lee de
él dibujos, recetas y botín. Esto resuelve el reparto de archivos, no el permiso: hay que preguntar al autor antes de publicar.
Si el mod entero está cerrado, sigue parado. Los arreglos sobre archivos del original se pierden (avisa cuáles).

**Stoneworks 26.3.5** (código MPL-2.0; dibujos reservados y CC BY-NC): 843 de 843 puestos, con nombre y tras reiniciar;
0 archivos del original en el `.smod`. Botín probado en 8 bloques.

**Cómo le llega el `.jar` al jugador** (instalación limpia en Linux, `.smod` en `sunrise-mods/` y encendido en
`sunrise-mods.txt`): el juego no lo descarga, y nada en su código ni en su lanzador lo deja en su sitio.
- Sin él, el mundo no se abre: «This world plays with stoneworks, which did not load» (no dice que falta el `.jar`).
- Con él en `<carpeta del juego>/jars/<sha512>.jar` funciona. En Android, según el código, es la carpeta de la instancia;
  sin probar en el teléfono.

## Lo que el mod añade por código (30-12-2026)
- **Beautify completo, salvo lo de abajo:** lámparas, candelabros, tarro, cuadros, libros, macetas, celosías, persianas en
  grupo, madera que arde, partículas, casas de aldea y el oficio de botánico. El daño del alambre de Macaw's también.
  Faltan: encender el candelabro con un proyectil, la pila de libros que cae, la maceta colgante al cambiar el
  vecino, `multi_flower_pot`, textos de ayuda y el sonido de trabajo del aldeano.
- **MoreOres+ 7.0.3 (MIT):** 66 de 66 bloques, 78 de 78 objetos y 191 de 191 recetas aceptadas. En terreno nuevo salen
  12 de 25 minerales (los de piedra, casi ninguno: el original los pone muy abajo). Puestas a mano, 12 de 13 vetas
  salen; `kyawthuite` no sale nunca (ver abajo). Con diamante de control: armadura de rubí 28 (20), espada 15 (7), pico
  5,7 s en obsidiana (9,5). Faltan el arco radiante y los efectos de armadura.
  El joyero coge el oficio y vende rubíes; la lámpara sigue la redstone. Sin probar: lanza.
- **Skniro's Nether & End Ores (MIT):** 16 vetas; en el juego salen 8 de 8 en el Nether y 7 de 8 en el End (la esmeralda
  del End no sale nunca, ver abajo).
- **Vetas de tamaño 1 o 2:** no ponen ningún bloque, tampoco en Minecraft Java (misma fórmula; 0 de 20000 en la cuenta y
  0 de 64 en el juego). No es un fallo del conversor: se deja como el original y `informe.py` lo avisa.
- **SimpleOres (CC0):** ya se convierte entero; ver el final de este archivo.
- **Cierran el juego al arrancar y el examen no lo ve**, así que se quitan y se avisa: encantamientos con efectos del
  mod, recetas de tipo propio, propiedades repetidas y sonidos de aldeano que Minecraft no trae.
- **Objetos falsos:** los dibujos sueltos (adornos de armadura) se tomaban por objetos; MoreOres+ traía 401.

## Texturas que faltan o no se pueden usar (30-12-2026)
- Las del mod van dentro del `.smod` si su licencia lo permite. Hace falta Pillow (`pip install pillow`).
- **Falta alguna** (`texturas.py`, siempre): se recolorea una hermana (`oak_barn_door` a `cherry_barn_door`) o se usa la
  más parecida. Probado borrando 4 de Trapdoors: el dibujo queda igual; cambian un poco el tono y los detalles (el
  cierre dorado de una se perdió). `QUE_FALTA.md` dice cuáles son.
- **Dibujos cerrados** (`INVENTA=1 convertir.sh ...`, `inventar.py`): texturas, modelos y nombres nuevos, sin abrir los del
  original y sin que haga falta su `.jar`. El nombre da el material (color) y el patrón (ladrillo, teja, pilar...).
  Stoneworks: 300 texturas, 843 de 843 bloques puestos, muestra vista en el juego. Android: sin código, no se compila.
- Límites: los nombres salen en inglés; una forma especial queda como el bloque de Minecraft al que se parece; los
  objetos sueltos son una pieza redonda; sin sonidos. Si el **mod entero** está cerrado, sigue parado: hace falta permiso.

## Bloques que guardan cosas: Storage Delight 26.12.22 (NeoForge, 26.3, MIT; 30-12-2026)
`guarda.rs` sirve para cualquier bloque cuya clase cree un inventario de 9 a 54 huecos con ventana de cofre
(`ChestMenu`). `reconocer.py` saca del código los huecos, la propiedad de la tapa y los dos sonidos.
- 185 de 185 reconocidos sin tocar nada a mano. `informe.py`: no falta nada que se haya encontrado.
- **En el juego (Linux):** los 185 guardan en el último hueco y lo conservan tras cerrar y volver. Probado en un cajón, con el
  barril de Minecraft de control: abre, cambia el dibujo, cierra, y el comparador da lo mismo (0, 7 y 15). La tolva mete y
  saca. Al romperlo suelta lo que guarda.
- Starling no abre la ventana ni da señal al comparador por sí solo: lo hace la pieza (`Tocar`).
- Distinto del original: la ventana lleva el nombre del bloque («Oak Drawer», no «Drawer»); no enfada a los piglins ni suma en
  las estadísticas de barriles. `oak_pantry_cabinet` no traía dibujo abierto ni botín: usa el más parecido y no suelta el bloque.
- Android: compila para arm64. Sin probar: teléfono, sonido, varios jugadores.

## Máquinas con ventana propia: las de gemas de MoreOres+ 7.0.3 (Fabric, 26.3, MIT; 30-12-2026)
`papel.py` ejecuta «en papel» las clases del mod (sin Java ni el juego) y `maquinas.py` apunta qué hace su ventana: huecos,
qué deja poner cada uno, botones, barras (sube cada número de la máquina y mira qué se dibuja), tanques y objetos encima.
Eso vale para cualquier mod. El trabajo lo hace `maquina.rs`, que solo conoce máquinas que se llenan con objetos y tienen botones de
empezar, pausar, seguir y parar; las demás salen en «sin entender» y se quedan fuera.
- **En el juego (Linux):** las 47 recetas (24 y 23) dan lo suyo y ponen el dibujo del bloque. Probados los cuatro botones,
  energía, agua, polvo y redstone, tolvas (arriba, lado, abajo), mayúsculas+clic, orientación, lo que suelta y volver a abrir.
- **Arreglado de paso:** los valores por defecto de propiedades propias con nombre distinto en el código (`NONE` es `empty`) y los
  bloques que se colocan girados un cuarto de vuelta. El informe contaba 12 recetas donde hay 47.
- **Como el original:** un cubo tarda unos 3 minutos y medio en vaciarse. Los botones aquí van en cualquier dimensión (en Java,
  solo en el mundo normal). El agua se ve de un color liso y el resultado, una vez hecho, a tamaño normal.
- **Sin poner:** meter lo de la mano con Alt+clic derecho.
- **Ojo:** la misma pieza puesta en un bloque, su entidad y su menú (que se llaman igual) no deja arrancar el juego, y el examen
  del SDK no lo dice; van en tres piezas.

## Traductor de funciones (`traduce.py`)

Ejecuta en papel cada función sencilla de un objeto o bloque con valores que no se saben (el jugador, lo que ha caído). En cada `if`
que depende del juego vuelve a empezar por los dos lados, y con todos los caminos escribe la función en Rust
(`src/traducido.rs`). Vale para cualquier mod. Si encuentra algo que no conoce, deja fuera **esa función entera** y sale en
`QUE_FALTA.md`; no inventa nada. Lo que omite a sabiendas también sale («queda fuera: …»).

- **Sabe:** llevar algo en el inventario o puesto, usarlo, usarlo sobre un bloque, golpear, texto de ayuda; pisar, colocar, romper,
  caer encima, vecinos, espera programada y proyectiles.
- **Al pisar, al caer y con los vecinos** Starling no deja sonar ni soltar objetos: se apunta y se hace al acabar ese instante.
- **En el teléfono** no hay Mayúsculas ni Control: sale directamente el texto largo.
- **MoreOres+ (probado en el juego, Linux):** traje radiante (efectos solo completo, frena la caída y gasta las botas), espada, lingote
  de energía (usar, golpear, romper el bloque radiante entre 4 y 7 rayos), bloque de energía (pisar, lluvia, despejar) y textos.
- **Beautify (probado):** velas con flecha de fuego, maceta colgante que suelta la flor, textos con y sin Mayúsculas.
- **Sin oír:** los sonidos nuevos (libros al caer, bloque de energía al pisar); el laboratorio no tiene sonido.
- **Sin poner:** el dibujo de plantas con Control, color de la barra de la espada, Control + otra mano
  del lingote, aviso a los sensores de sculk.
- **Arreglado de paso:** `papel.py` cortaba las funciones largas en la instrucción 100 y no miraba las interfaces; `texturas.py` se
  quedaba colgado con muchos dibujos (de más de 80 s a menos de 27 s).

## Maceteros (`macetas.py` y `macetero.rs`)

Bloques que guardan varias plantas y las dibujan, cada una en su maceta y a su tamaño. `macetas.py` los reconoce por lo que tienen
(entidad propia, tabla de sitios, función que dice qué es una planta), no por el nombre, y saca del código los números: sitios,
tamaños, etiquetas de plantas, qué objeto añade una maceta y cuánto gira cada lado. Si falta un dato, se queda fuera.

- **Probado en el juego (Linux) con Beautify:** plantar, añadir hasta 4 macetas, no plantar dos veces en la misma, cambiar la
  disposición agachado, recuperar la planta (con su nombre), soltar todo al romper, los cuatro lados y volver a abrir el mundo.
- **Como el original:** las plantas solo caen si lo rompe un jugador; con una explosión se pierden.

## Arcos y flechas propios (`arcos.py` y `flecha.rs`)

`arcos.py` (lo llama `traduce.py`) reconoce las flechas (`AbstractArrow`) y los arcos (`ProjectileWeaponItem`) de un mod por sus
clases, no por el nombre, y saca del código qué dispara, con qué fuerza, tamaño y textura. Si falta un dato, quedan fuera y se dice.

- **La flecha** es una entidad propia con la física de las de Minecraft escrita en Rust: cae, frena en el agua, se clava, se recoge,
  desaparece al minuto. Lo que hace al dar a alguien (`onHitEntity`) lo traduce `traduce.py`; si no sabe, pega como una normal y
  el informe lo dice.
- **El arco** se tensa como el normal, gasta solo sus flechas y respeta Poder, Empuje, Fuego e Infinidad.
- **También:** el color de la barra de desgaste (`getBarColor`).
- **Probado en el juego (Linux) con MoreOres+:** no dispara sin flechas ni con flechas normales, gasta una, se desgasta, se clava,
  se recoge, rayo, daño y salto de la vaca, creativo, Infinidad, Poder, Empuje, Fuego, bajo el agua, volver a abrir el mundo. Compila para Android.
- **Sin probar:** dar a otro jugador, que desaparezca al minuto, y los sonidos (el laboratorio no tiene).
- **Límite de Starling 0.9.3:** los comandos (`/kill`, `/data`) no ven las entidades de los mods.

## Alta de objetos en papel (`registro.py`)

`objetos.py` ya no depende de que los números estén escritos al lado de cada objeto: `registro.py` ejecuta en papel el alta del mod
(con las librerías que lleva dentro del jar y su configuración por defecto) y apunta qué propiedades se piden para cada objeto.
Lo leído a la antigua queda de respaldo. En MoreOres+ los dos coinciden en los números, y el nuevo ve además rareza, resistencia al
fuego y material de adornos. En SimpleOres pasa de 0 a 40 herramientas y armaduras de 40.

## Hornos, placas, cofres, pistas, arcos, tijeras y cubo (SimpleOres)

`placas.py`, `tijeras.py` y `cubos.py` leen el alta del mod ejecutada en papel y dejan `piezas/*.json`; `codigo.py` añade el Rust de
`comportamientos/` (`horno`, `placa`, `pista`, `arco_normal`, `tijeras`, `cubo`). Lo que no saben leer lo apuntan en `leido.json`.

- **Probado en el juego (Linux):** velocidad de los hornos, placas (qué las pisa), cofres, pistas al señalar, arcos (daño, fuego, la muerte
  cuenta como del jugador), tijeras (oveja, calabaza, colmena, dispensador…) y el cubo de cobre: agua, lava (se rompe al vaciarla), nieve
  polvo, calderos, ordeñar y beber, seis bichos de agua con su nombre, de 16 en 16, dispensador, horno y quema a quien lo lleva con lava.
- **Nieve polvo:** en Starling 0.9.3 mirar desde un mod (`clip`) da error al topar con ella; `cubo.rs` recorre la mirada a pasos.
- **Minerales:** `mundo.py` sigue también las funciones propias del mod que dan de alta vetas (`overworld(clave)`). Antes estaño, mitril y
  adamantio no salían. Si un mineral no queda en ningún bioma, el informe lo nombra. Vistos en el mundo los 8 bloques de mineral.
- **Límites:** el cubo lleno no sale en creativo ni cuenta para logros; el arco no hace zoom.
- **Botín con condiciones propias (`condiciones.py`):** ejecuta en papel la condición del mod con cada herramienta y la cambia por
  `minecraft:match_tool`. Lo que no entiende se quita (si no, el juego se cierra al arrancar) y sale en el informe.
- **Plantas (`plantas.py`, lo usa `traduce.py`):** crecer, abono, dónde aguantan, cosecha a mano y qué semilla pone qué bloque. La plantilla
  `wheat` queda solo para cultivos de edad 0 a 7; las demás usan la de seta con su propia regla de suelo. Prueba: `cultivos.py`.
- **Plantas en el mundo (`mundo.py`):** los tipos de rasgo y filtro que programa el mod se ejecutan en papel y pasan a `overlay`,
  `sequence` o `simple_block`; si hacen otra cosa, se dejan fuera. Prueba: `silvestres.py`.
- **Comidas (`objetos.py` + `registro.py`):** se ejecuta el alta en papel y se leen los pasos de `FoodProperties` y `Consumable`. Ojo: con
  `new FoodProperties(n, s, …)` la saturación ya viene calculada; con el constructor por pasos hay que multiplicarla. Prueba: `comidas.py`.
- **Efectos propios (`efectos.py` + `efecto.rs`):** `MobEffect` del mod. **Raciones y mordiscos:** los traduce `traduce.py`. Prueba: `tartas.py`.
- **Tabla de cortar (`tablas.py` + `tabla.rs`):** un bloque que guarda un montón, lo enseña encima y lo corta con la herramienta de la receta.
  Se reconoce por su código; las recetas salen de los datos del mod. Prueba: `tabla.py`. **Herramientas propias:** `ToolMaterial` del mod en
  `objetos.py`; prueba: `cuchillos.py`.
- **Olla (`ollas.py` + `olla.rs`):** un bloque con ventana que cocina recetas sin orden con calor debajo, guarda el plato y lo sirve en su envase.
  Las recetas salen de los datos del mod; `ollas.json` dice lo leído y lo que se queda fuera. Al romperla, la comida viaja en `custom_data`.
- **Pestañas de creativo (`pestanas.py`):** todo mod debe salir con las suyas, en el orden del original. Si no se saben leer, sus objetos van a una
  pestaña con el nombre del mod. Antes de entregar un mod, comprobar en el juego que la pestaña está y tiene objetos.
- **Criaturas (`criaturas.py` + `criatura.rs`, `modelos.py` + `modelo.rs`):** talla, vida, sonidos, huevo, cubo, variantes con su condición, trofeo,
  aparición; modelo, texturas y animación leídos del código.
- **Comportamiento de las criaturas (`metas.py`):** se ejecuta en papel su `registerGoals`; las metas de Minecraft pasan a `GoalSpec` y
  `criatura.rs` quita las de la plantilla y pone esas. Fuera, y dichas en el informe: las metas del mod, las de Minecraft con cambios suyos
  y las que llevan una condición propia. Los peces siguen con su meta de nadar. Una criatura que desciende de su misma plantilla y llama a
  `super.registerGoals()` se queda con las de la plantilla.
- **GeckoLib (`gecko.py`):** `.geo.json` y `.animation.json` a las mismas tablas que `modelos.py`; los dibuja `modelo.rs`, sin la librería.
- **Mods de 1.20 (`antiguo.py`, `datos_antiguos.py`):** pasa los nombres `class_1234` a los de Mojang (tablas descargadas al laboratorio) y los datos a 26.3.
- **Cestas (`cesta.py` + `cesta.rs`):** guardan cosas y recogen lo que cae en su boca; se paran con redstone. Los armarios los lee `reconocer.py`.
- **Suelo y cuerdas (`suelo.py` + `suelo.rs`):** bloques que se emparejan, esteras de dos partes, cuerdas, redes, vallas y lo que amortigua la caída.
- **Tierras (`tierras.py` + `tierra.rs`):** compost que madura según lo de alrededor, tierra que abona lo de encima y su tierra de labor.
- **Fogón y sartén (`fogones.py` + `fogon.rs`, `sarten.rs`):** varias comidas encima, cada una en su sitio, y una pila que se cocina de una en una.
  Usan las recetas de hoguera del juego en marcha, también las de otros mods. La sartén, además, es arma y cocina en la mano. Si la clase del
  objeto ya gasta en `postHurtEnemy`, no se le pone `minecraft:weapon` (gastaría dos veces).
- **Botín (`condiciones.py`):** una función propia que saca la pila guardada en el bloque pasa a `minecraft:copy_components`.
- **Encantamientos con efecto por código (`encantos.py` + `encanto.rs`):** ejecuta en papel `apply` con cada nivel del 1 al 10 y apunta
  qué aparece (`EntityType.spawn`), dónde (desde los pies o desde el bloque pisado) y con qué mecha. Si el efecto hace otra cosa, mira
  el sitio o lee números del archivo, se queda fuera entero, `materiales.py` lo quita y el informe lo dice. Probado con
  `thunder_striker`: 1, 2, 2 y 4 rayos; dinamita en los niveles 3 y 4. El aviso «couldn't bind enchantment tag … missing required
  member» al abrir el mundo no estropea nada: la mesa ofrece los normales y el del mod, y los aldeanos cogen sus oficios.
- **Botín por código (`botin.py`):** lo que un mod monta con `LootPool` dentro de `LootTableEvents.MODIFY` pasa a una tabla propia
  (`MOD:anadido/…`) que se suma a la del juego. Entiende objetos, pesos, tiradas, probabilidad, cantidades y «si lo mata un jugador»;
  lo que no conoce se queda fuera y el informe lo dice. En MoreOres+: templo de la jungla, mina, herrero y guardián anciano; en
  2.400 cofres del herrero sale lo que toca por probabilidad. SimpleOres da los mismos archivos que antes.
