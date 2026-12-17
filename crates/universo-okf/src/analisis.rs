//! Vía lenta de la escucha (propuesta 16, M1): la parte pura del analizador.
//! Extrae los turnos de texto de un transcript JSONL de Claude Code, arma el
//! pedido al modelo y lee su respuesta como propuestas para la cola.
//!
//! El analizador produce cuatro tipos de propuesta:
//! - `candidata`: criterio expresado por la persona, con la guía de U13;
//! - `caso`: una situación con la decisión que tomó la persona;
//! - `dificil`: un caso difícil, en que la persona corrigió o rechazó lo que
//!   hizo el agente;
//! - `sin_criterio`: una decisión que el agente tomó sin criterio aplicable.
//!
//! Ninguna propuesta llega a un universo sin pasar por `universo revisar`
//! (M3). Las que repiten cinco palabras seguidas del tramo se descartan
//! ([`crate::registro_caso::tramo_repetido`]): al repositorio llegan
//! paráfrasis.
use crate::registro_caso::{TRAMO, tramo_repetido};
use serde_json::{Value, json};

/// Tipos de propuesta que acepta la cola.
pub const TIPOS: [&str; 4] = ["candidata", "caso", "dificil", "sin_criterio"];
/// Caracteres máximos de un campo de texto de una propuesta.
pub const MAX_CAMPO: usize = 300;
/// Propuestas máximas por tramo.
pub const MAX_PROPUESTAS: usize = 20;

/// Un turno de texto del transcript.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turno {
    /// `persona` o `agente`.
    pub quien: &'static str,
    pub texto: String,
}

/// El texto de un `message.content` de Claude Code: una cadena o una lista de
/// bloques, de los que sólo cuentan los de tipo `text`.
fn texto_de(contenido: &Value) -> Option<String> {
    match contenido {
        Value::String(s) => Some(s.clone()),
        Value::Array(bloques) => {
            let partes: Vec<&str> = bloques
                .iter()
                .filter(|b| b["type"] == "text")
                .filter_map(|b| b["text"].as_str())
                .collect();
            (!partes.is_empty()).then(|| partes.join("\n"))
        }
        _ => None,
    }
}

/// Los turnos de texto de unas líneas JSONL del transcript. Se saltan las
/// líneas dañadas, los resultados de herramientas, las llamadas a herramientas
/// y lo que no es un mensaje.
pub fn turnos(lineas: &[&str]) -> Vec<Turno> {
    let mut salida = Vec::new();
    for linea in lineas {
        let Ok(v) = serde_json::from_str::<Value>(linea) else {
            continue;
        };
        let quien = match v["type"].as_str() {
            Some("user") => "persona",
            Some("assistant") => "agente",
            _ => continue,
        };
        if v["isMeta"] == true {
            continue;
        }
        let Some(texto) = texto_de(&v["message"]["content"]) else {
            continue;
        };
        let texto = texto.trim();
        if texto.is_empty() || texto.starts_with("<command-") || texto.starts_with("<local-command")
        {
            continue;
        }
        salida.push(Turno {
            quien,
            texto: texto.to_string(),
        });
    }
    salida
}

/// El tramo como texto plano, un turno por bloque.
pub fn tramo(turnos: &[Turno]) -> String {
    turnos
        .iter()
        .map(|t| format!("[{}]\n{}\n", t.quien, t.texto))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Inicio de la sección de la skill que describe los argumentos del MCP,
/// generada por `universo-mcp`: al analizador no le sirve.
const INICIO_INTERFAZ_MCP: &str = "<!-- interfaz-mcp:inicio";

/// La guía sin la sección de la interfaz del MCP (va al final de la skill).
fn guia_de_deteccion(guia: &str) -> &str {
    guia.find(INICIO_INTERFAZ_MCP)
        .map_or(guia, |i| &guia[..i])
        .trim_end()
}

/// El pedido al modelo: la guía, el criterio ya guardado (títulos) y el tramo.
pub fn pedido(guia: &str, criterios: &[String], tramo: &str) -> String {
    let guia = guia_de_deteccion(guia);
    let mut lista = criterios
        .iter()
        .take(200)
        .map(|c| format!("- {c}"))
        .collect::<Vec<_>>()
        .join("\n");
    if lista.is_empty() {
        lista = "(ninguno)".into();
    }
    format!(
        "Eres el analizador de Felix. Lee el tramo de conversación entre una persona y un agente y propone, \
         sin inventar, lo que la persona podría querer guardar. Nada de lo que propongas se guarda sin que la \
         persona lo revise.\n\n\
         Reglas:\n\
         - Escribe paráfrasis concisas en tercera persona impersonal. Nunca copies cinco palabras seguidas de la \
           conversación: las propuestas que lo hagan se descartan.\n\
         - No incluyas nombres de personas, credenciales, secretos ni datos personales.\n\
         - Si no hay nada que proponer, devuelve una lista vacía. Es preferible no proponer a proponer ruido.\n\n\
         Tipos de propuesta:\n\
         - \"candidata\": criterio general que la persona expresó o validó (usa la guía de abajo). Campos: \
           \"texto\", \"validacion\" (\"explicita\" o \"implicita\").\n\
         - \"caso\": una situación concreta en que la persona tomó una decisión. Campos: \"situacion\", \
           \"decision\" (etiqueta corta y reutilizable), \"rasgos\" (lista de rasgos de la situación que no \
           nombren la decisión), \"materia\" (ingeniería, diseño, escritura…), opcionales \"porque\" y \
           \"resultado\".\n\
         - \"dificil\": la persona corrigió o rechazó lo que hizo el agente. Mismos campos que \"caso\"; la \
           decisión es lo que la persona pidió en su lugar.\n\
         - \"sin_criterio\": el agente tomó una decisión con consecuencias sin que hubiera criterio aplicable \
           entre los ya guardados. Campos: \"decision\", \"materia\".\n\n\
         Responde sólo con un objeto JSON: {{\"propuestas\": [{{\"tipo\": \"...\", ...}}]}}\n\n\
         Criterio ya guardado (títulos):\n{lista}\n\n\
         Guía para detectar criterio:\n{guia}\n\n\
         Tramo:\n{tramo}\n"
    )
}

/// El primer objeto JSON de `texto` (puede venir rodeado de texto o de un
/// bloque de código).
pub fn objeto_json(texto: &str) -> Option<Value> {
    let inicio = texto.find('{')?;
    let fin = texto.rfind('}')?;
    (fin > inicio)
        .then(|| serde_json::from_str(&texto[inicio..=fin]).ok())
        .flatten()
}

/// La respuesta del modelo y su consumo de tokens: acepta la envoltura de
/// `claude -p --output-format json` (`result` y `usage`) o el objeto directo.
pub fn leer_respuesta(salida: &str) -> (Option<Value>, u64, u64) {
    let envoltura = objeto_json(salida);
    if let Some(v) = &envoltura {
        if let Some(resultado) = v["result"].as_str() {
            let usage = &v["usage"];
            let entrada = usage["input_tokens"].as_u64().unwrap_or(0)
                + usage["cache_read_input_tokens"].as_u64().unwrap_or(0)
                + usage["cache_creation_input_tokens"].as_u64().unwrap_or(0);
            let salida_t = usage["output_tokens"].as_u64().unwrap_or(0);
            return (objeto_json(resultado), entrada, salida_t);
        }
    }
    (envoltura, 0, 0)
}

fn campo(v: &Value, clave: &str) -> Option<String> {
    v[clave]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= MAX_CAMPO)
        .filter(|s| !s.chars().any(char::is_control))
        .map(str::to_string)
}

/// Por qué se descartó una propuesta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Descarte {
    /// Le falta un campo o tiene un tipo desconocido.
    Invalida,
    /// Repite cinco palabras seguidas del tramo.
    Copia,
}

/// Las propuestas válidas de la respuesta, normalizadas, y cuántas se
/// descartaron por cada motivo (inválidas, copias).
pub fn propuestas(respuesta: &Value, tramo: &str) -> (Vec<Value>, usize, usize) {
    let mut validas = Vec::new();
    let (mut invalidas, mut copias) = (0, 0);
    let lista = respuesta["propuestas"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for p in lista.iter().take(MAX_PROPUESTAS) {
        match normalizar_propuesta(p, tramo) {
            Ok(v) => validas.push(v),
            Err(Descarte::Invalida) => invalidas += 1,
            Err(Descarte::Copia) => copias += 1,
        }
    }
    invalidas += lista.len().saturating_sub(MAX_PROPUESTAS);
    (validas, invalidas, copias)
}

fn normalizar_propuesta(p: &Value, tramo: &str) -> Result<Value, Descarte> {
    let tipo = p["tipo"].as_str().ok_or(Descarte::Invalida)?;
    let v = match tipo {
        "candidata" => {
            let validacion = match p["validacion"].as_str() {
                Some("explicita") => "explicita",
                _ => "implicita",
            };
            json!({"tipo": tipo, "texto": campo(p, "texto").ok_or(Descarte::Invalida)?,
                   "validacion": validacion})
        }
        "caso" | "dificil" => {
            let rasgos: Vec<String> = p["rasgos"]
                .as_array()
                .map(|r| {
                    r.iter()
                        .filter_map(|x| x.as_str())
                        .map(str::trim)
                        .filter(|x| !x.is_empty() && x.chars().count() <= 100)
                        .take(10)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let mut v = json!({"tipo": tipo,
                "situacion": campo(p, "situacion").ok_or(Descarte::Invalida)?,
                "decision": campo(p, "decision").ok_or(Descarte::Invalida)?,
                "materia": campo(p, "materia").unwrap_or_else(|| "sin materia".into()),
                "rasgos": rasgos});
            for opcional in ["porque", "resultado"] {
                if let Some(t) = campo(p, opcional) {
                    v[opcional] = json!(t);
                }
            }
            v
        }
        "sin_criterio" => json!({"tipo": tipo,
            "decision": campo(p, "decision").ok_or(Descarte::Invalida)?,
            "materia": campo(p, "materia").unwrap_or_else(|| "sin materia".into())}),
        _ => return Err(Descarte::Invalida),
    };
    let copia = textos_de(&v)
        .iter()
        .any(|t| tramo_repetido(t, tramo, TRAMO).is_some());
    if copia {
        return Err(Descarte::Copia);
    }
    Ok(v)
}

/// Los textos de una propuesta que se guardarían.
pub fn textos_de(v: &Value) -> Vec<String> {
    let mut t: Vec<String> = ["texto", "situacion", "decision", "porque", "resultado"]
        .iter()
        .filter_map(|k| v[*k].as_str().map(str::to_string))
        .collect();
    if let Some(r) = v["rasgos"].as_array() {
        t.extend(r.iter().filter_map(|x| x.as_str().map(str::to_string)));
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_pedido_lleva_la_guia_sin_la_interfaz_del_mcp() {
        let guia = "# Detectar\n\nQué es criterio.\n\n<!-- interfaz-mcp:inicio (x) -->\n## Interfaz del MCP\n<!-- interfaz-mcp:fin -->\n";
        let p = pedido(guia, &[], "tramo");
        assert!(p.contains("Qué es criterio."), "{p}");
        assert!(
            !p.contains("Interfaz del MCP") && !p.contains("interfaz-mcp"),
            "{p}"
        );
        assert!(pedido("sin marcas", &[], "t").contains("sin marcas"));
    }

    #[test]
    fn extrae_solo_turnos_de_texto() {
        let lineas = [
            r#"{"type":"user","message":{"role":"user","content":"Siempre reutiliza antes de crear"}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Entendido"},{"type":"tool_use","name":"Bash"}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"salida"}]}}"#,
            r#"{"type":"user","isMeta":true,"message":{"content":"meta"}}"#,
            r#"{"type":"summary","summary":"x"}"#,
            "roto",
        ];
        let t = turnos(&lineas);
        assert_eq!(
            t,
            vec![
                Turno {
                    quien: "persona",
                    texto: "Siempre reutiliza antes de crear".into()
                },
                Turno {
                    quien: "agente",
                    texto: "Entendido".into()
                },
            ]
        );
    }

    #[test]
    fn lee_la_envoltura_y_descarta_copias_e_invalidas() {
        let envoltura = json!({"result": "```json\n{\"propuestas\": [\
            {\"tipo\":\"candidata\",\"texto\":\"Reutilizar antes de crear\",\"validacion\":\"explicita\"},\
            {\"tipo\":\"candidata\",\"texto\":\"siempre reutiliza antes de crear algo\"},\
            {\"tipo\":\"caso\",\"situacion\":\"Pedido de botón con uno similar disponible\",\"decision\":\"reutilizar\",\"rasgos\":[\"existe algo parecido\"]},\
            {\"tipo\":\"otro\"}]}\n```",
            "usage": {"input_tokens": 10, "cache_read_input_tokens": 5, "output_tokens": 7}})
        .to_string();
        let (r, entrada, salida) = leer_respuesta(&envoltura);
        assert_eq!((entrada, salida), (15, 7));
        let tramo = "[persona]\nsiempre reutiliza antes de crear algo nuevo\n";
        let (validas, invalidas, copias) = propuestas(&r.unwrap(), tramo);
        assert_eq!(validas.len(), 2, "{validas:?}");
        assert_eq!((invalidas, copias), (1, 1));
        assert_eq!(validas[1]["materia"], "sin materia");
    }
}
