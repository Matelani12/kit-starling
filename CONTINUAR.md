# Cómo continuar en otra sesión

Para el usuario: abre una sesión nueva con `kit-starling`, rama `claude/ecstatic-hawking-ntf72y`, adjunta el
código de Twilight Forest 4.17.2 (`.tgz`) y el `.smod` de Thaumcraft 0.110.1, y escribe:

> Lee CONTINUAR.md (rama claude/ecstatic-hawking-ntf72y) y sigue con el mod puente. Te mando mi Twilight Forest.

## Estado al 29-12-2026
Todo lo nuevo está en la rama `claude/ecstatic-hawking-ntf72y` (incluye `claude/kind-hawking-z41ptz`); `main` se
quedó en el puente 0.4.0.

| Pieza | Versión | Dónde está | Teléfono |
|---|---|---|---|
| Puente | 0.17.1 | `puente/`, `entrega/` | **0.17.1 enviada, sin probar por él**; 0.17.0 OK y subida a `Matelani12/puente` `main`, sin etiqueta |
| Mods inventados | 1.0.0 | `pruebas/formas/`, `entrega/prueba_{magia,clima,maquinas,reglas}` | OK (lo dijo el usuario) |
| Tinkers' | 1.1.4 | `entrega/`; código = rama `tconstruct` (1.1.2) + `parches/` 1.1.3 y 1.1.4, en ese orden | 1.1.4 OK (lo dijo el usuario), menos bombas y tuberías |
| Thaumcraft | 0.110.2 | lo tiene el usuario; aquí solo `parches/` | OK (0.110.2, lo dijo el usuario, sin capturas) |

### Sigue, en este orden
0. **Puente 0.8.0**: las reglas y los valores se ven en JEI (`ESTADO.md`, al final). Probado por el usuario en su teléfono: «funciona bien».
0. **Puente 0.7.0**: recetas calculadas con varios ingredientes (`ESTADO.md`, al final). Probado por el usuario en su teléfono.
   **Puente 0.6.0.** El usuario quiere que mods con mecánicas distintas (maná, temperatura, presión…) se
   conecten entre sí, no «sus» mods en concreto. Hecho con formas comunes y reglas en datos: `CONTRATO.md`, «Formas
   comunes»; estudio en `MECANICAS.md`; pruebas en `ESTADO.md`. Probado por el usuario en su teléfono.
   **JEI táctil 26.3.5**: `ESTADO.md`, al final; cambios en `jei/`. Probado por el usuario en su teléfono: «funciona bien».
1. Fase 4, Twilight Forest: probado en Linux (abajo). El enlace Thaumcraft-Bosque «que ya existe» de `PLAN.md` **no está**
   en el código recibido (Bosque 4.17.2 y Thaumcraft 0.110.1): preguntado al usuario qué era. Falta el teléfono.
2. Sin ver aún en el teléfono: Create triturando el estaño y una bomba en un tanque de Tinkers'. En Linux, Create 1.1.0 con el puente 0.8.2: triturado visto en un servidor (`ESTADO.md`, al final).
3. Mejoras posibles: (aspectos de menas y brutos: hechos en Thaumcraft 0.110.2);
   el servidor dedicado ya va (`ESTADO.md`, al final).

### Hecho en la última sesión
- Teléfono, puente 0.5.0 con Tinkers' 1.1.3 y Thaumcraft 0.110.1 (capturas `pruebas/telefono-050-*`): 0 fallos, 14
  objetos de 2 mods, 42 dudosos, 6 recetas calculadas (Create: estaño, taumio y vacío), 33 madres, 160 ms;
  estaño con Metallum 10; fundir y moldear bien.
- Aviso «recipe cannot be placed»: inofensivo. Starling lee las recetas al arrancar, antes de pedir archivos
  a los mods (`world_rest_common.rs`), y otra vez al abrir el mundo, ya con los del puente
  (`world_entry_server.rs`). En Linux sale solo al arrancar; ni al abrir el mundo ni con `/reload`.
- Fase 5: `guia/GUIA.md` y `guia/plantilla/` (mod `mi_mod`). En Linux compila, el puente la acepta, lee
  materiales y también arranca sin el puente. Con el 0.8.4: otro mod llama a su `sumar` (2+3=5), ANDROID OK, ACEPTADO.
- **Publicar (preparado, nada subido):** `guia/GUIDE.md` (inglés), `puente/{icon.png,page.toml,page/,README.md,Cargo.lock}` y
  `herramientas/publicar.sh CARPETA`, que junta solo lo público. El examen oficial (`check --release`) pasa con una
  licencia y un autor provisionales. El usuario eligió **MIT** y dio permiso para un repositorio público aparte (este es
  privado). Repositorio público: `Matelani12/puente`, rama
  `main` (se rehace con `publicar.sh`; pidió subir directo a `main`). Autor: `Matelani12` (lo dijo él). La solicitud de registro es la nº 922 de sunrise-mods (pendiente el 30-12-2026 a las 01:15 UTC; se ve en
  `registry/repositories/1517388601.toml`). La 0.13.0 (máquinas en los precios) está probada por él y subida a `Matelani12/puente`, sin etiqueta. La 0.16.0 (`e728203`) y la 0.17.0 (materiales, `e6bf647`), también probadas y subidas, sin etiqueta: la 0.17.0 es la que hay que publicar en la tienda cuando acepten el registro. La 0.15.0 (botones táctiles para las teclas de los mods, lo pidió el 30-12-2026) incluye la 0.14.0 (mecánicas del jugador), está probada por él en el teléfono y subida a `Matelani12/puente`, sin etiqueta. La 0.12.0 (sugerencias) está probada por él y subida a `Matelani12/puente`, sin etiqueta. La 0.11.0 (pantalla del conversor) está probada por él y subida a `Matelani12/puente` (sin etiqueta: falta el registro nº 922). La 0.10.0 (adaptadores y menú) está en `entrega/`, ya probada en el teléfono y subida a `Matelani12/puente`; al aceptarse el registro se publica esta y no la 0.9.0 (ver el final de `ESTADO.md`). **Falta** que acepten el repositorio en https://playsunrise.net/mods/submit (lo hace él) y la primera Para PC: ver «Puente PC» al final de `ESTADO.md`; esperar a un Sunrise publicado más nuevo que `nightly-2026-11-19`.
  versión (`cargo sunrise-mod release`). Pasos: `docs/modding/src/how-to/publish.md` de Starling.
  Español e inglés desde la 0.9.0 (`puente/src/idioma.rs`; una prueba avisa si un texto queda sin traducir).

### Fase 4: Twilight Forest 4.17.2 (Linux, 29-12-2026)
- El usuario envió el código (`.tgz`, no se guarda aquí). Compila sin cambios. Con puente 0.5.0, Tinkers' 1.1.3 y
  Thaumcraft 0.110.1 carga en los dos órdenes: 17 OK, 0 FALLO, mismos resultados.
- Aspectos: 273 objetos del Bosque los ganan; todos los metales salen iguales (metallum 10), sin carácter propio.
- Tinkers' funde ya sus metales: madera de hierro → hierro; hojacero ↔ hojacero; ardiente ↔ ardiente (250 mB, gasta un
  lingote de hierro); caballero → lingote y bloque de caballero **de Tinkers'**. Los dos últimos piden más calor que la lava
  (1300 y 1500): probados con sangre ardiente (`blazing_blood`).
- Regla del usuario cumplida: 0 menas, cristales y troncos de Thaumcraft en dos zonas de 128x128 del Bosque; en el mundo
  normal, el mismo recuento da miles. Sus biomas no están en `is_overworld`, que es donde Thaumcraft genera.
- Fallo menor del Bosque (no del puente): se salta `parrot_imitations.json` («unknown sound»); los loros no imitan a sus monstruos.
- Guiones: `herramientas/bosque/` (van en `lab/scripts/auto/`). Captura: `pruebas/fase4-bosque.png`.

### Para empezar
- Lee después `ESTADO.md` (detalles, solo lo que haga falta) y `CONTRATO.md`.
- El laboratorio no se guarda: `herramientas/montar.sh` (en segundo plano, más de una hora) y `herramientas/ANDROID.md`.
- Vigilar el disco (`df -h /home`) y no hacer `git commit -a` mientras un agente edita el repositorio.
- Preguntar al usuario antes de subir a `main` o a `tconstruct`.
- Mods reales para probar: catálogo https://horizon-rust.github.io/horizon-mods/index.json; se convierten con
  `herramientas/reales/`. No guardarlos aquí, ni tampoco Create o Thaumcraft: pedirlos si hacen falta.
- Guiones: `herramientas/fluidos/` (Tinkers') y `herramientas/conjunta/` (los tres mods); llevan rutas del
  laboratorio de esa sesión y habrá que ajustarlas.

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
- Graphify: `uv tool install graphifyy`; `graphify update <carpeta>`, luego `query`, `affected` y `explain` con
  `--graph`. Borrar `graphify-out/` de `puente/` antes de empaquetar: se cuela en el `.smod`.
- Skills context-efficiency y delegate-reading: en `.claude/skills/`.

## Confirmado en el teléfono del usuario

- Fase 0 (0.1.0): 3 OK. Fase 1 (0.2.0): 17 OK, 0 FALLO, 29-12-2026. Capturas `pruebas/telefono-*`.
- También se contiene allí el `panic` de otro mod, que era una duda abierta.

- 0.4.0 con Tinkers' 1.1.2, `prueba_veta` y `prueba_taller` (29-12-2026, capturas `pruebas/telefono-040-*`):
  funciona. 8 objetos conectados, 31 dudosos sin tocar, 0 fallos, 55 ms. La junta del taller se fabrica
  con el estaño de la veta; un lingote se funde en Tinkers' y vuelve a salir 1 a 1.
  `puente_prueba` no estaba instalado: las 17 pruebas no se repitieron con la 0.4.0 en el teléfono.

## Mod de un amigo del usuario: Create (29-12-2026)
- `create-mod-1_1_0.smod` (id `create`, 6.0.11-0.2.0, MIT): enviado por el usuario para probarlo con el
  puente. No se guarda aquí; si hace falta en otra sesión, pedirlo. Resultado (Linux): el paquete tal cual NO compila
  contra 0.9.3 (`src/glue/states.rs:543`, falta el campo `rotation`; en copia de laboratorio se añadió `..`).
  Así carga con el puente; zinc y latón se funden y vuelven 1 a 1 en Tinkers'; con el puente 0.5.0 tritura, lava y funde también el estaño ajeno.
- Leído en su código: 515 de sus 1.884 archivos de receta están apagados por el propio mod (condición
  `mod_loaded: create_horizon_left_out`); entre ellos, los de metales de otros mods. Pide `FLUIDS` a los
  bloques vecinos: sus tuberías mueven metal de los tanques de Tinkers' 1.1.3 (visto en Linux).
- Al usuario le compila en el teléfono por separado; se le dio un mensaje para avisar al autor.

## Puente 0.4.0 con mods reales (Linux, 29-12-2026)
- 11 mods de otros autores + Create + Tinkers' cargan juntos (copias de laboratorio convertidas; ninguno
  carga tal como se descarga). No cargan: actuallyadditions y rangedpumps (datos rechazados por el juego).
- El puente no etiquetó mal nada, pero tampoco conectó nada nuevo en ellos: ya traen etiquetas, o sus
  recetas están en el código. Plomo, estaño, osmio y uranio de Mekanism se funden sin necesitar reglas.
- Puente 0.5.0 (hecho, Linux y Android OK; detalles en `ESTADO.md` y `CONTRATO.md`): polvos con material
  conocido, etiquetas madre, recetas de máquina calculadas por plantilla y ayuda en `/puente porque`.
  Con él, Create tritura, funde y lava el estaño ajeno igual que su zinc; se funden los polvos de Mekanism.
  En el teléfono: OK (arriba).
- Prueba conjunta (Linux): puente 0.5.0, Tinkers' 1.1.3, Thaumcraft 0.110.1 y los de prueba; y lo mismo con
  Create y Mekanism. 17 OK, dos órdenes, mundo de las versiones anteriores intacto, sin aspectos de más.
  El aviso «recipe cannot be placed» de esa prueba es inofensivo (causa arriba).

## Fase 3: Thaumcraft 0.110.1 (Linux, 29-12-2026)
- `parches/thaumcraft-0.110.1-aspectos.patch`: se aplica con `git apply` sobre el paquete 0.110.0
  descomprimido. Android: OK, ACEPTADO, 0 símbolos faltan. En el teléfono: OK.
- 225 objetos ganan aspectos con Tinkers' y los mods de prueba (65-280 ms); 358 con Create y Mekanism
  (337 ms). Mismo resultado en dos órdenes de carga; sin el puente, igual que antes. 192 pruebas de unidad.
- El usuario corrige a mano en `sunrise-mods/thaumcraft-aspectos.json`; la lista calculada queda en
  `sunrise-mods/thaumcraft-aspectos-calculados.txt`.
- Límite: los metales desconocidos salen todos iguales. Menas, brutos y multijugador: hechos en la 0.110.2
  (`ESTADO.md`, al final).

## Líquidos: Tinkers' 1.1.3 (Linux, 29-12-2026)
- `parches/tconstruct-1.1.3-liquidos.patch`: se aplica con `git am` sobre la rama `tconstruct` (ecf81f9b),
  que sigue en la 1.1.2.
- Sus tanques, fundición y moldes ofrecen `FLUIDS`. Create y Enderstorage meten y sacan metal o lava con
  cantidades exactas; rangedpumps llena un tanque de agua (copia de laboratorio con una receta corregida).
- Mod de prueba: `pruebas/fluidos/prueba_tubo`. Android: OK, ACEPTADO, 0 símbolos faltan.
- Grifos, canales, aleador, fundición abrasada y mundo de la 1.1.2: igual que en la 1.1.2, sin pérdidas.
- Enviados al usuario juntos: puente 0.5.0, Tinkers' 1.1.3 y Thaumcraft 0.110.1; vistos en su teléfono.

## Fase 2, decisiones (29-12-2026)

- Tinkers' 1.1.1 ya funde y moldea metales ajenos por etiqueta `c:` (visto en el juego, en Linux).
- Tinkers' 1.1.2: quitar `serde` con `derive` (en Linux impide cargar otros mods a la vez),
  elegir siempre el mismo objeto cuando dos mods tienen el mismo metal, y conectarse al
  puente para la preferencia y los metales anunciados. Sin el puente debe funcionar igual.
- Un metal desconocido trae su propio fluido (ver el final de `CONTRATO.md`).
- El usuario confirma (29-12-2026) que Tinkers' 1.1.1 le carga bien en el teléfono junto a
  otros mods: el choque de `serde` se ha visto solo en Linux.
- El código de Tinkers' 1.1.2 (sin la 1.1.3) está en la rama `tconstruct` de este repositorio (primer commit:
  la 1.1.1 que envió el usuario).
- El mod preferido sale de `preferencia` en las excepciones del puente (0.2.2).

## Cómo quiere trabajar el usuario
- Juega en un teléfono Android y puede que no programe: español, corto y sencillo, sin jerga.
- **Ideal:** cualquier mod se conecta solo, sin modificarlo cada vez (el ejemplo es JEI). Todos los
  mods usan la API de mods de Starling: el puente lee de ahí. Los nombres solo proponen.
- Quiere que se usen las skills y Graphify "sin limitarse", agentes con modelos más baratos para
  gastar menos, y que se le avise cuando convenga cambiar de sesión (guardando todo antes).
- A veces pregunta "del 1 al 100": responder con un número y qué falta. El último fue 88.
- Dio permiso general para el proyecto en cada sesión hasta ahora. Consultar siempre antes de borrar
  archivos suyos, publicar o usar sus cuentas. Su correo es privado.
- Sus mods de Twilight Forest y Telekinesis son de uso personal. El Twilight Forest no debe llevar
  biomas, árboles ni menas de Thaumcraft.

## Encargos a los agentes (lo que funcionó)
Hasta tres a la vez funcionó (con nombres y carpetas propios, y vigilando memoria y disco), con: objetivo, archivos que leer, pruebas dentro del juego, "nunca debilitar una prueba",
`cargo sunrise-mod` solo en copias, parar solo sus procesos, commits locales sin push ni nombre de
modelo, nada del juego en el repo, informe corto. La sesión principal revisa el código, mira las
capturas y hace el push.

## Cuando salga un Starling o Sunrise con el PR 8317
- Usar los parches de `parches/sunrise-nuevo/` (Tinkers', Bosque, Thaumcraft) y `herramientas/puente_pc.sh` (Puente). JEI no necesita cambios.
  Detalles y qué probar: última sección de `ESTADO.md`. Hasta entonces, el usuario sigue con sus versiones de ahora.

## Puente PC (Sunrise publicado `dev-2026-12-02-814d486`)
- Funciona ahí con Tinkers' y Thaumcraft; rama pública `sunrise-pc` de `Matelani12/puente`. Falta que el usuario lo pruebe en su PC. Detalles: final de `ESTADO.md`.
