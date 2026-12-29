# Estado de la fase 0

## Hecho
- Laboratorio en /home/user/lab (fuera del repo): Starling v0.9.3 clonado en lab/starling,
  Rust 1.99.1, JDK 25 en lab/jdk, archivos del juego en lab/mc (verificados por sha1),
  NDK r28c en lab/ndk, mod-builds en lab/mod-builds.
- SDK local, sunrise-prepare y recursos listos.
- `puente/` y `puente_prueba/` compilan en Linux, cada uno solo (.smod en lab/build).
- En el juego: juntos (compilados por separado) las 3 pruebas dan OK; solo, el mod de prueba
  dice que el puente no está; con un puente alterado las 3 dan FALLO. Capturas en `pruebas/`.

## Comandos que funcionaron
    git clone --depth 1 --branch v0.9.3 https://github.com/starling-client/starling /home/user/lab/starling
    rustup toolchain install 1.99.1 --profile minimal -c clippy,rust-src
    python3 -I lab/scripts/minecraft.py /home/user/lab/mc /home/user/lab/starling/research-lock.json
    source /home/user/lab/env.sh; cd lab/starling; tools/developer_sdk.sh /home/user/lab/sdk

## Diseño
- puente declara `puente:servicios_v1`; el mod de prueba declara `puente_prueba:puente_v1`.
  Cada uno lee el registro del otro, sin dependencias.

## Problemas abiertos
- El JSON de la versión que publica Mojang hoy no es el fijado: usar el de `manifest_sha1`
  de research-lock.json (minecraft.py ya lo hace).
- `cargo sunrise-mod build` no puede bajar el Cargo.lock del juego (404): copiar
  lab/starling/Cargo.lock a la ruta que indica el error y repetir.
- libsunrise_patch.so sale distinto en cada compilación; al juntar se usa el del primero
  (probado en los dos órdenes).

## Cómo repetir (scripts en `herramientas/`, se copian a lab/scripts; env.sh a lab/)
    lab/scripts/build.sh /home/user/puente-starling/puente puente
    lab/scripts/build.sh /home/user/puente-starling/puente_prueba puente_prueba
    Xvfb :77 -screen 0 1280x720x24 &
    lab/scripts/run.sh puente --world P1 --creative            # arrancar y salir (ctl.py ... quit)
    lab/scripts/run.sh puente_prueba --world T1 --creative
    lab/scripts/juntos.sh juntos --world T2 --creative
    python3 lab/scripts/ctl.py lab/xdg/ctl.sock "command puente_prueba" "chat-log 10" "quit"

## Siguiente paso
- Comprobación de Android (lab/scripts/preparar_android.sh, en curso), mod_lib.check y empaquetar.
