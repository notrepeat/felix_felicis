//! Raíces de palabras para la vía rápida de la escucha (propuesta 16, M1).
//!
//! La búsqueda de `universo search` compara por prefijo y no encuentra
//! variantes: «verificar» no encuentra «verificación». Aquí cada palabra se
//! normaliza (minúsculas, sin tildes) y se le quitan sufijos flexivos y
//! derivativos frecuentes del español y del inglés, al estilo de los
//! stemmers Snowball pero más corto: una **lematización ligera**, sin
//! dependencias ni diccionario. Se descartan las palabras vacías.
//!
//! No pretende ser un analizador morfológico: dos palabras distintas pueden
//! compartir raíz y una misma palabra puede quedar con dos raíces según su
//! forma. Para decidir si un criterio aplica basta con que las variantes
//! comunes coincidan; el umbral de la escucha absorbe el resto.
use crate::busqueda::normalizar;
use std::collections::BTreeSet;

/// Largo mínimo de una raíz: no se recorta por debajo.
const MINIMO: usize = 4;

/// Sufijos, del más largo al más corto dentro de cada grupo; se quita el
/// primero que deje una raíz de al menos [`MINIMO`] letras.
const SUFIJOS: &[&str] = &[
    // Derivativos del español.
    "amientos", "imientos", "amiento", "imiento", "aciones", "uciones", "adoras", "adores",
    "ancias", "encias", "idades", "ividad", "acion", "ucion", "adora", "ador", "ancia", "encia",
    "mente", "ables", "ibles", "istas", "ismos", "idad", "able", "ible", "ista", "ismo", "anza",
    "osos", "osas", "ivos", "ivas", "ivo", "iva", "oso", "osa",
    // Formas verbales del español.
    "ariamos", "eriamos", "iriamos", "aremos", "eremos", "iremos", "abamos", "abais", "aban",
    "ando", "iendo", "aron", "ieron", "aste", "iste", "amos", "emos", "imos", "aran", "eran",
    "iran", "aria", "eria", "iria", "ados", "idos", "adas", "idas", "aba", "ado", "ido", "ada",
    "ida", "ara", "era", "ira", "an", "en", "ar", "er", "ir", // Inglés.
    "ations", "ation", "ated", "ates", "ate", "ments", "ment", "ings", "ing", "ness", "ers", "ied",
    "ies", "ed", "ly", // Plural y vocal final.
    "es", "os", "as", "s", "a", "e", "o",
];

/// Pronombres enclíticos que se quitan tras un infinitivo o gerundio
/// («reutilizarlo», «verificándolo»).
const ENCLITICOS: &[&str] = &[
    "selos", "selas", "los", "las", "les", "nos", "lo", "la", "le", "se", "me", "te",
];

/// Palabras vacías del español y del inglés (ya normalizadas).
const VACIAS: &[&str] = &[
    "a", "al", "algo", "ante", "antes", "asi", "aun", "bien", "cada", "como", "con", "cual",
    "cuando", "de", "del", "desde", "donde", "dos", "el", "ella", "ellos", "en", "entre", "era",
    "es", "esa", "ese", "eso", "esta", "este", "esto", "estos", "estas", "fue", "ha", "hay",
    "hace", "hacer", "la", "las", "le", "les", "lo", "los", "mas", "me", "mi", "mis", "muy",
    "nada", "ni", "no", "nos", "o", "otra", "otro", "para", "pero", "poco", "por", "porque", "que",
    "quiero", "se", "sea", "ser", "si", "sin", "sobre", "solo", "son", "su", "sus", "tambien",
    "te", "tiene", "todo", "todos", "tu", "un", "una", "uno", "unos", "va", "vez", "y", "ya", "yo",
    "the", "and", "or", "of", "to", "in", "on", "for", "with", "is", "are", "be", "it", "this",
    "that", "an", "as", "at", "by", "from", "we", "you", "i", "do", "not", "please", "can", "will",
    "should", "would", "ok",
];

/// La raíz de una palabra ya normalizada (minúsculas, sin tildes).
pub fn raiz(palabra: &str) -> String {
    let mut p = palabra.to_string();
    for e in ENCLITICOS {
        if let Some(base) = p.strip_suffix(e) {
            if ["ar", "er", "ir", "ando", "iendo"]
                .iter()
                .any(|v| base.ends_with(v))
                && base.chars().count() >= MINIMO + 2
            {
                p = base.to_string();
                break;
            }
        }
    }
    for s in SUFIJOS {
        if let Some(base) = p.strip_suffix(s) {
            if base.chars().count() >= MINIMO {
                return base.to_string();
            }
        }
    }
    p
}

/// Raíces de las palabras con contenido de `texto`, sin repetidas.
pub fn raices(texto: &str) -> BTreeSet<String> {
    normalizar(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 3 && !VACIAS.contains(p))
        .filter(|p| !p.chars().all(|c| c.is_ascii_digit()))
        .map(raiz)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variantes_comunes_comparten_raiz() {
        for grupo in [
            &["verificar", "verificación", "verificamos", "verifica"][..],
            &[
                "reutilizar",
                "reutilizarlo",
                "reutilizando",
                "reutilización",
            ],
            &["componente", "componentes"],
            &["validate", "validation", "validated"],
        ] {
            let r: BTreeSet<String> = grupo.iter().map(|p| raiz(&normalizar(p))).collect();
            assert_eq!(r.len(), 1, "{grupo:?} → {r:?}");
        }
    }

    #[test]
    fn descarta_vacias_numeros_y_palabras_cortas() {
        let r = raices("Antes de crear el 2º botón, ¿hay uno que sirva? OK");
        assert!(r.contains("boton"), "{r:?}");
        assert!(
            !r.iter().any(|x| x == "antes" || x == "de" || x == "ok"),
            "{r:?}"
        );
    }
}
