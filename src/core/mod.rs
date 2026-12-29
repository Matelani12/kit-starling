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
