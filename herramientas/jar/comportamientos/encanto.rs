//! Encantamientos con efecto propio: al darse el caso que dice su archivo, hacen aparecer cosas (rayos, dinamita encendida…)
//! junto a quien lo sufre. Qué, dónde y con qué mecha en cada nivel lo saca `encantos.py` del código del mod.
use mod_api::{Compound, EnchantmentEffects, EnchantmentEntityEffect, EnchantmentEntityEffectCodec, EnchantmentEntityEffectContext, EntitySpawn, ServerHost, Tag};
use std::sync::Arc;

/// Una cosa que aparece: `suelo` cuenta desde el bloque que se pisa; si no, desde la casilla de los pies.
#[derive(Clone, Copy)]
pub struct Sale {
    pub que: &'static str,
    pub suelo: bool,
    pub lejos: [i32; 3],
    pub mecha: Option<i16>,
}

/// Lo que sale en cada nivel, desde el 1. Los niveles que pasen del último hacen lo del último.
#[derive(Clone, Copy)]
pub struct Encanto(pub &'static [&'static [Sale]]);

impl EnchantmentEntityEffectCodec for Encanto {
    fn decode(&self, _: &mod_api::serde_json::Value) -> Result<Arc<dyn EnchantmentEntityEffect>, String> {
        Ok(Arc::new(*self))
    }
}

impl EnchantmentEntityEffect for Encanto {
    fn apply(&self, host: &mut dyn ServerHost, c: &EnchantmentEntityEffectContext<'_>) {
        let n = (c.level as usize).min(self.0.len());
        let Some(cosas) = n.checked_sub(1).and_then(|i| self.0.get(i)) else { return };
        let Some(nivel) = c.affected.level(host) else { return };
        let p = c.affected.position(host).unwrap_or(c.position);
        for x in *cosas {
            let y = if x.suelo { p[1] - 1.0e-5 } else { p[1] };
            let casilla = [p[0].floor(), y.floor(), p[2].floor()];
            let donde = [0, 1, 2].map(|i| casilla[i] + f64::from(x.lejos[i]) + if i == 1 { 0.0 } else { 0.5 });
            let mut datos = Compound::new();
            if let Some(m) = x.mecha {
                datos.insert("fuse".into(), Tag::Short(m));
            }
            let _ = nivel.summon(host, x.que, donde, datos);
        }
    }
}

pub fn alta(efectos: &mut dyn EnchantmentEffects, id: &str, e: Encanto) {
    if let Ok(id) = mod_api::Identifier::parse(id) {
        let _ = efectos.register_entity(id, Arc::new(e));
    }
}
