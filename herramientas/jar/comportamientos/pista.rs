//! Líneas de ayuda al señalar un objeto que siempre dicen lo mismo.
use mod_api::{ClientHost, ItemPart, Text, TooltipEvent};

pub struct Pista(pub Vec<Text>);

#[mod_api::sunrise_part]
impl ItemPart for Pista {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_, '_>) {
        for l in &self.0 {
            let _ = event.lines.push((l.clone(), u32::MAX));
        }
    }
}

pub fn de_color(mut t: Text, color: &str) -> Text {
    t.style.color = Some(color.to_owned());
    t
}
