# Plan: mod puente ("mini Forge") para Starling

Fecha: 28-12-2026. Base: Starling 0.9.3. Estado: fase 0 en marcha.

## 1. Objetivo

Que los mods de Starling se conecten entre sí en el teléfono, solos cuando sea
posible, y también con mods de otras personas.

El puente es **general**: su núcleo no sabe nada de Tinkers' ni de Thaumcraft.
Esos dos son solo los primeros mods que se conectan. Un mod con mecánicas nuevas
debe poder conectarse sin cambiar el núcleo.

Primera meta: un metal de otro mod se puede fundir en Tinkers' y volver a
moldear, sin comandos y sin ganar material gratis.

## 2. Lo que ya se sabe

| Tema | Resultado | De dónde sale |
|---|---|---|
| Un mod que usa el código de otro, en el teléfono | No funciona: cada mod se compila solo | Notas del 23-12; el servidor cambió el 26-12, se confirma en la fase 0 |
| Compartir datos sin ese enlace | Sí: un mod publica un registro propio y otro lo lee | Notas del 23-12: probado en Linux y compila para Android, no visto en un teléfono |
| Leer etiquetas, recetas y objetos de otros mods | La API lo ofrece | Documentación y conector de Starling |
| Energía, fluidos e inventarios comunes | Starling ya los trae | Documentación de Starling |
| Conector Starling | Sirve para consultar la API. Está hecho para portar mods de Modrinth y enviarlos a la biblioteca pública, así que el puente no se hace con él | Descripción del conector |

## 3. Diseño

El puente usa **registros compartidos**, no dependencias entre mods:

- `anuncio`: cada mod dice "existo, esta es mi versión y esto ofrezco".
- `datos`: información de cualquier tipo, con un nombre como `mimod:temperatura`.
- `servicios`: funciones que un mod ofrece a otro, buscadas por nombre.
- `avisos`: "ha pasado esto", para que otros mods reaccionen.

Los metales (`puente:material`) y los aspectos (`puente:aspecto`) son dos tipos
de `datos` más, no partes especiales. Un tipo desconocido se ignora sin fallar.
Energía, fluidos e inventarios usan lo que Starling ya trae.

### Protecciones (de Forge, NeoForge y Fabric; ver INVESTIGACION.md)

1. **Dos momentos:** primero todos publican, después se lee. El orden de carga
   no debe importar, y un mod puede pedir "avísame cuando aparezca esto".
2. **Firma en cada función:** nombre, versión y tipos. Si no coincide, no se
   llama, y se dice qué dos mods no se entienden.
3. **Fallos aislados:** si un mod devuelve un error, se anota quién fue y se sigue.
4. **Límite de bucles:** si A avisa a B y B a A, se corta a cierta profundidad.
5. **Número de cambio:** sube cuando cambian los datos, para no usar copias viejas.
6. **Duplicados sin depender del orden:** nadie pisa lo de otro mod; decide una
   lista de preferencia y, en empate, el nombre.
7. **Nombres antiguos:** alias para lo que se renombra y reglas "solo si existe".
8. **Versión mayor y menor:** la mayor rompe, la menor solo añade.

Por comprobar en Starling antes de la fase 1: si se puede publicar tras el
arranque (si no, cada mod publicará al arrancar una única "puerta" que consulta
datos vivos), si un fallo grave de un mod se puede contener en el teléfono, si
las funciones siguen valiendo tras una recarga, y qué ven cliente y servidor.

### Cómo se conecta un mod con mecánicas distintas

| Caso | Conexión |
|---|---|
| Usa objetos, recetas, etiquetas, energía o fluidos normales | Automática, en esa parte |
| Su autor usa el puente | Completa: publica sus datos, servicios y avisos |
| No usa el puente, pero su mecánica se ve desde la API | Adaptador: un módulo aparte hecho para ese mod |
| Su mecánica es interna y no se ve desde fuera | No es posible sin cambiar ese mod |

Que dos mods se comuniquen no decide qué debe pasar entre ellos (por ejemplo,
qué hace el calor con la magia). Esa regla la escribe un mod o un adaptador.

Reglas:

1. Solo tipos de Rust estándar y de la API, para que sean iguales en todos los mods.
2. La versión va en el nombre del registro (`..._v1`), para no romper mods viejos.
3. Cada mod debe seguir funcionando si el puente no está instalado.
4. Un archivo de excepciones permite desactivar o corregir cualquier conexión.
5. Si algo falla, se salta esa conexión y se escribe en el registro del juego.

**Límite conocido:** los fluidos se declaran al arrancar, antes de ver la lista
completa de objetos de otros mods. Por eso empezamos con una lista de metales
conocidos (cobre, estaño, plata, plomo, níquel...). Un metal totalmente nuevo
necesitará un anuncio del otro mod o una entrada en la lista.

## 3b. El mod de prueba (idea del usuario)

Un mod propio, `puente_prueba`, que hace de "mod de otra persona" y examina el
puente. Al entrar en un mundo escribe en el chat una línea por prueba, con OK o
FALLO, para verlo en el teléfono sin mirar registros. `/puente_prueba` lo repite.

| Caso | Qué debe pasar |
|---|---|
| Dato enviado del puente al mod de prueba | Llega igual |
| Dato enviado del mod de prueba al puente | Llega igual |
| Función del puente llamada desde el mod de prueba | Devuelve lo correcto |
| Metal conocido con etiqueta común (estaño) | Se detecta solo |
| Metal inventado y anunciado | Se detecta por el anuncio |
| Metal inventado sin etiqueta ni anuncio | No se detecta y no rompe nada |
| Anuncio con datos malos o de otra versión | Se rechaza con aviso, sin cerrar el juego |
| Mecánica inventada (temperatura) que el núcleo no conoce | Otro mod la lee, la usa y recibe sus avisos |
| Función con otra firma | No se llama y se nombra a los dos mods |
| Un mod devuelve un error | Se anota y los demás siguen |
| Dos mods que se avisan sin fin | Se corta sin colgar el juego |
| Dos mods ofrecen el mismo metal | Mismo resultado en cualquier orden de carga |
| Puente no instalado | El mod de prueba arranca y lo dice |

Se amplía en cada fase (fundir, aspectos, ciclos) y después sirve de ejemplo
para otros autores. No prueba por sí solo que Tinkers' o Thaumcraft funcionen:
eso se comprueba con los mods de verdad.

## 4. Fases

### Fase 0. Preparación y dudas
- Montar Starling 0.9.3, el juego de prueba y la comprobación de Android.
- Confirmar en el servidor actual que un mod dependiente no compila.
- Hacer `puente` y `puente_prueba` mínimos: dato de ida, de vuelta y función.
- **Prueba en tu teléfono:** instalas los dos y me dices qué líneas salen en el chat.
- **Listo cuando:** las tres pruebas dan OK en el teléfono. Si falla, se para y se
  cambia el diseño antes de gastar más.

### Fase 1. Núcleo del puente
- Registros, versiones, lector de etiquetas `c:` y archivo de excepciones.
- Añadir a `puente_prueba` los metales y los demás casos de la tabla.
- Mecánica inventada de punta a punta, sin tocar el núcleo.
- Un informe que diga qué mods y conexiones ha encontrado.
- **Listo cuando:** detecta los metales del mod de prueba y arranca bien con y sin él,
  y la mecánica inventada funciona sin una sola línea propia en el núcleo.

### Fase 2. Tinkers' funde metales de otros mods
- Fundir pepita, lingote, bloque y mena, y moldear de vuelta.
- Comprobar que ningún ciclo de fundir y moldear da material de más.
- **Listo cuando:** se hace a mano en un mundo de supervivencia nuevo y Tinkers'
  sigue igual sin el puente.
- **Necesita:** código de Tinkers' (`tconstruct-...-codigo.tgz`).

**Hallazgo (29-12, leyendo el código de Tinkers' 1.1.1, sin probar en el juego):**
Tinkers' ya trae fluidos y recetas de fundir y moldear por etiqueta `c:` para
estaño, plomo, plata, níquel, zinc, osmio, uranio, aluminio, bronce y otros
(`src/gen/recipes.json`). Su `LEEME.md` dice que no hay integración con otros
mods, así que hay que comprobar cuál de las dos cosas es cierta. Orden de trabajo:

1. Probar Tinkers' 1.1.1 sin cambios con el estaño de `puente_prueba`.
2. Si funciona, el puente solo aporta lo que falta: qué objeto sale cuando dos
   mods tienen el mismo metal (hoy, `item_of` da el que representa a la etiqueta)
   y los metales anunciados que Tinkers' no conoce.
3. Un metal desconocido necesita un fluido: como se declaran al arrancar, se
   estudia un fluido común con el metal guardado como dato, o que lo traiga su mod.

### Fase 2J. JEI entiende mods nuevos sin cambiar (idea del usuario; ver AUTOMATICO.md)

El ideal del usuario: un mod como JEI se complementa con cualquier mod nuevo sin
que nadie lo modifique. El puente traduce.

- "JEI para Starling" busca en cada mod el registro `<id>:jei_plugin_v1`. El puente
  publica uno solo, con las recetas que cualquier mod le entregue.
- Con el JEI que trae Starling no se puede así: exige compilar los mods juntos.
- Las recetas se publican en un registro de datos que también lea el cliente, porque
  JEI vive en la pantalla y la puerta del puente solo existe en el servidor.
- Señales, de más a menos fiable: lo que el mod declara, capacidad del bloque,
  etiqueta `c:`, receta normal, receta JSON de tipo desconocido, nombre con
  comprobación. El nombre solo nunca basta: `minecraft:lead` es la rienda, no plomo.
- Lo deducido se marca como tal, y las excepciones pueden apagarlo.
- Orden: 1) recetas declaradas y complemento de JEI; 2) recetas JSON de tipos
  desconocidos; 3) nombre con comprobación; 4) multijugador.
- **Listo cuando:** un mod inventado, que JEI y el puente no conocen, muestra sus
  recetas en JEI sin cambiar ninguno de los dos.
- **Hallazgo (29-12, leyendo el código de "JEI para Starling" 26.3.4 que envió el usuario,
  sin probar):** ese JEI ya descubre solo los tipos de receta desconocidos y les crea una
  categoría (`src/generic.rs`). El puente NO debe repetirlo: solo lleva lo que JEI no puede
  ver, las recetas hechas en código (como los metales anunciados de Tinkers'). Primero
  se prueba en el juego qué enseña ya y qué deja fuera.
- JEI 26.3.4 también usa `serde` con `derive`: en Linux puede chocar con otros mods (ver ESTADO.md).

### Fase 2G. Conexión automática para cualquier mod (petición del usuario, 2026-12-29)
Va **antes** que Thaumcraft y Twilight Forest: esos son solo casos de uso, no el objetivo.
Todos los mods usan la misma API de Starling, así que el puente lee de ahí, sin nombres de mods
escritos en su código:
- objetos, bloques y fluidos registrados; etiquetas; recetas (también de tipos desconocidos);
- capacidades de los bloques (guarda objetos, fluidos o energía);
- con eso publica datos generales (materiales, familias, recetas, máquinas) que cualquier mod consulta.

Un mod que no conoce el puente **aporta** datos sin cambiar. Para **usar** los de otros, su código
debe preguntar algo: al puente, o a las etiquetas, recetas y capacidades normales de Starling.
Falta averiguar si el puente puede añadir él mismo recetas o etiquetas al cargar, para que lleguen
también a los mods que no lo conocen.

Averiguado en la fase 2J: **sí puede** añadir recetas y etiquetas al cargar
(`data_pack_files`), y llegan a mods que no lo conocen.

Diseño (puente 0.4.0):
1. **Etiquetas comunes que faltan.** Si un objeto se llama como un lingote, pepita, bloque, mineral
   crudo, mena, polvo, placa, vara, gema, tablón o tronco **y** una receta, una etiqueta antigua
   (`forge:`) u otra señal lo confirma, el puente lo suma a su etiqueta `c:` o de Minecraft. Así
   las recetas normales de otro mod lo aceptan. Nunca quita ni cambia etiquetas.
2. **Datos generales** por la puerta: familias de objetos, recetas y máquinas, con la señal usada.
3. **Nada de recetas de máquinas inventadas**: el puente no sabe qué sería justo y podría regalar
   material. Solo equivalencias.
4. Todo sale en `/puente` con su motivo y se puede apagar en las excepciones.

Terminado cuando: dos mods inventados, compilados por separado y que no conocen el puente, se
complementan sin cambiar el puente; y un mod ajeno real, sin modificar, aporta datos correctos.
Medir también los falsos emparejamientos con el juego base y todos los mods del laboratorio.

### Fase 3. Thaumcraft calcula aspectos solo
- Sumar los aspectos de los ingredientes de cada receta, con límite y excepciones.
- Evitar bucles (A hace B y B hace A) y respetar los aspectos puestos a mano.
- Calcularlo una vez al cargar, para no frenar el teléfono.
- **Listo cuando:** los objetos de Tinkers' y del mod de prueba tienen aspectos razonables.
- **Hecho en Linux** (Thaumcraft 0.110.1, sobre la 0.110.0); falta el teléfono. Ver `CONTINUAR.md`.

### Fase 4. Twilight Forest y demás
- Pasar al puente el enlace Thaumcraft-Twilight Forest que ya existe.
- Mantener tu regla: sin biomas, árboles ni menas de Thaumcraft en el bosque.
- Después, Mo' Creatures y los mods de otras personas, uno por uno.

### Fase 5. Reglas para otros autores
- Guía corta, plantilla y ejemplo para que otros mods se conecten.
- Publicar solo si tú lo pides, y tras revisar la licencia de cada mod.

## 5. Reparto para gastar menos tokens

| Trabajo | Quién |
|---|---|
| Diseño, decisiones y revisión final | Yo (modelo principal) |
| Escribir código y repetir pruebas | Un agente Sonnet, uno a la vez |
| Buscar en el código y resumir registros | Un agente Haiku, solo si hay mucho que leer |

- Cada agente recibe un encargo corto: archivos, límites, prueba y formato de respuesta.
- Graphify localiza funciones; se lee solo ese trozo.
- `ESTADO.md` guarda lo hecho y el siguiente paso, para no estudiar todo otra vez.
- No me fío solo del "todo pasa": reviso el código y miro las capturas del juego.

## 6. Pruebas de cada entrega

1. Compila en Linux.
2. Funciona en el juego: solo, con cada mod y con todos juntos.
3. Pasa la comprobación de Android y las reglas del servidor (32 MiB y 64 MB).
4. Se prueba en supervivencia, sin comandos.
5. Un mundo viejo sigue abriendo.
6. Tú lo pruebas en el teléfono. Hasta entonces no digo que funciona ahí.

## 7. Riesgos

| Riesgo | Qué haremos |
|---|---|
| El intercambio de datos falla en el teléfono | Se prueba primero, en la fase 0 |
| Material infinito | Prueba automática de ciclos y lista de excepciones |
| Otro mod no usa etiquetas comunes | Entrada a mano en la lista |
| Starling se actualiza | Fijar 0.9.3 y revisar antes de subir de versión |
| El contenedor se borra | Guardar en GitHub al final de cada fase |

## 8. Lo que falta de tu parte

1. Código de Tinkers' (para la fase 2) y de Thaumcraft (para la fase 3).
2. Decidir si guardo el trabajo en `kit-starling`, que es privado y está vacío.
3. Probar en el teléfono al final de cada fase.

Las fases 0 y 1 no necesitan tus archivos.
