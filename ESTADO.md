# Estado de la fase 0

## Hecho
- Laboratorio en /home/user/lab (fuera del repo): Starling v0.9.3 clonado en lab/starling,
  Rust 1.99.1, JDK 25 en lab/jdk, archivos del juego en lab/mc (verificados por sha1),
  NDK r28c en lab/ndk, mod-builds en lab/mod-builds.
- SDK local compilándose (lab/logs/sdk.log).

## Comandos que funcionaron
    git clone --depth 1 --branch v0.9.3 https://github.com/starling-client/starling /home/user/lab/starling
    rustup toolchain install 1.99.1 --profile minimal -c clippy,rust-src
    python3 -I lab/scripts/minecraft.py /home/user/lab/mc /home/user/lab/starling/research-lock.json
    source /home/user/lab/env.sh; cd lab/starling; tools/developer_sdk.sh /home/user/lab/sdk

## Diseño
- puente declara `puente:servicios_v1`; el mod de prueba declara `puente_prueba:puente_v1`.
  Cada uno lee el registro del otro, sin dependencias.

## Problemas abiertos
- Ninguno.

## Siguiente paso
- Terminar el SDK, crear los dos mods y compilarlos.
