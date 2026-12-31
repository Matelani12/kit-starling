# kit-starling

Conversor automático de mods de Minecraft Java (`.jar`, Fabric) a mods de **Starling** (`.smod`). En desarrollo.

*Automatic converter from Java Minecraft mods (Fabric `.jar`) to Starling mods (`.smod`). Work in progress; docs are in Spanish.*

## Qué convierte

- Objetos, herramientas, armaduras, comidas, recetas, botín, encantamientos y pestañas de creativo.
- Bloques: escaleras, puertas, armarios, cestas, cuerdas, cultivos; olla, sartén, fogón y tabla de cortar.
- Minerales y plantas en la generación del mundo.
- Criaturas: modelo, animación (también GeckoLib), vida, huevo, cubo, variantes y aparición.
- Mods de Fabric para Minecraft 26.3; los de 1.20 están empezando (probado con uno).

Todavía no: comportamiento propio de las criaturas, máquinas, magia, jefes, dimensiones ni pantallas complicadas.
Al terminar, el conversor escribe un informe con lo que no supo convertir.

## Uso

    herramientas/jar/convertir.sh MOD.jar CARPETA_DE_SALIDA CARPETA_DE_STARLING

Necesita Python 3, Java, Rust y el código de Starling. Los detalles están en [CONVERTIDOR.md](CONVERTIDOR.md).

## Dónde está cada cosa

| Archivo | Qué es |
|---|---|
| [CONVERTIDOR.md](CONVERTIDOR.md) | Cómo funciona el conversor |
| [CONTINUAR.md](CONTINUAR.md) | Estado del trabajo y lo que falta |
| `herramientas/jar/` | El conversor |
| `herramientas/lab_conversor/` | Las pruebas dentro del juego |
| [AVISOS.md](AVISOS.md) | Licencias y avisos de terceros |

Los mods originales no están aquí: son de sus autores. Respeta la licencia de cada mod que conviertas.
Proyecto no oficial, sin relación con Mojang ni Microsoft.

## Licencia

El código de este repositorio es [MIT](LICENSE): puedes usarlo, cambiarlo y compartirlo citando el origen. No cubre lo que es de otros:
las piezas listadas en [AVISOS.md](AVISOS.md), las capturas del juego, los mods de `entrega/` basados en otros mods, las skills de `.claude/skills/`
ni la rama `tconstruct`, que siguen con su propia licencia. Los mods que conviertas mantienen la licencia de sus autores.
