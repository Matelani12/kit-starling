# Investigación: qué copiar (como idea) de Forge, NeoForge y Fabric

28-12-2026. Solo lectura de código y documentos oficiales; no se ejecutó nada ni se copió código.
Marcas: [V] = visto en el código o la documentación. [I] = deducción mía.

Repos (commit): NeoForge 025fa8f (NF), Documentation 903e47d (NFdoc), FancyModLoader 2d4fafb (FML),
Bus b0584b4, MinecraftForge f60e88e (MF), fabric 005c671 (FAPI), fabric-loader cb9523b (FL),
fabric-docs 211e8fd, JEI 80ccd3e, EMI bb8caa4, Curios d62b98d, Trinkets b6e6044,
TinkersConstruct 0a25257 (rama 1.20.1), Mantle 084b417.

## 1. Mensajes entre mods

- [V] NeoForge, orden: construir mods, registros y configuración, preparación común, preparación por
  lado, registros tardíos, **enviar mensajes**, **leer mensajes**, carga completa, cierre de la red.
  Cada fase espera a que terminen todos los mods. (NF `internal/CommonModLoader.java`; MF `ModStateProvider.java` igual)
- [V] `sendTo(mod, clave, proveedor)`: si el receptor no está, devuelve `false` y no guarda nada.
  El contenido es un proveedor (se evalúa al leer). Leer un mensaje lo saca de la cola. Una clave que
  nadie filtra se queda ahí sin aviso. No hay control de tipo. El remitente "no es fiable".
  (FML `fml/InterModComms.java`)
- [V] Fabric ObjectShare: clave obligatoria `mod:nombre` (si no, error); clave ausente da `null`; el
  lector comprueba el tipo; `whenAvailable` se llama al momento o cuando llegue el valor, una sola vez;
  `putIfAbsent` es atómico; hay `remove`. El orden entre mods no está definido. (FL `api/ObjectShare.java`, `impl/ObjectShareImpl.java`)
- [V] Fabric entrypoints: se llaman todos aunque uno falle; los errores se juntan y se lanzan al final,
  nombrando al mod culpable. Orden de arranque: `main`, luego `client` o `server`.
  (FL `impl/FabricLoaderImpl.java`, `minecraft/.../Hooks.java`)

## 2. Publicar una mecánica nueva

- [V] NeoForge `BlockCapability.create(nombre, tipo, contexto)`: crea o devuelve la que ya exista. Mismo
  nombre con otro tipo: excepción. Se puede listar todas (`getAll`). (NF `capabilities/CapabilityRegistry.java`)
- [V] Fabric `BlockApiLookup`: igual, con error que dice los dos tipos. Admite proveedores de reserva
  para bloques ajenos. (FAPI `ApiLookupMapImpl.java`, `BlockApiLookup.java`)
- [V] Varios proveedores para un bloque: gana el primero que no devuelva nulo. (NF `BlockCapability.java`)
- [V] NeoForge marca si una capacidad se puede reenviar a ciegas ("proxyable"); por defecto no. (mismo archivo)
- [V] Data maps: datos de datapack unidos a objetos; si dos mods dan valor al mismo objeto hay una regla
  de mezcla (por defecto gana el de más prioridad). (NFdoc `resources/server/datamaps/index.md`)
- [I] Sin dependencia dura, en Java el consumidor aún necesita la clase de la interfaz (copiada o aislada
  tras `isLoaded`). Nuestro caso es peor: no hay ni clase compartida.

## 3. Datos tardíos o que cambian

- [V] Caché + invalidación: el proveedor **debe** avisar (`invalidateCapabilities(pos)`) si algo aparece,
  cambia o desaparece. El oyente no debe consultar dentro del propio aviso, sino en su tick. Tras cada
  aviso hay que volver a consultar para recibir más. (NF `BlockCapabilityCache.java`, NFdoc `inventories/capabilities.md`)
- [V] Forge antiguo: el valor es un `LazyOptional` con aviso al invalidarse. (MF `LazyOptional.java`)
- [V] Recarga: evento al entrar un jugador o al hacer `/reload`, y evento de etiquetas distinto para
  servidor y cliente. (NF `OnDatapackSyncEvent.java`, `TagsUpdatedEvent.java`)
- [V] Mantle guarda en caché el objeto preferido de cada etiqueta y la borra al actualizarse las etiquetas. (`TagPreference.java`)
- [V] Red: cada canal tiene versión y puede ser opcional; si falta uno obligatorio o la versión difiere,
  se corta la conexión con el motivo. (NF `network/negotiation/NetworkComponentNegotiator.java`)
- [V] Datos guardados de un tipo desconocido (mod quitado): se registra el error, se salta y se sigue.
  Fallo al leer uno: igual. (NF `attachment/AttachmentHolder.java`)
- [V] Sincronizar solo a quien entiende el canal (`hasChannel`). (NF `AttachmentSync.java`)

## 4. Orden, cancelación, errores y bucles

- [V] NeoForge: 5 prioridades; cancelado no llega a los siguientes salvo que lo pidan. (Bus `api/`)
- [V] Si un oyente lanza una excepción, el bus la anota y la **relanza**: los demás no corren. (Bus `EventBus.java`)
- [V] En el arranque, el fallo de un mod detiene las fases de los que dependen de él y se informa. (FML `ModLoader.java`, `DeferredWorkQueue.java`)
- [V] Fabric: fases con nombre y orden "antes/después"; el despacho genérico no captura errores. (FAPI `ArrayBackedEvent.java`)
- [V] JEI: cada plugin va en su propio `try`; el error se anota con su identificador y sigue. Si falla el
  plugin base, sí se detiene. EMI hace lo mismo y carga el suyo primero. (JEI `PluginCaller.java`, EMI `EmiReloadManager.java`)
- [V] En el bus no vi guardia contra recursión. [I] Los bucles A avisa B avisa A son cosa de cada mod.

## 5. Versiones y compatibilidad

- [V] NeoForge: dependencia `required`, `optional` (valida versión si está), `incompatible`,
  `discouraged`; con rango de versiones, orden y motivo legible. (NFdoc `gettingstarted/modfiles.md`)
- [V] Fabric: `depends`, `recommends`, `suggests`, `breaks`, `conflicts`; campo libre `custom`. (fabric-docs `loader/fabric-mod-json.md`)
- [V] API separada de la implementación: JEI publica `mezz.jei.api` aparte. Mods duplicados: error claro (FML `UniqueModListBuilder.java`).
- [V] Condiciones de datos (`mod_loaded`, etiqueta vacía, no, o) para cargar algo solo si hay con qué. (NF `common/conditions/`)

## 6. Ejemplos reales

- [V] JEI: los otros mods traen un "plugin" que JEI descubre (anotación en NeoForge, entrypoint
  `jei_mod_plugin` en Fabric). Un plugin roto se descarta, incluso si le falta una clase. (`*PluginFinder.java`, `PluginHelper.java`)
- [V] EMI: igual, y además lleva un puente propio para leer plugins de JEI (`jemi/JemiPlugin.java`).
- [V] Curios: las ranuras se declaran en datos, sin código. Si dos mods declaran `ring`, es una sola;
  tamaño: gana el mayor salvo `replace`; también `add`/`remove`. (`common/slot/SlotType.java`,
  `common/data/CuriosSlotResources.java`). Trinkets usa la misma regla (`data/SlotLoader.java`).
- [V] Tinkers': materiales en datos; los "de integración" solo existen si la etiqueta del metal tiene
  algo, y si no, pueden **redirigir** a otro material para no perder herramientas guardadas
  (`AbstractMaterialDataProvider.compat`, `MaterialDataProvider.java`, `MaterialManager.java`).
  Dependencias opcionales en `mods.toml` y `isLoaded` para JEI, Twilight Forest, Ceramics y otros.
- [V] Metales duplicados: etiqueta común y preferencia por orden de mods en la configuración, con
  desempate por nombre. (Mantle `TagPreference.java`)
- [I] Fallos típicos que esto evita: material repetido, leer antes de que el otro registre, y caída por
  usar una clase de un mod ausente. No investigué informes de errores reales.

## 7. Lo que no se puede llevar sin tipos compartidos

| Se pierde | Equivalente solo con `std` y tipos de la API [I] |
|---|---|
| Interfaz propia (`IEnergia`) | Mapa nombre -> `Arc<dyn Fn>`, con la firma fija escrita en la documentación |
| Comprobación de tipo al registrar | Guardar un texto de firma (`"temp.leer/1: (pos)->f64"`) y compararlo |
| Clases de evento | Nombre del aviso + mapa de campos; cancelar = el oyente devuelve un valor |
| Rangos de versión | Entero mayor y menor en el anuncio; el lector pide un mínimo |
| Mixins, cambiar código ajeno | No hay equivalente desde el puente |

Cuidado [I]: una `struct` o `enum` propio, aunque el texto sea idéntico, es otro tipo en cada mod; el
`downcast` de `Any` solo sirve con tipos de `std` o de la API, y depende de que se compile con la misma versión.

## Ideas

| Idea | De dónde | Decisión | Por qué |
|---|---|---|---|
| Fases: anunciar, luego leer; nada se lee al arrancar | IMC | Adaptar | Evita depender del orden de carga |
| "Avísame cuando aparezca" | ObjectShare | Adaptar | Sirve para quien llega tarde; llamarlo en un tick, no dentro del `put` |
| Claves `mod:nombre`, nadie pisa las de otro | ObjectShare | Adoptar | Evita choques |
| Firma junto a cada función | Capability / Lookup | Adaptar | Sustituye al control de tipo |
| Número de generación e invalidación | Cachés de capability | Adaptar | Una función guardada puede quedar muerta |
| Aislar cada llamada y anotar el culpable | JEI, EMI, entrypoints | Adoptar | Un mod roto no tumba a los demás |
| Cortar recursión (profundidad máxima) | Hueco visto en el bus | Adoptar | Nadie lo hace por nosotros |
| Prioridad y "cancelado" en avisos | Bus | Adaptar | Basta con orden fijo y una respuesta |
| Mezcla definida de datos repetidos | Data maps, Curios | Adoptar | Resultado igual sin importar el orden |
| Preferencia y desempate para duplicados | Mantle | Adoptar | Un solo metal por nombre |
| Alias o redirección de identificadores | Tinkers' | Adoptar | No perder objetos al quitar un mod |
| Condiciones "solo si" | Condiciones, Tinkers' | Adaptar | Datos sin sentido no se activan |
| Lista de capacidades publicadas | `getAll` | Adoptar | Permite adaptadores y diagnóstico |
| Marca "se puede reenviar" | proxyable | Descartar por ahora | Aún no hay quien reenvíe |
| Capacidades con clases genéricas, mixins | NF, Fabric | Descartar | Imposible sin tipos compartidos |
| Protocolo de red propio | Negociación NF | Descartar por ahora | [I] Primero ver qué sincroniza Starling |

## Sin verificar (hay que probarlo en Starling)

- Si un registro compartido admite escribir o borrar después del arranque, y desde qué hilo.
- Qué momentos da Starling (todos cargados, entrar al mundo, recarga) y si el orden es fijo.
- Si `std::panic::catch_unwind` atrapa fallos en el teléfono (depende de cómo se compile).
- Si un `Arc<dyn Fn>` creado por un mod sigue siendo válido tras recargar o quitar ese mod.
- Si servidor y cliente ven el mismo registro o hace falta sincronizar.
