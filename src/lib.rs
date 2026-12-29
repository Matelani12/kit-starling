//! Tinkers' Construct para Starling: porte a Rust del mod de SlimeKnights (MIT).
mod core;
mod books;
mod crafting;
mod crystals;
mod effects;
mod gadgets;
mod hud;
mod inventory;
mod jei;
#[allow(dead_code, unused_imports)]
mod jei_api;
mod models;
mod nbt;
mod puente;
mod ranged_client;
mod screens;
mod slimes;
mod smeltery;
mod smeltery_client;
mod stack;
mod tables;
mod tooltip;
mod treasure;
mod world;

use std::{collections::HashMap, sync::OnceLock};
use crate::core::{data::DATA, short, tool};
use mod_api::{
    AttributeTooltip, ClientHost, Host, HostSide, ServerHost, ItemKey, ItemPart, Sentiment,
    BuildCreativeModeTabContentsEvent, Command, CommandArgumentValue, CreativeTabPlacement, CreativeTabVisibility, DamageItemEvent, Flow, Hooks, Identifier, ItemAttributeModifierEvent,
    MenuLinksEvent, ScreenExclusionAreasEvent, ScreenInitPostEvent, ScreenMouseScrolledPreEvent, ItemNameEvent, ItemStack, ItemTooltipEvent, LoopContext, PlayerBreakSpeedEvent, RegisterCommandsEvent, RegisterItemModelsEvent, RegisterItemTintSourcesEvent, Registrar, RegistrationContext, Text,
};

#[derive(Default)]
struct Mod;

/// Atributos del mod que vanilla no tiene: (nombre, valor, mínimo, máximo).
const ATTRIBUTES: &[(&str, f64, f64, f64)] = &[
    ("bouncy", 0.0, 0.0, 1.0), ("use_item_speed", 0.2, 0.0, 1.0), ("protection_cap", 0.8, 0.0, 0.95), ("critical_damage", 1.5, 0.0, 100.0), ("chrysophilite", 0.0, 0.0, 100.0),
    ("jump_count", 1.0, 1.0, 100.0), ("knockback_multiplier", 1.0, 0.0, 1024.0), ("experience_multiplier", 1.0, 0.0, 1024.0), ("crouch_damage_multiplier", 1.0, 0.0, 1024.0),
    ("good_effect_duration_multiplier", 1.0, 0.0, 1024.0), ("bad_effect_duration_multiplier", 1.0, 0.0, 1024.0), ("swim_speed", 1.0, 0.0, 1024.0),
];

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        tooltip::register(r);
        crafting::register(r);
        for (n, d, lo, hi) in ATTRIBUTES {
            if let Err(e) = r.declare_attribute(n, *d, *lo, *hi, true, Sentiment::Positive, AttributeTooltip::default()) { log::error!("atributo {n}: {e:?}"); }
        }
        // quien puede llevar armadura los tiene
        for who in ["player", "zombie", "husk", "drowned", "zombie_villager", "skeleton", "stray", "bogged", "wither_skeleton", "piglin", "piglin_brute", "zombified_piglin", "pillager", "vindicator"] {
            let all = ATTRIBUTES.iter().map(|a| (format!("tconstruct:{}", a.0), None)).collect();
            if let Err(e) = r.modify_entity_attributes(&format!("minecraft:{who}"), all) { log::error!("atributos de {who}: {e:?}"); }
        }
        let mut keys = HashMap::new();
        for id in DATA.tools.keys() {
            let key = r.item_key(&format!("tconstruct:{id}"));
            keys.insert(key, format!("tconstruct:{id}"));
            r.item_part(key, ToolItem(id.clone()));
        }
        for id in PARTS {
            let key = r.item_key(&format!("tconstruct:{id}"));
            r.item_part(key, ToolItem((*id).to_owned()));
        }
        let _ = TOOLS.set(keys);
        effects::potions::register(r);
        effects::ranged::register(r); effects::extra::register(r);
        tables::register(r);
        smeltery::register(r);
        screens::register(r);
        inventory::register(r); hud::register(r);
        smeltery_client::register(r);
        world::register(r);
        slimes::register(r);
        gadgets::register(r);
        books::register(r);
        crystals::register(r);
        jei::register(r);
        puente::register(r);
    }
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) { books::draw(host, event.draw, event.screen); }
    fn screen_mouse_button_pressed_pre(&self, _host: &mut dyn ClientHost, event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>) -> Flow { if books::click(event.screen, event.button) { Flow::Cancel } else { Flow::Continue } }
    fn screen_key_pressed_pre(&self, _host: &mut dyn ClientHost, event: &mut mod_api::ScreenKeyPressedPreEvent<'_>) -> Flow { if books::key(event.screen, event.key) { Flow::Cancel } else { Flow::Continue } }
    fn screen_init_post(&self, _host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) { screens::init(event); }
    fn screen_mouse_scrolled_pre(&self, _host: &mut dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow { if books::wheel(event.screen, event.scroll[1]) || screens::wheel(event) || smeltery_client::wheel(event.screen.menu, event.screen.mouse, event.scroll[1]) { Flow::Cancel } else { Flow::Continue } }
    fn screen_exclusion_areas(&self, _host: &dyn ClientHost, event: &mut ScreenExclusionAreasEvent<'_>) { screens::areas(event); event.areas.extend(smeltery_client::area(event.screen.menu)); }
    fn server_stopped(&self, _host: &mut dyn ServerHost, _event: &mut mod_api::ServerStoppedEvent) { treasure::stopped(); world::forget(); slimes::forget(); gadgets::forget(); smeltery::forget(); puente::stopped(); effects::stopped(); effects::worn::stopped(); }
    fn menu_links(&self, host: &mut dyn ServerHost, event: &mut MenuLinksEvent<'_>) { tables::links(host, event); smeltery::links(host, event); }

    fn register_item_models(&self, _cx: &RegistrationContext, event: &mut RegisterItemModelsEvent<'_>) { models::register(event); }
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityJoinLevelEvent<'_>) -> Flow { slimes::joined(host, event); gadgets::joined(host, event); Flow::Continue }
    fn potential_spawns(&self, host: &dyn Host, event: &mut mod_api::PotentialSpawnsEvent<'_>) -> Flow { slimes::spawns(host, event); Flow::Continue }
    fn finalize_spawn(&self, host: &dyn Host, event: &mut mod_api::FinalizeSpawnEvent<'_>) -> Flow { slimes::finalize(host, event); Flow::Continue }
    fn mob_split(&self, _host: &mut dyn ServerHost, event: &mut mod_api::MobSplitEvent<'_>) -> Flow { slimes::split(event); Flow::Continue }
    fn living_jump_power(&self, _context: &dyn LoopContext, event: &mut mod_api::LivingJumpPowerEvent<'_>) { slimes::jump(event); }
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathEvent<'_>) -> Flow { effects::extra::death(host, event); Flow::Continue }
    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerRespawnedEvent<'_>) { effects::extra::respawned(host, event.player); }
    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDropsEvent<'_>) -> Flow { slimes::drops(host, event); effects::extra::drops(event); Flow::Continue }
    fn register_render_state_modifiers(&self, _cx: &RegistrationContext, event: &mut mod_api::RegisterRenderStateModifiersEvent<'_>) { slimes::watch(event); gadgets::watch(event); }
    fn render_living_pre(&self, _host: &dyn ClientHost, event: &mut mod_api::RenderLivingPreEvent<'_>) -> Flow { slimes::draw(event) }
    fn level_tick_post(&self, mut host: HostSide<'_>, event: &mut mod_api::LevelTickPostEvent) { if let HostSide::Server(host) = &mut host { world::grow(&mut **host, event.level); } }
    fn register_block_tint_sources(&self, _cx: &RegistrationContext, event: &mut mod_api::RegisterBlockTintSourcesEvent<'_>) { world::tints(event); }
    fn register_item_tint_sources(&self, _cx: &RegistrationContext, event: &mut RegisterItemTintSourcesEvent<'_>) { models::register_tints(event); }
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) { tooltip::tooltip(host, event); }

    /// Una herramienta rota no pega ni protege.
    fn item_attribute_modifier(&self, event: &mut ItemAttributeModifierEvent<'_>) {
        if TOOLS.get().is_some_and(|t| t.contains_key(&event.stack.item())) && event.stack.project().is_some_and(|s| stack::is_broken(&s)) { event.modifiers.clear(); }
    }

    // ---- efectos de las herramientas en el juego
    fn tags_updated(&self, _context: &dyn mod_api::ReloadContext, _event: &mut mod_api::TagsUpdatedEvent) { effects::forget_facts(); puente::reloaded(); }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut mod_api::ServerTickEvent<'_>) {
        if !matches!(event.phase, mod_api::ServerTickPhase::ServerTickEnd { .. }) { return; }
        effects::facts(host);
        effects::ranged::server_tick(host);
        effects::more::casts(host);
        effects::flush(host);
        effects::armor::forget_mobs(host);
        gadgets::tick(host);
        puente::tick(host);
        inventory::tick(host);
        treasure::server_tick();
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, _event: &mut mod_api::RenderFramePreEvent) { slimes::refresh(host); gadgets::frame_pre(host); books::frame(host); ranged_client::frame(host); }
    fn register_entity_renderers(&self, _cx: &RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) { ranged_client::renderers(event); gadgets::renderers(event); }
    fn entity_tick_post(&self, host: HostSide, event: &mut mod_api::EntityTickPostEvent<'_>) { if let HostSide::Server(h) = host { match event.kind { effects::ranged::ENTITY => effects::ranged::tick(h, event.entity), gadgets::FRAME_ID => gadgets::frame_tick(h, event.entity), _ => {} } } }
    fn player_tick_pre(&self, host: HostSide, event: &mut mod_api::PlayerTickPreEvent) { if let HostSide::Server(h) = host { effects::armor::tick(h, event.player); } }
    fn entity_leave_level(&self, host: HostSide, event: &mut mod_api::EntityLeaveLevelEvent<'_>) { if matches!(host, HostSide::Server(_)) { slimes::left(event.entity); gadgets::left(event.entity); effects::drop_worn(event.entity); effects::worn::forget(event.entity); } }
    fn living_equipment_change(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingEquipmentChangeEvent<'_>) { effects::armor::equipment(host, event); }
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut mod_api::AttackEntityEvent<'_>) -> Flow { if gadgets::attack(host, event.entity as u32, event.kind) == Flow::Cancel { return Flow::Cancel; } if let Some(t) = host.entity(event.entity as u32) && effects::interact::attack_entity(host, t) { return Flow::Cancel; } effects::melee::attack_entity(host, event) }
    fn entity_interact(&self, host: HostSide, event: &mut mod_api::EntityInteractEvent<'_>) -> Option<mod_api::InteractionResult> { gadgets::interact(host, event) }
    fn register_entity_layers(&self, _cx: &RegistrationContext, event: &mut mod_api::RegisterEntityLayersEvent<'_>) { gadgets::layers(event); }
    fn standalone_models(&self, _cx: &RegistrationContext, event: &mut mod_api::StandaloneModelsEvent<'_>) { gadgets::models(event); }
    fn model_baking_completed(&self, host: &mut dyn ClientHost, _event: &mut mod_api::ModelBakingCompletedEvent) { gadgets::baked(host); }
    fn critical_hit(&self, host: HostSide, event: &mut mod_api::CriticalHitEvent<'_>) { effects::melee::critical_hit(&host, event); }
    fn sweep_attack(&self, host: HostSide, event: &mut mod_api::SweepAttackEvent<'_>) -> Flow { effects::melee::sweep_attack(&host, event) }
    fn living_incoming_damage(&self, level: &mut dyn mod_api::HitHost, event: &mut mod_api::LivingIncomingDamageEvent<'_>) -> Flow {
        effects::melee::incoming(event);
        effects::armor::incoming(level, event)
    }
    fn living_damage_pre(&self, level: &mut dyn mod_api::HitHost, event: &mut mod_api::LivingDamagePreEvent<'_>) { effects::armor::before_damage(level, event); }
    fn living_damage_post(&self, level: &mut dyn mod_api::HitHost, event: &mut mod_api::LivingDamagePostEvent<'_>) { slimes::damaged(event); effects::melee::damaged(level, event); }
    fn mob_effect_applicable(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobEffectApplicableEvent) -> Option<mod_api::EffectApplicable> {
        effects::armor::immune(host, event.entity, event.effect).then_some(mod_api::EffectApplicable::Deny)
    }
    fn living_fall(&self, _context: &dyn LoopContext, event: &mut mod_api::LivingFallEvent<'_>) -> Flow { if slimes::fall(event) == Flow::Cancel { return Flow::Cancel; } effects::worn::fall(event) }
    fn living_knockback(&self, _level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingKnockbackEvent<'_>) -> Flow { effects::more::knockback(event); effects::worn::knockback(event.entity, &mut event.strength); Flow::Continue }
    fn living_visibility(&self, host: &dyn Host, event: &mut mod_api::LivingVisibilityEvent) { effects::worn::visibility(host, event); }
    fn player_input(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerInputEvent<'_>) { effects::worn::input(host, event.player, event.flags); }
    fn mob_effect_added(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobEffectAddedEvent<'_>) { effects::worn::effect_added(host, event.entity, event.new_effect); }
    fn loot_table_load(&self, _context: &dyn mod_api::DataLoadContext, event: &mut mod_api::LootTableLoadEvent<'_>) { treasure::load(event.id, event.table); }
    fn block_drops(&self, _level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockDropsEvent<'_>) -> Flow {
        if let Some(p) = event.breaker && event.experience > 0 { event.experience = effects::mining::bonus(p, event.experience); }
        Flow::Continue
    }
    fn living_experience_drop(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingExperienceDropEvent<'_>) -> Flow {
        if let Some(p) = event.attacking_player { event.amount = effects::worn::experience(host, p, event.amount, Some(event.entity)); }
        Flow::Continue
    }
    fn living_entity_use_item_start(&self, _host: HostSide, event: &mut mod_api::LivingEntityUseItemStartEvent<'_>) -> Flow {
        if TOOLS.get().is_some_and(|t| t.contains_key(&event.stack.item())) && stack::is_broken(event.stack) { Flow::Cancel } else { Flow::Continue }
    }
    fn living_entity_use_item_finish(&self, host: HostSide, event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>) {
        if !TOOLS.get().is_some_and(|t| t.contains_key(&event.stack.item())) {
            if let (HostSide::Server(h), Some(id)) = (&host, event.entity) && event.stack.item().id(&**h) == Some("minecraft:milk_bucket") {
                effects::later(move |h| if let Some(l) = h.entity(id as u32).and_then(|e| h.living(e)) { effects::more::milk(h, l); });
            }
            if let (HostSide::Server(h), Some(id)) = (host, event.entity) && let Some(item @ ("tconstruct:magma_bottle" | "tconstruct:cheese_ingot" | "tconstruct:cheese_block")) = event.stack.item().id(&*h) { let item = item.to_owned(); effects::later(move |h| gadgets::eaten(h, id as u32, &item)); }
            return;
        }
        // la herramienta no se gasta al comerla
        *event.result = Some(event.stack.clone());
        let (Some(id), slot) = (event.entity, effects::hand_slot(event.hand)) else { return };
        if matches!(host, HostSide::Server(_)) { effects::later(move |h| if let Some(l) = h.entity(id as u32).and_then(|e| h.living(e)) { effects::worn::eaten(h, l, slot); }); }
    }
    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut mod_api::LeftClickBlockEvent) -> Flow { effects::mining::left_click(host, event); if effects::interact::attack_block(host, event.pos, event.face) || host.players().acting_player().is_some_and(|p| inventory::attack(host, p)) { Flow::Cancel } else { Flow::Continue } }
    fn left_click_empty(&self, host: &mut dyn mod_api::ClientHost, _event: &mut mod_api::LeftClickEmptyEvent) { inventory::left_empty(host); }
    fn right_click_empty(&self, host: &mut dyn mod_api::ClientHost, _event: &mut mod_api::RightClickEmptyEvent) { inventory::right_empty(host); }
    fn client_setup(&self, context: &mut dyn mod_api::ClientSetupContext, _event: &mut mod_api::ClientSetupEvent) { inventory::client_setup(context); }
    fn client_tick_post(&self, host: &mut dyn mod_api::ClientHost, _event: &mut mod_api::ClientTickPostEvent) { inventory::client_tick(host); }
    fn register_gui_layers(&self, _cx: &RegistrationContext, event: &mut mod_api::RegisterGuiLayersEvent<'_>) { hud::layers(event); }
    fn compute_fov_modifier(&self, _host: &dyn ClientHost, event: &mut mod_api::ComputeFovModifierEvent) { hud::fov(event); }
    fn submit_custom_geometry(&self, _host: &dyn ClientHost, event: &mut mod_api::SubmitCustomGeometryEvent<'_>) { hud::lines(event); }
    fn player_fish(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerFishEvent<'_>) -> Flow { effects::more::fish(host, event); Flow::Continue }
    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow { effects::mining::break_speed(&host, event); Flow::Continue }
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut mod_api::BreakBlockEvent<'_>) -> Flow { effects::mining::break_block(host, event) }
    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut mod_api::LootDropsEvent<'_, '_>) { effects::loot::loot(host, event); }
    fn get_enchantment_level(&self, event: &mut mod_api::GetEnchantmentLevelEvent<'_>) {
        if let Some(id) = TOOLS.get().and_then(|t| t.get(&event.stack.item())) { effects::loot::enchantments(id, event); }
    }
    fn enchanted_block_loot(&self, _level: &dyn mod_api::LevelHost, event: &mut mod_api::EnchantedBlockLootEvent<'_>) {
        if let Some(e) = event.entity { event.level += effects::loot::armor_bonus(e.id(), &event.enchantment.to_string()); }
    }
    fn enchanted_entity_loot(&self, _host: &mut dyn ServerHost, event: &mut mod_api::EnchantedEntityLootEvent<'_>) {
        if let Some(e) = event.attacker { event.level += effects::loot::armor_bonus(e.id(), &event.enchantment.to_string()); }
    }

    fn build_creative_mode_tab_contents(&self, host: HostSide, event: &mut BuildCreativeModeTabContentsEvent<'_>) {
        let host: &dyn Host = match &host { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h };
        let mut out = vec![];
        match event.tab {
            "tconstruct:tools" => for id in DATA.tools.keys() {
                for m in ["iron", "cobalt", "manyullyn", "hepatizon", "slimesteel", "rose_gold", "queens_slime"] { out.extend(stack::with_material(host, id, m)); }
            },
            "tconstruct:tool_parts" => for id in PARTS {
                let stat = tool::part_stat(id);
                for (m, v) in &DATA.materials {
                    if v["def"]["hidden"] == true || DATA.stats(m, stat).is_none() { continue; }
                    let Some(key) = Identifier::parse(&format!("tconstruct:{id}")).ok().and_then(|i| host.item_key(&i)) else { continue };
                    let mut s = ItemStack::of(key);
                    stack::part(&mut s, &format!("tconstruct:{m}"));
                    out.push(s);
                }
            },
            "tconstruct:general" => out = crystals::all(host),
            _ => return,
        }
        let mut seen: Vec<ItemStack> = vec![];
        for s in out { if seen.contains(&s) { continue; } seen.push(s.clone()); let _ = event.output.insert(CreativeTabPlacement::Last, s, CreativeTabVisibility::Both); }
    }

    /// `/tconstruct tool <herramienta> <materiales separados por comas> [modificador=nivel,…] [líquido=cantidad]`
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::op("tconstruct tool <player:player> <tool:word> <parts:text>", 2).executes(|host, _source, call| {
            let word = |n: &str| match call.argument(n) { Some(CommandArgumentValue::String(s)) => s.clone(), _ => String::new() };
            let Some(CommandArgumentValue::Player(player)) = call.argument("player") else { return Err(Box::new(Text::literal("?"))) };
            let (id, parts) = (word("tool"), word("parts"));
            let mut it = parts.split_whitespace();
            let full = |s: &str| if s.contains(':') { s.to_owned() } else { format!("tconstruct:{s}") };
            let mats: Vec<String> = it.next().unwrap_or("").split(',').map(full).collect();
            let mods = it.next().unwrap_or("").split(',').filter(|s| !s.is_empty()).map(|s| { let (n, l) = s.split_once('=').unwrap_or((s, "1")); (full(n), l.parse().unwrap_or(1.0)) }).collect();
            if !DATA.tools.contains_key(short(&id)) || !mats.iter().all(|m| stack::known_material(m)) { return Err(Box::new(Text::literal("herramienta o material desconocido"))); }
            let mut stack = stack::make(host, &id, mats, mods).ok_or_else(|| Box::new(Text::literal("sin objeto")))?;
            if let Some((f, n)) = it.next().and_then(|t| t.split_once('=')) { stack::set_fluid(&mut stack, Some(&core::smeltery::Fluid::new(&full(f), n.parse().unwrap_or(1000)))); }
            player.give_stack(host, stack).map(|_| 1).map_err(|e| Box::new(Text::literal(format!("{e:?}"))))
        }));
    }
}

static TOOLS: OnceLock<HashMap<ItemKey, String>> = OnceLock::new();

/// Una herramienta o pieza, con su id sin espacio de nombres.
struct ToolItem(String);
#[mod_api::sunrise_part]
impl ItemPart for ToolItem {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut mod_api::InventoryTickEvent<'_>) { treasure::tick(&self.0, host, event); }
    fn item_name(&self, _context: &dyn LoopContext, event: &mut ItemNameEvent<'_>) {
        if let Some(n) = event.stack.project().and_then(|s| tooltip::name(&self.0, &s)) { *event.name = Some(n); }
    }
    /// El desgaste se para al romperse: la herramienta queda rota, no desaparece.
    fn damage_item(&self, host: &mut dyn ServerHost, event: &mut DamageItemEvent<'_>) -> Flow { effects::wear::damage_item(&self.0, host, event); Flow::Continue }
    fn can_perform_action(&self, _context: &mod_api::ItemAbilityContext<'_>, event: &mut mod_api::CanPerformActionEvent<'_>) {
        let (Some(f), Some(s)) = (effects::known_facts(), event.stack.project()) else { return };
        if !stack::is_broken(&s) && let Some(g) = effects::Gear::read(&format!("tconstruct:{}", self.0), &s, &f) && effects::interact::ability(&g, &f, event.ability) { event.can_perform = true; }
    }
    fn item_stacked_on_other(&self, host: HostSide, event: &mut mod_api::ItemStackedOnOtherEvent<'_, '_>) -> Flow { inventory::clicked(host, event) }
    fn use_item(&self, host: HostSide, event: &mut mod_api::UseItemEvent<'_>) -> Option<mod_api::InteractionResult> { effects::ranged::use_item(host, event) }
    fn item_interact_mob(&self, host: HostSide, event: &mut mod_api::ItemInteractMobEvent<'_>) -> Option<mod_api::InteractionResult> { effects::interact::on_mob(host, event) }
    fn release_using(&self, host: HostSide, event: &mut mod_api::ReleaseUsingEvent<'_>) { effects::ranged::release(host, event); }
    /// Un punto de desgaste o de reserva no vuelve a levantar la herramienta ni para lo que se está picando.
    fn should_cause_reequip_animation(&self, _host: &dyn ClientHost, event: &mut mod_api::ShouldCauseReequipAnimationEvent<'_>) {
        if !event.slot_changed && event.old.is_some_and(|o| o.item() == event.stack.item() && stack::materials(o) == stack::materials(event.stack) && stack::is_broken(o) == stack::is_broken(event.stack)) { event.reequip = false; }
    }
    fn should_cause_block_break_reset(&self, _host: &dyn ClientHost, event: &mut mod_api::ShouldCauseBlockBreakResetEvent<'_>) {
        if event.held.is_some_and(|o| o.item() == event.stack.item() && stack::materials(o) == stack::materials(event.stack) && stack::is_broken(o) == stack::is_broken(event.stack)) { event.reset = false; }
    }
    fn use_on(&self, mut host: HostSide, event: &mut mod_api::UseOnEvent<'_>) -> Option<mod_api::InteractionResult> { effects::interact::use_on(&mut host, event) }
}

pub const PARTS: &[&str] = &[
    "pick_head", "hammer_head", "small_axe_head", "broad_axe_head", "small_blade", "broad_blade", "adze_head", "large_plate", "bow_limb", "bow_grip", "bowstring", "tool_binding", "tough_binding", "tool_handle",
    "tough_handle", "helmet_plating", "chestplate_plating", "leggings_plating", "boots_plating", "maille", "shield_core", "repair_kit", "arrow_head", "arrow_shaft", "fletching",
];
