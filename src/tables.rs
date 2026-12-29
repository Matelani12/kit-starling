//! Mesas en el servidor: contenedores, reglas de ranura, resultado y gasto. Las pantallas están en `screens.rs`.
use crate::core::{worktable, data::DATA, recipes::{self, Item, Msg, Outcome, Station}, short};
use crate::{screens, nbt::{self, Get}, stack::{self, HostTags}};
use mod_api::{BlockClick, HostSide, InteractionResult, UseWithoutItemEvent, 
    BlockPart, HostTransaction, HostBlockStates, BlockEntityPart, BlockEntityScope, BlockEntityView, Host, Identifier, ItemStack, LevelRandomHost, MenuButtonEvent, MenuContainer, MenuPart, MenuSlotChangedEvent, MenuSlotRulesEvent, MenuSlotTakeEvent,
    MenuSlotWrite, ModContainer, ModContainerInsertRule, PreRemoveSideEffectsEvent, Registrar, ServerHost, SoundSource, TagMembers, Tag,
};
use serde_json::Value;

/// Una estación: su menú, sus entradas y los bloques que lo abren con su disposición inicial.
pub struct Bench { pub menu: &'static str, pub inputs: usize, pub blocks: &'static [&'static str] }
pub const STATION: Bench = Bench { menu: "tconstruct:tinker_station", inputs: 3, blocks: &["tinker_station"] };
pub const ANVIL: Bench = Bench { menu: "tconstruct:tinkers_anvil", inputs: 5, blocks: &["tinkers_anvil", "scorched_anvil"] };
pub const WORK: &str = "tconstruct:modifier_worktable";
pub const BUILDER: &str = "tconstruct:part_builder";
/// (bloque, ranuras, etiqueta que admite, tope por ranura, compara también los datos)
pub const CHESTS: &[(&str, usize, &str, u32, bool)] = &[
    ("tinkers_chest", 64, "", 16, false), ("part_chest", 256, "tconstruct:chest_parts", 8, true), ("cast_chest", 256, "tconstruct:casts", 4, false),
];
/// Botón que solo se traga el clic (barras de desplazamiento).
pub const NOTHING: i32 = 9999;
const NAME: &str = "tc_name";
const PATTERN: &str = "tc_pattern";

/// Un hueco de una disposición.
pub fn slot_of(layout: &'static Value, i: usize) -> Option<&'static Value> {
    if i == 0 { layout.get("tool_slot").filter(|v| v.is_object()) } else { layout["input_slots"].get(i - 1) }
}
/// Disposiciones de una mesa: la suya primero y las herramientas por orden.
pub fn layouts(block: &str, inputs: usize) -> Vec<&'static Value> {
    let main = DATA.layouts.get(short(block)).or_else(|| DATA.layouts.get("tinker_station"));
    let mut rest: Vec<(i64, &String, &Value)> = DATA.layouts.iter().filter(|(_, v)| v["sortIndex"].is_i64() && v["input_slots"].as_array().is_some_and(|a| a.len() <= inputs)).map(|(k, v)| (v["sortIndex"].as_i64().unwrap_or(0), k, v)).collect();
    rest.sort_by_key(|e| (e.0, e.1));
    main.into_iter().chain(rest.into_iter().map(|e| e.2)).collect()
}
pub fn accepts(layout: &'static Value, i: usize, item: &Item, tags: &dyn crate::core::tool::Tags) -> bool {
    slot_of(layout, i).is_some_and(|s| s.get("filter").is_none_or(|f| recipes::matches(f, &Item { count: 99, ..item.clone() }, tags)))
}

/// Primer objeto de una salida, también cuando es una etiqueta.
pub fn output_stack(host: &dyn Host, v: &Value, count: u32) -> Option<ItemStack> {
    let (id, tag, _) = recipes::output(v)?;
    let id = Identifier::parse(id).ok()?;
    let key = if tag {
        let t = host.tags().key(&id)?;
        match host.tags().items(t.typed()) { TagMembers::Members(v) => crate::core::represent(v.iter().filter_map(|k| Some((k.id(host)?.to_owned(), *k))))?.1, _ => return None }
    } else { host.item_key(&id)? };
    let mut s = ItemStack::of(key);
    s.set_count(count).ok()?;
    Some(s)
}
/// Lo que da la estación con esas ranuras.
pub fn station_result(host: &dyn Host, slots: &[Option<ItemStack>]) -> Result<Option<(Outcome, ItemStack)>, Msg> {
    let items: Vec<Option<Item>> = slots.iter().map(|s| s.as_ref().and_then(|s| stack::item(host, s))).collect();
    let Some(out) = recipes::station(&Station { tool: items[0].as_ref(), inputs: &items[1..] }, &HostTags(host))? else { return Ok(None) };
    let id = short(&out.tool.id).to_owned();
    // la misma herramienta conserva nombre, encantamientos y todo lo demás
    let base = slots[0].clone().filter(|s| s.item().id(host).map(short) == Some(id.as_str())).or_else(|| Some(ItemStack::of(host.item_key(&Identifier::parse(&format!("tconstruct:{id}")).ok()?)?)));
    let Some(mut s) = base else { return Ok(None) };
    stack::write(host, &mut s, &out.tool);
    let _ = s.set_count(out.count.max(1));
    if stack::max_damage(&s).is_some() { s.set_damage(out.damage.max(0) as u32); }
    Ok(Some((out, s)))
}
fn named(s: &mut ItemStack, name: &str) {
    let name = name.trim();
    if !name.is_empty() { let _ = s.apply_components(&nbt::comp([("minecraft:custom_name", nbt::s(name))])); }
}

/// Los patrones del constructor de piezas con lo que hay puesto.
pub fn builder_patterns(host: &dyn Host, slots: &[Option<ItemStack>]) -> (Vec<recipes::Pattern>, Option<Item>, Option<Item>) {
    let pattern = slots[0].as_ref().and_then(|s| stack::item(host, s));
    let input = slots[1].as_ref().and_then(|s| stack::item(host, s));
    let list = pattern.as_ref().map(|p| recipes::patterns(p, input.as_ref(), &HostTags(host))).unwrap_or_default();
    (list, pattern, input)
}
struct Built { out: recipes::PartOutcome, stack: ItemStack }
fn builder_result(host: &dyn Host, slots: &[Option<ItemStack>], wanted: &str) -> (Option<usize>, Option<Built>) {
    let (list, pattern, input) = builder_patterns(host, slots);
    let Some(at) = list.iter().position(|p| p.id == wanted) else { return (None, None) };
    let built = pattern.and_then(|p| recipes::build_part(&list[at], input.as_ref(), &p, &HostTags(host))).and_then(|out| {
        let mut s = output_stack(host, &out.output, out.count)?;
        if let Some(m) = &out.material { stack::part(&mut s, m); }
        Some(Built { out, stack: s })
    });
    (Some(at), built)
}

type View<'a> = BlockEntityView<'a>;
fn slots_of(view: &View<'_>, n: usize) -> Vec<Option<ItemStack>> { (0..n as u32).map(|i| view.item_slot(i).and_then(|s| s.to_owned())).collect() }
fn text_of(view: &View<'_>, key: &str) -> String { view.nbt().str(key).unwrap_or_default() }
/// Lee del bloque lo que las recetas necesitan, sin quedarse con él.
fn read(subject: &mut BlockEntityScope<'_>, n: usize, key: &str) -> Option<(Vec<Option<ItemStack>>, String)> { subject.with_view(|v| (slots_of(&v, n), text_of(&v, key))) }
fn take(slots: &mut [Option<ItemStack>], i: usize, n: u32) { if n > 0 { slots[i] = slots[i].take().and_then(|s| s.shrink(n)); } }
fn store(subject: &mut BlockEntityScope<'_>, slots: Vec<Option<ItemStack>>) {
    subject.with_view(|mut v| for (i, s) in slots.into_iter().enumerate() { if let Err(e) = v.set_item_slot(i as u32, s) { log::error!("mesa, ranura {i}: {e:?}"); } });
}
fn give(subject: &mut BlockEntityScope<'_>, uuid: u128, stack: ItemStack) {
    let host = subject.host();
    let Some(p) = host.player(uuid) else { return };
    if let Ok(Some(rest)) = p.give_stack(host, stack) { let _ = p.drop_stack(host, rest, false); }
}
fn sound(subject: &mut BlockEntityScope<'_>, id: &str) {
    let Some((level, p)) = subject.with_view(|v| (v.level(), v.position())) else { return };
    level.play_sound(subject.host(), id, [f64::from(p[0]) + 0.5, f64::from(p[1]) + 0.5, f64::from(p[2]) + 0.5], SoundSource::Blocks, 1.0, 1.0, None);
}
/// El bloque del menú visto desde un anfitrión cualquiera.
fn entity(host: &dyn Host, player: Option<u128>, pos: Option<[i32; 3]>) -> Option<mod_api::BlockEntityRef> {
    host.block_entity(host.player(player?)?.level(host)?, pos?)
}

/// Cambia un dato del menú; un hueco que aún no existe no se crea solo.
fn datum(v: &mut View<'_>, i: usize, x: i32) {
    let mut d = v.data_slots().to_vec();
    d.resize(d.len().max(i + 1), 0);
    d[i] = x;
    v.set_data_slots(&d);
}
struct StationMenu(&'static Bench);
impl StationMenu {
    fn refresh(&self, subject: &mut BlockEntityScope<'_>) {
        let n = self.0.inputs + 1;
        let Some((slots, name)) = read(subject, n, NAME) else { return };
        let out = station_result(subject.host(), &slots).ok().flatten().map(|(_, mut s)| { named(&mut s, &name); s });
        subject.with_view(|mut v| { let _ = v.set_item_slot(n as u32, out); });
    }
}
#[mod_api::sunrise_part]
impl MenuPart for StationMenu {
    fn menu_transfer(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuTransferEvent<'_>) -> Option<mod_api::RecipeTransferResult> { transfer(host, event) }
    /// `Cancel` lo acepta; sin eso el botón no llega a `menu_button`.
    fn menu_button_valid(&self, _: &dyn Host, event: &mut mod_api::MenuButtonValidEvent<'_>) -> mod_api::Flow { if event.id >= 0 { mod_api::Flow::Cancel } else { mod_api::Flow::Continue } }
    fn menu_slot_changed(&self, host: &mut dyn ServerHost, event: &mut MenuSlotChangedEvent<'_>) {
        let n = self.0.inputs + 1;
        let slots: Vec<_> = (0..n).map(|i| event.context.slot(MenuContainer::Main, i)).collect();
        let name = entity(host, event.context.player, event.context.pos).and_then(|e| e.data(host)).and_then(|c| c.str(NAME)).unwrap_or_default();
        let out = station_result(host, &slots).ok().flatten().map(|(_, mut s)| { named(&mut s, &name); s });
        event.outputs.push(MenuSlotWrite::new(MenuContainer::Main, n, out));
    }
    fn menu_slot_take(&self, event: &mut MenuSlotTakeEvent<'_>) {
        let n = self.0.inputs + 1;
        if event.slot != n { return; }
        let Some((mut slots, _)) = read(&mut event.subject, n, NAME) else { return };
        let Ok(Some((out, _))) = station_result(event.subject.host(), &slots) else { return };
        let back: Vec<ItemStack> = { let host = event.subject.host(); out.take.iter().enumerate().filter(|(_, n)| **n > 0).filter_map(|(i, n)| output_stack(host, &Value::String(emptied(host, slots[i + 1].as_ref()?)?.into()), *n)).collect() };
        for s in back { give(&mut event.subject, event.player, s); }
        take(&mut slots, 0, out.take_tool);
        for (i, c) in out.take.iter().enumerate() { take(&mut slots, i + 1, *c); }
        store(&mut event.subject, slots);
        event.subject.with_view(|mut v| { v.set_nbt(NAME.into(), None); });
        for (id, c) in &out.give {
            if let Some(s) = output_stack(event.subject.host(), &Value::String(id.clone()), *c) { give(&mut event.subject, event.player, s); }
        }
        sound(&mut event.subject, if self.0.inputs > 3 { "minecraft:block.anvil.use" } else { "tconstruct:saw" });
        self.refresh(&mut event.subject);
    }
    fn menu_button(&self, event: &mut MenuButtonEvent<'_>) {
        let id = event.context.id;
        if id < 0 || id as usize >= layouts(event.block.unwrap_or(""), self.0.inputs).len() { return; }
        event.subject.with_view(|mut v| { datum(&mut v, 0, id); });
    }
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main || event.slot > self.0.inputs { return; }
        let Some(e) = entity(host, event.context.player, event.context.pos) else { return };
        let block = e.kind(host).and_then(|k| k.id(host).map(str::to_owned)).unwrap_or_default();
        let at = e.data_slots(host).and_then(|d| d.first().copied()).unwrap_or(0).max(0) as usize;
        let Some(layout) = layouts(&block, self.0.inputs).get(at).copied() else { return };
        event.may_place = stack::item(host, event.stack).is_some_and(|i| accepts(layout, event.slot, &i, &HostTags(host)));
    }
}

/// Lo que la mesa de modificadores ofrece con esas ranuras y, si hay uno elegido, lo que sale.
pub struct Worked { pub found: Option<worktable::Found>, pub result: Result<Option<(worktable::Work, ItemStack)>, Msg> }
pub fn work(host: &dyn Host, slots: &[Option<ItemStack>], chosen: i32) -> Worked {
    let items: Vec<Option<Item>> = slots.iter().map(|s| s.as_ref().and_then(|s| stack::item(host, s))).collect();
    let none = Worked { found: None, result: Ok(None) };
    let (Some(tool), Some(first)) = (&items[0], &slots[0]) else { return none };
    let tags = HostTags(host);
    let Some(f) = worktable::find(tool, &items[1..], &tags) else { return none };
    let id = usize::try_from(chosen).ok().and_then(|i| f.options.get(i)).map(|m| m.0.clone());
    let result = match id.map(|id| worktable::result(&f, tool, &items[1..], &id, &tags)) {
        Some(Ok(Some(w))) => Ok(match &w.made {
            worktable::Made::Tool(t) => { let mut s = first.clone(); stack::write(host, &mut s, t); Some(s) }
            worktable::Made::Crystal(m, n) => crate::crystals::crystal(host, m, *n),
        }.map(|s| (w, s))),
        Some(Err(m)) => Err(m),
        _ => Ok(None),
    };
    Worked { found: Some(f), result }
}
/// Lo que deja un cubo o una botella al gastarse.
fn emptied(host: &dyn Host, s: &ItemStack) -> Option<&'static str> {
    let id = s.item().id(host)?;
    if id.ends_with("_bucket") { Some("minecraft:bucket") } else if (id.ends_with("_bottle") && id != "minecraft:glass_bottle" && id != "minecraft:experience_bottle") || id == "minecraft:dragon_breath" || id == "minecraft:potion" { Some("minecraft:glass_bottle") } else { None }
}
struct WorkMenu;
impl WorkMenu {
    fn refresh(subject: &mut BlockEntityScope<'_>, chosen: i32) {
        let Some((slots, _)) = read(subject, 3, NAME) else { return };
        let out = work(subject.host(), &slots, chosen).result.ok().flatten().map(|r| r.1);
        subject.with_view(|mut v| { let _ = v.set_item_slot(3, out); datum(&mut v, 0, chosen); });
    }
}
#[mod_api::sunrise_part]
impl MenuPart for WorkMenu {
    fn menu_transfer(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuTransferEvent<'_>) -> Option<mod_api::RecipeTransferResult> { transfer(host, event) }
    fn menu_button_valid(&self, _: &dyn Host, event: &mut mod_api::MenuButtonValidEvent<'_>) -> mod_api::Flow { if event.id >= 0 { mod_api::Flow::Cancel } else { mod_api::Flow::Continue } }
    /// Cualquier cambio suelta lo elegido, como el original.
    fn menu_slot_changed(&self, host: &mut dyn ServerHost, event: &mut MenuSlotChangedEvent<'_>) {
        if let Some(e) = entity(host, event.context.player, event.context.pos) { let _ = e.set_data_slots(host, vec![-1]); }
        event.outputs.push(MenuSlotWrite::new(MenuContainer::Main, 3, None));
    }
    fn menu_slot_take(&self, event: &mut MenuSlotTakeEvent<'_>) {
        if event.slot != 3 { return; }
        let Some((mut slots, _)) = read(&mut event.subject, 3, NAME) else { return };
        let chosen = event.subject.with_view(|v| v.data_slots().first().copied()).flatten().unwrap_or(-1);
        let Ok(Some((w, _))) = work(event.subject.host(), &slots, chosen).result else { return };
        let mut back = vec![];
        {
            let host = event.subject.host();
            for (i, n) in w.take.iter().enumerate() { if *n > 0 && let Some(id) = slots[i + 1].as_ref().and_then(|s| emptied(host, s)) { back.extend(output_stack(host, &Value::String(id.into()), *n)); } }
            for (id, n) in &w.give { back.extend(output_stack(host, &Value::String(id.clone()), *n)); }
            if let Some(m) = &w.crystal { back.extend(crate::crystals::crystal(host, m, 1)); }
            if let (Some(rest), Some(old)) = (&w.rest, &slots[0]) { back.extend(unenchanted(host, old, rest)); }
        }
        take(&mut slots, 0, w.take_tool);
        for (i, n) in w.take.iter().enumerate() { take(&mut slots, i + 1, *n); }
        store(&mut event.subject, slots);
        for s in back { give(&mut event.subject, event.player, s); }
        sound(&mut event.subject, "tconstruct:saw");
        Self::refresh(&mut event.subject, -1);
    }
    fn menu_button(&self, event: &mut MenuButtonEvent<'_>) { let id = event.context.id; if (0..NOTHING).contains(&id) { Self::refresh(&mut event.subject, id); } }
}
fn unenchanted(host: &dyn Host, old: &ItemStack, rest: &[(String, i64)]) -> Option<ItemStack> {
    let book = old.item().id(host) == Some("minecraft:enchanted_book");
    if book && rest.is_empty() { return output_stack(host, &Value::String("minecraft:book".into()), 1); }
    let mut s = old.clone();
    s.set_count(1).ok()?;
    let map = Tag::Compound(rest.iter().map(|(k, l)| (k.as_str().into(), Tag::Int(*l as i32))).collect());
    s.apply_components(&nbt::comp([(if book { "minecraft:stored_enchantments" } else { "minecraft:enchantments" }, map)])).ok()?;
    Some(s)
}

struct BuilderMenu;
impl BuilderMenu {
    fn refresh(subject: &mut BlockEntityScope<'_>) {
        let Some((slots, want)) = read(subject, 2, PATTERN) else { return };
        let (at, built) = builder_result(subject.host(), &slots, &want);
        subject.with_view(|mut v| { let _ = v.set_item_slot(2, built.map(|b| b.stack)); datum(&mut v, 0, at.map_or(-1, |a| a as i32)); });
    }
}
#[mod_api::sunrise_part]
impl MenuPart for BuilderMenu {
    fn menu_transfer(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuTransferEvent<'_>) -> Option<mod_api::RecipeTransferResult> { transfer(host, event) }
    /// `Cancel` lo acepta; sin eso el botón no llega a `menu_button`.
    fn menu_button_valid(&self, _: &dyn Host, event: &mut mod_api::MenuButtonValidEvent<'_>) -> mod_api::Flow { if event.id >= 0 { mod_api::Flow::Cancel } else { mod_api::Flow::Continue } }
    fn menu_slot_changed(&self, host: &mut dyn ServerHost, event: &mut MenuSlotChangedEvent<'_>) {
        let slots: Vec<_> = (0..2).map(|i| event.context.slot(MenuContainer::Main, i)).collect();
        let e = entity(host, event.context.player, event.context.pos);
        let want = e.and_then(|e| e.data(host)).and_then(|c| c.str(PATTERN)).unwrap_or_default();
        let (at, built) = builder_result(host, &slots, &want);
        if let Some(e) = e { let mut d = e.data_slots(host).map(|d| d.to_vec()).unwrap_or_default(); d.resize(d.len().max(1), 0); d[0] = at.map_or(-1, |a| a as i32); let _ = e.set_data_slots(host, d); }
        event.outputs.push(MenuSlotWrite::new(MenuContainer::Main, 2, built.map(|b| b.stack)));
    }
    fn menu_slot_take(&self, event: &mut MenuSlotTakeEvent<'_>) {
        if event.slot != 2 { return; }
        let Some((mut slots, want)) = read(&mut event.subject, 2, PATTERN) else { return };
        let (_, Some(Built { out, .. })) = builder_result(event.subject.host(), &slots, &want) else { return };
        take(&mut slots, 0, u32::from(out.take_pattern));
        take(&mut slots, 1, out.take);
        store(&mut event.subject, slots);
        if let Some(s) = out.leftover.and_then(|(v, n)| output_stack(event.subject.host(), &v, n)) { give(&mut event.subject, event.player, s); }
        sound(&mut event.subject, "tconstruct:saw");
        Self::refresh(&mut event.subject);
    }
    fn menu_button(&self, event: &mut MenuButtonEvent<'_>) {
        let Some((slots, old)) = read(&mut event.subject, 2, PATTERN) else { return };
        let (list, _, _) = builder_patterns(event.subject.host(), &slots);
        let Some(p) = usize::try_from(event.context.id).ok().and_then(|i| list.get(i)) else { return };
        // el mismo botón otra vez lo suelta, como el original
        let next = (p.id != old).then(|| nbt::s(p.id));
        event.subject.with_view(|mut v| { v.set_nbt(PATTERN.into(), next); });
        Self::refresh(&mut event.subject);
    }
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main || event.slot > 1 { return; }
        let is = event.stack.item().id(host).is_some_and(|id| crate::core::tool::Tags::has(&HostTags(host), id, "tconstruct:patterns"));
        event.may_place = is == (event.slot == 0);
    }
}

/// Cofres: qué admite cada uno, y un solo montón de cada cosa en los que crecen.
struct ChestMenu(usize);
#[mod_api::sunrise_part]
impl MenuPart for ChestMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main { return; }
        let (_, slots, tag, max, components) = CHESTS[self.0];
        event.max_stack = event.max_stack.min(max);
        if tag.is_empty() { return; }
        let ok = event.stack.item().id(host).is_some_and(|id| crate::core::tool::Tags::has(&HostTags(host), id, tag));
        let same = |s: &ItemStack| s.same_item(event.stack) && (!components || s.same_components(event.stack));
        event.may_place = ok && (0..slots).filter(|i| *i != event.slot).all(|i| event.context.slot(MenuContainer::Main, i).is_none_or(|s| !same(&s)));
    }
}

/// Al romper una mesa cae lo que tenía dentro, menos el resultado sin recoger.
struct Table(usize);
#[mod_api::sunrise_part]
impl BlockPart for Table {
    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> { open(host, event.click) }
}
/// Solo los bloques con clase de menú en vanilla abren el suyo al usarlos; los demás lo piden aquí.
pub fn open(host: HostSide<'_>, c: &BlockClick<'_>) -> Option<InteractionResult> {
    if let HostSide::Server(h) = host {
        let h = &mut *h;
        let p = h.player(c.player)?;
        let e = h.block_entity(p.level(h)?, c.pos)?;
        if let Err(e) = p.open_menu(h, e) { log::error!("menú en {:?}: {e:?}", c.pos); }
        let id = p.level(h).and_then(|l| l.block_state(h, c.pos)).and_then(|s| s.block().id(h)).unwrap_or("").to_owned();
        crate::treasure::opened(h, p, &id);
    }
    Some(InteractionResult::Success)
}
#[mod_api::sunrise_part]
impl BlockEntityPart for Table {
    fn pre_remove_side_effects(&self, _level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        event.effects.set_keep_contents(true);
        for i in 0..self.0 as u32 { let _ = event.effects.drop_slot(event.entity.item_slot(i).and_then(|s| s.to_owned())); }
    }
}

/// Lo que hay que poner en una ranura: cuál, qué vale, cuánto hace falta y cuánto cabe aprovechar.
/// `fits` dice cuántos objetos de esa pila hacen falta, si vale.
struct Want { slot: usize, fits: Box<dyn Fn(&dyn Host, &ItemStack) -> Option<u32>>, most: u32 }
/// Una receta por el nombre que lleva en JEI, que a veces añade un tramo: `(tipo, receta, tramo)`.
fn recipe(kinds: &[&'static str], id: &str) -> Option<(&'static str, &'static Value, String)> {
    let id = id.strip_prefix("tconstruct:").unwrap_or(id);
    let find = |id: &str| kinds.iter().find_map(|k| DATA.recipes.get(&format!("tconstruct:{k}"))?.get(id).map(|r| (*k, r)));
    find(id).map(|(k, r)| (k, r, String::new())).or_else(|| { let (a, b) = id.rsplit_once('/')?; find(a).map(|(k, r)| (k, r, b.to_owned())) })
}
fn wants(menu: &str, block: &str, id: &str) -> Option<(Vec<Want>, Option<i32>, Option<String>)> {
    let ing = |slot: usize, v: &'static Value| Want { slot, most: 64, fits: Box::new(move |h, s| stack::item(h, s).is_some_and(|i| recipes::matches(v, &Item { count: 99, ..i }, &HostTags(h))).then(|| recipes::needed(v))) };
    let named = |slot: usize, id: &'static str| Want { slot, most: 64, fits: Box::new(move |h, s| (s.item().id(h) == Some(id)).then_some(1)) };
    let list = |v: &'static Value| v.as_array().map_or(&[][..], |a| &a[..]);
    if menu == BUILDER {
        let (kind, r, rest) = recipe(&["part_builder", "item_part_builder", "part_builder_recycling", "part_builder_tool_recycling"], id)?;
        let mut out = vec![ing(0, if kind.ends_with("recycling") { &r["pattern"] } else { &r["pattern_item"] })];
        let pattern = match kind {
            "part_builder_recycling" => { out.push(ing(1, &r["tool"])); r["results"].as_object()?.keys().find(|k| short(k) == rest)?.clone() }
            "part_builder_tool_recycling" => { out.push(ing(1, &r["tools"])); format!("tconstruct:{rest}") }
            _ => {
                let want = r["pattern"].as_str()?;
                if kind == "part_builder" || r["material"].is_string() {
                    // vale cualquier material con el que salga la pieza
                    out.push(Want { slot: 1, most: 64, fits: Box::new(move |h, s| {
                        let tags = HostTags(h);
                        let i = stack::item(h, s)?;
                        let p = r["pattern_item"].as_array().map_or(Some(&r["pattern_item"]), |a| a.first())?;
                        let id = p["item"].as_str().map(str::to_owned).or_else(|| crate::core::tool::Tags::item_of(&tags, p["tag"].as_str().unwrap_or(""))).unwrap_or_default();
                        let p = Item { id, count: 1, ..Default::default() };
                        recipes::patterns(&p, Some(&i), &tags).iter().find(|x| x.id == want).and_then(|x| recipes::build_part(x, Some(&i), &p, &tags)).map(|o| o.take)
                    }) });
                }
                want.to_owned()
            }
        };
        return Some((out, None, Some(pattern)));
    }
    if menu == WORK {
        let (kind, r, _) = recipe(&["enchantment_converting", "extract_modifier", "modifier_set_worktable", "modifier_sorting", "remove_modifier", "toggle_interaction"], id)?;
        let mut out = vec![match kind {
            "enchantment_converting" => Want { slot: 0, most: 1, fits: Box::new(move |h, s| stack::item(h, s).is_some_and(|i| !i.enchants.is_empty() && (i.id == "minecraft:enchanted_book") == (r["match_book"] == true)).then_some(1)) },
            "modifier_sorting" => Want { slot: 0, most: 1, fits: Box::new(|h, s| stack::item(h, s).is_some_and(|i| i.tool.is_some()).then_some(1)) },
            _ => Want { most: recipes::needed(&r["tools"]), ..ing(0, &r["tools"]) },
        }];
        out.extend(worktable::ings(r).iter().enumerate().map(|(i, v)| ing(i + 1, v)));
        return Some((out, None, None));
    }
    let bench = [&STATION, &ANVIL].into_iter().find(|b| b.menu == menu)?;
    let (kind, r, _) = recipe(&["modifier", "swappable_modifier", "multilevel_modifier", "incremental_modifier", "multilevel_incremental_modifier", "tool_building", "overslime_modifier", "fixed_material_swapping", "material"], id)?;
    let mut out = vec![];
    let mut layout = 0;
    match kind {
        "tool_building" => {
            let id = r["result"].as_str()?;
            let parts: Vec<&'static str> = r["parts_override"].as_array().map_or_else(|| recipes::tool_parts(id), |a| a.iter().filter_map(Value::as_str).collect());
            let extra = list(&r["extra_requirements"]);
            let n = parts.len();
            out.extend(parts.into_iter().enumerate().map(|(i, p)| named(i + 1, p)));
            out.extend(extra.iter().enumerate().map(|(i, v)| ing(n + i + 1, v)));
            let own = r["slot_layout"].as_str().map(short).and_then(|l| DATA.layouts.get(l)).or_else(|| DATA.layouts.get(short(id)));
            layout = own.and_then(|o| layouts(block, bench.inputs).iter().position(|l| std::ptr::eq(*l, o))).unwrap_or(0) as i32;
        }
        "material" => {
            let m = r["material"].as_str()?;
            out.push(Want { slot: 0, most: 1, fits: Box::new(move |h, s| stack::item(h, s).is_some_and(|i| i.damage > 0 && i.tool.is_some_and(|t| t.materials.iter().any(|x| crate::core::data::base_material(x) == crate::core::data::base_material(m)))).then_some(1)) });
            out.push(ing(1, &r["ingredient"]));
        }
        _ => {
            out.push(Want { most: 1, ..ing(0, &r["tools"]) });
            if let Some(i) = r.get("input").or(r.get("ingredient")) { out.push(ing(1, i)); }
            out.extend(list(&r["inputs"]).iter().enumerate().map(|(i, v)| ing(i + 1, v)));
        }
    }
    (out.iter().all(|w| w.slot <= bench.inputs)).then_some((out, Some(layout), None))
}
/// El «+» de un visor de recetas: lleva los ingredientes del inventario a la mesa abierta.
fn transfer(host: &mut dyn ServerHost, event: &mut mod_api::MenuTransferEvent<'_>) -> Option<mod_api::RecipeTransferResult> {
    use mod_api::RecipeTransferResult::*;
    let p = host.player(event.player)?;
    let e = host.block_entity(p.level(host)?, event.pos?)?;
    let block = e.kind(host).and_then(|k| k.id(host).map(str::to_owned)).unwrap_or_default();
    let Some((wants, layout, pattern)) = wants(event.menu, &block, event.recipe) else { return Some(NotIntoMenu) };
    let n = match event.menu { BUILDER => 2, WORK => 3, m => [&STATION, &ANVIL].into_iter().find(|b| b.menu == m)?.inputs + 1 };
    let old: Vec<Option<ItemStack>> = (0..n as u32).map(|i| e.item_slot(host, i).ok().flatten()).collect();
    // lo que está en la mesa cuenta como si estuviera en el inventario, y se mira primero en su propio hueco
    let mut pool: Vec<Option<ItemStack>> = old.clone();
    let bag: Vec<Option<ItemStack>> = p.with_inventory(host, |inv| { (0..36u32).map(|i| inv.get(i).and_then(|s| s.project())).collect() })?;
    pool.extend(bag.iter().cloned());
    let mut new: Vec<Option<ItemStack>> = vec![None; n];
    let mut missing = vec![];
    for (cell, w) in wants.iter().enumerate() {
        let order: Vec<usize> = std::iter::once(w.slot).chain((0..pool.len()).filter(|i| *i != w.slot)).collect();
        let Some((at, min)) = order.into_iter().find_map(|i| { let s = pool[i].as_ref()?; (w.fits)(host, s).filter(|n| s.count() >= *n).map(|n| (i, n)) }) else { missing.push(cell as u32); continue };
        let s = pool[at].take()?;
        let take = if event.max { s.count().min(w.most.max(min)) } else { min };
        let mut put = s.clone();
        let _ = put.set_count(take);
        pool[at] = s.shrink(take);
        new[w.slot] = Some(put);
    }
    if !missing.is_empty() { event.missing_cells.extend(missing); return Some(Missing); }
    if event.dry_run { return Some(Moves); }
    let back: Vec<ItemStack> = pool.iter_mut().take(n).filter_map(Option::take).collect();
    for (i, s) in pool.into_iter().skip(n).enumerate() { if bag[i] != s { let _ = p.set_inventory_slot(host, i as u32, s); } }
    let done = host.transaction(|h, tx| { for (i, s) in new.iter().enumerate() { e.set_item_slot(h, tx, i as u32, s.clone())?; } Ok::<_, mod_api::BlockEntityItemError>(()) });
    if done.is_err() { log::error!("JEI: no se pudo llenar {block}"); }
    for s in back { if let Ok(Some(rest)) = p.give_stack(host, s) { let _ = p.drop_stack(host, rest, false); } }
    if let Some(x) = &pattern { let _ = e.merge_data_quiet(host, nbt::comp([(PATTERN, nbt::s(x))])); }
    let (out, datum) = match event.menu {
        BUILDER => { let (at, b) = builder_result(host, &new, pattern.as_deref().unwrap_or("")); (b.map(|b| b.stack), at.map_or(-1, |a| a as i32)) }
        WORK => (None, -1),
        _ => (station_result(host, &new).ok().flatten().map(|r| r.1), layout.unwrap_or(0)),
    };
    let mut d = e.data_slots(host).map(|d| d.to_vec()).unwrap_or_default();
    d.resize(d.len().max(1), 0);
    d[0] = datum;
    let _ = e.set_data_slots(host, d);
    let _ = host.transaction(|h, tx| e.set_item_slot(h, tx, n as u32, out));
    Some(Moves)
}

/// El nombre escrito en la estación abierta por ese jugador.
pub fn rename(host: &mut dyn ServerHost, player: mod_api::PlayerRef, pos: [i32; 3], name: &str) {
    let Some(e) = player.level(host).and_then(|l| host.block_entity(l, pos)) else { return };
    let kind = e.kind(host).and_then(|k| k.id(host).map(|i| short(i).to_owned())).unwrap_or_default();
    let Some(bench) = [&STATION, &ANVIL].into_iter().find(|b| b.blocks.contains(&kind.as_str())) else { return };
    let open = player.container_menu(host).and_then(|m| m.kind(host)).flatten();
    if open.as_deref() != Some(bench.menu) { return; }
    let name: String = name.chars().filter(|c| !c.is_control() && *c != '§').take(50).collect();
    let _ = e.merge_data_quiet(host, nbt::comp([(NAME, Tag::String(name.as_str().into()))]));
    let n = bench.inputs + 1;
    let slots: Vec<_> = (0..n as u32).map(|i| e.item_slot(host, i).ok().flatten()).collect();
    let out = station_result(host, &slots).ok().flatten().map(|(_, mut s)| { named(&mut s, &name); s });
    let _ = host.transaction(|h, tx| e.set_item_slot(h, tx, n as u32, out));
}

/// El cofre de al lado: el primero que toque la mesa, con sus dos mitades si es doble.
pub fn links(host: &mut dyn ServerHost, event: &mut mod_api::MenuLinksEvent<'_>) {
    let data = match event.menu { BUILDER => 1, screens::CRAFTING => 0, _ => return };
    let Some(level) = host.player(event.player).and_then(|p| p.level(host)) else { return };
    let mut found = 0;
    for d in [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]] {
        let p: [i32; 3] = std::array::from_fn(|i| event.pos[i] + d[i]);
        let Some(kind) = host.block_entity(level, p).and_then(|e| e.kind(host)).and_then(|k| k.id(host).map(str::to_owned)) else { continue };
        let n = match kind.as_str() { "minecraft:chest" | "minecraft:trapped_chest" | "minecraft:barrel" | "minecraft:shulker_box" => 27, "minecraft:dispenser" | "minecraft:dropper" => 9, "minecraft:hopper" => 5, _ => continue };
        found = n;
        let state = level.block_state(host, p);
        let meta = host.block_states();
        let prop = |k: &str| state.and_then(|s| s.property(&meta, k).ok().flatten().map(str::to_owned)).unwrap_or_default();
        let half = prop("type");
        if n == 27 && (half == "left" || half == "right") {
            // la otra mitad está a la derecha de la izquierda, mirando hacia donde mira
            let f = match prop("facing").as_str() { "north" => [0, -1], "south" => [0, 1], "west" => [-1, 0], _ => [1, 0] };
            let side = if half == "left" { [-f[1], f[0]] } else { [f[1], -f[0]] };
            let other = [p[0] + side[0], p[1], p[2] + side[1]];
            // la mitad derecha va primero, como en `ChestBlock`
            if half == "right" { event.links.extend([p, other]); } else { event.links.extend([other, p]); }
            found = 54;
        } else { event.links.push(p); }
        break;
    }
    if let Some(e) = host.block_entity(level, event.pos) { let mut d = e.data_slots(host).map(|d| d.to_vec()).unwrap_or_default(); if d.get(data).copied() != Some(found) { d.resize(d.len().max(data + 1), 0); d[data] = found; let _ = e.set_data_slots(host, d); } }
}

fn container(slots: usize, open: Vec<usize>, rules: Vec<ModContainerInsertRule>, menu: &str) -> ModContainer {
    ModContainer { slots, faces: std::array::from_fn(|_| open.clone()), inputs: open.clone(), outputs: open, insert_rules: rules, menu: Some(menu.to_owned()) }
}
pub fn register(r: &mut dyn Registrar) {
    let mut table = |id: &str, slots: usize, open: Vec<usize>, menu: &str, keep: usize| {
        let block = r.block_key(&format!("tconstruct:{id}"));
        r.block_container(&block, container(slots, open, vec![], menu));
        let kind = r.block_entity_type(id).blocks(&[id]).build();
        if let Err(e) = r.block_entity_part(&kind, Table(keep)) { log::error!("mesa {id}: {e:?}"); }
    };
    table("part_builder", 3 + screens::LINKS, vec![], BUILDER, 2);
    table("modifier_worktable", 4, vec![], WORK, 3);
    table("crafting_station", 10 + screens::LINKS, vec![], screens::CRAFTING, 9);
    for b in [&STATION, &ANVIL] { for id in b.blocks { table(id, b.inputs + 2, vec![], b.menu, b.inputs + 1); } }
    for (id, n, ..) in CHESTS { table(id, *n, (0..*n).collect(), &format!("tconstruct:{id}"), *n); }
    r.menu_part(BUILDER, BuilderMenu);
    r.menu_part(WORK, WorkMenu);
    r.menu_part(STATION.menu, StationMenu(&STATION));
    r.menu_part(ANVIL.menu, StationMenu(&ANVIL));
    for (i, c) in CHESTS.iter().enumerate() { r.menu_part(&format!("tconstruct:{}", c.0), ChestMenu(i)); }
}
