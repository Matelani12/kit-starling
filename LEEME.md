# Tinkers' Construct para Starling 0.9.3

Port a Rust nativo de Tinkers' Construct 3.12.1 (SlimeKnights, licencia MIT, Minecraft 1.20.1 Forge) para Starling 0.9.3 (Minecraft 26.3). Los datos, texturas, modelos y textos salen del original; la lógica está reescrita. No es un producto de SlimeKnights.

## Instalar en el teléfono
1. Abre o comparte `tconstruct.smod` **con la app Starling**. Así va a la carpeta `sunrise-native-mods`.
2. Si tienes una copia en `sunrise-mods` (la carpeta que abre «Open Folder»), bórrala: mientras esté ahí, el mod no aparece bien.
3. Options > Mods > **Compile**, espera y **reinicia** el juego.
4. Si no hay teclado: en las opciones del mod activa «Mostrar siempre las estadísticas» para ver los datos de herramientas sin mantener Shift.

## Primeros pasos (el orden de los tutoriales de 2025-2026)
1. Patrones y Part Builder: haz piezas de madera, pedernal, hueso…
2. Estación de tinkers: monta herramientas, repáralas y ponles mejoras.
3. Grout, ladrillos chamuscados y un melter; después la fundición completa y los moldes.
4. Yunque de tinkers para armas grandes; aleaciones; sangre ardiente y fundición de ladrillo abrasado en el Nether.
5. Mesa de modificadores para quitar, extraer y ordenar mejoras.

## Con JEI
Es opcional. Con «JEI para Starling» instalado salen las recetas del mod (piezas, estación, modificadores, fundición, moldes, aleaciones…) y el botón «+» coloca los ingredientes. Deja apagado el JEI que trae Starling.

## Con el mod Puente
Es opcional. Si otro mod anuncia por el puente un metal que Tinkers' no conoce, con su propio fluido (que debe tener forma en el mundo, `world`), la fundidora y la fundición lo funden (pepita 10, lingote 90, bloque 810 mB; bruto y mena como el estaño) y se moldea en pepita y lingote con los moldes de siempre, y en bloque en la cuenca. No salen en JEI ni hay herramientas de ese metal. Los anuncios que no cuadran se ignoran y quedan en el registro.

## Cuando dos mods traen el mismo metal
Si varios mods tienen estaño (u otro metal), al moldear sale siempre el objeto del mismo mod, se carguen en el orden que se carguen: primero el de Minecraft, después el de Tinkers' y, si no, el del mod cuyo nombre va antes en el alfabeto.

Para elegir otro hace falta el mod **Puente** 0.2.2 o posterior. Crea un archivo de texto llamado `puente-excepciones.json` dentro de la carpeta `sunrise-mods` del juego, con esto:

    {"preferencia": ["id_del_mod"]}

Puedes poner varios, del que más te gusta al que menos: `["mod_a", "mod_b"]`. Si el primero no tiene esa forma (por ejemplo, no tiene bloque), se usa el siguiente. Escribe `/reload` en el chat para que se aplique. Si borras el archivo y haces `/reload`, vuelve a lo de antes. Con un Puente más antiguo el archivo no cambia nada.

## Cambios
- **1.1.2**: convive en Linux con otros mods (sin `serde` con `derive`); conexión con el mod Puente para metales nuevos; el mismo metal de dos mods sale igual en cualquier orden y se puede elegir; arreglado que no se podía fabricar el melter ni el tanque con el cristal normal de Minecraft, y que el calentador no se abría para ponerle combustible.

## Teclas
- **I**: cosas de las grebas (Shift: bolsillos; Control: cinturón; sola: correa de escudo o mesa de trabajo portátil).
- **Z**: casco (Shift: bolsillos; sola: cambia de mapa o mira con el catalejo; agachado con cráneo de creeper: autodestrucción). En el inventario, clic derecho con el cursor vacío abre los bolsillos de una herramienta.

## Qué es distinto del original
- Con otros mods: los metales que ya conoce (estaño, plomo…) se funden y moldean por las etiquetas `c:`. Con el mod **Puente** instalado, también los metales nuevos que otro mod anuncie (ver abajo). 16 materiales que solo existían con otros mods no están.
- Limos: usan el limo de vanilla con otro aspecto; no llevan armadura; los terracubos no salen en el agua y el saqueo no aumenta su botín.
- Árboles sin raíces ni adornos especiales del original.
- Las mangas solo aceptan los objetos arrojadizos del mod. El carcaj se abre agachado + atacar.
- El mapa del casco dibuja el terreno y la flecha del jugador, sin marcadores de otros jugadores ni estandartes.
- La mesa de trabajo portátil se abre en su propia ventana, aparte de los bolsillos.
- Los monstruos no usan armas del mod. En el picado en área se ve el contorno, pero no las grietas de los demás bloques.
- Las casillas de fundición llegan como mucho a 250 y la estructura se vuelve a mirar una vez por segundo.
- Los efectos de «después del golpe» llegan al final del mismo tick.
- Las mesas, el yunque y los desagües se ven siempre igual, sin copiar la madera o el metal con que se hacen.
- La armadura de viajero, el kit de reparación, las botellas de slime y el tocino funcionan en la mesa de trabajo, pero no salen en el libro de recetas del juego; sí en los libros del mod.
- Las mesas unidas no muestran pestañas ni enseñan los objetos encima.

## Compilar
`python3 bin/conv.py TINKERS_CONSTRUCT ESTA_CARPETA DATOS_VANILLA` genera `data/` y `assets/` a partir de un clon del original y de los datos del juego (no incluidos). Después, `cargo sunrise-mod build` con el SDK de Starling 0.9.3, siempre sobre una copia.
