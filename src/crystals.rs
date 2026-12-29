//! Cristales de modificador y ranuras creativas: nombre, descripción y uso sobre una herramienta en el inventario.
use crate::{core::{data::DATA, recipes::Item, short, tool::build, worktable}, nbt::{self, Get}, screens, stack::{self, HostTags}, tooltip::{self, colored, tr}};
use mod_api::{Flow, Host, HostSide, ItemNameEvent, ItemPart, ItemStack, LoopContext, Registrar, Text};

pub const SLOT: &str = "slot";
pub const KINDS: [&str; 4] = ["upgrades", "abilities", "defense", "souls"];
/// Un montón de cristales de ese modificador.
pub fn crystal(host: &dyn Host, id: &str, n: u32) -> Option<ItemStack> {
    let mut s = ItemStack::of(host.item_key(&mod_api::Identifier::parse("tconstruct:modifier_crystal").ok()?)?);
    stack::set_custom(&mut s, |c| { c.insert(stack::CRYSTAL.into(), nbt::s(id)); });
    s.set_count(n).ok()?;
    Some(s)
}
pub fn slot(host: &dyn Host, kind: &str) -> Option<ItemStack> {
    let mut s = ItemStack::of(host.item_key(&mod_api::Identifier::parse("tconstruct:creative_slot").ok()?)?);
    set_slot(&mut s, kind);
    Some(s)
}
pub fn set_slot(s: &mut ItemStack, kind: &str) {
    stack::set_custom(s, |c| { c.insert(SLOT.into(), nbt::s(kind)); });
    let _ = s.apply_components(&nbt::comp([("minecraft:custom_model_data", nbt::map([("strings", mod_api::Tag::List(vec![nbt::s(kind)]))]))]));
}
fn text(s: &ItemStack, key: &str) -> Option<String> { stack::custom(s)?.str(key) }

struct Gem(bool);
#[mod_api::sunrise_part]
impl ItemPart for Gem {
    fn item_name(&self, _: &dyn LoopContext, event: &mut ItemNameEvent<'_>) {
        let Some(s) = event.stack.project() else { return };
        *event.name = if self.0 { let Some(m) = text(&s, stack::CRYSTAL) else { return }; let c = tooltip::modifier_color(&m); Some(colored(Text::translate("item.tconstruct.modifier_crystal.format", vec![tooltip::modifier_name(&m, 0.0)]), c)) }
            else { let Some(k) = text(&s, SLOT) else { return }; Some(tr(format!("item.tconstruct.creative_slot.{k}"))) };
    }
    /// Clic derecho en creativo: el cristal sobre la herramienta lo añade, y la herramienta sobre el cristal lo quita.
    fn item_stacked_on_other(&self, host: HostSide, event: &mut mod_api::ItemStackedOnOtherEvent<'_, '_>) -> Flow {
        let c = &mut *event.click;
        if !matches!(c.action, mod_api::ClickAction::Secondary) { return Flow::Continue; }
        let onto = matches!(c.direction, mod_api::StackedOnOtherDirection::CarriedOnOther);
        let (Some(a), Some(b)) = (c.carried().cloned(), c.clicked().cloned()) else { return Flow::Continue };
        let (gem, tool) = if onto { (a, b) } else { (b, a) };
        let Some(what) = text(&gem, if self.0 { stack::CRYSTAL } else { SLOT }) else { return Flow::Continue };
        let h: &dyn Host = match &host { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h };
        let Some(p) = c.player.and_then(|u| h.player(u)) else { return Flow::Continue };
        if p.is_creative(h) != Some(true) { return Flow::Continue; }
        let Some(item) = stack::item(h, &tool) else { return Flow::Continue };
        let Some(mut t) = item.tool.clone() else { return Flow::Continue };
        match change(h, &item, &mut t, &what, self.0, onto, gem.count()) {
            Ok(()) => { let mut out = tool; stack::write(h, &mut out, &t); if onto { c.set_clicked(Some(out)); } else { c.set_carried(Some(out)); } }
            Err(m) => if let HostSide::Server(h) = host { p.action_bar(h, screens::message(&m)); },
        }
        Flow::Cancel
    }
}
fn change(h: &dyn Host, item: &Item, t: &mut crate::core::tool::Tool, what: &str, gem: bool, add: bool, n: u32) -> Result<(), crate::core::recipes::Msg> {
    let tags = HostTags(h);
    if !gem {
        let n = if add { i64::from(n) } else { -1 };
        if build(t, &tags).slots.get(what).copied().unwrap_or(0) + n >= 0 { *t.extra_slots.entry(what.to_owned()).or_default() += n; }
        return Ok(());
    }
    if !add { let l = t.upgrades.iter().find(|u| u.0 == what).map_or(0.0, |u| u.1); return worktable::remove(t, item, what, l, &tags); }
    match t.upgrades.iter_mut().find(|u| u.0 == what) { Some(u) => u.1 += n as f32, None => t.upgrades.push((what.to_owned(), n as f32)) }
    crate::core::recipes::validate(t, &tags).map(|_| ())
}
/// Las líneas de su descripción: clave y argumentos.
pub fn lines(id: &str, s: &ItemStack) -> Option<Vec<(String, Vec<Text>)>> {
    let one = |k: &str| (k.to_owned(), vec![]);
    match short(id) {
        "modifier_crystal" => Some(match text(s, stack::CRYSTAL) {
            Some(m) => vec![one(&format!("modifier.tconstruct.{}.flavor", short(&m))), one(&format!("modifier.tconstruct.{}.description", short(&m))), one("item.tconstruct.modifier_crystal.tooltip")],
            None => vec![one("item.tconstruct.modifier_crystal.missing")],
        }),
        "creative_slot" => Some(vec![match text(s, SLOT) { Some(k) => ("item.tconstruct.creative_slot.tooltip".into(), vec![tr(format!("stat.tconstruct.slot.display.{k}"))]), None => one("item.tconstruct.creative_slot.missing") }]),
        _ => None,
    }
}
pub fn all(host: &dyn Host) -> Vec<ItemStack> { KINDS.iter().filter_map(|k| slot(host, k)).chain(DATA.modifiers.keys().filter(|k| !matches!(k.as_str(), "creative_slot" | "stat_override")).filter_map(|m| crystal(host, &format!("tconstruct:{m}"), 1))).collect() }
pub fn register(r: &mut dyn Registrar) {
    for (id, g) in [("modifier_crystal", true), ("creative_slot", false)] { let k = r.item_key(&format!("tconstruct:{id}")); r.item_part(k, Gem(g)); }
}
