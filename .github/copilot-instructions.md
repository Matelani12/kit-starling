# Instrucciones para Copilot

Este repositorio convierte mods de Minecraft Java (`.jar`, Fabric 26.3) en mods de Starling (`.smod`).
Responde y escribe los pull requests en español, corto y sencillo: quien los lee puede no saber programar.

## Qué leer antes de cambiar algo

- `CONVERTIDOR.md`: qué hace cada script y sus límites. Es lo primero.
- `CONTINUAR.md`: qué está hecho y qué falta.
- `herramientas/lab_conversor/LEEME.md`: las pruebas dentro del juego.

`herramientas/jar/convertir.sh` llama a los scripts `herramientas/jar/*.py` en orden. Lo que un mod hace en Java se traduce
a Rust con las piezas de `herramientas/jar/comportamientos/*.rs`.

## Reglas

1. **Los arreglos son para cualquier mod.** Nunca escribas en el código el nombre de un mod, bloque u objeto concreto para que
   salga bien: reconócelo por cómo está escrito su código o sus datos.
2. **No inventes.** Si algo no se puede convertir, déjalo fuera y haz que `informe.py` lo diga. Un tipo desconocido de receta,
   botín o encantamiento cierra el juego al abrir.
3. No subas archivos del juego, mods (`.jar`, `.smod`), texturas ajenas ni claves.
4. No publiques nada en la biblioteca de Starling.
5. Cambios pequeños: una sola cosa por pull request, sin reordenar ni dar formato a lo demás.
6. No toques `puente/`, `puente_prueba*/` ni `entrega/` salvo que la tarea lo pida.
7. Si cambias lo que hace un script, actualiza su parte en `CONVERTIDOR.md`.

## Cómo comprobar

Aquí **no** están el juego, Starling ni los mods de prueba: no se puede convertir un mod ni probarlo. No intentes descargarlos.
Lo que sí puedes comprobar:

    python3 -m compileall -q herramientas
    bash -n herramientas/jar/convertir.sh

Para funciones sueltas, pruébalas con datos pequeños escritos por ti, sin dejar esos archivos en el repositorio.

## Qué poner en el pull request

- Qué cambia y por qué, en dos o tres frases.
- Qué has comprobado de verdad, con la orden usada.
- Una lista **«Falta probar en el juego»** con lo que no has podido comprobar. Nunca digas que funciona en el juego.
