//! Efectos de estado propios del mod: cuándo toca y qué hacen en cada tic. Los `if` los saca `efectos.py` del código del mod.
use mod_api::{ApplyEffectTickEvent, GameRuleValue, Host, MobEffectPart, ShouldApplyEffectTickThisTickEvent};

pub struct Efecto {
    pub toca: fn(&mut ShouldApplyEffectTickThisTickEvent),
    pub hace: Box<dyn Fn(&dyn Host, &mut ApplyEffectTickEvent<'_>) + Send + Sync>,
}

/// Una regla del juego de sí o no, en la dimensión de quien lo sufre.
#[allow(dead_code)]
pub fn regla(host: &dyn Host, dimension: &str, id: &str) -> bool {
    host.level(dimension).is_some_and(|l| matches!(l.game_rule(host, id), Ok(Some(GameRuleValue::Bool(true)))))
}

#[mod_api::sunrise_part]
impl MobEffectPart for Efecto {
    fn should_apply_effect_tick_this_tick(&self, _: &dyn Host, event: &mut ShouldApplyEffectTickThisTickEvent) {
        (self.toca)(event);
    }

    fn apply_effect_tick(&self, host: &dyn Host, event: &mut ApplyEffectTickEvent<'_>) {
        (self.hace)(host, event);
    }
}
