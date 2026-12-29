//! `LevelingValue` y las fórmulas en notación postfija de los módulos.
use serde_json::Value;

pub fn leveling(m: &Value, level: f32) -> f32 {
    let n = |k: &str| m.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    n("flat") + n("each_level") * level
}

/// Evalúa una fórmula en notación polaca inversa. `None` si está mal formada.
pub fn postfix(formula: &[Value], var: &dyn Fn(&str) -> Option<f32>) -> Option<f32> {
    let mut st: Vec<f32> = Vec::with_capacity(8);
    for t in formula {
        if let Some(n) = t.as_f64() {
            st.push(n as f32);
            continue;
        }
        let s = t.as_str()?;
        if let Some(name) = s.strip_prefix('$') {
            st.push(var(name)?);
            continue;
        }
        // operadores de pila y de un operando
        match s {
            "duplicate" => { let a = *st.last()?; st.push(a); continue; }
            "swap" => { let n = st.len(); if n < 2 { return None; } st.swap(n - 1, n - 2); continue; }
            _ => {}
        }
        let r = st.pop()?;
        let one = match s {
            "negate" => Some(-r),
            "abs" => Some(r.abs()),
            "floor" => Some(r.floor()),
            "ceil" => Some(r.ceil()),
            "sqrt" => Some(r.sqrt()),
            "non-negative" => Some(if r < 0.0 { 0.0 } else { r }),
            "percent_clamp" => Some(r.clamp(0.0, 1.0)),
            _ => None,
        };
        if let Some(v) = one { st.push(v); continue; }
        let l = st.pop()?;
        let b = |c: bool| if c { 1.0 } else { 0.0 };
        let pow = |a: f32, b: f32| (a as f64).powf(b as f64) as f32;
        st.push(match s {
            "+" => l + r,
            "-" => l - r,
            "!-" => r - l,
            "*" => l * r,
            // dividir entre cero da cero, como en el original
            "/" => if r == 0.0 { 0.0 } else { l / r },
            "!/" => if l == 0.0 { 0.0 } else { r / l },
            "^" => pow(l, r),
            "!^" => pow(r, l),
            "==" => b(l == r),
            "!=" => b(l != r),
            "<" => b(l < r),
            "<=" => b(l <= r),
            ">" => b(l > r),
            ">=" => b(l >= r),
            "~~" => b((r - l).abs() < 1e-5),
            "!~" => b((r - l).abs() >= 1e-5),
            "min" => l.min(r),
            "max" => l.max(r),
            _ => return None,
        });
    }
    (st.len() == 1).then(|| st[0])
}

/// El valor de un módulo: su fórmula si la tiene, y si no `flat + each_level * nivel`.
/// `percent` multiplica la base; sin él se suma escalado por `multiplier`.
pub fn module_value(m: &Value, level: f32, base: f32, multiplier: f32, value_name: &str, extra: &dyn Fn(&str) -> Option<f32>) -> f32 {
    if let Some(f) = m.get("formula").and_then(Value::as_array) {
        let var = |n: &str| match n {
            "level" => Some(level),
            "multiplier" => Some(multiplier),
            n if n == value_name => Some(base),
            n => extra(n),
        };
        return postfix(f, &var).unwrap_or(base);
    }
    let v = leveling(m, level);
    if m.get("percent").and_then(Value::as_bool).unwrap_or(false) {
        base * (1.0 + v)
    } else {
        base + v * multiplier
    }
}
