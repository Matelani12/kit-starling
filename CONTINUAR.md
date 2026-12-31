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
- Fase 3: código de Thaumcraft (`thaumcraft-codigo-0.111.0.tgz` o posterior).
- Probar en el teléfono los `.smod` de cada fase.

## Confirmado en el teléfono del usuario

- Fase 0 (0.1.0): 3 OK. Fase 1 (0.2.0): 17 OK, 0 FALLO, 29-12-2026. Capturas `pruebas/telefono-*`.
- También se contiene allí el `panic` de otro mod, que era una duda abierta.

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

## Estado al 29-12-2026 (puente 0.4.0)
- Hecho en Linux: núcleo, metales, Tinkers' 1.1.2, JEI (0.3.0) y conexión automática (0.4.0).
- Enviado al usuario, a la espera de su prueba en el teléfono: puente 0.4.0, Tinkers' 1.1.2,
  `puente_prueba`, `puente_prueba_b`, `prueba_veta` y `prueba_taller`.
- Sigue: 1) corregir lo que falle en el teléfono; 2) probar con mods reales de otros autores (pedir
  `.smod`; solo se ha usado JEI); 3) fluidos entre mods (Tinkers' no ofrece `FLUIDS`); 4) Thaumcraft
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

## Conversor de .jar: por dónde va (30-12-2026)

Hechos: minerales, Storage Delight, máquinas de gemas, armaduras y Beautify, macetas, arco radiante, SimpleOres.
Cómo funciona el conversor: `CONVERTIDOR.md`. Se lanza con `herramientas/jar/convertir.sh`.

Laboratorio: `herramientas/lab_conversor/montar.sh` lo monta solo (algo más de una hora) y `LEEME.md` explica las pruebas.

SimpleOres: todo visto en el juego (Linux). Repasados después: MoreOres+ (47 recetas, botones, traje, arco), Beautify (velas, macetas),
trampillas y puertas de Macaw y las vetas de Nether Ores.

Botín de MoreOres+ hecho (`botin.py`). `thunder_striker` también (`encantos.py`), visto en el juego en los 4 niveles. Entregados al usuario el 31-12-2026 `simpleores.smod` y `moreores.smod`: compilan para Android y pasan las reglas del servidor de mods.

Falta:
1. Que el usuario los pruebe en el teléfono.
2. **Mod siguiente, elegido el 31-12-2026: Farmer's Delight Refabricated** (Modrinth `farmers-delight-refabricated`, 26.3-3.6.33, MIT).
   Se convierte y compila, pero sin comportamientos. En `lab/tmp/mods/granja`. De él dependen Rustic, Storage, More, Crate y Ube's Delight.
   **Hecho (31-12-2026):** (a) y casi todo (b): abre, botín con tijeras, plantas silvestres en sus biomas, y crecen, se abonan, se cosechan
   y caen sin apoyo col, cebolla, tomate (trepa la soga), arroz y colonias de setas (`condiciones.py`, `plantas.py`, `mundo.py`).
   De (b) falta: abono en tomateras ya brotadas, que la soga vuelva al caer el tomate, tijeras o cuchillo en las colonias, plantar arroz a mano
   desde fuera del agua (`RiceItem.useOn`), tierra fértil (`rich_soil`). También lo que añade a los cofres (`placas.py` no lee su configuración).
   También (c) y (d): comidas con hambre, saturación, recipiente y efectos propios (`objetos.py`, `efectos.py`), tartas a mordiscos o con
   cuchillo y platos por raciones con comparador (`traduce.py`). Falta de ahí: efecto especial de cacao, leche, zumo y polo de melón
   (`*ConsumeEffect` propios), textos de ayuda con los efectos, combustible de `FuelBlockItem`, barra de hambre dorada.
   También (e): cuchillos con su daño y resistencia, paja, jamón y botín de cofres (`objetos.py`, `placas.py`), y la tabla de cortar con 117 de sus
   118 recetas (`tablas.py` + `tabla.rs`). Falta: cuchillo sobre calabaza (`UseOnContext.getClickedFace` en `traduce.py`) y sobre las tartas de
   Minecraft, cuero y porciones (`modifyDrops`), daño extra de `backstabbing` (el informe no lo dice), recetas de tabla que aporten otros mods.
   También (f): olla con su ventana y 28 de 28 recetas (`ollas.py` + `olla.rs`), fogón y sartén (`fogones.py` + `fogon.rs`, `sarten.rs`).
   Falta de (f): recetas `dough` (masa con cubo de agua; con huevo sí) y `food_serving` (servir en la mesa), libro de recetas de la olla, su
   vapor, su barra y el dibujo del objeto lleno, y el giro y la barra de la sartén. Cocinando en la mano, lo hecho cae a los pies.
   También (g): armarios (`reconocer.py`, `guarda.rs`), cestas (`cesta.py`), tatamis, cuerdas, redes, pacas, alfombra y valla de cuerda
   (`suelo.py`), combustibles (`objetos.py`), compost, tierra fértil y su tierra de labor (`tierras.py`).
   Falta de (g): título «Cabinet» de la ventana (sale el nombre del bloque), tocar la campana con la cuerda, correa en la valla,
   red agachado sin daño y partículas propias.
   Siguiente: criaturas propias, con el ejemplo de Twilight Forest (abajo). Un primer mod bueno: Fish of Thieves.
   Orden propuesto: (a) que abra: botín con tipos propios (`can_item_perform_ability`, `copy_skillet`), que cierra el juego;
   (b) cultivos que crecen (col, tomate, cebolla, arroz) y plantas silvestres en el mundo; (c) comidas y sus dos efectos;
   (d) tartas y platos por raciones; (e) tabla de cortar y cuchillos; (f) olla, sartén y fogón; (g) armarios, cestas y tatamis;
   (h) mods que dependen de otro mod (Rustic Delight se para: busca objetos y modelos de Farmer's Delight).

Ejemplo para aprender: el usuario dio el código de su port personal de Twilight Forest 4.17.2 (`twilightforest-codigo-4.17.2.tgz`, 31-12-2026).
No está en el repositorio ni debe subirse; en el laboratorio, `lab/ejemplos/twilight` (si falta, pedírselo). Es solo para consultar:
- `twilightforest-starling/src/mobs`: criaturas (el juego las construye copiando otra de Minecraft con `sunrise/entity_type`, y aquí se les pone su
  mente, ataques y jefes); `client/mobs`, `models`: sus dibujos y animaciones; `worldgen`: dimensión, biomas y estructuras; `items`, `blocks`.
- `bin/convert.py`, `mobs.py`, `worldgen.py`, `anim.py`: cómo se pasó cada cosa de Java; `oracle26`: mide el mod original para comparar.
- Para el conversor sirve sobre todo para **criaturas propias**, que hoy no sabe hacer (después de Farmer's Delight).

Peces (Fish of Thieves), 31-12-2026: el usuario los ha visto funcionar en su teléfono (varias especies, colores y huevos). Es el primer mod con
criaturas del conversor (`criaturas.py` + `criatura.rs`, `modelos.py` + `modelo.rs`). Faltaban las pestañas de creativo en todos los mods: ya están (`pestanas.py`).
Falta de los peces: bancos, ataques, cebo y cría; variantes `amber`, `shores` y parte de `sandy`; placas, frutas, árboles, efecto y cofres.
GeckoLib (`gecko.py`) y mods de 1.20 (`antiguo.py`, `datos_antiguos.py`, `anfibio.rs`): More Crustacean abre, 12/12 criaturas dibujadas, con vida, caja y botín.
Falta ahí: la plantilla `wolf` deja cosas de lobo (caza ovejas: visto; mirar sonidos, hueso y vida al recargar), 2 bloques animados, pociones,
efectos, trampa, tratos, botín por código. Siguiente: comportamiento propio de las criaturas, leído de sus `Goal`.

Segundo ejemplo, dado por el usuario: su port de More Crustacean 1.2.1 (White_Heket) con el `.jar` original de Fabric 1.20. Tampoco se sube
(el mod es CC-BY-NC-SA: solo consultar); en el laboratorio, `lab/ejemplos/crustaceos` (si falta, pedírselo). Enseña:
- `port/mod-port/tools/gen_content.py`: pasa modelos `.geo.json` de GeckoLib a Rust; `src/crabs.rs`, `behaviour.rs`: tabla de criaturas, objetivos,
  excavar, mudar, bailar; `GUIA-NUEVO-MOD.md`: trampas que solo se ven en el juego.
- Starling trae su GeckoLib (`starling/extras/libraries/geckolib`): mirar si un mod convertido puede usarla antes de escribir otra.
- El original no se convierte tal cual: es de Minecraft 1.20, con nombres intermedios (`class_1234`) y formatos antiguos.
Trampas ya vistas allí: una criatura copiada de otra puede perder su vida máxima al recargar (volver a ponerla en `entity_join_level`); no
devolver vida a la que se cargó muriéndose; las claves de botín antiguas no dan error, simplemente no hacen nada.

Límites conocidos: el cubo lleno no sale en creativo ni cuenta para logros; el arco no hace zoom.
