//! Lo que la pantalla hace con el texto que manda el servidor. Sin nada del juego.

/// Lo más que se acepta juntar, por si el servidor miente.
const TOPE: usize = 2_000_000;

/// Lo que va llegando a trozos y lo último completo.
pub struct Llegado {
    a_medias: String,
    pub completo: String,
}

impl Llegado {
    pub const fn nuevo() -> Self {
        Self { a_medias: String::new(), completo: String::new() }
    }

    pub fn llegar(&mut self, primero: bool, ultimo: bool, texto: &str) {
        if primero {
            self.a_medias.clear();
        }
        if self.a_medias.len() + texto.len() > TOPE {
            return;
        }
        self.a_medias.push_str(texto);
        if ultimo {
            self.completo = std::mem::take(&mut self.a_medias);
        }
    }
}

/// Cambia cada «⟦clase:mod:id⟧» por su nombre, o por su id si no tiene.
pub fn con_nombres(texto: &str, nombre: &dyn Fn(&str, &str) -> Option<String>) -> String {
    let mut sale = String::new();
    let mut queda = texto;
    while let Some((antes, resto)) = queda.split_once('⟦') {
        let Some((marca, despues)) = resto.split_once('⟧') else { break };
        let (clase, id) = marca.split_once(':').unwrap_or(("", marca));
        match antes.strip_suffix(" de ") {
            Some(cuanto) if clase == "fluido" => sale += &format!("{cuanto} mB de "),
            _ => sale += antes,
        }
        sale += &nombre(clase, id).unwrap_or_else(|| id.to_owned());
        queda = despues;
    }
    sale + queda
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nombres_en_su_idioma() {
        let n = |c: &str, id: &str| (c == "fluido").then(|| format!("Lava<{id}>"));
        assert_eq!(
            con_nombres("Cambia 100 de ⟦fluido:a:lava⟧ por 5 de ⟦objeto:a:palo⟧.", &n),
            "Cambia 100 mB de Lava<a:lava> por 5 de a:palo."
        );
        assert_eq!(con_nombres("sin marcas ⟦rota", &n), "sin marcas ⟦rota");
    }

    #[test]
    fn trozos_en_orden() {
        let mut l = Llegado::nuevo();
        l.llegar(true, false, "medio perdido");
        l.llegar(true, false, "ab");
        assert_eq!(l.completo, "");
        l.llegar(false, true, "cd");
        assert_eq!(l.completo, "abcd");
    }
}
