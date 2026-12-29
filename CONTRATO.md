# Contrato del puente, versión 1

Lo único que un mod necesita para conectarse. No enlaza código de nadie.

## La puerta

Cada mod declara el registro `<su id>:puerta_v1` con una sola entrada,
`<su id>:puerta`, del tipo:

    Arc<dyn Fn(&mut dyn ServerHost, &str, &str) -> Result<String, String> + Send + Sync>

Recibe una operación y un JSON, y devuelve un JSON o un texto de error. Todo lo
demás va dentro del JSON, así que este tipo no cambia nunca. Funciona en el lado
del servidor (también en un mundo de un jugador).

## Lo que responde la puerta de un mod

| Operación | Entrada | Respuesta |
|---|---|---|
| `anuncio` | `{}` | `{contrato:[1,0], mod, version, datos:[{tipo,version}], servicios:[{nombre,firma,version}], escucha:[tipo]}` |
| `datos` | `{tipo}` | `[{id, valor}]` |
| `servicio` | `{nombre, args}` | lo que diga su firma |
| `aviso` | `{tipo, origen, valor}` | se ignora |

Solo `anuncio` es obligatoria. Nombres siempre con el id delante: `mimod:temperatura`.
Versiones `[mayor, menor]`: se entienden si la mayor es igual y la menor ofrecida
no es más baja que la pedida.

## Lo que responde la puerta del puente (`puente:puerta_v1`)

| Operación | Entrada | Respuesta |
|---|---|---|
| `mods` | `{}` | anuncios aceptados y rechazados, con el motivo |
| `datos` | `{tipo, version}` | `{generacion, entradas:[{origen, id, valor}]}`, en orden fijo |
| `servicio` | `{nombre, firma, version, args}` | la respuesta del mod que lo ofrece |
| `avisar` | `{tipo, origen, valor}` | a cuántos llegó y quién falló |
| `cambio` | `{tipo}` | sube la generación de ese tipo y olvida su copia |

Cuando todos los mods están leídos, el puente envía el aviso `puente:listo`.
Antes de ese aviso no se piden datos.

## Reglas del núcleo

1. No menciona ningún mod ni ninguna mecánica: ni metales, ni aspectos, ni temperatura.
2. Un error, una respuesta que no es JSON o un `panic` ajeno se anota con el nombre
   del mod y no detiene a los demás.
3. No llama a otro mod mientras retiene un cerrojo.
4. Más de 8 llamadas anidadas se cortan con un error.
5. El resultado no depende del orden de carga.
6. Las excepciones del usuario pueden apagar un mod, un tipo o una entrada.

## Módulos incluidos, fuera del núcleo

`puente:material` se obtiene de las etiquetas `c:` y de los anuncios. Usa la misma
puerta que cualquier mod. Si dos mods ofrecen el mismo metal, se guardan los dos y
el preferido sale de la lista de preferencia o, en empate, del nombre.
