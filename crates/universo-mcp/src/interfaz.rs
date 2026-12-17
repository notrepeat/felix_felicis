//! La interfaz que el servidor anuncia, como fuente única: las definiciones
//! de `tools/list` son las que validan la forma de los argumentos (con el
//! campo culpable), las que arman las `instructions` de `initialize` y las
//! que generan la sección de la skill `felix-criterio` que describe el MCP.
//! Así la skill no puede quedar con otros nombres de campo que el servidor.
use serde_json::{Map, Value, json};

/// Esquema de argumentos que llevan todas las herramientas.
pub const ESQUEMA: &str = "felix-mcp-v1";

/// Marcas de la sección generada en `skills/felix-criterio/SKILL.md`.
pub const INICIO_SKILL: &str =
    "<!-- interfaz-mcp:inicio (generada desde universo-mcp; no editar a mano) -->";
pub const FIN_SKILL: &str = "<!-- interfaz-mcp:fin -->";

/// La skill de esta versión, la misma que instala `universo conectar`.
pub const SKILL: &str = include_str!("../../../skills/felix-criterio/SKILL.md");

/// Nombres de la CLI (`universo capturar --proyecto …`) que un agente suele
/// usar como campos del MCP, con el campo que corresponde.
const NOMBRES_CLI: [(&str, &str); 12] = [
    ("texto", "text"),
    ("proyecto", "project"),
    ("tarea", "task"),
    ("validacion", "validation"),
    ("autor", "author"),
    ("motivo", "reason"),
    ("nota", "note"),
    ("contexto", "context"),
    ("universo", "universe"),
    ("consulta", "query"),
    ("materia", "subject"),
    ("situacion", "situation"),
];

/// Tope de problemas por respuesta y de largo del nombre de campo que se
/// repite: los nombres los elige el agente y no deben inflar la respuesta.
const MAX_PROBLEMAS: usize = 16;
const MAX_NOMBRE: usize = 64;

/// Indicación que acompaña a `invalid_tool_arguments` con problemas de forma.
pub const PISTA: &str = "Arguments follow this tool's inputSchema in tools/list: English field names, schema \"felix-mcp-v1\", no extra fields. They are not the flags of the universo CLI. Fix the fields in problems and call again once; if it fails again, tell the owner.";

/// Pista cuando la forma era válida y la herramienta rechazó un valor (por
/// ejemplo, un texto de varias líneas o sólo espacios).
pub const PISTA_VALOR: &str = "The shape of the arguments is valid but the tool rejected a value: texts must be a single line, not blank, without control characters, within their maxLength; dates follow their pattern. Fix it and call again once; if it fails again, tell the owner.";

/// Un problema de forma en los argumentos de una llamada.
#[derive(Debug, Clone, PartialEq)]
pub struct Problema {
    pub campo: String,
    pub problema: &'static str,
    pub esperado: Option<String>,
}

impl Problema {
    pub fn a_json(&self) -> Value {
        let mut v = json!({"field": self.campo, "problem": self.problema});
        if let Some(e) = &self.esperado {
            v["expected"] = json!(e);
        }
        v
    }
}

fn nombre_acotado(campo: &str) -> String {
    campo.chars().take(MAX_NOMBRE).collect()
}

/// Lo que espera una propiedad, en pocas palabras.
fn esperado(prop: &Value) -> String {
    if let Some(c) = prop.get("const") {
        return format!("{c}");
    }
    if let Some(valores) = prop.get("enum").and_then(Value::as_array) {
        let v: Vec<String> = valores.iter().map(|v| format!("{v}")).collect();
        return format!("one of {}", v.join(", "));
    }
    let tipo = prop.get("type").and_then(Value::as_str).unwrap_or("value");
    let mut texto = tipo.to_string();
    let (min, max) = match tipo {
        "string" => (prop.get("minLength"), prop.get("maxLength")),
        "integer" | "number" => (prop.get("minimum"), prop.get("maximum")),
        "array" => (prop.get("minItems"), prop.get("maxItems")),
        _ => (None, None),
    };
    let unidad = match tipo {
        "string" => " characters",
        "array" => " items",
        _ => "",
    };
    match (min, max) {
        (Some(a), Some(b)) => texto.push_str(&format!(", {a}-{b}{unidad}")),
        (None, Some(b)) => texto.push_str(&format!(", at most {b}{unidad}")),
        (Some(a), None) => texto.push_str(&format!(", at least {a}{unidad}")),
        (None, None) => {}
    }
    texto
}

/// Entero en el sentido de JSON Schema: `5.0` también lo es.
fn entero(v: &Value) -> Option<f64> {
    v.as_i64()
        .map(|n| n as f64)
        .or_else(|| v.as_u64().map(|n| n as f64))
        .or_else(|| v.as_f64().filter(|f| f.fract() == 0.0))
}

/// Si `valor` cumple la propiedad. Cubre el subconjunto de JSON Schema que
/// usan las definiciones de este servidor; `pattern` no se revisa aquí (lo
/// revisa la herramienta). Nunca rechaza lo que la herramienta acepta: los
/// largos se cuentan en caracteres, que nunca son más que los bytes.
fn cumple(prop: &Value, valor: &Value) -> bool {
    if let Some(c) = prop.get("const") {
        return valor == c;
    }
    if let Some(valores) = prop.get("enum").and_then(Value::as_array) {
        if !valores.contains(valor) {
            return false;
        }
    }
    let numero = |clave: &str| prop.get(clave).and_then(Value::as_f64);
    match prop.get("type").and_then(Value::as_str) {
        Some("string") => {
            let Some(s) = valor.as_str() else {
                return false;
            };
            let n = s.chars().count() as f64;
            numero("minLength").is_none_or(|m| n >= m) && numero("maxLength").is_none_or(|m| n <= m)
        }
        Some("integer") => entero(valor).is_some_and(|n| {
            numero("minimum").is_none_or(|m| n >= m) && numero("maximum").is_none_or(|m| n <= m)
        }),
        Some("boolean") => valor.is_boolean(),
        Some("object") => valor.is_object(),
        Some("array") => valor.as_array().is_some_and(|items| {
            let n = items.len() as f64;
            numero("maxItems").is_none_or(|m| n <= m)
                && numero("minItems").is_none_or(|m| n >= m)
                && prop
                    .get("items")
                    .is_none_or(|esquema| items.iter().all(|i| cumple(esquema, i)))
        }),
        _ => true,
    }
}

/// Revisa la forma de `argumentos` contra la definición de la herramienta
/// (la misma de `tools/list`). Devuelve los problemas, en orden: faltantes,
/// sobrantes (con el nombre correcto si es un nombre de la CLI) y valores.
pub fn validar(definicion: &Value, argumentos: &Map<String, Value>) -> Vec<Problema> {
    let esquema = &definicion["inputSchema"];
    let props = esquema["properties"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    let mut problemas = Vec::new();
    for requerido in esquema["required"].as_array().into_iter().flatten() {
        let Some(campo) = requerido.as_str() else {
            continue;
        };
        if !argumentos.contains_key(campo) {
            problemas.push(Problema {
                campo: campo.to_string(),
                problema: "missing",
                esperado: props.get(campo).map(esperado),
            });
        }
    }
    for (campo, valor) in argumentos {
        match props.get(campo) {
            None => {
                let sugerido = NOMBRES_CLI
                    .iter()
                    .find(|(cli, mcp)| *cli == campo && props.contains_key(*mcp))
                    .map(|(_, mcp)| format!("use \"{mcp}\""));
                problemas.push(Problema {
                    campo: nombre_acotado(campo),
                    problema: "unknown",
                    esperado: sugerido,
                });
            }
            Some(prop) if !cumple(prop, valor) => problemas.push(Problema {
                campo: campo.clone(),
                problema: "invalid_value",
                esperado: Some(esperado(prop)),
            }),
            Some(_) => {}
        }
    }
    problemas.truncate(MAX_PROBLEMAS);
    problemas
}

/// Cuerpo de `invalid_tool_arguments` con sus problemas y la pista. Repite
/// nombres de campo, nunca valores.
pub fn error_argumentos(herramienta: &str, problemas: &[Problema]) -> Value {
    let pista = if problemas.is_empty() {
        PISTA_VALOR
    } else {
        PISTA
    };
    json!({"schema": ESQUEMA, "status": "error", "code": "invalid_tool_arguments",
           "tool": herramienta,
           "problems": problemas.iter().map(Problema::a_json).collect::<Vec<_>>(),
           "hint": pista})
}

/// Campos de una definición: (obligatorios, opcionales), cada uno con sus
/// valores admitidos si los fija el esquema.
fn campos(definicion: &Value) -> (Vec<String>, Vec<String>) {
    let esquema = &definicion["inputSchema"];
    let requeridos: Vec<&str> = esquema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let formato = |nombre: &str, prop: &Value| -> String {
        if let Some(c) = prop.get("const") {
            format!("`{nombre}: {c}`")
        } else if let Some(valores) = prop.get("enum").and_then(Value::as_array) {
            let v: Vec<&str> = valores.iter().filter_map(Value::as_str).collect();
            format!("`{nombre}` ({})", v.join(" \\| "))
        } else {
            format!("`{nombre}`")
        }
    };
    let props = esquema["properties"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    let obligatorios = requeridos
        .iter()
        .filter_map(|r| props.get(*r).map(|p| formato(r, p)))
        .collect();
    let opcionales = props
        .iter()
        .filter(|(n, _)| !requeridos.contains(&n.as_str()))
        .map(|(n, p)| formato(n, p))
        .collect();
    (obligatorios, opcionales)
}

/// La interfaz en markdown, generada desde las definiciones: la tabla de
/// campos y las reglas que el esquema solo no dice. Es la sección de la skill
/// y el núcleo de las `instructions`.
pub fn resumen(definiciones: &[Value]) -> String {
    let mut s = String::new();
    s.push_str("## Interfaz del MCP\n\n");
    s.push_str(
        "Los argumentos del MCP **no son los flags de la CLI**: van en inglés, todos \
         llevan `schema: \"felix-mcp-v1\"` y no se acepta ningún campo de más. Si tu \
         cliente difiere las herramientas, carga el esquema antes de llamar (en \
         Claude Code: `ToolSearch` con `select:mcp__felix-criterio__<herramienta>`).\n\n",
    );
    s.push_str("| Herramienta | Obligatorios | Opcionales |\n|---|---|---|\n");
    for d in definiciones {
        let nombre = d["name"].as_str().unwrap_or_default();
        let (obligatorios, opcionales) = campos(d);
        let lista = |v: &[String]| {
            if v.is_empty() {
                "—".to_string()
            } else {
                v.join(", ")
            }
        };
        s.push_str(&format!(
            "| `{nombre}` | {} | {} |\n",
            lista(&obligatorios),
            lista(&opcionales)
        ));
    }
    s.push_str(
        "\n- `author` es el nombre del agente, sin prefijo: el servidor lo guarda como \
         `agente:<author>`.\n\
         - `universe` elige el universo de `felix.toml`; sin él, el por defecto. Sólo \
         `search` acepta `\"todos\"`.\n\
         - Si la respuesta es `invalid_tool_arguments`, `problems` dice qué campo falta \
         (`missing`), sobra (`unknown`, con el nombre correcto si usaste uno de la CLI) \
         o no vale (`invalid_value`). Corrige y reintenta una vez; si vuelve a fallar, \
         guarda con la CLI y avísale al dueño. Nunca dejes una captura fallida sin \
         decirlo.\n",
    );
    s
}

/// Las definiciones de un servidor con `--criterio`, escritura y métricas:
/// las que describe la skill.
pub fn definiciones_completas() -> Vec<Value> {
    let mut d = crate::dominio::herramientas(true, true);
    d.push(crate::metricas::definicion());
    d.push(crate::expediente::definicion());
    d
}

/// La sección generada de la skill, con sus marcas.
pub fn seccion_skill() -> String {
    format!(
        "{INICIO_SKILL}\n{}{FIN_SKILL}",
        resumen(&definiciones_completas())
    )
}

/// Estado de la skill instalada frente a la de esta versión.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum EstadoSkill {
    AlDia,
    Desactualizada,
    /// No está instalada (o no se pudo leer): puede ser otro cliente.
    Ausente,
}

pub fn estado_skill(instalada: Option<&str>) -> EstadoSkill {
    match instalada {
        None => EstadoSkill::Ausente,
        Some(t) if t == SKILL => EstadoSkill::AlDia,
        Some(_) => EstadoSkill::Desactualizada,
    }
}

/// Donde `universo conectar` deja la skill para Claude Code.
pub fn ruta_skill_claude() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    let home = std::path::PathBuf::from(home);
    home.is_absolute()
        .then(|| home.join(".claude/skills/felix-criterio/SKILL.md"))
}

/// Un universo, para las `instructions`.
pub struct UniversoInfo<'a> {
    pub nombre: &'a str,
    pub escritura: bool,
    pub por_defecto: bool,
}

/// Las `instructions` de `initialize`: qué es el servidor, sus universos, la
/// interfaz generada de las herramientas que anuncia y, si la skill instalada
/// no es la de esta versión, cómo ponerla al día.
pub fn instrucciones(
    definiciones: &[Value],
    universos: &[UniversoInfo],
    skill: EstadoSkill,
) -> String {
    let mut s = String::from(
        "Felix: the owner's criterio repository (decisions, principles, preferences). \
         Search it before deciding something the owner may have an opinion on; store \
         the criterio the owner expresses as a candidate. Version ",
    );
    s.push_str(env!("CARGO_PKG_VERSION"));
    s.push_str(".\n\n");
    if !universos.is_empty() {
        let lista: Vec<String> = universos
            .iter()
            .map(|u| {
                format!(
                    "`{}` ({}{})",
                    u.nombre,
                    if u.escritura {
                        "agents write"
                    } else {
                        "read-only"
                    },
                    if u.por_defecto { ", default" } else { "" }
                )
            })
            .collect();
        s.push_str(&format!("Universes: {}.\n\n", lista.join(", ")));
    }
    if skill == EstadoSkill::Desactualizada {
        s.push_str(
            "WARNING: the installed felix-criterio skill is not this version's and may \
             describe these tools wrongly; this interface is authoritative. Tell the \
             owner to run `universo conectar --aplicar` in their criterio repository.\n\n",
        );
    }
    s.push_str(&resumen(definiciones));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definicion(nombre: &str) -> Value {
        definiciones_completas()
            .into_iter()
            .find(|d| d["name"] == nombre)
            .unwrap()
    }

    fn args(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn una_captura_con_los_nombres_de_la_cli_dice_que_falta_y_que_sobra() {
        let p = validar(
            &definicion("capture"),
            &args(
                json!({"texto": "x", "proyecto": "p", "autor": "claude", "validacion": "explicita"}),
            ),
        );
        let resumen: Vec<(&str, &str, Option<&str>)> = p
            .iter()
            .map(|p| (p.campo.as_str(), p.problema, p.esperado.as_deref()))
            .collect();
        assert_eq!(
            resumen,
            vec![
                ("schema", "missing", Some("\"felix-mcp-v1\"")),
                ("text", "missing", Some("string, 1-300 characters")),
                ("project", "missing", Some("string, 1-100 characters")),
                ("author", "missing", Some("string, 1-100 characters")),
                ("autor", "unknown", Some("use \"author\"")),
                ("proyecto", "unknown", Some("use \"project\"")),
                ("texto", "unknown", Some("use \"text\"")),
                ("validacion", "unknown", Some("use \"validation\"")),
            ]
        );
    }

    #[test]
    fn una_captura_valida_no_tiene_problemas() {
        let p = validar(
            &definicion("capture"),
            &args(
                json!({"schema": "felix-mcp-v1", "text": "x", "project": "p",
                         "author": "claude", "validation": "explicita", "universe": "candidatos"}),
            ),
        );
        assert!(p.is_empty(), "{p:?}");
    }

    #[test]
    fn los_valores_fuera_de_esquema_se_nombran_sin_repetir_el_valor() {
        let p = validar(
            &definicion("capture"),
            &args(json!({"schema": "felix-mcp-v2", "text": "x", "project": 5,
                         "author": "claude", "validation": "segura"})),
        );
        let campos: Vec<_> = p.iter().map(|p| (p.campo.as_str(), p.problema)).collect();
        assert_eq!(
            campos,
            vec![
                ("project", "invalid_value"),
                ("schema", "invalid_value"),
                ("validation", "invalid_value"),
            ]
        );
        let cuerpo = error_argumentos("capture", &p).to_string();
        assert!(
            !cuerpo.contains("segura") && !cuerpo.contains("felix-mcp-v2"),
            "{cuerpo}"
        );
    }

    #[test]
    fn un_entero_con_decimal_cero_vale_como_en_la_herramienta() {
        let p = validar(
            &definicion("search"),
            &args(
                json!({"schema": "felix-mcp-v1", "query": "a", "include_values": true, "limit": 5.0}),
            ),
        );
        assert!(p.is_empty(), "{p:?}");
    }

    /// La validación previa no puede rechazar lo que la herramienta acepta:
    /// `capture_case` admite tantas notas como rasgos.
    #[test]
    fn capture_case_admite_en_el_esquema_las_notas_que_admite_el_worker() {
        let notas: Vec<String> = (0..universo_okf::registro_caso::MAX_RASGOS)
            .map(|i| format!("criterios/n{i}"))
            .collect();
        let p = validar(
            &definicion("capture_case"),
            &args(
                json!({"schema": "felix-mcp-v1", "situation": "s", "decision": "d",
                         "project": "p", "subject": "m", "author": "x",
                         "illustrates": notas, "contradicts": []}),
            ),
        );
        assert!(p.is_empty(), "{p:?}");
    }

    #[test]
    fn los_nombres_largos_y_los_muchos_campos_se_acotan() {
        let mut a = Map::new();
        for i in 0..40 {
            a.insert(format!("{}{i}", "x".repeat(200)), json!(1));
        }
        let p = validar(&definicion("capture"), &a);
        assert_eq!(p.len(), MAX_PROBLEMAS);
        assert!(p.iter().all(|p| p.campo.chars().count() <= MAX_NOMBRE));
    }

    /// El contrato: la sección de la skill es la que genera el esquema. Si
    /// cambia una herramienta, este test falla hasta regenerar la skill con
    /// `FELIX_REGENERAR_SKILL=1 cargo test -p universo-mcp seccion_mcp`.
    #[test]
    fn la_seccion_mcp_de_la_skill_es_la_que_genera_el_esquema() {
        let ruta = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../skills/felix-criterio/SKILL.md"
        );
        let texto = std::fs::read_to_string(ruta).unwrap();
        let (Some(i), Some(f)) = (texto.find(INICIO_SKILL), texto.find(FIN_SKILL)) else {
            panic!("la skill no tiene las marcas de la interfaz MCP");
        };
        let actual = &texto[i..f + FIN_SKILL.len()];
        let generada = seccion_skill();
        if actual != generada && std::env::var_os("FELIX_REGENERAR_SKILL").is_some() {
            let nuevo = format!("{}{generada}{}", &texto[..i], &texto[f + FIN_SKILL.len()..]);
            std::fs::write(ruta, nuevo).unwrap();
            return;
        }
        assert_eq!(
            actual, generada,
            "la skill describe otra interfaz que el servidor; regenera con FELIX_REGENERAR_SKILL=1"
        );
    }

    /// Fuera de la sección generada, la skill no nombra campos del MCP: así
    /// no hay dos descripciones de la interfaz que puedan divergir.
    #[test]
    fn fuera_de_la_seccion_la_skill_no_describe_argumentos_del_mcp() {
        let i = SKILL.find(INICIO_SKILL).unwrap();
        let f = SKILL.find(FIN_SKILL).unwrap() + FIN_SKILL.len();
        let fuera = format!("{}{}", &SKILL[..i], &SKILL[f..]);
        for campo in [
            "`schema",
            "`author",
            "`project",
            "`universe",
            "felix-mcp-v1",
        ] {
            assert!(
                !fuera.contains(campo),
                "la skill nombra {campo} fuera de la sección generada"
            );
        }
    }

    #[test]
    fn la_skill_instalada_se_compara_con_la_de_esta_version() {
        assert_eq!(estado_skill(Some(SKILL)), EstadoSkill::AlDia);
        assert_eq!(estado_skill(Some("vieja")), EstadoSkill::Desactualizada);
        assert_eq!(estado_skill(None), EstadoSkill::Ausente);
    }

    #[test]
    fn las_instrucciones_avisan_solo_si_la_skill_esta_desactualizada() {
        let d = definiciones_completas();
        let u = [UniversoInfo {
            nombre: "candidatos",
            escritura: true,
            por_defecto: true,
        }];
        let vieja = instrucciones(&d, &u, EstadoSkill::Desactualizada);
        assert!(vieja.contains("universo conectar --aplicar"));
        assert!(vieja.contains("`candidatos` (agents write, default)"));
        for estado in [EstadoSkill::AlDia, EstadoSkill::Ausente] {
            assert!(!instrucciones(&d, &u, estado).contains("WARNING"));
        }
        assert!(
            vieja.contains(
                "| `capture` | `schema: \"felix-mcp-v1\"`, `text`, `project`, `author` |"
            ),
            "{vieja}"
        );
    }
}
