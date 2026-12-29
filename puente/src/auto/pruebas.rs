use super::*;

fn s(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

fn mesa(entrada: &str, n: usize, salida: &str, m: u32) -> Value {
    json!({"type": "minecraft:crafting_shapeless", "ingredients": vec![entrada; n], "result": {"id": salida, "count": m}})
}

fn horno(entrada: &str, salida: &str) -> Value {
    json!({"type": "minecraft:smelting", "ingredient": entrada, "result": {"id": salida}})
}

fn correr(objetos: &[&str], bloques: &[&str], etiquetas: &[(&str, &[&str])], recetas: &[Value], apagado: &Apagado) -> Resultado {
    let objetos = s(objetos);
    let bloques = s(bloques);
    let etiquetas: Etiquetas = etiquetas.iter().map(|(t, v)| ((*t).to_owned(), s(v))).collect();
    let recetas: Vec<Receta> = recetas.iter().filter_map(leer_receta).collect();
    analizar(&Mundo { objetos: &objetos, bloques: &bloques, etiquetas: &etiquetas, recetas: &recetas }, apagado)
}

fn puestas(r: &Resultado) -> Vec<(&str, &str)> {
    r.conexiones.iter().map(|c| (c.objeto.as_str(), c.etiqueta.as_str())).collect()
}

#[test]
fn nombres() {
    for (id, forma, mat) in [
        ("a:x_ingot", Forma::Lingote, "x"),
        ("a:ingot_x", Forma::Lingote, "x"),
        ("a:raw_x", Forma::Bruto, "x"),
        ("a:raw_x_block", Forma::BloqueBruto, "x"),
        ("a:block_of_x", Forma::Bloque, "x"),
        ("a:deepslate_x_ore", Forma::Mena, "x"),
        ("a:stripped_x_wood", Forma::Tronco, "x"),
        ("a:copper_golem_ingot", Forma::Lingote, "copper_golem"),
    ] {
        assert_eq!(proponer(id), Ok(Some((forma, mat.to_owned()))), "{id}");
    }
    for id in ["a:lead", "a:x_pressure_plate", "a:x_planks_slab", "a:ingot", "a:x_leash"] {
        assert_eq!(proponer(id), Ok(None), "{id}");
    }
    assert!(proponer("a:ore_x_nugget").is_err());
}

#[test]
fn familia_completa_por_recetas() {
    let objetos = ["a:t_ingot", "a:t_nugget", "a:t_block", "a:raw_t", "a:t_ore", "a:t_plate"];
    let recetas = [
        mesa("a:t_nugget", 9, "a:t_ingot", 1),
        mesa("a:t_ingot", 1, "a:t_nugget", 9),
        mesa("a:t_ingot", 9, "a:t_block", 1),
        mesa("a:t_block", 1, "a:t_ingot", 9),
        horno("a:raw_t", "a:t_ingot"),
        horno("a:t_ore", "a:t_ingot"),
        mesa("a:t_ingot", 2, "a:t_plate", 1),
    ];
    let r = correr(&objetos, &["a:t_block", "a:t_ore"], &[], &recetas, &Apagado::default());
    assert_eq!(r.conexiones.len(), 6, "{r:?}");
    assert!(r.descartados.is_empty(), "{r:?}");
    let archivos = archivos(&r);
    let de = |ruta: &str| archivos.iter().find(|(r, _)| r == ruta).map(|(_, v)| v.as_str()).unwrap_or_default().to_owned();
    assert!(de("tags/c:item/ingots").contains("#c:ingots/t"));
    assert!(de("tags/c:block/storage_blocks/t").contains("a:t_block"));
    assert!(de("tags/c:item/ores/t").contains("\"required\":false"));
    assert!(de("tags/c:block/ingots/t").is_empty());
}

#[test]
fn madera() {
    let recetas = [mesa("a:w_log", 1, "a:w_planks", 4)];
    let r = correr(&["a:w_log", "a:w_planks"], &["a:w_log", "a:w_planks"], &[], &recetas, &Apagado::default());
    assert_eq!(puestas(&r), [("a:w_log", "a:w_logs"), ("a:w_planks", "minecraft:planks")]);
    assert!(archivos(&r).iter().any(|(k, v)| k == "tags/minecraft:block/logs_that_burn" && v.contains("#a:w_logs")));
}

#[test]
fn el_nombre_solo_no_basta() {
    let objetos = ["a:copper_golem_ingot", "a:lead", "a:half_planks", "a:half_slab", "a:x_rod"];
    let recetas = [mesa("a:half_planks", 3, "a:half_slab", 6)];
    let r = correr(&objetos, &["a:half_planks"], &[], &recetas, &Apagado::default());
    assert!(r.conexiones.is_empty(), "{r:?}");
    assert_eq!(r.descartados.len(), 3, "{r:?}");
}

#[test]
fn bloque_de_cuatro_no_entra() {
    let recetas = [mesa("a:g_ingot", 4, "a:g_block", 1), mesa("a:g_block", 1, "a:g_ingot", 4), horno("a:raw_g", "a:g_ingot")];
    // Ni con una etiqueta antigua que lo declare.
    for etiquetas in [&[][..], &[("forge:storage_blocks/g", &["a:g_block"][..])][..]] {
        let r = correr(&["a:g_ingot", "a:g_block", "a:raw_g"], &["a:g_block"], etiquetas, &recetas, &Apagado::default());
        assert_eq!(puestas(&r), [("a:g_ingot", "c:ingots/g"), ("a:raw_g", "c:raw_materials/g")]);
        assert!(r.descartados.contains_key("a:g_block"), "{r:?}");
    }
}

#[test]
fn receta_ajena_con_la_etiqueta_tambien_cuenta() {
    // Otro mod hace 4 pepitas de la etiqueta → 1 lingote: etiquetar regalaría material.
    let recetas = [
        mesa("a:t_nugget", 9, "a:t_ingot", 1),
        mesa("a:t_ingot", 1, "a:t_nugget", 9),
        mesa("#c:nuggets/t", 4, "b:t_ingot", 1),
    ];
    let r = correr(&["a:t_ingot", "a:t_nugget", "b:t_ingot"], &[], &[("c:ingots/t", &["b:t_ingot"]), ("c:nuggets/t", &["b:t_nugget"])], &recetas, &Apagado::default());
    assert!(!puestas(&r).iter().any(|(o, _)| *o == "a:t_nugget"), "{r:?}");
}

#[test]
fn ganancias() {
    let base = [mesa("a:t_ingot", 9, "a:t_block", 1), mesa("a:t_block", 1, "a:t_ingot", 9)];
    for (objeto, bloque, extra) in [
        // Una mena que se fabrica con el lingote.
        ("a:t_ore", true, vec![mesa("a:t_ingot", 1, "a:t_ore", 1), horno("a:t_ore", "a:t_ingot")]),
        // Dos placas por lingote.
        ("a:t_plate", false, vec![mesa("a:t_ingot", 1, "a:t_plate", 2)]),
        // Tres varas por lingote.
        ("a:t_rod", false, vec![mesa("a:t_ingot", 1, "a:t_rod", 3)]),
    ] {
        let mut recetas = base.to_vec();
        recetas.extend(extra);
        let bloques: &[&str] = if bloque { &["a:t_block", "a:t_ore"] } else { &["a:t_block"] };
        let r = correr(&["a:t_ingot", "a:t_block", objeto], bloques, &[], &recetas, &Apagado::default());
        assert!(r.descartados.contains_key(objeto), "{objeto}: {r:?}");
    }
    // Dos varas por lingote es lo normal.
    let mut recetas = base.to_vec();
    recetas.push(mesa("a:t_ingot", 2, "a:t_rod", 4));
    let r = correr(&["a:t_ingot", "a:t_block", "a:t_rod"], &["a:t_block"], &[], &recetas, &Apagado::default());
    assert!(puestas(&r).contains(&("a:t_rod", "c:rods/t")), "{r:?}");
    let recetas = [mesa("a:w_log", 1, "a:w_planks", 8)];
    let r = correr(&["a:w_log", "a:w_planks"], &["a:w_log", "a:w_planks"], &[], &recetas, &Apagado::default());
    assert!(r.conexiones.is_empty(), "{r:?}");
}

#[test]
fn azar_condiciones_y_rotas_no_prueban() {
    let mut azar = horno("a:raw_t", "a:t_ingot");
    azar["result"]["chance"] = json!(0.5);
    let mut condicion = horno("a:raw_t", "a:t_ingot");
    condicion["neoforge:conditions"] = json!([]);
    let rota = json!({"type": "minecraft:smelting", "result": 3});
    let r = correr(&["a:raw_t", "a:t_ingot"], &[], &[], &[azar, condicion, rota], &Apagado::default());
    assert!(r.conexiones.is_empty());
}

#[test]
fn nunca_toca_minecraft_ni_lo_apagado() {
    let recetas = [horno("minecraft:raw_t", "a:t_ingot"), horno("a:raw_u", "a:u_ingot")];
    let objetos = ["minecraft:raw_t", "a:t_ingot", "a:raw_u", "a:u_ingot"];
    let r = correr(&objetos, &[], &[], &recetas, &Apagado::default());
    assert!(puestas(&r).iter().all(|(o, _)| o.starts_with("a:")));
    assert_eq!(r.conexiones.len(), 3);
    for apagado in [
        Apagado { mods: s(&["a"]), ..Apagado::default() },
        Apagado { etiquetas: s(&["c:ingots/u", "c:raw_materials/u", "c:ingots/t"]), ..Apagado::default() },
        Apagado { objetos: s(&["a:t_ingot", "a:u_ingot", "a:raw_u"]), ..Apagado::default() },
    ] {
        assert!(correr(&objetos, &[], &[], &recetas, &apagado).conexiones.is_empty(), "{apagado:?}");
    }
}

#[test]
fn etiquetas_apiladas_y_repetir_da_igual() {
    let archivos: BTreeMap<String, Vec<Vec<u8>>> = [
        ("c:ingots/t".to_owned(), vec![br#"{"values":["a:x"]}"#.to_vec(), br#"{"values":[{"id":"b:y","required":false}]}"#.to_vec()]),
        ("c:ingots".to_owned(), vec![br##"{"values":["#c:ingots/t","#c:ingots"]}"##.to_vec()]),
    ]
    .into();
    let e = resolver_etiquetas(&archivos);
    assert_eq!(e["c:ingots"], s(&["a:x", "b:y"]));
    // Lo ya etiquetado (por ejemplo, por una pasada anterior) no se vuelve a añadir.
    let recetas = [horno("a:raw_t", "a:t_ingot")];
    let r = correr(&["a:raw_t", "a:t_ingot"], &[], &[("c:ingots/t", &["a:t_ingot"]), ("c:raw_materials/t", &["a:raw_t"])], &recetas, &Apagado::default());
    assert!(r.conexiones.is_empty() && r.descartados.is_empty());
    assert_eq!(r.familias["t"].len(), 2);
}

#[test]
fn recetas_en_forma_comun() {
    let ajena = json!({"type": "m:press", "ingredients": [{"tag": "c:ingots/x", "count": 2}], "results": [{"id": "m:p", "count": 1, "chance": 0.25}]});
    let n = normalizar(&ajena).unwrap();
    assert_eq!(n["entradas"], json!([{"etiqueta": "c:ingots/x", "cantidad": 2}]));
    assert_eq!(n["salidas"][0]["probabilidad"], json!(0.25));
    assert_eq!(normalizar(&mesa("a:t", 9, "a:b", 1)).unwrap()["entradas"][0]["cantidad"], json!(9));
    assert!(normalizar(&json!({"type": "m:raro", "gives": 1})).is_none());
    assert_eq!(estacion("m:press", &s(&["m:press"])).unwrap().0, "m:press");
    assert!(estacion("m:nada", &s(&[])).is_none());
}
