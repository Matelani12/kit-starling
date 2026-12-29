# sabotaje.py REPO SALIDA : escribe en SALIDA copias estropeadas del puente y de las pruebas B,
# para ver que cada prueba puede dar FALLO. El sabotaje se elige en marcha:
# el puente lee el archivo $SABOTAJE; las pruebas B, la variable MALO.
import shutil, sys
from pathlib import Path
repo, out = Path(sys.argv[1]), Path(sys.argv[2])

def copia(mod, nombre):
    d = out/nombre; shutil.rmtree(d, ignore_errors=True); shutil.copytree(repo/mod, d); return d

def cambia(archivo, viejo, nuevo):
    s = archivo.read_text()
    assert s.count(viejo) >= 1, (archivo.name, viejo)
    archivo.write_text(s.replace(viejo, nuevo, 1))

d = copia('puente', 'puente_sab')
lib, nuc, puro, mat = d/'src/lib.rs', d/'src/nucleo/mod.rs', d/'src/nucleo/puro.rs', d/'src/material.rs'
cambia(puro, 'pub const CONTRATO', 'pub fn sab(n: &str) -> bool {\n    std::env::var("SABOTAJE").ok().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|s| s.trim() == n)\n}\n\npub const CONTRATO')
# material
cambia(mat, 'if miembros.is_empty() {', 'if miembros.is_empty()\n            || (crate::nucleo::puro::sab("sin-hierro") && etiqueta.ends_with("/iron"))\n            || (crate::nucleo::puro::sab("sin-estano") && etiqueta.ends_with("/tin"))\n        {')
cambia(mat, '    Ok(salida)\n}', '    if crate::nucleo::puro::sab("sombrio") {\n        salida.push(json!({"id": "sombrio", "valor": {}}));\n    }\n    Ok(salida)\n}')
# núcleo
cambia(nuc, 'let entradas: Vec<Value> = entradas.into_iter().map(', 'if puro::sab("sin-anunciado") {\n        entradas.retain(|x| x.id != "lunarium");\n    }\n    if puro::sab("orden") {\n        entradas.reverse();\n    }\n    if puro::sab("dato-cambiado") {\n        entradas.iter_mut().for_each(|x| {\n            if x.id == "saludo" {\n                x.valor = Value::Null\n            }\n        });\n    }\n    if puro::sab("sin-leer") && tipo.ends_with(":temperatura") {\n        entradas.clear();\n    }\n    let entradas: Vec<Value> = entradas.into_iter().map(')
cambia(nuc, '            e.reloj += 1;\n            let reloj', '            if !puro::sab("sin-numero") {\n                e.reloj += 1;\n            }\n            let reloj')
cambia(nuc, 'e.copia.retain(|(t, _), _| t != tipo);', 'if !puro::sab("copia-vieja") {\n                e.copia.retain(|(t, _), _| t != tipo);\n            }')
cambia(nuc, 'estado().anotar(format!("{id} falló en datos', 'if !puro::sab("sin-anotar") {\n                            estado().anotar(format!("{id} falló en datos')
cambia(nuc, 'de {tipo}: {error}"));\n', 'de {tipo}: {error}"));\n                        }\n')
cambia(nuc, 'if ofrecida.sirve(pedida) {', 'if ofrecida.sirve(pedida) || puro::sab("cualquier-version") {')
cambia(nuc, 'let peticion = json!({"nombre": nombre, "args": args}).to_string();', 'let args = if puro::sab("sin-args") { json!({"grados": 0}) } else { args };\n    let peticion = json!({"nombre": nombre, "args": args}).to_string();')
cambia(nuc, 's.firma == firma && s.version', '(s.firma == firma || puro::sab("sin-firma")) && s.version')
cambia(nuc, 'let linea = format!("{id} falló en {nombre}: {error}");', 'let linea = if puro::sab("sin-nombre") && !error.starts_with("panic") || puro::sab("sin-panic") && error.starts_with("panic") {\n            "falló".to_owned()\n        } else {\n            format!("{id} falló en {nombre}: {error}")\n        };')
cambia(nuc, '.filter(|(id, (a, _))| *id != origen', '.filter(|_| !(puro::sab("sin-aviso") && tipo.ends_with("_cambio")))\n                .filter(|(id, (a, _))| *id != origen')
cambia(puro, 'if n.get() >= PROFUNDIDAD {', 'if n.get() >= PROFUNDIDAD && !sab("sin-limite") {')

# pruebas B con el anuncio estropeado
d = copia('puente_prueba_b', 'puente_prueba_b_sab')
cambia(d/'src/lib.rs', '"anuncio" => Ok(anuncio().to_string()),', '''"anuncio" => match std::env::var("MALO").as_deref() {
            Ok("json") => Ok("{mal".to_owned()),
            Ok("contrato") => Ok(anuncio().to_string().replace("\\"contrato\\":[1,0]", "\\"contrato\\":[2,0]")),
            Ok("panic") => panic!("anuncio roto"),
            Ok("error") => Err("no quiero".to_owned()),
            _ => Ok(anuncio().to_string()),
        },''')
