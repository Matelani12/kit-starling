use super::{data::DATA, formula::postfix, tool::*};
use serde_json::json;

/// Etiquetas reales, aplanadas por bin/tagcheck.py.
static TAGS: std::sync::LazyLock<std::collections::HashMap<String, Vec<String>>> =
    std::sync::LazyLock::new(|| serde_json::from_str(&std::fs::read_to_string("/home/user/lab/tags.json").expect("bin/tagcheck.py")).unwrap());
struct T;
impl Tags for T {
    fn has(&self, item: &str, tag: &str) -> bool { TAGS.get(tag).is_some_and(|v| v.iter().any(|i| i == item)) }
    fn fluid(&self, id: &str, tag: &str) -> bool { fluids(tag).iter().any(|f| f == id) }
    fn fluid_of(&self, tag: &str) -> Option<String> { fluids(tag).into_iter().next() }
    fn item_of(&self, tag: &str) -> Option<String> { TAGS.get(tag)?.first().cloned() }
}
fn fluids(tag: &str) -> Vec<String> {
    let (ns, p) = tag.split_once(':').unwrap();
    if ns == "minecraft" { return vec![tag.to_owned()]; }
    let Ok(t) = std::fs::read_to_string(format!("/home/user/tconstruct/data/{ns}/tags/fluid/{p}.json")) else { return vec![] };
    let v: serde_json::Value = serde_json::from_str(&t).unwrap();
    v["values"].as_array().unwrap().iter().filter_map(|e| e.as_str().or(e["id"].as_str())).flat_map(|e| match e.strip_prefix('#') { Some(t) => fluids(t), None => vec![e.to_owned()] }).collect()
}
fn tool(id: &str, m: &[&str], up: &[(&str, f32)]) -> Built {
    build(&Tool { id: id.into(), materials: m.iter().map(|s| format!("tconstruct:{s}")).collect(), upgrades: up.iter().map(|(a, b)| (format!("tconstruct:{a}"), *b)).collect(), ..Default::default() }, &T)
}
fn near(a: f32, b: f32) { assert!((a - b).abs() < 1e-3, "{a} != {b}"); }

/// Pico de cobalto entero, contado a mano con las reglas de `FloatToolStat`.
#[test]
fn cobalt_pickaxe() {
    let b = tool("pickaxe", &["cobalt"; 3], &[]);
    near(b.stat("durability"), 839.0); // 1+0,05 en f32 queda por debajo, y Java también trunca
    near(b.stat("attack_damage"), 2.25 + 0.5 + 0.5); // cabeza + base del pico + `pierce`
    near(b.stat("mining_speed"), 6.5 * 1.05 * 1.24); // `lightweight` 3 multiplica por 1+0,08*3
    assert_eq!(TIERS[b.tier], "minecraft:diamond");
    assert_eq!(b.slots["upgrades"], 3);
    assert_eq!(b.slots["abilities"], 1);
    assert_eq!(b.level("lightweight"), 3.0);
    assert_eq!(b.level("pierce"), 1.0);
}
/// Prisa suma 4 por nivel antes del porcentaje del mango.
#[test]
fn haste_adds_before_percent() {
    let (a, b) = (tool("pickaxe", &["cobalt"; 3], &[]), tool("pickaxe", &["cobalt"; 3], &[("haste", 2.0)]));
    let lw = a.stat("mining_speed") / (6.5 * 1.05);
    near(b.stat("mining_speed"), 14.5 * 1.05 * lw);
}
/// Martillo: cabeza x0,5 y dos placas x0,25, por 4 de durabilidad.
#[test]
fn hammer_scales_parts() {
    let b = tool("sledge_hammer", &["cobalt"; 4], &[]);
    near(b.stat("durability"), (800.0 * 1.05f32 * 4.0).trunc());
    near(b.stat("attack_damage"), (2.25 + 3.0) * 1.35);
}
#[test]
fn slots_and_tier_from_modifiers() {
    assert_eq!(TIERS[tool("pickaxe", &["wood"; 3], &[("netherite", 1.0)]).tier], "minecraft:netherite");
    assert_eq!(tool("pickaxe", &["wood"; 3], &[("draconic", 1.0)]).slots["abilities"], 2);
}
/// `reinforced` 5: 0,025*5*(11-5) = 0,75.
#[test]
fn reinforced_formula() {
    let f = json!([0.025, "$level", "*", 11.0, "$level", "-", "*"]);
    near(postfix(f.as_array().unwrap(), &|_| Some(5.0)).unwrap(), 0.75);
}
/// Toda fórmula del mod usa solo operadores que el intérprete conoce.
#[test]
fn every_formula_parses() {
    fn walk(v: &serde_json::Value, bad: &mut Vec<String>, n: &mut usize) {
        match v {
            serde_json::Value::Object(o) => for (k, x) in o {
                if k == "formula" { if let Some(a) = x.as_array() { *n += 1; if postfix(a, &|_| Some(1.0)).is_none() { bad.push(x.to_string()); } } }
                walk(x, bad, n);
            },
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, bad, n)),
            _ => {}
        }
    }
    let (mut bad, mut n) = (vec![], 0);
    for v in DATA.modifiers.values() { walk(v, &mut bad, &mut n); }
    assert!(n > 20 && bad.is_empty(), "{n} fórmulas, sin entender: {bad:#?}");
}
/// Las definiciones de todas las herramientas dan durabilidad y materiales con sus datos.
#[test]
fn every_tool_builds() {
    let mut bad = vec![];
    for id in DATA.tools.keys() {
        let slots = material_slots(&DATA, id);
        let mats: Vec<String> = slots.iter().map(|(s, _)| DATA.materials.iter().find(|(_, m)| m["stats"].get(s).is_some()).map_or(format!("?{s}"), |(k, _)| k.clone())).collect();
        let b = build(&Tool { id: id.clone(), materials: mats.clone(), ..Default::default() }, &T);
        let ammo = matches!(id.as_str(), "arrow" | "shuriken" | "throwing_axe" | "minotaur_axe");
        if mats.iter().any(|m| m.starts_with('?')) || (!ammo && b.stat("durability") <= 1.0) { bad.push(format!("{id}: {mats:?} {:?}", b.stats)); }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

mod mesas {
    use super::*;
    use crate::core::recipes::*;
    fn it(id: &str, n: u32) -> Item { Item { id: id.into(), count: n, ..Default::default() } }
    fn part(id: &str, m: &str) -> Item { Item { material: Some(format!("tconstruct:{m}")), ..it(&format!("tconstruct:{id}"), 1) } }
    fn pick(damage: i64) -> Item {
        Item { damage, tool: Some(Tool { id: "pickaxe".into(), materials: ["iron", "wood", "wood"].map(|m| format!("tconstruct:{m}")).into(), ..Default::default() }), ..it("tconstruct:pickaxe", 1) }
    }
    fn go(tool: Option<&Item>, inputs: Vec<Option<Item>>) -> Found { station(&Station { tool, inputs: &inputs }, &T) }

    #[test]
    fn builds_a_pickaxe_from_its_parts_in_order() {
        let ok = go(None, vec![Some(part("pick_head", "iron")), Some(part("tool_handle", "wood")), Some(part("tool_binding", "wood")), None]).unwrap().unwrap();
        assert_eq!((ok.tool.id.as_str(), &ok.tool.materials[..], ok.take), ("pickaxe", &pick(0).tool.unwrap().materials[..], vec![1, 1, 1, 0]));
        // en otro orden no es un pico
        assert!(go(None, vec![Some(part("tool_handle", "wood")), Some(part("pick_head", "iron")), Some(part("tool_binding", "wood")), None]).unwrap().is_none());
    }
    #[test]
    fn haste_fills_one_level_and_spends_one_slot() {
        // 45 de redstone por nivel: 30 dejan dos tercios, y el resto no vuelve a gastar ranura
        let a = go(Some(&pick(0)), vec![Some(it("minecraft:redstone", 30)), None, None]).unwrap().unwrap();
        assert_eq!((a.take.clone(), a.tool.extra_slots["upgrades"]), (vec![30, 0, 0], -1));
        near(a.tool.upgrades[0].1, 30.0 / 45.0);
        let mid = Item { tool: Some(a.tool), ..pick(0) };
        let b = go(Some(&mid), vec![Some(it("minecraft:redstone", 64)), None, None]).unwrap().unwrap();
        assert_eq!((b.take, b.tool.extra_slots["upgrades"], b.tool.upgrades[0].1), (vec![15, 0, 0], -1, 1.0));
    }
    #[test]
    fn no_slots_left_is_an_error() {
        let mut p = pick(0);
        p.tool.as_mut().unwrap().extra_slots.insert("upgrades".into(), -3);
        assert_eq!(go(Some(&p), vec![Some(it("minecraft:redstone", 5)), None]).unwrap_err().0, "recipe.tconstruct.modifier.not_enough_slot");
    }
    #[test]
    fn dyes_trims_and_banners() {
        let worn = |id: &str| Item { tool: Some(Tool { id: id.into(), materials: vec!["tconstruct:iron".into(); material_slots(&DATA, id).len()], ..Default::default() }), ..it(&format!("tconstruct:{id}"), 1) };
        // un solo tinte da su color exacto; mezclar conserva el brillo; las herramientas normales no se tiñen
        let a = go(Some(&worn("plate_chestplate")), vec![Some(it("minecraft:red_dye", 5)), None]).unwrap().unwrap();
        assert_eq!((a.tool.data[DYED].as_str(), a.take.clone()), ("11546150", vec![1, 0]));
        let b = go(Some(&Item { tool: Some(a.tool), ..worn("plate_chestplate") }), vec![Some(it("minecraft:blue_dye", 1))]).unwrap().unwrap();
        assert_eq!((mix([0xB02E26, 0x3C44AA].into_iter()).unwrap().to_string(), b.tool.upgrades.len()), (b.tool.data[DYED].clone(), 1));
        assert!(go(Some(&pick(0)), vec![Some(it("minecraft:red_dye", 1))]).unwrap().is_none());
        let t = |m: &str| go(Some(&worn("plate_boots")), vec![Some(it(m, 1)), Some(it("minecraft:coast_armor_trim_smithing_template", 1))]).unwrap().unwrap().tool.data;
        assert_eq!((t("minecraft:diamond")["tconstruct:trim_material"].as_str(), t("tconstruct:sky_slime_crystal")["tconstruct:trim_material"].as_str()), ("minecraft:diamond", "tconstruct:skyslime"));
        assert_eq!(t("minecraft:diamond")["tconstruct:trim_pattern"], "minecraft:coast");
        let flag = Item { banner: Some("creeper=black".into()), ..it("minecraft:red_banner", 1) };
        let c = |clear: bool, f: &Item| go(Some(&worn("plate_shield")), vec![Some(f.clone()), clear.then(|| it("tconstruct:sky_slime_bottle", 1))]).map(|o| o.unwrap().tool.data["tconstruct:banner_patterns"].clone());
        assert_eq!((c(false, &flag).unwrap().as_str(), c(true, &flag).unwrap().as_str(), c(true, &it("minecraft:red_banner", 1)).is_err()), ("base=red;creeper=black", "creeper=black", true));
        // la flecha con poción se vuelve una propia
        let d = go(None, vec![None, Some(Item { potion: Some("minecraft:poison".into()), ..it("minecraft:tipped_arrow", 8) })]).unwrap().unwrap();
        assert_eq!((d.tool.id.as_str(), d.tool.data["tconstruct:tipped"].as_str(), d.take), ("arrow", "minecraft:poison", vec![0, 1]));
    }
    #[test]
    fn repairs_with_the_head_material() {
        // el hierro da 250: un lingote repara un tercio, y las dos piezas de madera (`cultivated` 2) lo doblan: 166
        let a = go(Some(&pick(200)), vec![Some(it("minecraft:iron_ingot", 5)), None]).unwrap().unwrap();
        assert_eq!((a.damage, a.take), (0, vec![2, 0]));
        let b = go(Some(&pick(200)), vec![Some(it("minecraft:iron_ingot", 1)), None]).unwrap().unwrap();
        assert_eq!((b.damage, b.take), (34, vec![1, 0]));
        assert_eq!(go(Some(&pick(0)), vec![Some(it("minecraft:iron_ingot", 1))]).unwrap_err().0, "recipe.tconstruct.tool_repair.fully_repaired");
    }
    #[test]
    fn part_builder_buttons_and_costs() {
        let pattern = it("tconstruct:pattern", 1);
        let planks = it("minecraft:oak_planks", 5);
        let v = patterns(&pattern, Some(&planks), &T);
        let head = v.iter().find(|p| p.id == "tconstruct:pick_head").expect("cabeza de pico");
        assert!(v.windows(2).all(|w| w[0].cost <= w[1].cost));
        let r = build_part(head, Some(&planks), &pattern, &T).unwrap();
        assert_eq!((r.take, r.count, r.material.as_deref()), (2, 1, Some("tconstruct:wood")));
        // el hierro solo se cuela
        assert!(patterns(&pattern, Some(&it("minecraft:iron_ingot", 5)), &T).iter().all(|p| p.id == "tconstruct:arrow_head" || p.kind != "part_builder" || p.recipe["allow_uncraftable"] == true));
    }
    #[test]
    fn swaps_a_part_and_repairs() {
        let r = go(Some(&pick(100)), vec![Some(part("pick_head", "cobalt")), None, None]).unwrap().unwrap();
        assert_eq!((r.tool.materials[0].as_str(), r.damage, r.take), ("tconstruct:cobalt", 0, vec![1, 0, 0]));
    }
}

// ------------------------------------------------------------- fundición
use super::{recipes::Item, smeltery::{self as sm, Fluid}};
fn it(id: &str) -> Item { Item { id: id.into(), count: 1, ..Default::default() } }
fn part(id: &str, m: &str) -> Item { Item { material: Some(format!("tconstruct:{m}")), ..it(id) } }
fn fl(id: &str, n: i64) -> Fluid { Fluid::new(&format!("tconstruct:{id}"), n) }

/// Un lingote son 90 a 800 grados; el mineral en bruto da 4/3 en la fundición y su valor justo en la fundidora.
#[test]
fn melts_iron() {
    let i = sm::melt(&it("minecraft:iron_ingot"), sm::SMELTERY, &T).unwrap();
    assert_eq!((i.output, i.temperature), (fl("molten_iron", 90), 800));
    assert_eq!(sm::melt(&it("minecraft:raw_iron"), sm::SMELTERY, &T).unwrap().output.amount, 120);
    let f = sm::melt(&it("minecraft:raw_iron"), sm::FOUNDRY, &T).unwrap();
    assert_eq!(f.output.amount, 90);
    assert!(!f.byproducts.is_empty());
    // media vida, menos metal; redondeado a la unidad de la receta
    let half = Item { damage: 125, max_damage: 250, ..it("minecraft:iron_pickaxe") };
    assert_eq!(sm::melt(&half, sm::SMELTERY, &T).unwrap().output.amount, 130);
    assert_eq!(sm::melt(&part("tconstruct:pick_head", "cobalt"), sm::SMELTERY, &T).unwrap().output, fl("molten_cobalt", 180));
    assert!(sm::melt(&it("minecraft:stick"), sm::SMELTERY, &T).is_none());
}
#[test]
fn fuels() {
    assert_eq!(sm::fuel("minecraft:lava", &T).unwrap(), sm::Fuel { amount: 50, duration: 100, temperature: 1000, rate: 10 });
    assert_eq!(sm::solid_fuel(1600).unwrap(), sm::Fuel { amount: 0, duration: 400, temperature: 800, rate: 8 });
    assert!(sm::fuel("minecraft:water", &T).is_none());
}
/// Bronce de amatista: 90 de cobre y 100 de amatista dan 90, solo con calor.
#[test]
fn alloying() {
    let list = sm::alloys(&T);
    let all: Vec<usize> = (0..list.len()).collect();
    let mut t = sm::Tank { fluids: vec![fl("molten_copper", 100), fl("molten_amethyst", 100)], capacity: 200, single: false };
    assert!(!sm::alloy_tank(&mut t, &list, &all, 500, &T));
    assert!(sm::alloy_tank(&mut t, &list, &all, 1000, &T));
    assert_eq!(t.fluids, vec![fl("molten_copper", 10), fl("molten_amethyst_bronze", 90)]);
}
#[test]
fn casting() {
    // lingote con molde de oro: el molde queda; de arena: se gasta
    let c = sm::cast(true, Some(&it("tconstruct:ingot_cast")), &fl("molten_iron", 1000), &T).unwrap();
    assert_eq!((c.amount, c.consumed), (90, false));
    assert!(sm::cast(true, Some(&it("tconstruct:ingot_sand_cast")), &fl("molten_iron", 1000), &T).unwrap().consumed);
    // cabeza de pico
    let c = sm::cast(true, Some(&it("tconstruct:pick_head_cast")), &fl("molten_cobalt", 1000), &T).unwrap();
    assert_eq!(c.amount, 180);
    assert_eq!(c.made, sm::Made::Part { id: "tconstruct:pick_head", material: "tconstruct:cobalt".into() });
    // hacer el molde: oro sobre una pieza
    let c = sm::cast(true, Some(&part("tconstruct:pick_head", "wood")), &fl("molten_gold", 1000), &T).unwrap();
    assert!(c.switch && c.consumed && matches!(c.made, sm::Made::Item(v, false) if v == "tconstruct:pick_head_cast"));
    // compuesto: hierro bañado no, piedra con arcilla sí
    let c = sm::cast(true, Some(&part("tconstruct:pick_head", "rock")), &fl("molten_clay", 1000), &T).unwrap();
    assert_eq!(c.made, sm::Made::Part { id: "tconstruct:pick_head", material: "tconstruct:seared_stone".into() });
    // bloque en la cuenca vacía, y cubo en la mesa
    assert_eq!(sm::cast(false, None, &fl("molten_iron", 1000), &T).unwrap().amount, 810);
    assert!(matches!(sm::cast(true, None, &fl("molten_iron", 1000), &T).unwrap().made, sm::Made::Item(v, _) if v == "minecraft:iron_bars"));
    assert!(sm::cast(true, None, &fl("molten_cobalt", 1000), &T).is_none());
    assert_eq!(sm::cast(true, Some(&it("minecraft:bucket")), &fl("molten_iron", 1000), &T).unwrap().made, sm::Made::Filled(sm::Vessel::Item("tconstruct:molten_iron_bucket".into())));
    assert!(sm::cast(false, Some(&it("tconstruct:smeltery_bricks")), &fl("molten_copper", 1000), &T).is_none());
    assert!(matches!(sm::cast(false, Some(&it("tconstruct:seared_bricks")), &fl("molten_copper", 1000), &T).unwrap().made, sm::Made::Item(_, true)));
}
#[test]
fn vessels() {
    assert_eq!(sm::drain_item(&it("minecraft:lava_bucket"), 1000, &T).unwrap(), (Fluid::new("minecraft:lava", 1000), sm::Vessel::Item("minecraft:bucket".into())));
    assert!(sm::drain_item(&it("minecraft:lava_bucket"), 999, &T).is_none());
    assert_eq!(sm::fill_item(&it("tconstruct:copper_can"), &fl("molten_iron", 500), &T).unwrap().0, 90);
    assert!(sm::fill_item(&it("minecraft:bucket"), &Fluid::new("minecraft:water", 1000), &T).is_some());
}

/// Caja de 3x3 por dentro y dos capas, sin esquinas; el controlador en la pared norte.
struct Box3 { corners: bool, hole: Option<sm::Pos>, plug: Option<sm::Pos> }
impl sm::Site for Box3 {
    fn inner(&self, p: sm::Pos) -> bool { self.plug != Some(p) && (self.hole == Some(p) || self.kind(p).is_none()) }
    fn part(&self, p: sm::Pos, r: sm::Role) -> Option<bool> { if self.hole == Some(p) { return None; } self.kind(p).filter(|t| !(*t && r == sm::Role::Floor)) }
}
impl Box3 {
    fn kind(&self, [x, y, z]: sm::Pos) -> Option<bool> {
        let (ex, ez) = (x == 0 || x == 4, z == 0 || z == 4);
        if !(0..=4).contains(&x) || !(0..=4).contains(&z) || !(0..=2).contains(&y) { return None; }
        if y == 0 { return (self.corners || !(ex || ez)).then_some(false); }
        if ex && ez { return self.corners.then_some(false); }
        (ex || ez).then_some([x, y, z] == [0, 1, 2])
    }
}
#[test]
fn structure() {
    let ok = Box3 { corners: false, hole: None, plug: None };
    let (s, _) = sm::detect(&ok, [2, 1, 0], (0, -1), false).unwrap();
    assert_eq!((s.min, s.max, s.tanks.as_slice()), ([0, 0, 0], [4, 2, 4], &[[0, 1, 2]][..]));
    assert_eq!(sm::measure(&s, false), (18, 90 * 12 * 18, 1 + (2 * 6 + 2 * 6 + 9) / 15));
    // la fundidora sí quiere esquinas
    assert_eq!(sm::detect(&ok, [2, 1, 0], (0, -1), true).unwrap_err().key, "invalid_wall_frame");
    let f = Box3 { corners: true, ..ok };
    assert_eq!(sm::detect(&f, [2, 1, 0], (0, -1), true).unwrap().0.max, [4, 2, 4]);
    assert_eq!(sm::detect(&f, [2, 0, 0], (0, -1), true).unwrap().0.min, [0, 0, 0]);
    let e = sm::detect(&Box3 { corners: false, hole: Some([1, 0, 1]), plug: None }, [2, 1, 0], (0, -1), false).unwrap_err();
    assert_eq!((e.key, e.at), ("invalid_floor_block", Some([1, 0, 1])));
    assert_eq!(sm::detect(&Box3 { corners: false, hole: None, plug: Some([2, 1, 1]) }, [2, 1, 0], (0, -1), false).unwrap_err().key, "invalid_inner_block");
}

mod worktable {
    use super::*;
    use crate::core::{recipes::Item, worktable::*};
    fn it(id: &str, n: u32) -> Option<Item> { Some(Item { id: id.into(), count: n, ..Default::default() }) }
    fn pick(up: &[(&str, f32)]) -> Item {
        let t = Tool { id: "pickaxe".into(), materials: vec!["tconstruct:iron".into(); 3], upgrades: up.iter().map(|(a, b)| (format!("tconstruct:{a}"), *b)).collect(), extra_slots: [("upgrades".to_owned(), -1i64)].into(), ..Default::default() };
        Item { id: "tconstruct:pickaxe".into(), count: 1, tool: Some(t), ..Default::default() }
    }
    fn go(i: &Item, l: Option<Item>, r: Option<Item>, id: &str) -> Work {
        let v = [l, r];
        let f = find(i, &v, &T).expect("receta");
        result(&f, i, &v, &format!("tconstruct:{id}"), &T).unwrap().expect("resultado")
    }
    #[test]
    fn sponge_removes_and_returns_the_slot() {
        let w = go(&pick(&[("reinforced", 1.0)]), it("minecraft:wet_sponge", 1), None, "reinforced");
        let Made::Tool(t) = w.made else { panic!() };
        assert!(t.upgrades.is_empty() && t.extra_slots.values().all(|v| *v == 0));
        assert_eq!((w.take, w.give), (vec![1, 0], vec![("minecraft:sponge".to_owned(), 1)]));
    }
    #[test]
    fn extracts_onto_a_crystal() {
        let w = go(&pick(&[("reinforced", 2.0)]), it("tconstruct:sky_slime_crystal", 1), it("minecraft:wet_sponge", 1), "reinforced");
        assert_eq!(w.crystal.as_deref(), Some("tconstruct:reinforced"));
        let Made::Tool(t) = w.made else { panic!() };
        assert_eq!(t.upgrades[0].1, 1.0);
    }
    #[test]
    fn compass_sorts_both_ways_for_free() {
        let p = pick(&[("reinforced", 1.0), ("haste", 1.0), ("sharpness", 1.0)]);
        let order = |w: Work| { let Made::Tool(t) = w.made else { panic!() }; assert!(w.take.iter().all(|n| *n == 0)); t.upgrades.iter().map(|u| u.0.replace("tconstruct:", "")).collect::<Vec<_>>().join(" ") };
        assert_eq!(order(go(&p, it("minecraft:compass", 1), None, "reinforced")), "haste reinforced sharpness");
        assert_eq!(order(go(&p, None, it("minecraft:compass", 1), "reinforced")), "sharpness haste reinforced");
    }
    #[test]
    fn enchantments_become_crystals() {
        let mut b = it("minecraft:enchanted_book", 1).unwrap();
        b.enchants = vec![("minecraft:sharpness".into(), 3), ("minecraft:silk_touch".into(), 1)];
        let v = [it("tconstruct:sky_slime_crystal", 3), it("minecraft:lapis_lazuli", 9)];
        let f = find(&b, &v, &T).unwrap();
        assert_eq!(f.options, vec![("tconstruct:sharpness".to_owned(), 3.0)]);
        let w = result(&f, &b, &v, "tconstruct:sharpness", &T).unwrap().unwrap();
        assert!(matches!(w.made, Made::Crystal(_, 3)) && w.take == [3, 9] && w.take_tool == 1);
        assert!(result(&f, &b, &[it("tconstruct:sky_slime_crystal", 1), it("minecraft:lapis_lazuli", 9)], "tconstruct:sharpness", &T).is_err());
    }
}

/// Metales anunciados por el puente: cantidades y tiempos como los del estaño, y anuncios estropeados.
#[test]
fn announced_metals() {
    use super::{foreign, recipes::Item, smeltery::{self as sm, Fluid}};
    struct W;
    impl Tags for W {
        fn has(&self, item: &str, tag: &str) -> bool { T.has(item, tag) }
        fn fluid(&self, id: &str, tag: &str) -> bool { id == "m:copy" && tag == "c:molten_tin" || T.fluid(id, tag) }
        fn fluid_of(&self, tag: &str) -> Option<String> { T.fluid_of(tag) }
        fn item_of(&self, tag: &str) -> Option<String> { T.item_of(tag) }
    }
    impl foreign::World for W {
        fn item(&self, id: &str) -> bool { !id.ends_with("missing") }
        fn has_fluid(&self, id: &str) -> bool { !id.ends_with("missing") }
    }
    let entry = |id: &str, value: serde_json::Value| json!({"origen": "m", "id": id, "valor": value});
    let good = |n: &str| json!({"items": [format!("m:{n}_ingot")], "formas": {"nugget": format!("m:{n}_nugget"), "ingot": format!("m:{n}_ingot"), "storage_block": format!("m:{n}_block"), "raw_material": format!("m:{n}_raw"), "ore": format!("m:{n}_ore")}, "fundido": {"fluido": format!("m:{n}"), "temperatura": 225}});
    let bad = |fluid: &str, t: serde_json::Value| json!({"items": ["m:x"], "fundido": {"fluido": fluid, "temperatura": t}});
    let mut log = vec![];
    let metals = foreign::read(&[
        entry("lunarium", good("lunarium")),
        entry("tin", good("tin2")),
        entry("hot", bad("m:hot", json!(1_000_000))),
        entry("text", bad("m:text", json!("700"))),
        entry("nofluid", bad("m:missing", json!(500))),
        entry("stolen", bad("minecraft:lava", json!(500))),
        entry("tincopy", bad("m:copy", json!(500))),
        entry("iron_copy", json!({"items": ["minecraft:iron_ingot", "other:thing", "m:missing", 7], "fundido": {"fluido": "m:ironcopy", "temperatura": 500}})),
        entry("twin_a", json!({"items": ["m:shared"], "fundido": {"fluido": "m:a", "temperatura": 500}})),
        entry("twin_b", json!({"items": ["m:shared"], "fundido": {"fluido": "m:b", "temperatura": 500}})),
        entry("same_a", json!({"items": ["m:sa"], "fundido": {"fluido": "m:one", "temperatura": 500}})),
        entry("same_b", json!({"items": ["m:sb"], "fundido": {"fluido": "m:one", "temperatura": 500}})),
        entry("two_forms", json!({"formas": {"nugget": "m:t", "storage_block": "m:t"}, "fundido": {"fluido": "m:t", "temperatura": 500}})),
        entry("junk", json!(3)),
        json!({"origen": "puente", "id": "tagged", "valor": {"items": ["minecraft:iron_ingot"]}}),
        entry("tagged", json!({"fundido": {"fluido": "m:tagged", "temperatura": 500}})),
    ], &W, &mut log);
    let names: Vec<&str> = metals.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["iron_copy", "lunarium", "tagged", "twin_a", "twin_b", "two_forms"], "{log:?}");
    for m in &metals { if m.name != "lunarium" { assert!(m.inputs.is_empty(), "{m:?} {log:?}"); } }
    assert!(log.iter().any(|l| l.contains("minecraft:iron_ingot ya se funde")), "{log:?}");
    foreign::set(metals);
    // contra las recetas de estaño del mod, que están a 225 grados
    for (mine, tin) in [("nugget", "nugget"), ("ingot", "ingot"), ("block", "block"), ("raw", "raw"), ("ore", "ore_singular")] {
        let r = &super::data::DATA.recipes[if matches!(mine, "raw" | "ore") { "tconstruct:ore_melting" } else { "tconstruct:melting" }][format!("smeltery/melting/metal/tin/{tin}").as_str()];
        for rate in [sm::MELTER, sm::SMELTERY] {
            let got = sm::melt(&Item { id: format!("m:lunarium_{mine}"), count: 1, ..Default::default() }, rate, &T).unwrap();
            let base = r["result"]["amount"].as_i64().unwrap();
            let want = if r["rate"] == "metal" { base * rate.0 / 9 } else { base };
            assert_eq!((got.output.amount, got.time, got.temperature), (want, r["time"].as_i64().unwrap(), 225), "{mine}");
        }
    }
    let f = Fluid::new("m:lunarium", 810);
    let mold = |id: &str| Item { id: id.into(), count: 1, ..Default::default() };
    for (cast, amount, time, consumed) in [("tconstruct:ingot_cast", 90, 39, false), ("tconstruct:nugget_cast", 10, 13, false), ("tconstruct:ingot_sand_cast", 90, 39, true), ("tconstruct:nugget_red_sand_cast", 10, 13, true)] {
        let c = sm::cast(true, Some(&mold(cast)), &f, &T).unwrap_or_else(|| panic!("{cast}"));
        assert_eq!((c.amount, c.time, c.consumed), (amount, time, consumed), "{cast}");
    }
    let block = sm::cast(false, None, &f, &T).unwrap();
    assert_eq!((block.amount, block.time), (810, 117));
    assert!(sm::cast(true, None, &f, &T).is_none());
    foreign::set(vec![]);
}

/// Qué objeto representa a una etiqueta: igual en cualquier orden de carga, y antes el mod preferido.
#[test]
fn pick_does_not_depend_on_order() {
    use super::{represent, prefer};
    let chosen = |ids: &[&str]| { let mut v: Vec<_> = ids.iter().map(|i| (i.to_string(), ())).collect(); let a = represent(v.clone()); v.reverse(); assert_eq!(a, represent(v)); a.map(|p| p.0) };
    assert_eq!(chosen(&["zinc:tin", "alfa:tin"]).as_deref(), Some("alfa:tin"));
    assert_eq!(chosen(&["alfa:tin", "tconstruct:tin", "minecraft:tin"]).as_deref(), Some("minecraft:tin"));
    assert_eq!(chosen(&["tconstruct:flowing_molten_tin", "tconstruct:molten_tin"]).as_deref(), Some("tconstruct:molten_tin"));
    assert_eq!(chosen(&[]), None);
    prefer(vec!["pick_test".into()]);
    assert_eq!(chosen(&["minecraft:tin", "pick_test:tin"]).as_deref(), Some("pick_test:tin"));
    prefer(vec![]);
}
