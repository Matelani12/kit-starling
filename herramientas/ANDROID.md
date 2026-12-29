# Android: cómo se preparó (29-12-2026)

NDK r28c descomprimido en `lab/ndk` (dl.google.com/android/repository/android-ndk-r28c-linux.zip).

```
 Android listo (lab/andr y lab/base-tpl). Preparado por el agente th_ (Thaumcraft).
 
 Comandos usados:
   cd /home/user/kit-starling && bash herramientas/preparar_android.sh
   source /home/user/lab/env.sh; export SUNRISE_SDK_BASE=$LAB/sdk SUNRISE_SDK_TRUSTED_KEY=$(cat $LAB/sdk/developer-key.pub)
   cd $LAB/th/tpl && cargo-sunrise-mod sunrise-mod new plantilla --template native --sunrise e8f7d1528fd3384287110e52b62f770e0bae0df6
   cd plantilla && cargo-sunrise-mod sunrise-mod build --update-lock   # tras copiar starling/Cargo.lock a la ruta game-lock que pide
   python3 $LAB/scripts/comprobar.py $LAB $LAB/th/tpl/plantilla/target/sunrise-mod/plantilla.smod --build      # 29 min con la máquina cargada
   base-tpl = andr/src/target/aarch64-linux-android/quick/{,deps/}*.so (sin libplantilla) + libstd-*.so del sysroot aarch64
   (cargo-sunrise-mod = /home/user/lab/starling/target/debug/cargo-sunrise-mod)
 
 Para usarlo:
   flock /home/user/lab/andr.lock python3 /home/user/lab/scripts/comprobar.py /home/user/lab MOD.smod --build
   python3 -I /home/user/lab/scripts/simbolos.py /home/user/lab/base-tpl /home/user/lab/andr/out/<nombre del smod sin .smod>/lib*.so
   python3 -I /home/user/lab/scripts/modcheck.py /home/user/lab MOD.smod
 UN SOLO comprobar.py a la vez (comparte andr/src y borra la carpeta de mods): usad el flock.
 Disco muy justo: mirad `df -h /home/user` antes de compilar para Android.
```
