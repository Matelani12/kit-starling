//! Núcleo de Tinkers' Construct sin tocar el juego: datos, fórmulas y cálculo de herramientas.
//! Interpreta los mismos JSON del mod original (src/gen, los escribe bin/conv.py).
pub mod data;
pub mod foreign;
pub mod formula;
pub mod recipes;
pub mod shapes;
pub mod smeltery;
pub mod tool;
pub mod worktable;
#[cfg(test)]
mod tests;

/// `tconstruct:x` -> `x`; los demás espacios se quedan enteros.
pub fn short(id: &str) -> &str {
    id.strip_prefix("tconstruct:").unwrap_or(id)
}

/// Mods que prefiere el usuario (excepciones del puente), del más al menos preferido.
static PREFERRED: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(Vec::new());
pub fn prefer(mods: Vec<String>) { *PREFERRED.write().unwrap_or_else(std::sync::PoisonError::into_inner) = mods; }

/// Cuál de los objetos de una etiqueta la representa, sin depender del orden de carga: el del mod que
/// prefiere el usuario; si no, minecraft, tconstruct y por nombre. Los fluidos que corren, al final.
pub fn represent<T>(all: impl IntoIterator<Item = (String, T)>) -> Option<(String, T)> {
    let preferred = PREFERRED.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    let rank = |id: &str| {
        let (space, name) = id.split_once(':').unwrap_or(("minecraft", id));
        let own = match space { "minecraft" => 0, "tconstruct" => 1, _ => 2 };
        (name.starts_with("flowing_") || name.ends_with("_flowing"), preferred.iter().position(|p| p == space).unwrap_or(usize::MAX), own)
    };
    all.into_iter().min_by(|a, b| rank(&a.0).cmp(&rank(&b.0)).then_with(|| a.0.cmp(&b.0)))
}
