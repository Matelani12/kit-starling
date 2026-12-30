//! Hornos que cocinan más deprisa (o más despacio) que el normal.
//!
//! Portado de `ModFurnaceBlockEntity` y su `AbstractFurnaceEntityMixin` de SimpleOres (PauleM, CC0-1.0). El horno lo lleva el
//! propio juego; aquí solo se le cambia cuánto tarda, al empezar cada cosa y al echar combustible, que es cuando él lo calcula.
use std::ops::ControlFlow;
use std::sync::OnceLock;

use mod_api::{BlockEntityTypeAddBlocksEvent, BlockEntityTypeKey, BlockKey, Compound, Host, Identifier, ItemStack, LevelRef, RecipeInput, ServerHost, Tag};

/// Cada horno con las veces que va más deprisa que el normal.
pub static HORNOS: OnceLock<Vec<(BlockKey, f64)>> = OnceLock::new();

/// Que el juego los tenga por hornos: sin esto son un bloque macizo con dibujo de horno.
pub static TIPO: OnceLock<BlockEntityTypeKey> = OnceLock::new();
pub fn son_hornos(event: &mut BlockEntityTypeAddBlocksEvent<'_>) {
    if let (Some(tipo), Some(h)) = (TIPO.get(), HORNOS.get()) {
        event.modify(*tipo, &h.iter().map(|x| x.0).collect::<Vec<_>>());
    }
}

pub fn ajusta(host: &mut dyn ServerHost, hornos: &[(BlockKey, f64)], pos: [i32; 3]) {
    // El aviso no dice en qué mundo está: se mira en todos, y al que ya está bien no se le toca nada.
    let mut niveles: Vec<LevelRef> = Vec::new();
    let _ = host.levels().visit_levels(&mut |n| {
        niveles.push(n);
        ControlFlow::Continue(())
    });
    for nivel in niveles {
        let Some(s) = nivel.block_state(&*host, pos) else { continue };
        if let Some((_, veces)) = hornos.iter().find(|h| h.0 == s.block()) {
            uno(host, nivel, pos, *veces);
        }
    }
}
fn uno(host: &mut dyn ServerHost, nivel: LevelRef, pos: [i32; 3], veces: f64) -> Option<()> {
    let horno = host.block_entity(nivel, pos)?;
    let datos = horno.data(&*host)?;
    let num = |k: &str| match datos.get(&k.into()) {
        Some(Tag::Int(n)) => Some(*n),
        _ => None,
    };
    let (va, total) = (num("cooking_time_spent")?, num("cooking_total_time")?);
    let prisa = match datos.get(&"speed_multiplier".into()) {
        Some(Tag::Float(f)) => f32::from_bits(*f),
        _ => 1.0,
    };
    let Some(Tag::List(cosas)) = datos.get(&"Items".into()) else { return None };
    let entra = cosas.iter().find_map(|c| match c {
        Tag::Compound(c) if matches!(c.get(&"Slot".into()), Some(Tag::Byte(0))) => ItemStack::from_nbt(&*host, c),
        _ => None,
    })?;
    let receta = nivel.recipe_for(&*host, &Identifier::parse("minecraft:smelting").ok()?, &RecipeInput::Single(entra)).ok()??;
    let normal = (receta.processing_time as f32 / prisa).ceil() as i32;
    let debe = (f64::from(normal) / veces) as i32;
    if debe <= 0 || total == debe {
        return None;
    }
    // Lo ya cocinado vale lo mismo en el tiempo nuevo.
    let lleva = if total > 0 { (i64::from(va) * i64::from(debe) / i64::from(total)).max(1) as i32 } else { va };
    let mut c = Compound::default();
    c.insert("cooking_total_time".into(), Tag::Int(debe));
    c.insert("cooking_time_spent".into(), Tag::Int(lleva));
    let _ = horno.merge_data_quiet(host, c);
    Some(())
}
