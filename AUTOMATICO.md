# Cómo conectar mods sin que cada uno cambie (caso JEI)

Marcas: **[V]** leído en el código o la documentación. **[I]** deducido, sin probar.
Nada de esto se ha ejecutado ni probado en el juego. Fecha: 2026-12-29.

## Respuesta corta

¿Puede el puente registrar **un** complemento en JEI que muestre recetas de cualquier mod
conectado, sin tocar JEI? **En parte sí.**

- Sí con "JEI para Starling" (su API está copiada en Tinkers'): busca el registro
  `<id>:jei_plugin_v1` de cada mod cargado. El puente puede declarar `puente:jei_plugin_v1`. [V]
- No con el JEI que trae Starling: solo admite complementos por un evento que exige
  compilar los dos mods juntos. [V] `starling/extras/mods/jei/src/lib.rs`, e8f7d15.
- Que funcione en el teléfono está **sin probar**. No encontré el código de ese JEI;
  lo anterior sale de la copia `tinkers/tconstruct/src/jei_api/bridge.rs`.

Ojo: hay al menos tres JEI distintos y cada uno se conecta de otra forma.

| JEI | Cómo recibe complementos |
|---|---|
| Integrado en Starling | Evento `jei:register_plugins`, con dependencia [V] |
| "JEI para Starling" (el de Tinkers') | Registro `<id>:jei_plugin_v1`, sin dependencia [V] |
| `Joeypc6/JEI-Sunrise` 0.5.8 (fa776ec) | Archivos `assets/<ns>/jei/categories/*.json` o dependencia [V] |

## Cómo lo hace Java

**JEI** (`mezz/JustEnoughItems`, 80ccd3e)
- Descubre complementos solo: en NeoForge busca la anotación `@JeiPlugin` en todos los
  mods; en Fabric, el punto de entrada `jei_mod_plugin`. [V] `ForgePluginFinder`, `FabricPluginFinder`.
- Sin complementos: lista de objetos, recetas de tipos vanilla y una categoría por
  etiquetas (configurable). [V] `VanillaPlugin`, `JeiInternalPlugin`, `TagInfoRecipeMaker`.
- **Un tipo de receta desconocido no sale**: cada lista se añade a mano en un complemento. [V]
  El complemento lo escribe el autor del mod o un tercero. [I]

**EMI** (`emilyploszaj/emi`, bb8caa4): su puente `JemiPlugin` lee las categorías que JEI
ya tiene y las repinta. Salta las de mods con complemento EMI propio y las repetidas. [V]
No inventa categorías nuevas. **REI**: no comprobé cómo carga complementos de JEI.

**Mods que se adaptan a mods que no conocen**

| Mod (commit) | Señal | Cómo evita errores | Fallos / límites |
|---|---|---|---|
| Moonlight (fd0b527), base de Every Compat | Nombre `*_planks` **y** que exista el tronco | No losas, máximo 2 propiedades, lista de mods ignorados (chipped, securitycraft, compressedblocks...) [V] | Lista de casos raros a mano; un comentario suyo dice que ya es inmanejable [V] |
| Almost Unified (ce09fde) | Etiquetas `c:ingots/{material}` y similares | Prioridad de mods; listas de objetos, etiquetas y recetas ignoradas, con patrones [V] | Solo une lo que está etiquetado [I] |
| ProjectE (f432b0c) | Recetas: el valor sale de los ingredientes | Toma el valor mínimo y registra abusos [V] | El mapeador genérico solo entiende tipos derivados de vanilla; las recetas no entendidas se cuentan y se saltan [V] |
| Jade (c423657) | Inventario, fluido o energía de **cualquier** bloque | Registra para `Block` en general; el mod puede sustituirlo [V] | Solo muestra lo que el mod expone [I] |
| Pipez (afa9ab9) | Capacidad del bloque vecino (objetos, fluidos, energía) | Si la capacidad no es nula, conecta [V] | Sin capacidad no hay conexión [V] |

Every Compat: no leí su código propio. KubeJS y aspectos tipo Thaumcraft: no revisados.

## Señales, de más a menos fiable

| Señal | Fiabilidad | Ejemplo | Riesgo |
|---|---|---|---|
| 1. El mod lo declara | Muy alta | Anuncio del puente | Dato mal escrito; el mod debe participar |
| 2. Capacidad del bloque | Alta | Una tubería llena una máquina nueva | Hace falta un bloque colocado; dice "guarda", no "para qué" |
| 3. Etiqueta común `c:` | Alta | `c:ingots/tin` | Mods sin etiquetar o etiquetando de más |
| 4. Receta vanilla | Alta | 9 pepitas = 1 lingote | Recetas de ida y vuelta que regalan material |
| 5. Receta de tipo desconocido (JSON) | Media | `ingredients` y `result` | Campos con otro sentido: energía, probabilidad, catalizador |
| 6. Nombre + comprobación | Baja | `x_planks` y existe `x_log` | Variantes decorativas |
| 7. Solo el nombre | Muy baja | `lead` | `minecraft:lead` es la rienda, no plomo |

Regla: el nombre **propone**, otra señal **confirma**. Nunca fundir ni crear nada solo por nombre.

## Qué ve el puente en Starling de un mod que no publica nada

- Ids de todos los objetos y bloques (`item_keys`, `block_keys`), en ambos lados. [V doc]
- Etiquetas y mapas de datos (`tags()`, `data_map_value`), en ambos lados. [V doc]
- `recipes_of_type(tipo)`: tipos vanilla y de mods, con su JSON. Hay que saber el nombre;
  las recetas que la API no sabe representar **no aparecen**. [V doc]
- Los archivos crudos: `list_resources(ServerData, "recipe", ".json")` y `open_resource`.
  Así se descubren tipos nuevos sin saber sus nombres. [V firma; en cliente, I]
- Capacidades: se consultan en una posición concreta, sobre todo en el servidor. [V doc]
- **No ve** recetas escritas dentro del código Rust de un mod, ni mecánicas internas. [I]

## Tiempos y lados (cliente / servidor)

- JEI corre en el cliente. La "puerta" del puente pide `ServerHost`: JEI **no puede llamarla**. [V]
- Los registros propios sí se leen desde el cliente; sus entradas se crean al arrancar. [V]
- El cliente ve recetas de vanilla y de mods; **ni siquiera en un jugador ve las de datapacks
  del mundo**, salvo que un mod las pida en `datapack_sync`. [V `host/recipes.rs`]
- En multijugador, los datos calculados en el servidor hay que enviarlos por red, y el
  servidor necesita el puente. [I]
- En un jugador, cliente y servidor podrían compartir una variable del puente. [I]
- El JEI integrado reconstruye al entrar, al llegar recetas y al recargar recursos. [V]
  Que "JEI para Starling" haga lo mismo es [I]; no hay forma vista de pedirle reconstruir.
- Su API no tiene `host` al registrar categorías. El puente debe escribir su propia
  función de oferta, que sí recibe `host`, y crear ahí categorías y recetas. [V tipos; I que baste]
- Su documentación dice que un tipo sin categoría recibe **una automática**. [V comentario en
  `jei_api/mod.rs`] No sé con qué tipos ni qué tan bien: **probarlo antes de programar**.
- Ese puente no lleva `handled_recipe_types`, y una receta añadida a la categoría de otro
  mod llega pero no se puede leer. [V `bridge.rs`]

## Cambios propuestos al puente (en este orden)

0. **Prueba previa** (muy barata): confirmar qué JEI usa el teléfono, y si un mod de prueba
   con un tipo de receta nuevo ya aparece solo. Si aparece bien, el cambio 3 se reduce.
1. **Canal legible por el cliente** (barato): registro `<id>:recetas_v1` con JSON fijo
   `{estacion, entradas, salidas}`. Se añade al contrato sin romper la puerta actual.
2. **Complemento único `puente:jei_plugin_v1`** (medio): módulo aparte, fuera del núcleo,
   que dibuja una categoría genérica por estación. JEI no cambia y el puente tampoco
   cambia cuando llega un mod nuevo.
3. **Descubrimiento automático** (medio-alto): leer `data/*/recipe`, separar tipos no vanilla
   y mostrar solo los que den entradas y salidas con ids o etiquetas que existan. Marcarlos
   "detectada". No usarlos para crear ni fundir nada.
4. **Excepciones con patrones** (barato): apagar por mod, objeto, etiqueta o tipo de receta,
   y una prioridad de mods. Orden de señales como en la tabla.
5. **Informe `/puente`** (barato): por cada conexión, qué señal la creó. Sirve para ver
   falsos positivos en el teléfono.
6. **Multijugador** (alto, después): enviar datos del servidor al cliente.

## No comprobado

- Código y licencia actual de "JEI para Starling"; su categoría automática; sus tiempos.
- Si `list_resources(ServerData)` devuelve algo en el cliente real.
- REI con complementos de JEI, Every Compat, KubeJS, Thaumcraft.
- Nada se compiló ni se ejecutó.

## Añadir recetas y etiquetas calculadas al cargar (fase 2J, paso C)

**Sí se puede**, y sirve a mods que no conocen el puente: lo que se añade son recetas y
etiquetas normales del juego. Experimento: `pruebas/mods_jei/exp_generador` (no va en el puente).

| Qué | Cómo se sabe |
|---|---|
| `Hooks::data_pack_files(&self, host, event)`: se empujan `(ruta, bytes)` en `event.files`; rutas `recipe/mod:x`, `tags/mod:item/x`, `loot_table/…`, `advancement/…` (sin `.json`) | Comprobado: la receta (cortapiedras) sale en JEI y la etiqueta funciona con `/clear` |
| Momento: al abrir el mundo y en cada `/reload`, antes de montar recetas y etiquetas | Comprobado |
| Lado: servidor (también el de un solo jugador) | Comprobado en un jugador; servidor dedicado, deducido |
| Para leer lo de otros: `add_server_reload_listeners` con `ServerReloadListener::prepare` y `FileToIdConverter::json("recipe")`; guardar el resultado **en `prepare`** | Comprobado: el orden es `prepare` → `data_pack_files` → aplicar |
| La documentación del SDK dice que los «apply» van antes de `data_pack_files` | Comprobado que **no** es así: guardando al aplicar, la primera apertura salió vacía |
| `host.list_resources(ServerData, …)` dentro de `data_pack_files` ya ve los archivos al abrir | Visto (2046 archivos); en `/reload` se supone que aún ve los anteriores (no comprobado) |
| Lo añadido queda por debajo de los datapacks del mundo | Documentación, no comprobado |
| Teléfono (Android) | El experimento compila para Android y no le falta ningún símbolo; **no probado en un teléfono** |

Límites: solo ve archivos (no las recetas hechas en código de otro mod); escribir una
etiqueta que ya existe se suma a ella, así que hay que evitar regalar material; en
multijugador lo necesita el servidor. Desde la 0.5.0 el puente usa este mecanismo para sus recetas calculadas
(`recipe/puente:calculada/…`), visto en el juego con Create: triturar, alto horno, horno y
lavado. Las reglas están en `CONTRATO.md`.

## ¿Tanque, tubería o tolva de un mod con bloques de otro? (medido sin compilar nada, 29-12-2026)

Leído en el código de Starling 0.9.3 y de Tinkers' 1.1.2; **nada se ejecutó**.

| Afirmación | Estado |
|---|---|
| La API tiene capacidades de bloque por nombre y tipo: `ITEMS` (`sunrise:items`), `FLUIDS` (`sunrise:fluids`), `ENERGY` (`sunrise:energy`); un mod las ofrece con `Registrar::block_capability` y otro las pide en una posición | Verificado en el código |
| El nombre se liga al tipo de Rust (`TypeId`): otro tipo con el mismo nombre no responde | Verificado en el código |
| Dos mods compilados por separado ven el mismo tipo de las capacidades estándar, así que se entienden | Deducido: el tipo viene de `mod_api`, igual que la puerta del puente, que sí se vio funcionar entre mods. En Android cada mod se compila contra la misma base |
| Objetos: una tolva llega a cualquier bloque con ranuras (`block_container`) o que ofrezca `ITEMS`, sea del mod que sea | Verificado en la documentación de `ITEMS`; no probado entre dos mods |
| Fluidos: solo si el dueño del bloque ofrece `FLUIDS`. Tinkers' 1.1.2 **no ofrece ninguna capacidad** (usa `block_container` y su propio NBT), así que la tubería de otro mod no puede sacar ni meter fluido en sus tanques; sí objetos en los que tengan ranuras | Verificado en sus fuentes |

El puente no puede arreglarlo desde fuera: el fluido está en datos propios de cada mod. La
solución es que el mod dueño registre `FLUIDS` en sus bloques (no hace falta el puente).
Probarlo en el juego entre dos mods queda pendiente.
