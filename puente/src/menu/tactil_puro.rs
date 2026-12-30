//! Los botones táctiles sin el juego: qué textos pueden ser teclas y la distribución con sus botones.
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// El juego no admite más botones propios que estos.
const TOPE: usize = 64;
/// Alto del botón y cuántas veces más ancho es, en partes de la pantalla.
const ALTO: f64 = 0.085;
const ANCHO: f64 = 1.9;
/// La pantalla más cuadrada que se espera: en las más alargadas sobra sitio.
const FORMA: f64 = 16.0 / 9.0;

/// Una tecla elegida: `mod:tecla`, la que pulsa y su nombre.
#[derive(Clone, Debug, PartialEq)]
pub struct Boton {
    pub id: String,
    pub clave: String,
    pub nombre: String,
}

/// Lo que el puente ha puesto.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Puestos {
    /// La última vez: `mod:tecla` → la que pulsaba.
    pub ahora: BTreeMap<String, String>,
    /// Desde siempre: la que pulsa y su texto. La distribución activa puede ser aún la de antes de quitarlos.
    pub todos: BTreeSet<(String, String)>,
}

/// Los nombres internos que puede tener la tecla de ese texto. Vacío si no parece de una tecla.
pub fn posibles(texto: &str) -> Vec<String> {
    let partes: Vec<&str> = texto.split('.').collect();
    let de_tecla = partes.iter().any(|p| p.starts_with("key") || p.ends_with("key"));
    if !de_tecla || partes.len() < 2 || partes.iter().any(|p| p.starts_with("categor")) {
        return Vec::new();
    }
    let ultima = partes[partes.len() - 1];
    let mut v = vec![texto.to_owned(), partes[1..].join("."), ultima.to_owned(), con_guiones(ultima)];
    v.dedup();
    v
}

/// `toggleOverlay` → `toggle_overlay`.
fn con_guiones(t: &str) -> String {
    let mut s = String::new();
    for c in t.chars() {
        if c.is_ascii_uppercase() && !s.is_empty() {
            s.push('_');
        }
        s.push(c.to_ascii_lowercase());
    }
    s
}

/// Las teclas que el jugador cambió, de `sunrise-mods.txt` (`key.<mod>.<tecla>:key.keyboard.x`).
pub fn cambiadas(texto: &str) -> Vec<(&str, &str)> {
    texto.lines().filter_map(|l| l.strip_prefix("key.")?.split_once(':')?.0.split_once('.')).collect()
}

fn numero(v: &Value, clave: &str, si_no: f64) -> f64 {
    v[clave].as_f64().unwrap_or(si_no)
}

/// Lo que ocupa un botón ya puesto, si se ve jugando.
fn ocupa(p: &Value) -> Option<[f64; 4]> {
    if p["visible_in_game"] == false {
        return None;
    }
    let (x, y) = (p["center"][0].as_f64()?, p["center"][1].as_f64()?);
    let alto = numero(p, "size", 0.1);
    let (w, h) = (alto * numero(p, "width_ratio", 1.0) / FORMA, alto * numero(p, "height_ratio", 1.0));
    Some([x - w / 2.0, y - h / 2.0, w, h])
}

fn chocan(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// El primer hueco: por filas desde arriba, primero a la derecha. El centro queda libre para apuntar.
fn hueco(ocupado: &[[f64; 4]]) -> Option<[f64; 2]> {
    let (w, h) = (ALTO * ANCHO / FORMA, ALTO);
    (0..8).flat_map(|fila| [0.94, 0.845, 0.75, 0.06, 0.155, 0.25].map(|x| [x, 0.15 + f64::from(fila) * 0.1])).find(|c| {
        let este = [c[0] - w / 2.0, c[1] - h / 2.0, w, h];
        !ocupado.iter().any(|o| chocan(&este, o))
    })
}

/// Un botón nuevo con el aspecto normal del juego. Lo que falta lo pone el juego.
fn nuevo([x, y]: [f64; 2]) -> Value {
    json!({"center": [x, y], "size": ALTO, "width_ratio": ANCHO, "height_ratio": 1.0, "opacity": 0.65, "visible_in_game": true, "visible_in_menu": false})
}

/// Las primeras palabras que caben en tantas letras; si no cabe ni una, un trozo.
fn corto(t: &str, letras: usize) -> String {
    let t = t.trim();
    if t.chars().count() <= letras {
        return t.to_owned();
    }
    let trozo: String = t.chars().take(letras).collect();
    let entero = t.chars().nth(letras) == Some(' ');
    let hasta = if entero { trozo.len() } else { trozo.rfind(' ').unwrap_or(trozo.len()) };
    trozo[..hasta].trim_end().to_owned()
}

/// La distribución con un botón por cada tecla, lo que se puso y cuántas no cupieron.
/// Los botones que ya estaban se quedan donde el jugador los dejó.
pub fn distribucion(base: &str, puestos: &Puestos, botones: &[Boton], id: &str, explica: &str) -> Result<(String, Puestos, usize), String> {
    let mut v: Value = serde_json::from_str(base).map_err(|e| e.to_string())?;
    let todo: &mut Map<String, Value> = v.as_object_mut().ok_or("no es un objeto JSON")?;
    let mut suyos: Vec<Value> = match todo.get("custom_buttons") {
        None => Vec::new(),
        Some(Value::Array(a)) => a.clone(),
        Some(_) => return Err("«custom_buttons» no es una lista".into()),
    };
    // Los míos están al final: los que añadió él con la misma tecla no se tocan.
    let mut sitios: BTreeMap<&str, Value> = BTreeMap::new();
    let mut vistas: BTreeMap<&str, Value> = BTreeMap::new();
    for (cual, clave) in &puestos.ahora {
        if !vistas.contains_key(clave.as_str()) {
            let Some(i) = suyos.iter().rposition(|b| b["key"] == clave.as_str()) else { continue };
            vistas.insert(clave, suyos.remove(i)["layouts"].take());
        }
        sitios.insert(cual, vistas[clave.as_str()].clone());
    }
    let texto = |b: &Value, k: &str| b[k].as_str().unwrap_or_default().to_owned();
    suyos.retain(|b| !puestos.todos.contains(&(texto(b, "key"), texto(b, "custom_label"))));
    let filas = todo.get("layouts").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut ocupado: Vec<[f64; 4]> = filas.iter().filter_map(Value::as_array).flatten().filter_map(ocupa).collect();
    let de_boton = |l: &Value| l.as_array().into_iter().flatten().filter_map(ocupa).collect::<Vec<_>>();
    ocupado.extend(suyos.iter().flat_map(|b| de_boton(&b["layouts"])));
    ocupado.extend(botones.iter().filter_map(|b| sitios.get(b.id.as_str())).flat_map(de_boton));
    if let Some([x, y]) = todo.get("floating_menu_pos").and_then(|p| Some([p[0].as_f64()?, p[1].as_f64()?])) {
        ocupado.push([x - 0.04, y - 0.05, 0.08, 0.1]);
    }
    // Una tecla compartida por dos mods es un solo botón con los dos nombres.
    let mut juntos: Vec<(&str, Vec<&Boton>)> = Vec::new();
    for b in botones {
        match juntos.iter_mut().find(|(c, _)| *c == b.clave) {
            Some((_, v)) => v.push(b),
            None => juntos.push((&b.clave, vec![b])),
        }
    }
    let (mut ahora, mut sobran) = (Puestos { ahora: BTreeMap::new(), todos: puestos.todos.clone() }, 0);
    for (clave, quienes) in juntos {
        let guardado = quienes.iter().find_map(|b| sitios.get(b.id.as_str()).filter(|l| l.is_array()).cloned());
        let sitio = guardado.or_else(|| {
            let c = hueco(&ocupado)?;
            let p = nuevo(c);
            ocupado.extend(ocupa(&p));
            Some(json!([p, p, p]))
        });
        let Some(sitio) = sitio.filter(|_| suyos.len() < TOPE) else {
            sobran += quienes.len();
            continue;
        };
        // El juego encoge el texto hasta que cabe: uno largo no se leería.
        let letras = if quienes.len() > 1 { 9 } else { 15 };
        let nombre = quienes.iter().map(|b| corto(&b.nombre, letras)).collect::<Vec<_>>().join(" / ");
        suyos.push(json!({"key": clave, "custom_label": nombre, "layouts": sitio}));
        ahora.todos.insert((clave.to_owned(), nombre));
        ahora.ahora.extend(quienes.iter().map(|b| (b.id.clone(), clave.to_owned())));
    }
    for (k, x) in [("custom_buttons", json!(suyos)), ("preset_id", json!(id)), ("active_profile", json!(id)), ("preset_name", json!("Puente")), ("preset_description", json!(explica))] {
        todo.insert(k.to_owned(), x);
    }
    serde_json::to_string_pretty(&v).map(|t| (t, ahora, sobran)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn b(id: &str, clave: &str) -> Boton {
        Boton { id: id.into(), clave: clave.into(), nombre: id.to_uppercase() }
    }

    fn sitio(texto: &str, clave: &str) -> [f64; 4] {
        let v: Value = serde_json::from_str(texto).unwrap();
        ocupa(&v["custom_buttons"].as_array().unwrap().iter().rfind(|x| x["key"] == clave).unwrap()["layouts"][0]).unwrap()
    }

    #[test]
    fn que_textos_son_teclas() {
        assert!(posibles("key.jei.toggleOverlay").contains(&"toggle_overlay".to_owned()));
        assert!(posibles("create.keyinfo.toolmenu").contains(&"toolmenu".to_owned()));
        assert!(posibles("key.categories.thaumcraft").is_empty());
        assert!(posibles("item.mod.espada").is_empty());
        assert_eq!(cambiadas("mod.a:true\nkey.a.b_c:key.keyboard.g\nkey.mal"), [("a", "b_c")]);
    }

    #[test]
    fn nombres_cortos() {
        for (largo, sale) in [("Zoom", "Zoom"), ("Cycle Item Display's Maps", "Cycle Item"), ("Abrir la bolsita ya", "Abrir la"), ("Interacción", "Interacci"), ("Zoom With Goggles", "Zoom With")] {
            assert_eq!(corto(largo, if largo.starts_with("Cycle") { 15 } else { 9 }), sale);
        }
    }

    #[test]
    fn botones_sin_taparse_y_sin_perder_nada() {
        let base = r#"{"otra": 7, "layouts": [[{"center": [0.92, 0.2], "size": 0.16}]], "floating_menu_pos": [0.44, 0.05],
            "custom_buttons": [{"key": "g", "custom_label": "mio", "layouts": [{"center": [0.06, 0.15], "size": 0.1}]}]}"#;
        let botones: Vec<Boton> = (0..9).map(|i| b(&format!("m:{i}"), &format!("t{i}"))).chain([b("n:g", "g"), b("o:g", "g")]).collect();
        let (t, puestos, sobran) = distribucion(base, &Puestos::default(), &botones, "puente", "x").unwrap();
        let v: Value = serde_json::from_str(&t).unwrap();
        assert_eq!((v["otra"].clone(), v["preset_id"].clone(), sobran, puestos.ahora.len()), (json!(7), json!("puente"), 0, 11));
        let suyos = v["custom_buttons"].as_array().unwrap();
        assert_eq!((suyos.len(), suyos[0]["custom_label"].clone(), suyos[10]["custom_label"].clone()), (11, json!("mio"), json!("N:G / O:G")));
        let mut r: Vec<[f64; 4]> = suyos.iter().map(|x| ocupa(&x["layouts"][0]).unwrap()).collect();
        r.push(ocupa(&v["layouts"][0][0]).unwrap());
        for (i, a) in r.iter().enumerate() {
            assert!(a[0] >= 0.0 && a[0] + a[2] <= 1.0 && a[1] + a[3] <= 1.0, "{a:?}");
            assert!(r[i + 1..].iter().all(|b| !chocan(a, b)), "{a:?}");
        }
        // Él mueve uno, cambia otra tecla y quita el resto: lo suyo se queda.
        let mut w = v.clone();
        w["custom_buttons"][1]["layouts"][0]["center"] = json!([0.5, 0.5]);
        let (t, puestos, _) = distribucion(&w.to_string(), &puestos, &[b("m:0", "z"), b("m:1", "t1")], "puente", "x").unwrap();
        assert_eq!((sitio(&t, "z")[1], sitio(&t, "t1")), (0.5 - ALTO / 2.0, r[2]));
        assert_eq!(puestos.ahora, BTreeMap::from([("m:0".into(), "z".into()), ("m:1".into(), "t1".into())]));
        // Quitar uno y ponerlo otra vez sin haber vuelto a elegir la distribución no lo repite.
        let (_, sin, _) = distribucion(&t, &puestos, &[b("m:0", "z")], "puente", "x").unwrap();
        let (otra, ..) = distribucion(&t, &sin, &[b("m:0", "z"), b("m:1", "t1")], "puente", "x").unwrap();
        assert_eq!(serde_json::from_str::<Value>(&otra).unwrap()["custom_buttons"].as_array().unwrap().len(), 3);
        // Sin ninguno queda solo lo que ya era suyo.
        let (t, ..) = distribucion(&t, &puestos, &[], "puente", "x").unwrap();
        assert_eq!(serde_json::from_str::<Value>(&t).unwrap()["custom_buttons"], json!([suyos[0]]));
        // Lo que no cabe se cuenta; lo que no se entiende no se toca.
        let muchos: Vec<Boton> = (0..99).map(|i| b(&format!("m:{i}"), &format!("t{i}"))).collect();
        let (_, p, sobran) = distribucion("{}", &Puestos::default(), &muchos, "puente", "x").unwrap();
        assert_eq!((p.ahora.len(), sobran), (48, 51));
        assert!(distribucion("[]", &Puestos::default(), &[], "p", "x").is_err() && distribucion(r#"{"custom_buttons": 1}"#, &Puestos::default(), &[], "p", "x").is_err());
    }
}
