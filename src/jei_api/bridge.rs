//! A JEI plugin that reaches JEI from a mod compiled apart from it.
//!
//! [`JeiPlugin`]s registered through JEI's event need the two mods to be compiled together, which
//! Starling on Android does not do: there each mod is a library of its own, and the Cargo feature
//! of an optional dependency is never on. So a mod can also leave its plugin in a registry of its
//! own, `<mod id>:jei_plugin_v1`, where JEI looks for it. All that crosses is made of the standard
//! library's and `mod_api`'s types alone, which every mod shares: types of JEI's would be other
//! types in the other library.
//!
//! To use it, copy JEI's `src/api` folder into the mod as a module (`jei_api`, say), write the
//! plugin against that copy, and call [`publish`] from `Hooks::register`. The mod needs
//! `capabilities = ["registries"]`, but no dependency on JEI, nor JEI to be installed. A recipe added to another mod's category arrives
//! there, but its value is one that category cannot read.
//!
//! The registry's name holds the version of these types: change one, and the name must change.

use super::*;
use mod_api::{
    DrawContext, FluidStack, HostRegistries, ItemStack, Registrar, RegistryKey, RegistryOptions,
    ScreenView, Text,
};
use std::any::Any;
use std::sync::{Arc, OnceLock};

type Payload = Arc<dyn Any + Send + Sync>;
type Area = [i32; 4];
/// Type, id, name, mod and payload.
type Custom = (String, String, Text, String, Option<Payload>);
/// One of the three is there.
type Ingredient = (Option<ItemStack>, Option<FluidStack>, Option<Custom>);
/// Role, place and size, ingredients, name, tooltip, `[background, output frame]`, shown index.
type Slot = (
    u8,
    Area,
    Vec<Ingredient>,
    Option<String>,
    Vec<Text>,
    [bool; 2],
    usize,
);
type Recipe = (Option<String>, Payload);
type Focuses = Vec<(u8, Ingredient)>;
/// Slots, invisible ingredients, shapeless, the button's place, linked slots.
type Layout = (
    Vec<Slot>,
    Vec<(u8, Vec<Ingredient>)>,
    Option<Option<(i32, i32)>>,
    Option<(i32, i32)>,
    Vec<Vec<usize>>,
);
/// A sprite's name or an ingredient.
type Icon = (Option<String>, Option<Ingredient>);
/// The message and the missing slots; neither for [`RecipeTransferError::Internal`].
type Refusal = (Option<Box<Text>>, Option<Vec<usize>>);
/// Whether the context is [`UidContext::Recipe`].
type InRecipe = bool;

type Subtype = Arc<dyn Fn(&Ingredient, InRecipe) -> Option<String> + Send + Sync>;
/// Type, name, unique id, tooltip, drawing.
type Kind = (
    String,
    Arc<dyn Fn(&Custom) -> Text + Send + Sync>,
    Arc<dyn Fn(&Custom, InRecipe) -> String + Send + Sync>,
    Arc<dyn Fn(&Custom) -> Vec<Text> + Send + Sync>,
    Arc<dyn Fn(&mut dyn DrawContext, &Custom, [f32; 2], f32) + Send + Sync>,
);
/// Type, title, size, icon and border; then the category's methods.
type Category = (
    (String, Text, [i32; 2], Option<Icon>, bool),
    Arc<dyn Fn(&Recipe, &Focuses) -> Layout + Send + Sync>,
    Arc<dyn Fn(&Recipe, &[Slot], &mut dyn DrawContext, [f32; 2], [f32; 2], i32) + Send + Sync>,
    Arc<dyn Fn(&Recipe, &[Slot], [f32; 2]) -> Vec<Text> + Send + Sync>,
    Arc<dyn Fn(&mut dyn DrawContext, [f32; 2], i32) + Send + Sync>,
    Arc<dyn Fn(&Recipe) -> bool + Send + Sync>,
    Arc<dyn Fn(&Recipe, &[Slot]) -> Option<(usize, Ingredient)> + Send + Sync>,
    Arc<dyn Fn(&Recipe, &Focuses) -> bool + Send + Sync>,
);
/// Menu, category, check and move.
type Transfer = (
    Option<String>,
    String,
    Arc<dyn Fn(&mut dyn ClientHost, &Recipe, &[Slot]) -> Result<(), Refusal> + Send + Sync>,
    Arc<dyn Fn(&mut dyn ClientHost, &Recipe, &[Slot], bool) -> Result<(), Refusal> + Send + Sync>,
);
/// A place to click and the categories it opens.
type Click = (Area, Vec<String>);
/// Excluded areas, places to click, what is under the mouse, where to drop and the drop.
type Screen = (
    Arc<dyn Fn(&ScreenView<'_>) -> Vec<Area> + Send + Sync>,
    Arc<dyn Fn(&ScreenView<'_>, [f32; 2]) -> Vec<Click> + Send + Sync>,
    Arc<dyn Fn(&ScreenView<'_>, [f32; 2]) -> Option<Ingredient> + Send + Sync>,
    Arc<dyn Fn(&ScreenView<'_>, &Ingredient) -> Vec<Area> + Send + Sync>,
    Arc<dyn Fn(&mut dyn ClientHost, usize, &Ingredient) + Send + Sync>,
);

/// What a plugin registers, phase by phase.
type Collected = (
    // Item and fluid subtypes.
    [Vec<(String, Subtype)>; 2],
    // Ingredient types, and the ingredients in the list from the start.
    (Vec<Kind>, Vec<Ingredient>),
    // Extra ingredients.
    Vec<Ingredient>,
    // Aliases.
    Vec<(Ingredient, Vec<String>)>,
    Vec<Category>,
    // Recipes and catalysts by category.
    Vec<(String, Vec<Recipe>)>,
    Vec<(String, Vec<Ingredient>)>,
    Vec<Transfer>,
    // Handlers and places to click by screen.
    Vec<(String, Vec<Screen>)>,
    Vec<(String, Vec<Click>)>,
    // The runtime is there (true) or gone.
    Arc<dyn Fn(bool) + Send + Sync>,
);

/// What a mod leaves for JEI: its plugin's name and what gathers all it registers.
pub type Offer = (
    String,
    Arc<dyn Fn(&dyn ClientHost) -> Collected + Send + Sync>,
);

const NAME: &str = "jei_plugin_v1";

/// Leaves `plugin` where JEI looks for it, from `Hooks::register` of the mod `mod_id`.
pub fn publish(r: &mut dyn Registrar, mod_id: &str, plugin: Arc<dyn JeiPlugin>) {
    let key: RegistryKey<Offer> = RegistryKey::new(registry_of(mod_id));
    r.declare_registry(key, RegistryOptions::new());
    r.register_entry(key, &format!("{mod_id}:plugin"), offer(plugin));
}

/// The plugins that the mods left with [`publish`], without those of the mods turned off. The name
/// of a plugin alone where gathering what it registers panicked.
pub fn published(host: &dyn ClientHost) -> Vec<Result<Arc<dyn JeiPlugin>, String>> {
    // The mods are the same until the game closes, so their names are kept once.
    static REGISTRIES: OnceLock<Vec<(String, &'static str)>> = OnceLock::new();
    let registries = REGISTRIES.get_or_init(|| {
        let mods = host.mods();
        let found = mods.ids().map(|id| (id.to_owned(), registry_of(id)));
        found.collect()
    });
    let mut plugins = Vec::new();
    for (mod_id, registry) in registries {
        let key: RegistryKey<Offer> = RegistryKey::new(registry);
        let Some(offers) = host.registry(key).filter(|_| host.on(mod_id)) else {
            continue;
        };
        plugins.extend(offers.iter().map(|(_, _, offer)| adopt(offer, host)));
    }
    plugins
}

fn registry_of(mod_id: &str) -> &'static str {
    Box::leak(format!("{mod_id}:{NAME}").into_boxed_str())
}

// ---------------------------------------------------------------------------------------------
// The values, out and back.

fn role_out(role: RecipeIngredientRole) -> u8 {
    match role {
        RecipeIngredientRole::Input => 0,
        RecipeIngredientRole::Output => 1,
        RecipeIngredientRole::Catalyst => 2,
        RecipeIngredientRole::RenderOnly => 3,
    }
}

fn role_in(role: u8) -> RecipeIngredientRole {
    match role {
        0 => RecipeIngredientRole::Input,
        1 => RecipeIngredientRole::Output,
        2 => RecipeIngredientRole::Catalyst,
        _ => RecipeIngredientRole::RenderOnly,
    }
}

fn context_in(in_recipe: InRecipe) -> UidContext {
    if in_recipe {
        UidContext::Recipe
    } else {
        UidContext::Ingredient
    }
}

fn custom_out(custom: &CustomIngredient) -> Custom {
    let c = custom.clone();
    (c.type_id.0, c.id, c.display_name, c.mod_id, c.data)
}

fn custom_in(custom: &Custom) -> CustomIngredient {
    let (type_id, id, display_name, mod_id, data) = custom.clone();
    CustomIngredient {
        type_id: IngredientTypeId(type_id),
        id,
        display_name,
        mod_id,
        data,
    }
}

fn ingredient_out(ingredient: &TypedIngredient) -> Ingredient {
    match ingredient {
        TypedIngredient::Item(stack) => (Some(stack.clone()), None, None),
        TypedIngredient::Fluid(stack) => (None, Some(stack.clone()), None),
        TypedIngredient::Custom(custom) => (None, None, Some(custom_out(custom))),
    }
}

/// `None` only for an ingredient that holds nothing, which [`ingredient_out`] never makes.
fn ingredient_in(ingredient: &Ingredient) -> Option<TypedIngredient> {
    match ingredient {
        (Some(stack), _, _) => Some(TypedIngredient::Item(stack.clone())),
        (_, Some(stack), _) => Some(TypedIngredient::Fluid(stack.clone())),
        (_, _, Some(custom)) => Some(TypedIngredient::Custom(custom_in(custom))),
        _ => None,
    }
}

fn all_out(ingredients: &[TypedIngredient]) -> Vec<Ingredient> {
    ingredients.iter().map(ingredient_out).collect()
}

fn all_in(ingredients: &[Ingredient]) -> Vec<TypedIngredient> {
    ingredients.iter().filter_map(ingredient_in).collect()
}

fn slot_out(slot: &RecipeSlot) -> Slot {
    (
        role_out(slot.role),
        [slot.x, slot.y, slot.width, slot.height],
        all_out(&slot.ingredients),
        slot.slot_name.clone(),
        slot.tooltip_lines.clone(),
        [slot.draw_background, slot.output_background],
        slot.display_index,
    )
}

fn slot_in(slot: &Slot) -> RecipeSlot {
    let (role, [x, y, width, height], ingredients, name, tooltip, [back, output], shown) = slot;
    RecipeSlot {
        role: role_in(*role),
        x: *x,
        y: *y,
        width: *width,
        height: *height,
        ingredients: all_in(ingredients),
        slot_name: name.clone(),
        tooltip_lines: tooltip.clone(),
        draw_background: *back,
        output_background: *output,
        display_index: *shown,
    }
}

fn slots_out(slots: &[RecipeSlot]) -> Vec<Slot> {
    slots.iter().map(slot_out).collect()
}

fn slots_in(slots: &[Slot]) -> Vec<RecipeSlot> {
    slots.iter().map(slot_in).collect()
}

fn recipe_out(recipe: &RegisteredRecipe) -> Recipe {
    (recipe.id.clone(), recipe.data.clone())
}

fn recipe_in(recipe: &Recipe) -> RegisteredRecipe {
    let (id, data) = recipe.clone();
    RegisteredRecipe { id, data }
}

fn focuses_out(focuses: &FocusGroup) -> Focuses {
    let out = |f: &Focus| (role_out(f.role), ingredient_out(&f.ingredient));
    focuses.focuses.iter().map(out).collect()
}

fn focuses_in(focuses: &Focuses) -> FocusGroup {
    let back = |(role, ingredient): &(u8, Ingredient)| {
        Some(Focus {
            role: role_in(*role),
            ingredient: ingredient_in(ingredient)?,
        })
    };
    FocusGroup {
        focuses: focuses.iter().filter_map(back).collect(),
    }
}

fn layout_out(layout: RecipeLayoutBuilder) -> Layout {
    let invisible = layout.invisible.iter();
    (
        slots_out(&layout.slots),
        invisible
            .map(|(role, list)| (role_out(*role), all_out(list)))
            .collect(),
        layout.shapeless,
        layout.transfer_button_pos,
        layout.focus_links,
    )
}

fn refusal_out(error: RecipeTransferError) -> Refusal {
    match error {
        RecipeTransferError::Internal => (None, None),
        RecipeTransferError::UserFacing(text) => (Some(text), None),
        RecipeTransferError::MissingSlots {
            message,
            missing_slot_indices,
        } => (Some(message), Some(missing_slot_indices)),
    }
}

fn refusal_in(refusal: Refusal) -> RecipeTransferError {
    match refusal {
        (Some(message), Some(missing_slot_indices)) => RecipeTransferError::MissingSlots {
            message,
            missing_slot_indices,
        },
        (Some(message), None) => RecipeTransferError::UserFacing(message),
        (None, _) => RecipeTransferError::Internal,
    }
}

fn area_out(area: Rect2i) -> Area {
    [area.x, area.y, area.width, area.height]
}

fn area_in([x, y, width, height]: Area) -> Rect2i {
    Rect2i::new(x, y, width, height)
}

fn click_out(click: &ClickableArea) -> Click {
    let types = click.recipe_types.iter().map(|t| t.0.clone());
    (area_out(click.area), types.collect())
}

fn click_in((area, types): &Click) -> ClickableArea {
    let types = types.iter().map(RecipeTypeId::new);
    ClickableArea::new(area_in(*area), types.collect())
}

// ---------------------------------------------------------------------------------------------
// The mod's side: its plugin as functions.

/// `plugin` as [`publish`] leaves it.
pub fn offer(plugin: Arc<dyn JeiPlugin>) -> Offer {
    let uid = plugin.plugin_uid();
    (uid, Arc::new(move |host| collected(&plugin, host)))
}

fn collected(plugin: &Arc<dyn JeiPlugin>, host: &dyn ClientHost) -> Collected {
    let mut subtypes = SubtypeManager::default();
    let mut to_subtypes = SubtypeRegistration {
        manager: &mut subtypes,
    };
    plugin.register_item_subtypes(&mut to_subtypes);
    plugin.register_fluid_subtypes(&mut to_subtypes);
    let interpreters = [subtypes.item_interpreters, subtypes.fluid_interpreters];

    let mut types = IngredientRegistration::default();
    plugin.register_ingredients(&mut types);
    let mut extra = ExtraIngredientRegistration::default();
    plugin.register_extra_ingredients(&mut extra);
    let mut aliases = AliasRegistration::default();
    plugin.register_ingredient_aliases(&mut aliases);
    let mut categories = CategoryRegistration::default();
    plugin.register_categories(&mut categories);
    let mut recipes = RecipeRegistration::default();
    plugin.register_recipes(host, &mut recipes);
    let mut catalysts = CatalystRegistration::default();
    plugin.register_recipe_catalysts(&mut catalysts);
    let mut transfers = TransferRegistration::default();
    plugin.register_recipe_transfer_handlers(&mut transfers);
    let mut screens = GuiHandlerRegistration::default();
    plugin.register_gui_handlers(&mut screens);

    let plugin = plugin.clone();
    (
        interpreters.map(|list| {
            let out = list.into_iter().map(|(id, i)| (id, subtype_out(i)));
            out.collect()
        }),
        (
            types.handlers.into_values().map(kind_out).collect(),
            all_out(&types.ingredients),
        ),
        all_out(&extra.extras),
        (aliases.aliases.iter())
            .map(|(ingredient, names)| (ingredient_out(ingredient), names.clone()))
            .collect(),
        categories
            .categories
            .into_iter()
            .map(category_out)
            .collect(),
        (recipes.recipes.iter())
            .map(|(kind, list)| (kind.0.clone(), list.iter().map(recipe_out).collect()))
            .collect(),
        (catalysts.catalysts.iter())
            .map(|(kind, list)| (kind.0.clone(), all_out(list)))
            .collect(),
        transfers.handlers.into_iter().map(transfer_out).collect(),
        (screens.container_handlers.into_iter())
            .map(|(id, list)| (id, list.into_iter().map(screen_out).collect()))
            .collect(),
        (screens.clickable_areas.into_iter())
            .map(|(id, list)| (id, list.iter().map(click_out).collect()))
            .collect(),
        Arc::new(move |available| {
            if available {
                plugin.on_runtime_available();
            } else {
                plugin.on_runtime_unavailable();
            }
        }),
    )
}

fn subtype_out(interpreter: Arc<dyn SubtypeInterpreter>) -> Subtype {
    Arc::new(move |ingredient, in_recipe| {
        interpreter.subtype_uid(&ingredient_in(ingredient)?, context_in(in_recipe))
    })
}

fn kind_out(handler: Arc<dyn IngredientTypeHandler>) -> Kind {
    let [name, unique, tooltip, draw] = [(); 4].map(|()| handler.clone());
    (
        handler.ingredient_type_id().0,
        Arc::new(move |custom| name.display_name(&custom_in(custom))),
        Arc::new(move |custom, in_recipe| {
            unique.unique_id(&custom_in(custom), context_in(in_recipe))
        }),
        Arc::new(move |custom| tooltip.tooltip_lines(&custom_in(custom))),
        Arc::new(move |to, custom, at, size| draw.draw(to, &custom_in(custom), at, size)),
    )
}

fn category_out(category: Arc<dyn RecipeCategory>) -> Category {
    let icon = category.icon().map(|icon| match icon {
        CategoryIcon::Sprite(name) => (Some(name), None),
        CategoryIcon::Ingredient(ingredient) => (None, Some(ingredient_out(&ingredient))),
    });
    let facts = (
        category.recipe_type().0,
        category.title(),
        [category.width(), category.height()],
        icon,
        category.needs_recipe_border(),
    );
    let [set, draw, tooltip, background, focus, output, shown] = [(); 7].map(|()| category.clone());
    (
        facts,
        Arc::new(move |recipe, focuses| {
            let mut layout = RecipeLayoutBuilder::default();
            set.set_recipe(&mut layout, &recipe_in(recipe), &focuses_in(focuses));
            layout_out(layout)
        }),
        Arc::new(move |recipe, slots, to, origin, mouse, ticks| {
            let slots = slots_in(slots);
            draw.draw(&recipe_in(recipe), &slots, to, origin, mouse, ticks);
        }),
        Arc::new(move |recipe, slots, mouse| {
            tooltip.tooltip(&recipe_in(recipe), &slots_in(slots), mouse)
        }),
        Arc::new(move |to, origin, ticks| background.draw_background(to, origin, ticks)),
        Arc::new(move |recipe| focus.uses_focus(&recipe_in(recipe))),
        Arc::new(move |recipe, slots| {
            let (index, now) = output.displayed_output(&recipe_in(recipe), &slots_in(slots))?;
            Some((index, ingredient_out(&now)))
        }),
        Arc::new(move |recipe, focuses| {
            shown.is_shown_for(&recipe_in(recipe), &focuses_in(focuses))
        }),
    )
}

fn transfer_out(handler: Arc<dyn RecipeTransferHandler>) -> Transfer {
    let check = handler.clone();
    (
        handler.menu_type().map(str::to_owned),
        handler.recipe_type().0,
        Arc::new(move |host, recipe, slots| {
            let done = check.check_transfer(host, &recipe_in(recipe), &slots_in(slots));
            done.map_err(refusal_out)
        }),
        Arc::new(move |host, recipe, slots, max| {
            let done = handler.transfer(host, &recipe_in(recipe), &slots_in(slots), max);
            done.map_err(refusal_out)
        }),
    )
}

fn screen_out(handler: Arc<dyn GuiContainerHandler>) -> Screen {
    let [extra, clicks, under, targets, accept] = [(); 5].map(|()| handler.clone());
    (
        Arc::new(move |screen| {
            extra
                .extra_areas(screen)
                .into_iter()
                .map(area_out)
                .collect()
        }),
        Arc::new(move |screen, mouse| {
            let areas = clicks.clickable_areas(screen, mouse);
            areas.iter().map(click_out).collect()
        }),
        Arc::new(move |screen, mouse| {
            let found = under.ingredient_under_mouse(screen, mouse)?;
            Some(ingredient_out(&found))
        }),
        Arc::new(move |screen, ingredient| {
            let Some(ingredient) = ingredient_in(ingredient) else {
                return Vec::new();
            };
            let areas = targets.ghost_targets(screen, &ingredient);
            areas.into_iter().map(area_out).collect()
        }),
        Arc::new(move |host, target, ingredient| {
            if let Some(ingredient) = ingredient_in(ingredient) {
                accept.accept_ghost(host, target, &ingredient);
            }
        }),
    )
}

// ---------------------------------------------------------------------------------------------
// JEI's side: the functions as a plugin.

/// The plugin that `offer` was made of, with what it registers now; its name if it panics.
pub fn adopt(offer: &Offer, host: &dyn ClientHost) -> Result<Arc<dyn JeiPlugin>, String> {
    let (uid, collect) = offer;
    let gather = std::panic::AssertUnwindSafe(|| collect(host));
    let collected = std::panic::catch_unwind(gather).map_err(|_| uid.clone())?;
    let uid = uid.clone();
    Ok(Arc::new(Adopted { uid, collected }))
}

struct Adopted {
    uid: String,
    collected: Collected,
}

impl JeiPlugin for Adopted {
    fn plugin_uid(&self) -> String {
        self.uid.clone()
    }

    fn register_item_subtypes(&self, registration: &mut SubtypeRegistration<'_>) {
        let c = &self.collected;
        for (id, subtype) in &c.0[0] {
            registration.register_item_subtype(id, Arc::new(Far(subtype.clone())));
        }
    }

    fn register_fluid_subtypes(&self, registration: &mut SubtypeRegistration<'_>) {
        let c = &self.collected;
        for (id, subtype) in &c.0[1] {
            registration.register_fluid_subtype(id, Arc::new(Far(subtype.clone())));
        }
    }

    fn register_ingredients(&self, registration: &mut IngredientRegistration) {
        let c = &self.collected;
        for kind in &c.1.0 {
            registration.register(Arc::new(Far(kind.clone())), Vec::new());
        }
        registration.ingredients.extend(all_in(&c.1.1));
    }

    fn register_extra_ingredients(&self, registration: &mut ExtraIngredientRegistration) {
        let c = &self.collected;
        registration.add_extra_ingredients(all_in(&c.2));
    }

    fn register_ingredient_aliases(&self, registration: &mut AliasRegistration) {
        let c = &self.collected;
        for (ingredient, names) in &c.3 {
            if let Some(ingredient) = ingredient_in(ingredient) {
                registration.add_aliases(ingredient, names.iter().cloned());
            }
        }
    }

    fn register_categories(&self, registration: &mut CategoryRegistration) {
        let c = &self.collected;
        for category in &c.4 {
            registration.add_category(Arc::new(Far(category.clone())));
        }
    }

    fn register_recipes(&self, _: &dyn ClientHost, registration: &mut RecipeRegistration) {
        let c = &self.collected;
        for (kind, recipes) in &c.5 {
            let recipes = recipes.iter().map(recipe_in);
            registration.add_registered_recipes(RecipeTypeId::new(kind), recipes);
        }
    }

    fn register_recipe_catalysts(&self, registration: &mut CatalystRegistration) {
        let c = &self.collected;
        for (kind, catalysts) in &c.6 {
            for catalyst in all_in(catalysts) {
                registration.add_catalyst(RecipeTypeId::new(kind), catalyst);
            }
        }
    }

    fn register_recipe_transfer_handlers(&self, registration: &mut TransferRegistration) {
        let c = &self.collected;
        for transfer in &c.7 {
            registration.add_transfer_handler(Arc::new(Far(transfer.clone())));
        }
    }

    fn register_gui_handlers(&self, registration: &mut GuiHandlerRegistration) {
        let c = &self.collected;
        for (id, screens) in &c.8 {
            for screen in screens {
                registration.add_gui_container_handler(id, Arc::new(Far(screen.clone())));
            }
        }
        for (id, clicks) in &c.9 {
            let areas = registration.clickable_areas.entry(id.clone()).or_default();
            areas.extend(clicks.iter().map(click_in));
        }
    }

    fn on_runtime_available(&self) {
        (self.collected.10)(true);
    }

    fn on_runtime_unavailable(&self) {
        (self.collected.10)(false);
    }
}

/// A part of a plugin of the other library, as functions.
struct Far<T>(T);

impl SubtypeInterpreter for Far<Subtype> {
    fn subtype_uid(&self, ingredient: &TypedIngredient, context: UidContext) -> Option<String> {
        (self.0)(&ingredient_out(ingredient), context == UidContext::Recipe)
    }
}

impl IngredientTypeHandler for Far<Kind> {
    fn ingredient_type_id(&self) -> IngredientTypeId {
        IngredientTypeId::new(&self.0.0)
    }
    fn display_name(&self, ingredient: &CustomIngredient) -> Text {
        (self.0.1)(&custom_out(ingredient))
    }
    fn unique_id(&self, ingredient: &CustomIngredient, context: UidContext) -> String {
        (self.0.2)(&custom_out(ingredient), context == UidContext::Recipe)
    }
    fn tooltip_lines(&self, ingredient: &CustomIngredient) -> Vec<Text> {
        (self.0.3)(&custom_out(ingredient))
    }
    fn draw(
        &self,
        draw: &mut dyn DrawContext,
        ingredient: &CustomIngredient,
        at: [f32; 2],
        size: f32,
    ) {
        (self.0.4)(draw, &custom_out(ingredient), at, size);
    }
}

impl RecipeCategory for Far<Category> {
    fn recipe_type(&self) -> RecipeTypeId {
        RecipeTypeId::new(&self.0.0.0)
    }
    fn title(&self) -> Text {
        self.0.0.1.clone()
    }
    fn width(&self) -> i32 {
        self.0.0.2[0]
    }
    fn height(&self) -> i32 {
        self.0.0.2[1]
    }
    fn icon(&self) -> Option<CategoryIcon> {
        let (sprite, ingredient) = self.0.0.3.as_ref()?;
        match sprite {
            Some(name) => Some(CategoryIcon::Sprite(name.clone())),
            None => ingredient_in(ingredient.as_ref()?).map(CategoryIcon::Ingredient),
        }
    }
    fn needs_recipe_border(&self) -> bool {
        self.0.0.4
    }
    fn set_recipe(
        &self,
        builder: &mut RecipeLayoutBuilder,
        recipe: &RegisteredRecipe,
        focuses: &FocusGroup,
    ) {
        let (slots, invisible, shapeless, button, links) =
            (self.0.1)(&recipe_out(recipe), &focuses_out(focuses));
        // The links count from this layout's first slot.
        let before = builder.slots.len();
        builder.slots.extend(slots_in(&slots));
        let invisible = invisible.iter();
        let invisible = invisible.map(|(role, list)| (role_in(*role), all_in(list)));
        builder.invisible.extend(invisible);
        builder.shapeless = shapeless.or(builder.shapeless);
        builder.transfer_button_pos = button.or(builder.transfer_button_pos);
        let links = links.into_iter();
        let links = links.map(|link| link.into_iter().map(|slot| slot + before).collect());
        builder.focus_links.extend(links);
    }
    fn draw(
        &self,
        recipe: &RegisteredRecipe,
        slots: &[RecipeSlot],
        draw: &mut dyn DrawContext,
        origin: [f32; 2],
        mouse: [f32; 2],
        gui_ticks: i32,
    ) {
        let (recipe, slots) = (recipe_out(recipe), slots_out(slots));
        (self.0.2)(&recipe, &slots, draw, origin, mouse, gui_ticks);
    }
    fn tooltip(
        &self,
        recipe: &RegisteredRecipe,
        slots: &[RecipeSlot],
        mouse: [f32; 2],
    ) -> Vec<Text> {
        (self.0.3)(&recipe_out(recipe), &slots_out(slots), mouse)
    }
    fn draw_background(&self, draw: &mut dyn DrawContext, origin: [f32; 2], gui_ticks: i32) {
        (self.0.4)(draw, origin, gui_ticks);
    }
    fn uses_focus(&self, recipe: &RegisteredRecipe) -> bool {
        (self.0.5)(&recipe_out(recipe))
    }
    fn displayed_output(
        &self,
        recipe: &RegisteredRecipe,
        shown: &[RecipeSlot],
    ) -> Option<(usize, TypedIngredient)> {
        let (index, now) = (self.0.6)(&recipe_out(recipe), &slots_out(shown))?;
        Some((index, ingredient_in(&now)?))
    }
    fn is_shown_for(&self, recipe: &RegisteredRecipe, focuses: &FocusGroup) -> bool {
        (self.0.7)(&recipe_out(recipe), &focuses_out(focuses))
    }
}

impl RecipeTransferHandler for Far<Transfer> {
    fn menu_type(&self) -> Option<&str> {
        self.0.0.as_deref()
    }
    fn recipe_type(&self) -> RecipeTypeId {
        RecipeTypeId::new(&self.0.1)
    }
    fn check_transfer(
        &self,
        host: &mut dyn ClientHost,
        recipe: &RegisteredRecipe,
        slots: &[RecipeSlot],
    ) -> Result<(), RecipeTransferError> {
        (self.0.2)(host, &recipe_out(recipe), &slots_out(slots)).map_err(refusal_in)
    }
    fn transfer(
        &self,
        host: &mut dyn ClientHost,
        recipe: &RegisteredRecipe,
        slots: &[RecipeSlot],
        max_transfer: bool,
    ) -> Result<(), RecipeTransferError> {
        let (recipe, slots) = (recipe_out(recipe), slots_out(slots));
        (self.0.3)(host, &recipe, &slots, max_transfer).map_err(refusal_in)
    }
}

impl GuiContainerHandler for Far<Screen> {
    fn extra_areas(&self, screen: &ScreenView<'_>) -> Vec<Rect2i> {
        (self.0.0)(screen).into_iter().map(area_in).collect()
    }
    fn clickable_areas(&self, screen: &ScreenView<'_>, mouse: [f32; 2]) -> Vec<ClickableArea> {
        (self.0.1)(screen, mouse).iter().map(click_in).collect()
    }
    fn ingredient_under_mouse(
        &self,
        screen: &ScreenView<'_>,
        mouse: [f32; 2],
    ) -> Option<TypedIngredient> {
        ingredient_in(&(self.0.2)(screen, mouse)?)
    }
    fn ghost_targets(&self, screen: &ScreenView<'_>, ingredient: &TypedIngredient) -> Vec<Rect2i> {
        let areas = (self.0.3)(screen, &ingredient_out(ingredient));
        areas.into_iter().map(area_in).collect()
    }
    fn accept_ghost(&self, host: &mut dyn ClientHost, target: usize, ingredient: &TypedIngredient) {
        (self.0.4)(host, target, &ingredient_out(ingredient));
    }
}

