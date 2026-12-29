# Mecánicas únicas de mods famosos de Java y qué necesita el puente

29-12-2026. Leído en buscador (resúmenes de wikis y páginas de los mods), sin mirar código. Los números cambian
según la versión. [G] = conocimiento general, sin fuente leída.

**Objetivo del usuario:** que mods con mecánicas distintas se conecten entre sí. No conectar «sus» mods uno a uno.

## Las mecánicas, por forma

| Forma | Ejemplos |
|---|---|
| **1. Algo que se guarda y se mueve** | Create: giro (RPM) y estrés; si se gasta más del que hay, la red se para. Mekanism: gases, infusiones, calor. PneumaticCraft: aire a presión y calor. Botania: maná en estanques. Ars Nouveau: Source en jarras. Blood Magic: esencia vital |
| **2. Un valor del jugador** | Iron's Spells y Ars Nouveau: maná propio. Tough As Nails y Legendary Survival Overhaul: temperatura y sed. Epic Fight: resistencia [G]. Pehkui: tamaño |
| **3. Un valor de cada objeto o bloque** | ProjectE: EMC, calculado por recetas. Thaumcraft: aspectos. Epic Fight: tipo de arma. Serene Seasons: en qué estación crece un cultivo (etiquetas). Valkyrien Skies: masa. Apotheosis: afijos y gemas |
| **4. Un estado del lugar** | Serene Seasons: estación. Mekanism: radiación. Thaumcraft: aura |
| **5. Algo que ocurre** | Lanzar un hechizo, capturar o evolucionar (Cobblemon), subir de nivel |
| **6. Una máquina que transforma** | Create, Mekanism, Tinkers': recetas propias |
| **7. Un sistema entero** | Red de Applied Energistics 2, combates de Cobblemon, física de Valkyrien Skies |

## Lo que enseña Java
Ni en Java se conectan solas: casi cada pareja tiene un mod de unión.
- Create ↔ energía: Create Crafts & Additions (con pérdida: 75 % al generar).
- Botania → energía: Mana Fluxfield (10 RF por maná) o Manaflux.
- AE2 ↔ PneumaticCraft: Applied Pneumatics. Curios ↔ Apotheosis: Apothic Curios.
- Epic Fight ↔ armas ajenas y Serene Seasons ↔ cultivos ajenos: archivos de datos.

Dos ideas que sí valen para muchos mods a la vez: **un idioma común** (energía, Curios) y **reglas en archivos de datos**.

## Qué hace el puente 0.5.0 con cada forma

| Forma | Hoy |
|---|---|
| 1 | Energía, líquidos y objetos: los conecta Starling si el mod usa lo normal. Maná, presión, giro…: nada |
| 2, 4 | Solo a mano: la puerta deja publicar cualquier dato, pero no hay forma común; cada mod debe conocer al otro |
| 3 | Automático para materiales y recetas. Otros valores: a mano |
| 5 | Avisos por la puerta, a mano |
| 6 | Automático (etiquetas y recetas calculadas), con un ingrediente |
| 7 | Solo por sus bordes: objetos, energía, recetas |

## Propuesta: puente 0.6.0, «formas comunes» (aprobada y construida; formato final en `CONTRATO.md`)
El núcleo sigue sin saber qué es maná o temperatura. Se añaden unas pocas formas y un motor de reglas:

- `puente:recurso`: nombre, unidad, cuánto hay en un bloque, meter y sacar (simular y hacer de verdad).
- `puente:valor_jugador`: nombre, mínimo, máximo, leer, sumar.
- `puente:valor_objeto`: nombre y tabla objeto → valor; el puente calcula los que faltan por recetas (como EMC y aspectos).
- `puente:estado_lugar`: nombre, leer en una posición, sumar si se deja.
- `puente:suceso`: nombre y datos de lo que ha pasado.
- `puente:regla`, en archivo de datos: «al lanzar un hechizo, sube 2 la temperatura»; «10 de energía por 1 de maná».
  La puede escribir un mod, un datapack o el jugador. Sin regla no se inventa ninguna conversión.

Con esto cada mod se conecta **una vez** al puente, no una vez por pareja: 10 mods son 10 conexiones, no 45.

Límites:
- Una mecánica interna que el mod no publica no se ve desde fuera: su autor (o un parche) añade unas líneas.
- Que dos mecánicas puedan hablar no dice qué debe pasar; eso lo dice la regla.
- Las conversiones de ida y vuelta pueden regalar recursos: el puente debe rechazar bucles que ganen.
- La forma 7 no se une entera; solo por sus bordes.

Prueba para darlo por terminado: tres mods inventados, compilados por separado y que no se conocen (magia con maná, clima con
temperatura y sed, y máquina a presión), unidos solo por reglas; quitar cualquiera no rompe nada.

## Fuentes
Create: https://create.fandom.com/wiki/Kinetic_Stress · https://www.curseforge.com/minecraft/mc-mods/createaddition
Mekanism: https://www.modrinth.com/mod/custom-machinery-mekanism
PneumaticCraft/AE2: https://www.curseforge.com/minecraft/mc-mods/applied-pneumatics
Botania: https://ftbwiki.org/Mana_Fluxfield · https://m.ftbwiki.org/Mana_Pool
Ars Nouveau: https://allthemods.github.io/alltheguides/atma/arsnouveau/source
Blood Magic: https://blog.curseforge.com/best-minecraft-magic-mods/
Iron's Spells: https://www.minecraft-guides.com/mod/irons-spells-and-spellbooks/wiki/spell-casting/
Temperatura y sed: https://modrinth.com/mod/legendary-survival-overhaul
Epic Fight: https://epicfight-docs.readthedocs.io/Guides/Weapons/page1/
ProjectE: https://modrinth.com/mod/autoemc · Serene Seasons: https://www.curseforge.com/minecraft/data-packs/seasonal-integration
Pehkui: https://modrinth.com/mod/pehkui · Cobblemon: https://modrinth.com/mod/cobblemon
Valkyrien Skies: https://blog.curseforge.com/valkyrien-skies-mod-faqs/
Apotheosis/Curios: https://www.curseforge.com/minecraft/mc-mods/apothic-curios/install
