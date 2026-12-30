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

Hechos: minerales, Storage Delight, máquinas de gemas, armaduras y Beautify, macetas, arco radiante.
**En curso: SimpleOres.** Cómo funciona el conversor: `CONVERTIDOR.md`. Se lanza con `herramientas/jar/convertir.sh`.

Nuevo: `placas.py`, `tijeras.py` y `cubos.py` escriben `SALIDA/piezas/*.json` (`modulo`, `nombre`, `cuenta`, `partes`,
`ganchos`) y `codigo.py` añade el Rust de `comportamientos/<modulo>.rs` y junta los ganchos.

Pruebas del laboratorio y lista de mods: `herramientas/lab_conversor/LEEME.md`.

Visto en el juego: velocidad y ventana de los hornos, placas de presión, objetos en cofres, arcos (tensado, fuego,
flecha espectral, gasto) y tijeras (oveja, colmena, dispensador, botín de hojas, telaraña, hierba y enredadera).

Falta:
1. Ver en el juego: el cubo de cobre (nada probado; el mundo sí abre), la calabaza con tijeras (se talla, pero no se vio
   qué suelta), las pistas de los objetos (`pista.rs`) y quién figura como autor al matar con el arco.
2. `informe.py`: descontar lo que ya hacen las piezas (`piezas/*.json`, `leido.json`); aún dice que faltan los hornos.
   Quitar el falso aviso de aldeanos. Decir los cofres y pistas que no se supieron leer.
3. Repasar que siguen bien los otros mods (MoreOres+, Beautify, trampillas, puertas): `registro.py` ha cambiado.
4. Comprobar en Android, poner al día `CONVERTIDOR.md` y entregar `simpleores.smod` y `moreores.smod`.

Límites conocidos: el cubo lleno no sale en creativo ni cuenta para logros; el arco no hace zoom.
