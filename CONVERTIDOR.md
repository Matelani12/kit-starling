# Convertir mods `.jar` a `.smod` (30-12-2026)

Starling no ejecuta Java, pero su código (0.9.3) trae `sunrise-port-pack`, que pasa el **contenido** de un `.jar`.
No traduce código: máquinas, menús, criaturas y mixins se quedan fuera. Diseño de sus autores para lo demás
(una IA por mod y comparar con el original): `docs/modpacks.md` de Starling.

## Pasos (en el código de Starling, etiqueta v0.9.3)
    cargo build --release -p sunrise-port-pack -p cargo-sunrise-mod     # unos 15 minutos
    sunrise-port-pack check MOD.jar SALIDA                              # deja SALIDA/carry y check.json
    python3 -I herramientas/jar/limpiar.py SALIDA/carry
    python3 -I herramientas/jar/materiales.py SALIDA/carry MOD.jar .local/sunrise-client/26.3   # necesita `sunrise-prepare`
    # añadir license y authors a SALIDA/carry/sunrise-mod.toml
    cd SALIDA/carry && cargo-sunrise-mod sunrise-mod check && cargo-sunrise-mod sunrise-mod build

`limpiar.py` hace falta: sin él, el examen rechazó el resultado (etiquetas y botines de bloques no convertidos) y los
bloques salían sin nombre.

## Primera prueba: Macaw's Fences and Walls 1.2.1 (NeoForge, 26.3, MIT)
- 166 de 198 bloques, 208 recetas, 59 texturas, 14 idiomas. El examen de paquetes pasa.
- Fuera, 32: puertas dobles y vallas metálicas apilables. Usan la propiedad propia `fencepart`: es código.
- Sin su comportamiento: 5 clases de bloque (p. ej. el daño del alambre) y 3 de objeto (combustible, textos de ayuda).
- **En el juego (Linux, 30-12-2026):** los 166 se colocan; unión, puertas, una receta, 6 botines y salir y volver, bien.
  Aspecto mirado en una muestra de cada familia. Sin probar: teléfono, español, menú creativo, redstone, varios jugadores.
- **Material (arreglado con `materiales.py`):** el convertidor elige la plantilla por la forma (`carry.rs:238`) y la piedra
  quedaba como roble. El script lee en las clases `ofFullCopy(Blocks.X)`: 166 de 166. En el juego: muro de andesita a
  mano 8,2 s y no suelta nada, con pico 2,2 s y se suelta, casi igual que la andesita normal; caballo de frisia de
  hierro, 25,6 s y 2,1 s; roble y seto se sueltan a mano. Los 166 se vuelven a colocar.
- El `.smod` no se guarda aquí (es de otro autor); se rehace con estos pasos.

## Segunda prueba: Beautify 3.7.6 (Fabric, 26.3, MIT), solo conversión
- **2 de 66 bloques.** Los otros 64 (celosías, macetas colgantes…) tienen propiedades propias, sin plantilla de Minecraft.
- El examen lo rechaza: 12 errores, cofres de botín que nombran objetos no convertidos. `limpiar.py` aún no los quita.
- Siguiente mejora, la que más cuenta: declarar bloques con propiedades y formas propias, en vez de dejarlos fuera.
