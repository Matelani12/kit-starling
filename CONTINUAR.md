# Cómo continuar en otra sesión

Para el usuario: abre una sesión nueva con el repositorio `kit-starling` y escribe:

> Lee CONTINUAR.md y sigue con el mod puente.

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
  solo texto). Se copian a `~/.claude/skills/`.

## Falta del usuario

- Fase 2: código de Tinkers' (`tconstruct-...-codigo.tgz`).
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
- El código de Tinkers' 1.1.2 se guarda aquí, en `entrega/`, como `.tgz`.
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
