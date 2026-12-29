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

## Android y paquetes
- `comprobar.py --build`: los dos, por separado, ANDROID OK (lab/logs/and-*.log).
- `modcheck.py` (mod-builds dbc2953): los dos ACEPTADO; una copia con un crate inventado, RECHAZADO.
- `simbolos.py`: contra una base Android compilada con el mod plantilla, faltan 0 símbolos.
  Contra el APK oficial no sirve comparar: nuestra base local tiene otros hashes (hasta std).
- Paquetes en `entrega/`.
- NADA probado en un teléfono.

## Problemas abiertos
- El JSON de la versión que publica Mojang hoy no es el fijado: usar el de `manifest_sha1`
  de research-lock.json (minecraft.py ya lo hace).
- `cargo sunrise-mod build` no puede bajar el Cargo.lock del juego (404): copiar
  lab/starling/Cargo.lock a la ruta que indica el error y repetir.
- libsunrise_patch.so sale distinto en cada compilación; al juntar se usa el del primero
  (probado en los dos órdenes).

- La build Android sin red pide `wasip1`: hacer antes el cargo fetch que ya incluye
  preparar_android.sh.

## Cómo repetir (scripts en `herramientas/`, se copian a lab/scripts; env.sh a lab/)
    lab/scripts/build.sh /home/user/puente-starling/puente puente
    lab/scripts/build.sh /home/user/puente-starling/puente_prueba puente_prueba
    Xvfb :77 -screen 0 1280x720x24 &
    lab/scripts/run.sh puente --world P1 --creative            # arrancar y salir (ctl.py ... quit)
    lab/scripts/run.sh puente_prueba --world T1 --creative
    lab/scripts/juntos.sh juntos --world T2 --creative
    python3 lab/scripts/ctl.py lab/xdg/ctl.sock "command puente_prueba" "chat-log 10" "quit"

Android y paquetes:

    bash lab/scripts/preparar_android.sh                       # una vez
    cp lab/build/puente/target/sunrise-mod/puente.smod entrega/puente-0.1.0.smod   # igual el otro
    python3 -I lab/scripts/modcheck.py /home/user/lab entrega/*.smod
    python3 lab/scripts/comprobar.py /home/user/lab entrega/puente-0.1.0.smod --build
    python3 -I lab/scripts/simbolos.py lab/base-tpl lab/andr/out/*/libpuente*.so

## Siguiente paso
- Prueba del usuario en su teléfono: instalar los dos .smod de `entrega/` (abrirlos con la app
  Starling, no copiarlos a sunrise-mods), Opciones > Mods > Compile y reiniciar; entrar a un
  mundo y anotar las líneas [Puente] (repetir con /puente_prueba). Si salen 3 OK, fase 1.

## Fase 0 cerrada (29-12-2026)
El usuario instaló los dos .smod en su teléfono: las tres pruebas dan OK (`pruebas/telefono-fase0.jpg`).
Siguiente: fase 1, según `CONTRATO.md` y `PLAN.md`.
