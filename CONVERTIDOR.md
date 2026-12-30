# Convertir mods `.jar` a `.smod` (30-12-2026)

Starling no ejecuta Java, pero su código (0.9.3) trae `sunrise-port-pack`, que pasa el **contenido** de un `.jar`.
No traduce código: máquinas, menús, criaturas y mixins se quedan fuera. Diseño de sus autores para lo demás
(una IA por mod y comparar con el original): `docs/modpacks.md` de Starling.

## Pasos (en el código de Starling, etiqueta v0.9.3)
    cargo build --release -p sunrise-port-pack -p cargo-sunrise-mod     # unos 15 minutos, una vez
    # recursos del juego en .local/sunrise-client/26.3: `sunrise-prepare` (herramientas/montar.sh, otra rama)
    herramientas/jar/convertir.sh MOD.jar SALIDA CARPETA_DE_STARLING    # segundos; deja el .smod

`convertir.sh` llama en orden a `sunrise-port-pack check`, `propios.py` (declara los bloques con propiedades propias),
`limpiar.py` (referencias sueltas, nombres) y `materiales.py` (dureza, sonido, herramienta), y pasa el examen.

## Primera prueba (antes de `propios.py`): Macaw's Fences and Walls 1.2.1 (NeoForge, 26.3, MIT)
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

## Con `propios.py` (30-12-2026)
| Mod | Antes | Ahora |
|---|---|---|
| Macaw's Fences 1.2.1 (NeoForge) | 166 de 198 | 198 de 198 |
| Beautify 3.7.6 (Fabric, MIT) | 2 de 66, rechazado | 66 de 66, aceptado |

- **En el juego (Linux), los dos a la vez:** 264 de 264 colocados y con nombre, sin errores. Vistos en captura 5 de los
  bloques nuevos de Macaw's y 16 estados de Beautify. A mano: puerta doble y persianas se abren y cierran; la valla
  metálica no se suelta sin pico; el candelabro alumbra. Sin probar: teléfono y varios jugadores.
- **Límites (son código del mod):** la puerta doble se coloca en mitades sueltas, siempre la de arriba y a la
  izquierda; las vallas metálicas no cambian al apilarse; no se puede poner flores en celosías y macetas ni elegir
  cuadro o libros; las lámparas no se apagan (por eso salen encendidas); nada cuelga del techo al colocarlo.
- Las formas salen de las cajas del modelo: aproximadas si hay giros raros o más de 10 cajas.
- Solo dos mods probados, los dos de decoración. Siguiente: los comportamientos, en Rust.
