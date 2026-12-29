# Conectar tu mod con otros mediante el puente

Para autores de mods de Starling. Tu mod **no depende del puente**: si el jugador no lo tiene, todo
sigue igual. Los detalles exactos están en `CONTRATO.md`.

## 1. Sin escribir código (basta para la mayoría)

El puente mira tus objetos, etiquetas y recetas, y completa las etiquetas comunes que falten. Ayúdale:

- **Nombres normales:** `tin_ingot`, `tin_nugget`, `tin_block`, `raw_tin`, `tin_ore`, `tin_dust`, `tin_plate`.
- **Recetas en archivos** (`data/<mod>/recipe/*.json`), no en código: el puente y JEI las leen solos.
- **Lo mejor, tus propias etiquetas:** pon tu lingote en `c:ingots/tin`. Lo ya etiquetado se respeta.
- **En tus recetas pide etiquetas** (`#c:ingots/tin`), no el objeto de un mod concreto.

> Si una receta pide una etiqueta que ningún archivo declara, el juego **no arranca** (Starling 0.9.3).
> Decláralas siempre, aunque sea vacías: `data/c/tags/item/ingots/tin.json` con `{"values": []}`.

Con etiquetas vacías verás al arrancar «ingredient has no placement candidates». El puente las rellena
después, al abrir el mundo.

## 2. Líquidos

Para que tuberías y tanques de otros mods funcionen con tus bloques, ofrece la capacidad `FLUIDS` de
Starling. No hace falta el puente.

## 3. Ofrecer algo propio (temperatura, magia, un metal nuevo…)

Parte de `plantilla/`: es un mod completo y pequeño. Cambia `mi_mod` por tu id. Enseña a:

1. anunciarte (`anuncio`);
2. dar datos a otros mods (`datos`);
3. ofrecer una función (`servicio`);
4. leer datos de los demás cuando todos están listos (`aviso` de `puente:listo`).

Un metal con líquido propio se anuncia en `puente:material`: ver «Metal que nadie conocía» en
`CONTRATO.md`. Las recetas que solo existen en tu código: «Recetas que solo existen en el código».

## 4. Conectar tu mecánica con las de otros mods

1. Anuncia lo que tienes (maná, calor, sed…) con una forma común y un servicio que la lea y la sume.
2. Avisa de lo que pasa en tu mod (un hechizo, una explosión) con `puente:suceso`.
3. Si quieres, añade reglas en `data/<tu_mod>/puente/reglas/`. El jugador también puede escribir las suyas.

La `plantilla/` ya trae las tres cosas: una cantidad (`calma`), un suceso (`susto`) y una regla.

No hace falta conocer a los otros mods. Formatos en `CONTRATO.md`, «Formas comunes»; ejemplos en `pruebas/formas/`.

## 5. Reglas

- Pon siempre tu id delante: `mi_mod:temperatura`.
- Si cambias algo y lo viejo deja de servir, sube el primer número de la versión; si solo añades, el segundo.
- Pide datos solo después de `puente:listo`.
- Trata lo que llega de otro mod como dudoso: comprueba que está lo que esperas y no uses `unwrap`.
- No llames al puente con un cerrojo (`Mutex`) cogido.

## 6. Comprobarlo en el juego

| Orden | Qué dice |
|---|---|
| `/puente` | tu mod debe salir en «Sí»; si sale en «No», dice por qué |
| `/puente auto` | qué etiquetó y qué recetas calculó |
| `/puente porque tin` | el motivo de cada objeto |
| `/puente mecanicas` | las cantidades, sucesos y valores de cada mod |
| `/puente reglas` | cada regla: en marcha, esperando o mal, y por qué |

La lista entera queda en `sunrise-mods/puente-conexiones.txt`. Prueba tu mod también **sin** el puente.
