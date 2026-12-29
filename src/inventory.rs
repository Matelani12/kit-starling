//! Inventarios dentro de una herramienta: bolsillos, cinturón, correa de escudo, mangas y carcajes.
//! Lo guardado va en `custom_data.tc_inv`, una lista por clave; el menú es almacenamiento pasajero que se copia a la herramienta en cada cambio.
use crate::core::{tool::Tags};
use crate::effects::{body, facts, later, lock, ranged, sound, Facts, Gear, Module};
use crate::nbt::{self, Get};
use crate::stack::{self, HostTags, BAG};
use crate::tooltip::{modifier_name, tr};
use mod_api::{
    ClickAction, ClientHost, Compound, DrawContext, Flow, Hand, Host, HostSide, HostTransaction as _, ItemPlace, ItemResource, ItemStack, ItemStackedOnOtherEvent, JavaString, Identifier, KeyRegistration, MenuContainer, MenuPart, MenuScreen, MenuScreenFrame,
    MenuScreenLayout, MenuScreenOpen, ModKeyMappingRef, ModMenuOpen, PayloadId, PlayerRef, RecipeInput, Registrar, ScreenSlot, ServerHost, StackedOnOtherDirection, Tag, Text, ToServer, Wire,
};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex, OnceLock}};

const MENU: &str = "tconstruct:tool_inventory";
/// Casillas que declara el menú; ninguna combinación del original pasa de aquí con sus ranuras normales.
const MAX: usize = 54;
const TRICK: &str = "tconstruct:trick_quiver_selected";
pub const SLEEVE: &str = "tconstruct:sleeves_selected";

/// Las casillas que aporta un modificador.
#[derive(Clone, Debug)]
pub struct Bag { pub modifier: String, key: String, pub slots: usize, limit: u32, pattern: Option<String>, filter: Value, quiver: bool, pub output: bool, tool: String, ballista: bool }
fn bag(g: &Gear, m: &Module<'_>) -> Option<Bag> {
    if !matches!(m.kind, "inventory" | "quiver_inventory" | "smelting") { return None; }
    Some(Bag {
        modifier: m.id.to_owned(), key: m.json["key"].as_str().unwrap_or(m.id).to_owned(), slots: m.leveled("slots", m.level, 0.0).max(0.0) as usize, limit: m.leveled("limit", m.level, 64.0).clamp(1.0, 64.0) as u32,
        pattern: m.json["pattern"].as_str().map(str::to_owned), filter: m.json["filter"].clone(), quiver: m.kind == "quiver_inventory", output: false, tool: g.item.clone(), ballista: g.built.flags.contains_key("tconstruct:ballista"),
    }).filter(|b| b.slots > 0)
}
/// En el orden del original: el último modificador va primero.
pub fn bags(g: &Gear, f: &Facts) -> Vec<Bag> {
    let mut all: Vec<Bag> = g.modules(f).filter_map(|m| bag(g, &m)).collect();
    all.reverse();
    // el horno de bolsillo tiene además las casillas de lo cocinado, de donde solo se saca
    for i in (0..all.len()).rev() {
        if all[i].modifier != "tconstruct:smelting" { continue; }
        let mut out = all[i].clone();
        (out.key, out.pattern, out.output) = ("tconstruct:smelting_output".into(), Some("tconstruct:result".into()), true);
        all.insert(i + 1, out);
    }
    all
}
pub fn bag_of(g: &Gear, f: &Facts, modifier: &str) -> Option<Bag> { bags(g, f).into_iter().find(|b| b.modifier == modifier) }

/// Lo guardado, una entrada por casilla. Lo que quedara fuera al perder un nivel pasa a las libres.
pub fn load(host: &dyn Host, s: &ItemStack, b: &Bag) -> Vec<Option<ItemStack>> {
    let mut out = vec![None; b.slots];
    let mut rest = vec![];
    for t in nbt::list(stack::custom(s).and_then(|c| c.at(BAG)).and_then(|c| c.at(&b.key))) {
        let Tag::Compound(c) = t else { continue };
        let Some(x) = ItemStack::from_nbt(host, c) else { continue };
        match out.get_mut(c.int("Slot") as usize) { Some(o @ None) => *o = Some(x), _ => rest.push(x) }
    }
    for x in rest { if let Some(o) = out.iter_mut().find(|o| o.is_none()) { *o = Some(x); } }
    out
}
fn put(host: &dyn Host, c: &mut Compound, b: &Bag, items: &[Option<ItemStack>]) {
    let list: Vec<Tag> = items.iter().enumerate().filter_map(|(i, x)| {
        let mut t = x.as_ref()?.to_nbt(host)?;
        t.insert("Slot".into(), Tag::Int(i as i32));
        Some(Tag::Compound(t))
    }).collect();
    let mut all = match c.at(BAG) { Some(Tag::Compound(a)) => a.clone(), _ => Compound::new() };
    let key = JavaString::from(b.key.as_str());
    if list.is_empty() { all.remove(&key); } else { all.insert(key, Tag::List(list)); }
    if all.is_empty() { c.remove(&JavaString::from(BAG)); } else { c.insert(BAG.into(), Tag::Compound(all)); }
}
/// Casilla del jugador por su número de inventario (0..36, armadura de pies a cabeza 36..40, mano izquierda 40).
fn place(player: u128, slot: u32) -> ItemPlace {
    match slot { 40 => ItemPlace::PlayerHand { player, hand: Hand::Off }, 36..=39 => ItemPlace::PlayerSlot { player, slot: slot as i32 + 64 }, n => ItemPlace::PlayerSlot { player, slot: n as i32 } }
}
fn at(host: &dyn Host, p: PlayerRef, slot: u32) -> Option<ItemStack> { p.with_inventory(host, |v| v.get(slot).and_then(|s| s.project())).flatten() }
fn gear(host: &dyn Host, s: &ItemStack) -> Option<Gear> { Gear::read(s.item().id(host)?, s, &facts(host)) }
/// Guarda en la herramienta de esa casilla lo que haya cambiado, y datos sueltos si los hay.
pub fn save(host: &mut dyn ServerHost, p: PlayerRef, slot: u32, bags: &[(&Bag, &[Option<ItemStack>])], extra: &[(&str, String)]) -> bool {
    let (Some(player), Some(s)) = (p.entity().uuid(host), at(host, p, slot)) else { return false };
    let old = stack::custom(&s).cloned().unwrap_or_default();
    let mut c = old.clone();
    for (b, items) in bags { put(host, &mut c, b, items); }
    if !extra.is_empty() {
        let mut d = stack::data_of(&c);
        for (k, v) in extra { d.insert((*k).to_owned(), v.clone()); }
        stack::set_data(&mut c, &d);
    }
    if c == old { return true; }
    crate::effects::edit_place(host, place(player, slot), |x| *x = c)
}
pub fn save_bag(host: &mut dyn ServerHost, p: PlayerRef, slot: u32, b: &Bag, items: &[Option<ItemStack>]) -> bool { save(host, p, slot, &[(b, items)], &[]) }

/// Nada que lleve cosas dentro entra en otra herramienta.
fn blacklisted(host: &dyn Host, s: &ItemStack) -> bool {
    s.item().id(host).is_none_or(|id| id.ends_with("shulker_box") || HostTags(host).has(id, "tconstruct:inventory_blacklist")) || gear(host, s).is_some_and(|g| !bags(&g, &facts(host)).is_empty())
}
impl Bag {
    fn takes(&self, host: &dyn Host, s: &ItemStack) -> bool {
        if self.output && !FILLING.load(Ordering::Relaxed) || blacklisted(host, s) { return false; }
        let Some(id) = s.item().id(host) else { return false };
        let has = |id: &str, t: &str| HostTags(host).has(id, t);
        // las mangas solo lanzan lo del mod: no hay modo de usar por el jugador un objeto de vanilla
        if self.modifier == "tconstruct:sleeves" && !id.starts_with("tconstruct:") { return false; }
        if self.quiver {
            return has(id, "minecraft:arrows") || id == "minecraft:firework_rocket" && has(&self.tool, "tconstruct:modifiable/ranged/crossbows") || self.ballista && has(id, "tconstruct:modifiable/ballista_ammo");
        }
        match (&self.filter, self.filter["tag"].as_str()) {
            (_, Some(t)) => has(id, &crate::effects::tag_name(t)),
            (Value::String(x), _) if x == "tconstruct:map" => id == "minecraft:filled_map" || id == "minecraft:map",
            _ => true,
        }
    }
}

// ------------------------------------------------------------------ menú
#[derive(Clone)]
struct Session { slot: u32, item: String, bags: Vec<Bag>, wait: u8, items: Vec<Option<ItemStack>> }
static OPEN: Mutex<Option<HashMap<u128, Session>>> = Mutex::new(None);
/// El menú se está rellenando: solo entonces valen sus casillas antes de estar listo.
static FILLING: AtomicBool = AtomicBool::new(false);
pub fn stopped() { *lock(&OPEN) = None; }
fn session(player: Option<u128>) -> Option<Session> { lock(&OPEN).as_ref()?.get(&player?).cloned() }

pub fn open(host: &mut dyn ServerHost, p: PlayerRef, slot: u32) -> bool {
    let Some(s) = at(host, p, slot) else { return false };
    let (Some(g), Some(player)) = (gear(host, &s), p.entity().uuid(host)) else { return false };
    let mut list = bags(&g, &facts(host));
    let mut left = MAX;
    for b in &mut list { b.slots = b.slots.min(left); left -= b.slots; }
    list.retain(|b| b.slots > 0);
    if list.is_empty() { return crafts(&g) && craft(host, p, &g); }
    let Some(menu) = host.menu_keys().into_iter().find(|m| m.id(&*host).is_some_and(|n| n.to_string() == MENU)) else { log::warn!("sin menú {MENU}"); return false };
    let title = host.hover_name(&s).unwrap_or_else(|_| tr(format!("item.{}", g.item.replace(':', "."))));
    let mut ask = ModMenuOpen::new(menu, title);
    ask.extra = json!({ "tool": slot, "bags": list.iter().map(|b| json!([b.pattern, b.slots])).collect::<Vec<_>>() }).to_string().into_bytes();
    let all: Vec<Option<ItemStack>> = list.iter().flat_map(|b| load(host, &s, b)).collect();
    match p.open_mod_menu(host, ask) { Ok(Some(_)) => {} e => { log::warn!("inventario sin abrir: {e:?}"); return false } }
    lock(&OPEN).get_or_insert_default().insert(player, Session { slot, item: g.item, bags: list, wait: 40, items: all });
    true
}
/// El juego instala el menú al acabar el tick: se rellena en cuanto existe.
pub fn tick(host: &mut dyn ServerHost) {
    let all: Vec<_> = lock(&OPEN).iter().flatten().filter(|(_, s)| s.wait > 0).map(|(u, s)| (*u, s.items.clone())).collect();
    for (u, items) in all {
        let menu = host.player(u).and_then(|p| p.container_menu(host)).filter(|m| m.slot_backing(host, MAX - 1) == Some(mod_api::MenuSlotBacking::Owned(MAX - 1)));
        let done = menu.map(|menu| {
            FILLING.store(true, Ordering::Relaxed);
            let r = host.transaction(|h, tx| -> Result<(), String> {
                for (i, x) in items.iter().enumerate() {
                    let Some(x) = x else { continue };
                    let n = x.count();
                    let got = ItemPlace::MenuSlot { menu, slot: i }.insert(h, tx, &ItemResource::of(x), n);
                    if got != Ok(n) { return Err(format!("casilla {i}: {got:?} de {n}")); }
                }
                Ok(())
            });
            FILLING.store(false, Ordering::Relaxed);
            r
        });
        let mut open = lock(&OPEN);
        let Some(s) = open.as_mut().and_then(|o| o.get_mut(&u)) else { continue };
        match done {
            Some(Ok(())) => { s.wait = 0; s.items.clear(); }
            Some(Err(e)) => { log::warn!("inventario sin rellenar: {e:?}"); s.wait = 1; }
            None => s.wait = s.wait.saturating_sub(1).max(1),
        }
    }
}
/// Copia el menú a la herramienta, si sigue en su sitio.
fn sync(host: &mut dyn ServerHost, p: PlayerRef, s: &Session, items: &[Option<ItemStack>]) {
    if s.wait > 0 || at(host, p, s.slot).and_then(|x| x.item().id(host).map(|i| i == s.item)) != Some(true) { return; }
    let mut from = 0;
    let parts: Vec<_> = s.bags.iter().map(|b| { let r = (b, &items[from..from + b.slots]); from += b.slots; r }).collect();
    save(host, p, s.slot, &parts, &[]);
}
struct Inside;
#[mod_api::sunrise_part]
impl MenuPart for Inside {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut mod_api::MenuSlotRulesEvent<'_>) {
        let Some(s) = session(event.context.player) else { return };
        if s.wait > 0 && event.container == MenuContainer::Main { event.may_place = FILLING.load(Ordering::Relaxed); return; }
        match event.container {
            MenuContainer::Player if event.slot == s.slot as usize => { event.may_pickup = false; event.may_place = false; }
            MenuContainer::Main => {
                let mut i = event.slot;
                let Some(b) = s.bags.iter().find(|b| { let here = i < b.slots; if !here { i -= b.slots; } here }) else { event.may_place = false; return };
                event.max_stack = event.max_stack.min(b.limit);
                event.may_place = b.takes(host, event.stack);
            }
            _ => {}
        }
    }
    fn menu_slot_changed(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuSlotChangedEvent<'_>) {
        let Some(s) = session(event.context.player) else { return };
        let Some(p) = event.context.player.and_then(|u| host.player(u)) else { return };
        let n = s.bags.iter().map(|b| b.slots).sum();
        let items: Vec<_> = (0..n).map(|i| event.context.slot(MenuContainer::Main, i)).collect();
        sync(host, p, &s, &items);
    }
    fn menu_removed(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuRemovedEvent<'_>) {
        let Some(s) = lock(&OPEN).as_mut().and_then(|m| m.remove(&event.uuid)) else { return };
        let mut items = event.owned_slots.to_vec();
        items.resize(MAX, None);
        if let Some(p) = event.player { sync(host, p, &s, &items); }
    }
}

// ------------------------------------------------------------------ mesa de trabajo portátil
const TABLE: &str = "tconstruct:tool_crafting";
/// Se abre con cuadrícula de 3x3 («Crafting Table») o de 2x2 («Workbench»).
fn crafts(g: &Gear) -> bool { side(g) > 0 }
fn side(g: &Gear) -> u8 { if g.built.flags.contains_key("tconstruct:crafting_table") { 3 } else if g.built.flags.contains_key("tconstruct:inventory_crafting") { 2 } else { 0 } }
fn craft(host: &mut dyn ServerHost, p: PlayerRef, g: &Gear) -> bool {
    let Some(menu) = host.menu_keys().into_iter().find(|m| m.id(&*host).is_some_and(|n| n.to_string() == TABLE)) else { log::warn!("sin menú {TABLE}"); return false };
    let mut ask = ModMenuOpen::new(menu, Text::translate("container.crafting", vec![]));
    ask.extra = vec![side(g)];
    match p.open_mod_menu(host, ask) { Ok(Some(_)) => true, e => { log::warn!("mesa portátil sin abrir: {e:?}"); false } }
}
fn grid(slots: Vec<Option<ItemStack>>) -> RecipeInput { RecipeInput::Crafting { width: 3, height: 3, slots } }
struct Table;
#[mod_api::sunrise_part]
impl MenuPart for Table {
    fn menu_slot_changed(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuSlotChangedEvent<'_>) {
        let slots: Vec<_> = (0..9).map(|i| event.context.slot(MenuContainer::Main, i)).collect();
        let level = event.context.player.and_then(|u| host.player(u)).and_then(|p| p.level(host));
        let out = level.zip(Identifier::parse("minecraft:crafting").ok()).and_then(|(l, k)| l.recipe_for(host, &k, &grid(slots)).ok().flatten()).map(|m| m.output);
        event.outputs.push(mod_api::MenuSlotWrite::new(MenuContainer::Main, 9, out));
    }
    fn menu_slot_take(&self, event: &mut mod_api::MenuSlotTakeEvent<'_>) {
        if event.slot != 9 { return; }
        let left = {
            let host = event.subject.host();
            let Some(p) = host.player(event.player) else { return };
            let (Some(menu), Some(level), Ok(kind)) = (p.container_menu(host), p.level(host), Identifier::parse("minecraft:crafting")) else { return };
            let slots: Vec<_> = (0..9).map(|i| menu.slot(host, i).flatten()).collect();
            let rest = level.recipe_for(host, &kind, &grid(slots.clone())).ok().flatten().map(|m| m.remainders).unwrap_or_default();
            Some((menu, slots, rest))
        };
        let Some((menu, slots, rest)) = left else { return };
        let player = event.player;
        let mut over = vec![];
        let r = event.subject.transaction(|scope, tx| -> Result<(), String> {
            let h = scope.host();
            for (i, s) in slots.iter().enumerate() {
                let Some(s) = s else { continue };
                let place = ItemPlace::MenuSlot { menu, slot: i };
                if place.extract(h, tx, &ItemResource::of(s), 1) != Ok(1) { return Err(format!("casilla {i}")); }
                let Some(Some(back)) = rest.get(i) else { continue };
                if s.count() > 1 || place.insert(h, tx, &ItemResource::of(back), back.count()) != Ok(back.count()) { over.push(back.clone()); }
            }
            Ok(())
        });
        if let Err(e) = r { log::warn!("mesa portátil: {e:?}"); return; }
        later(move |h| if let Some(p) = h.player(player) { for s in over { let _ = p.give_stack(h, s); } });
    }
}
fn table_draw(_: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let [x, y] = f.origin;
    let n = SIDE.load(Ordering::Relaxed);
    let mut part = |s: [f32; 4], at: [f32; 2]| d.sprite("tconstruct:tool_inventory", s, [x + at[0], y + at[1], s[2], s[3]], None);
    let top = 17.0 + f32::from(n) * 18.0;
    part([0.0, 0.0, 176.0, top], [0.0, 0.0]);
    part([0.0, 125.0, 176.0, 96.0], [0.0, top]);
    if n == 3 { part([176.0, 74.0, 54.0, 54.0], [29.0, 17.0]); part([176.0, 20.0, 62.0, 54.0], [83.0, 17.0]); } else { part([176.0, 128.0, 74.0, 36.0], [51.0, 17.0]); }
}
static SIDE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(3);
fn table_screen(o: MenuScreenOpen<'_>) -> Option<MenuScreen> {
    let n = o.extra.first().copied().unwrap_or(3);
    SIDE.store(n, Ordering::Relaxed);
    let small = n == 2;
    let mut slots: Vec<Option<ScreenSlot>> = (0..9u8).map(|i| {
        let (c, r) = (i % 3, i / 3);
        (c < n && r < n).then(|| ScreenSlot { position: [if small { 52.0 } else { 30.0 } + f32::from(c) * 18.0, 18.0 + f32::from(r) * 18.0], no_item_icon: None })
    }).collect();
    slots.push(Some(ScreenSlot { position: if small { [108.0, 28.0] } else { [124.0, 36.0] }, no_item_icon: None }));
    let height = 113.0 + f32::from(n) * 18.0;
    Some(MenuScreen::new(MenuScreenLayout { width: 176.0, height, slots, inventory_x: 8.0, inventory_y: height - 82.0, inventory_label: Some([8.0, height - 93.0]), title_label: Some([8.0, 6.0]), own_background: true, ..Default::default() }).with_draw(table_draw))
}

// ------------------------------------------------------------------ abrirlo y usarlo
/// Clic derecho con el ratón vacío sobre la herramienta en el inventario: lo abre, también en el móvil.
pub fn clicked(side: HostSide, event: &ItemStackedOnOtherEvent<'_, '_>) -> Flow {
    let c = &*event.click;
    if c.carried().is_some() || !matches!(c.action, ClickAction::Secondary) || !matches!(c.direction, StackedOnOtherDirection::OtherStackedOnMe) { return Flow::Continue; }
    let host: &dyn Host = match &side { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h };
    let (Some(s), Some(u)) = (c.clicked(), c.player) else { return Flow::Continue };
    let slot = c.container_slot as u32;
    let Some(p) = host.player(u) else { return Flow::Continue };
    if !gear(host, s).is_some_and(|g| crafts(&g) || !bags(&g, &facts(host)).is_empty()) || at(host, p, slot).as_ref() != Some(s) || session(Some(u)).is_some() { return Flow::Continue; }
    match side {
        HostSide::Server(_) => later(move |h| { open(h, p, slot); }),
        // en creativo el servidor no oye el clic
        HostSide::Client(h) => if p.is_creative(&*h) == Some(true) { ask(h, 3, slot as u8); },
    }
    Flow::Cancel
}
/// Pasa a la siguiente casilla con algo; una más allá de la última es «ninguna».
fn next(host: &mut dyn ServerHost, p: PlayerRef, slot: u32, s: &ItemStack, g: &Gear, b: &Bag, key: &str) -> bool {
    let items = load(host, s, b);
    let now = g.stored(key) as usize;
    let mut new = (now + 1) % (b.slots + 1);
    while new < b.slots && items[new].is_none() { new += 1; }
    if new == now { return false; }
    save(host, p, slot, &[], &[(key, new.to_string())]);
    let quiver = key == TRICK;
    let name = modifier_name(&b.modifier, 0.0);
    let line = match items.get(new).and_then(Option::as_ref) {
        None if quiver => Text::translate("modifier.tconstruct.trick_quiver.disabled", vec![name]),
        None => tr("modifier.tconstruct.sleeves.disabled"),
        Some(x) => {
            let (x, n) = (host.hover_name(x).unwrap_or_else(|_| Text::literal("?")), Text::literal((new + 1).to_string()));
            if quiver { Text::translate("modifier.tconstruct.trick_quiver.select", vec![name, x, n]) } else { Text::translate("modifier.tconstruct.sleeves.selected", vec![x, n]) }
        }
    };
    let _ = p.action_bar(host, line);
    true
}
/// Clic izquierdo con un arco o ballesta: agachado abre el carcaj y de pie cambia de flecha.
pub fn attack(host: &mut dyn ServerHost, p: PlayerRef) -> bool {
    let slot = p.selected_slot(host).unwrap_or(0) as u32;
    let Some(s) = at(host, p, slot) else { return false };
    let Some(g) = gear(host, &s) else { return false };
    let f = facts(host);
    if stack::is_broken(&s) || !g.has(&f, "interactable/left") { return false; }
    let sneak = p.entity().is_crouching(host).unwrap_or(false);
    if g.level("sinistral") > 0.0 && ranged::shoot_loaded(host, p, &s) { return true; }
    for m in g.modules(&f) {
        match m.kind {
            "trick_quiver" if !sneak => if let Some(b) = bag_of(&g, &f, m.id) && next(host, p, slot, &s, &g, &b, TRICK) { return true; },
            // el original abre el carcaj con cualquier ataque; aquí solo agachado, como dice su descripción, para poder picar con el arco en la mano
            "inventory_menu" if sneak && matches!(m.text("on_key"), "any" | "shift") => return open(host, p, slot),
            _ => {}
        }
    }
    false
}
/// Tecla de casco o de grebas, con lo que se tuviera pulsado.
fn armor(host: &mut dyn ServerHost, p: PlayerRef, slot: u32, key: &str) -> bool {
    let Some(s) = at(host, p, slot) else { return false };
    let Some(g) = gear(host, &s) else { return false };
    if stack::is_broken(&s) { return false; }
    let f = facts(host);
    if slot == 39 && key == "shift" && g.level("self_destructive") > 0.0 && let Some(me) = body(host, p) {
        crate::effects::give_effect(host, me, "tconstruct:self_destructing", 30, 2 * g.level("self_destructive") as i32);
        sound(host, p.entity(), "minecraft:entity.creeper.primed", 0.5);
        return true;
    }
    for m in g.modules(&f) {
        let on = m.json["on_key"].as_array().is_some_and(|a| a.iter().any(|k| k == key));
        match m.kind {
            "tool_belt" if on => {
                let Some(b) = bag_of(&g, &f, m.id) else { continue };
                let mut items = load(host, &s, &b);
                let mut changed = vec![];
                for i in 0..b.slots.min(36) {
                    let old = at(host, p, i as u32);
                    if old.as_ref().is_some_and(|x| blacklisted(host, x) || x.count() > b.limit) || old.is_none() && items[i].is_none() { continue; }
                    changed.push((i as u32, std::mem::replace(&mut items[i], old)));
                }
                // primero la herramienta: si no se pudo guardar, no se toca la barra
                if !save_bag(host, p, slot, &b, &items) { return true; }
                let any = !changed.is_empty();
                for (i, x) in changed { let _ = p.set_inventory_slot(host, i, x); }
                if any { sound(host, p.entity(), "minecraft:item.armor.equip_generic", 1.0); }
                return true;
            }
            "shield_strap" if on => {
                let Some(b) = bag_of(&g, &f, m.id) else { continue };
                let off = at(host, p, 40);
                if off.as_ref().is_some_and(|x| blacklisted(host, x)) { continue; }
                let mut items = load(host, &s, &b);
                if off.is_none() && items.iter().all(Option::is_none) { return true; }
                let new = items.remove(0);
                items.push(off);
                if !save_bag(host, p, slot, &b, &items) { return true; }
                let _ = p.set_inventory_slot(host, 40, new);
                sound(host, p.entity(), "minecraft:item.armor.equip_generic", 1.0);
                return true;
            }
            "minimap" if key != "shift" => if let Some(b) = bag_of(&g, &f, m.id) && next(host, p, slot, &s, &g, &b, crate::effects::more::MAP) { return true; },
            "inventory_menu" if matches!(m.text("on_key"), "any") && crafts(&g) => return craft(host, p, &g),
            "inventory_menu" if matches!(m.text("on_key"), "any") || m.text("on_key") == key => return open(host, p, slot),
            _ => {}
        }
    }
    false
}
/// Clic derecho con la mano vacía: lanza lo elegido en las mangas del peto.
fn sleeves(host: &mut dyn ServerHost, p: PlayerRef) {
    let Some(s) = at(host, p, 38) else { return };
    let Some(g) = gear(host, &s) else { return };
    let f = facts(host);
    if stack::is_broken(&s) || at(host, p, p.selected_slot(host).unwrap_or(0) as u32).is_some() { return; }
    let Some(b) = bag_of(&g, &f, "tconstruct:sleeves") else { return };
    let (Some(me), Some(player)) = (body(host, p), p.entity().uuid(host)) else { return };
    let chosen = g.stored(SLEEVE) as usize;
    if p.entity().is_crouching(host) != Some(true) {
        if chosen == b.slots { return; }
        let mut items = load(host, &s, &b);
        if let Some(x) = items[chosen].take() {
            let thrown = x.item().id(host).and_then(|i| Some((i.to_owned(), gear(host, &x)?))).is_some_and(|(_, g)| g.has(&f, "ammo/thrown"));
            let _ = me.set_hand_item(host, Hand::Main, Some(x));
            if thrown { ranged::toss(host, player, Hand::Main); } else { ranged::lob(host, player, Hand::Main); }
            items[chosen] = at(host, p, p.selected_slot(host).unwrap_or(0) as u32);
            let _ = me.set_hand_item(host, Hand::Main, None);
            save_bag(host, p, 38, &b, &items);
            return;
        }
    }
    next(host, p, 38, &s, &g, &b, SLEEVE);
}
/// Munición del carcaj de un modificador: la primera que valga, o la elegida.
pub fn ammo(host: &dyn Host, s: &ItemStack, g: &Gear, f: &Facts, m: &Module<'_>, fits: &dyn Fn(&ItemStack) -> bool) -> Option<(usize, ItemStack)> {
    let b = bag_of(g, f, m.id)?;
    let items = load(host, s, &b);
    if m.kind == "trick_quiver" { let i = g.stored(TRICK) as usize; return Some((i, items.into_iter().nth(i)??)); }
    items.into_iter().enumerate().find_map(|(i, x)| x.filter(|x| fits(x)).map(|x| (i, x)))
}
/// Saca hasta `n` de una casilla de un carcaj.
pub fn take(host: &mut dyn ServerHost, p: PlayerRef, slot: u32, modifier: &str, from: usize, n: u32) -> u32 {
    let Some(s) = at(host, p, slot) else { return 0 };
    let Some(b) = gear(host, &s).and_then(|g| bag_of(&g, &facts(host), modifier)) else { return 0 };
    let mut items = load(host, &s, &b);
    let Some(x) = items.get_mut(from).and_then(Option::take) else { return 0 };
    let n = x.count().min(n);
    items[from] = x.shrink(n);
    if save_bag(host, p, slot, &b, &items) { n } else { 0 }
}

// ------------------------------------------------------------------ del cliente al servidor
/// Qué pide: 0 clic izquierdo al aire, 1 casco, 2 grebas, 3 abrir la casilla `arg`, 4 clic derecho al aire. `arg` lleva también las teclas: 1 mayúsculas, 2 control.
#[derive(Wire)]
struct Ask { what: u8, arg: u8 }
static ASK: OnceLock<ToServer<Ask>> = OnceLock::new();
/// La tecla del casco estaba pulsada en el tick anterior.
static HELD: AtomicBool = AtomicBool::new(false);
static KEYS: OnceLock<[ModKeyMappingRef; 2]> = OnceLock::new();
fn ask(host: &mut dyn ClientHost, what: u8, arg: u8) { if let Some(t) = ASK.get() && let Err(e) = t.send(host, &Ask { what, arg }) { log::debug!("sin avisar al servidor: {e:?}"); } }
fn hears(host: &mut dyn ServerHost, p: PlayerRef, a: &Ask) {
    let key = if a.arg & 1 != 0 { "shift" } else if a.arg & 2 != 0 { "control" } else { "normal" };
    match a.what {
        0 => { attack(host, p); }
        1 => { armor(host, p, 39, key); }
        2 => { armor(host, p, 37, key); }
        3 if a.arg <= 40 => { open(host, p, u32::from(a.arg)); }
        4 => sleeves(host, p),
        // se suelta la tecla del casco
        5 => if let Some(me) = body(host, p) && let Some(k) = facts(host).effect("tconstruct:self_destructing") { me.remove_effect(host, k); },
        _ => {}
    }
}
pub fn left_empty(host: &mut dyn ClientHost) { ask(host, 0, 0); }
pub fn right_empty(host: &mut dyn ClientHost) { ask(host, 4, 0); }
pub fn client_setup(host: &mut dyn mod_api::ClientSetupContext) {
    if let (Ok(a), Ok(b)) = (host.mod_key_mapping("tconstruct", "helmet_interact"), host.mod_key_mapping("tconstruct", "leggings_interact")) { let _ = KEYS.set([a, b]); } else { log::warn!("teclas sin resolver"); }
}
pub fn client_tick(host: &mut dyn ClientHost) {
    let Some(keys) = KEYS.get() else { return };
    let down = matches!(keys[0].is_down(host), Ok(true));
    if HELD.swap(down, Ordering::Relaxed) && !down { ask(host, 5, 0); }
    crate::hud::tick(host, down);
    crate::hud::outline(host);
    for (i, k) in keys.iter().enumerate() {
        if !matches!(k.consume_click(host), Ok(true)) { continue; }
        let crouch = host.local_player().and_then(|p| p.entity().is_crouching(&*host)).unwrap_or(false);
        let bits = host.modifiers().bits;
        ask(host, i as u8 + 1, u8::from(crouch || bits & 1 != 0) | (bits & 2) as u8);
    }
}

// ------------------------------------------------------------------ pantalla
#[derive(Default)]
struct View { tool: u32, slots: usize }
static VIEW: Mutex<View> = Mutex::new(View { tool: 99, slots: 0 });
fn draw(_: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let v = lock(&VIEW);
    let [x, y] = f.origin;
    let rows = v.slots.div_ceil(9);
    let mut part = |s: [f32; 4], at: [f32; 2]| d.sprite("tconstruct:tool_inventory", s, [x + at[0], y + at[1], s[2], s[3]], None);
    let top = 17.0 + rows as f32 * 18.0;
    part([0.0, 0.0, 176.0, top], [0.0, 0.0]);
    part([0.0, 125.0, 176.0, 96.0], [0.0, top]);
    for r in 0..rows { part([0.0, 238.0, (v.slots - r * 9).min(9) as f32 * 18.0, 18.0], [7.0, 17.0 + r as f32 * 18.0]); }
    let inv = top + 14.0;
    let t = v.tool as usize;
    let at = if t < 9 { [8 + t * 18, 58] } else if t < 36 { [8 + (t % 9) * 18, (t / 9 - 1) * 18] } else { return };
    part([176.0, 0.0, 20.0, 20.0], [at[0] as f32 - 2.0, inv + at[1] as f32 - 2.0]);
}
fn screen(o: MenuScreenOpen<'_>) -> Option<MenuScreen> {
    let j: Value = serde_json::from_slice(o.extra).ok()?;
    let mut slots = vec![];
    for b in j["bags"].as_array()? {
        for _ in 0..b[1].as_u64()? {
            let i = slots.len();
            let icon = b[0].as_str().map(|p| format!("tconstruct:tinker_pattern/{}", crate::core::short(p)));
            slots.push(Some(ScreenSlot { position: [8.0 + (i % 9) as f32 * 18.0, 18.0 + (i / 9) as f32 * 18.0], no_item_icon: icon }));
        }
    }
    *lock(&VIEW) = View { tool: j["tool"].as_u64()? as u32, slots: slots.len() };
    let height = 113.0 + slots.len().div_ceil(9) as f32 * 18.0;
    Some(MenuScreen::new(MenuScreenLayout { width: 176.0, height, slots, inventory_x: 8.0, inventory_y: height - 82.0, inventory_label: Some([8.0, height - 93.0]), title_label: Some([8.0, 6.0]), own_background: true, ..Default::default() }).with_draw(draw))
}
pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, Inside);
    r.menu_part(TABLE, Table);
    if let Err(e) = r.register_menu_screen(TABLE, Arc::new(|_: &dyn ClientHost, o: MenuScreenOpen<'_>| table_screen(o))) { log::error!("pantalla {TABLE}: {e}"); }
    if let Err(e) = r.register_menu_screen(MENU, Arc::new(|_: &dyn ClientHost, o: MenuScreenOpen<'_>| screen(o))) { log::error!("pantalla {MENU}: {e}"); }
    for (id, key) in [("helmet_interact", "key.keyboard.z"), ("leggings_interact", "key.keyboard.i")] {
        r.register_key_mapping(KeyRegistration::new(id, key).label(&format!("key.tconstruct.{id}")));
    }
    let mut payloads = r.payload_handlers();
    let t = payloads.registrar("1").play_to_server_typed::<Ask>(PayloadId("tconstruct:ask".into()), |v, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        hears(cx.server_host().map_err(|e| format!("{e:?}"))?, player, &v);
        Ok(())
    });
    let _ = ASK.set(t);
}
