# Convertir mods `.jar` a `.smod` (30-12-2026)

Starling no ejecuta Java, pero su código (0.9.3) trae `sunrise-port-pack`, que pasa el **contenido** de un `.jar`.
No traduce código: máquinas, menús, criaturas y mixins se quedan fuera. Diseño de sus autores para lo demás
(una IA por mod y comparar con el original): `docs/modpacks.md` de Starling.

## Pasos (en el código de Starling, etiqueta v0.9.3)
    cargo build --release -p sunrise-port-pack -p cargo-sunrise-mod     # unos 15 minutos
    sunrise-port-pack check MOD.jar SALIDA                              # deja SALIDA/carry y check.json
    python3 -I herramientas/jar/limpiar.py SALIDA/carry
    # añadir license y authors a SALIDA/carry/sunrise-mod.toml
    cd SALIDA/carry && cargo-sunrise-mod sunrise-mod check && cargo-sunrise-mod sunrise-mod build

`limpiar.py` hace falta: sin él, el examen rechazó el resultado (etiquetas y botines de bloques no convertidos) y los
bloques salían sin nombre.

## Primera prueba: Macaw's Fences and Walls 1.2.1 (NeoForge, 26.3, MIT)
- 166 de 198 bloques, 208 recetas, 59 texturas, 14 idiomas. El examen de paquetes pasa.
- Fuera, 32: puertas dobles y vallas metálicas apilables. Usan la propiedad propia `fencepart`: es código.
- Sin su comportamiento: 5 clases de bloque (p. ej. el daño del alambre) y 3 de objeto (combustible, textos de ayuda).
- **Sin probar en el juego**, ni en Linux ni en el teléfono.
- El `.smod` no se guarda aquí (es de otro autor); se rehace con estos pasos.
