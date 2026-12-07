//! `universo expediente <nota>` (propuesta 16, M3 y M4): el expediente de
//! promover un criterio, con lo que está en contra primero y el escrutinio
//! marcado por método. Sólo lee: decidir es de la persona, con `promover`,
//! `objetar` o `caso --discrepa`.
use super::{Formato, analizar, criterio::resolver_repo_lectura, escribir_salida, promocion};
use serde_json::{Value, json};
use std::{io::Write, path::PathBuf};
use universo_okf::{
    analisis::leer_respuesta,
    criterio::RepoCriterio,
    expediente::{armar, prueba_posteriores, texto},
    lectura_criterio::grafos_de_repo,
};

pub(super) const USO: &str = "Uso: universo expediente <nota> [--de <universo>] [--a <universo>] [--juez] [--criterio <dir>] [--format text|json]\nArma el expediente de promover un criterio: primero lo que está en contra (objeciones, casos que discrepan, contradicciones, rivales), después lo que está a favor, qué cambia si se acepta y el escrutinio, cada resultado con su método (deductivo, datos o búsqueda). No escribe nada. Con --juez, un modelo (FELIX_ANALIZADOR, por defecto claude -p con un modelo barato) lee sólo el expediente y da el contraargumento más fuerte, marcado como opinión de un modelo: no es evidencia ni decide.\n";

pub(super) struct Solicitud {
    nota: String,
    de: Option<String>,
    a: Option<String>,
    juez: bool,
    criterio: Option<PathBuf>,
    formato: Formato,
}

pub(super) fn parsear(args: &[String]) -> Result<Solicitud, String> {
    let fail = || USO.to_string();
    let mut s = Solicitud {
        nota: String::new(),
        de: None,
        a: None,
        juez: false,
        criterio: None,
        formato: Formato::Texto,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--juez" {
            s.juez = true;
            i += 1;
            continue;
        }
        if !arg.starts_with("--") {
            if !s.nota.is_empty() {
                return Err(fail());
            }
            s.nota = arg.trim_end_matches(".md").to_string();
            i += 1;
            continue;
        }
        let (nombre, valor, consumidos) = match arg.split_once('=') {
            Some((n, v)) => (n, v.to_string(), 1),
            None => (arg, args.get(i + 1).cloned().ok_or_else(fail)?, 2),
        };
        if valor.is_empty() {
            return Err(fail());
        }
        match nombre {
            "--de" => s.de = Some(valor),
            "--a" => s.a = Some(valor),
            "--criterio" => s.criterio = Some(PathBuf::from(valor)),
            "--format" => {
                s.formato = match valor.as_str() {
                    "text" => Formato::Texto,
                    "json" => Formato::Json,
                    _ => return Err(fail()),
                }
            }
            _ => return Err(fail()),
        }
        i += consumidos;
    }
    if s.nota.is_empty() {
        return Err(fail());
    }
    Ok(s)
}

/// El destino por omisión: `vigente` si existe y no es el origen; si no, el
/// primer universo sin escritura de agentes distinto del origen.
pub(super) fn destino_por_omision(repo: &RepoCriterio, origen: &str) -> Option<String> {
    if origen != "vigente" && repo.universos.contains_key("vigente") {
        return Some("vigente".into());
    }
    repo.universos
        .values()
        .find(|u| !u.escritura_agentes && u.nombre != origen)
        .map(|u| u.nombre.clone())
}

/// El expediente completo de `nota`, o el código de error.
pub(super) fn expediente(
    nota: &str,
    de: Option<&str>,
    a: Option<&str>,
    criterio: Option<PathBuf>,
) -> Result<Value, String> {
    let repo =
        resolver_repo_lectura(criterio.clone(), false).map_err(|e| e.codigo().to_string())?;
    let origen = repo
        .universo(de)
        .map_err(|e| e.codigo().to_string())?
        .nombre
        .clone();
    let destino = a
        .map(str::to_string)
        .or_else(|| destino_por_omision(&repo, &origen));
    let universos = grafos_de_repo(&repo, |_| true);
    let g = universos
        .iter()
        .find(|(n, _)| *n == origen)
        .map(|(_, g)| g)
        .ok_or("note_not_found")?;
    let c = g.criterio(nota).ok_or("note_not_found")?;
    let mut escrutinio = Vec::new();
    if let Some(d) = &destino {
        escrutinio.push(promocion::prueba_destino(
            nota,
            Some(&origen),
            d,
            Some(repo.raiz.clone()),
        ));
    }
    // Falsación (M7): sólo cuentan los casos posteriores al criterio.
    escrutinio.push(prueba_posteriores(g, c));
    armar(nota, &origen, destino.as_deref(), &universos, escrutinio)
        .ok_or_else(|| "note_not_found".into())
}

/// Pedido al juez: sólo el expediente, nunca la sesión.
const PEDIDO_JUEZ: &str = "Eres un revisor adversario. Abajo va el expediente de promover un criterio del dueño a su criterio confirmado. Usando sólo lo que dice el expediente, da el contraargumento más fuerte contra promoverlo tal como está y el tipo de caso que lo rompería. No decides: la persona decide. Responde sólo JSON: {\"contraargumento\": \"...\", \"caso_que_lo_romperia\": \"...\"}, cada campo de una o dos frases.\n\nExpediente:\n";

/// M4: el juez opcional. Su resultado va marcado como `modelo` y con la
/// advertencia de que no es evidencia; si el modelo falla, lo dice.
fn juez(e: &Value) -> Value {
    let base = |r: String| {
        json!({"test": "juez", "method": "modelo", "result": r,
               "note": "opinión de un modelo sobre el expediente: no es evidencia ni decide"})
    };
    let mut expediente = e.clone();
    expediente["scrutiny"] = json!([]);
    match analizar::correr_modelo(&format!("{PEDIDO_JUEZ}{expediente}")) {
        Err(error) => base(format!("no disponible: {error}")),
        Ok(salida) => match leer_respuesta(&salida) {
            (Some(v), entrada, salida_t) => {
                let campo = |k: &str| {
                    v[k].as_str()
                        .map(|t| t.chars().take(400).collect::<String>())
                        .unwrap_or_default()
                };
                let mut r = base(format!(
                    "{} Lo rompería: {}",
                    campo("contraargumento"),
                    campo("caso_que_lo_romperia")
                ));
                r["tokens_in"] = json!(entrada);
                r["tokens_out"] = json!(salida_t);
                r
            }
            (None, ..) => base("no disponible: respuesta sin JSON".into()),
        },
    }
}

pub(super) fn ejecutar(s: Solicitud, salida: &mut impl Write, error: &mut impl Write) -> i32 {
    let r =
        expediente(&s.nota, s.de.as_deref(), s.a.as_deref(), s.criterio.clone()).map(|mut e| {
            if s.juez {
                let resultado = juez(&e);
                if let Some(lista) = e["scrutiny"].as_array_mut() {
                    lista.push(resultado);
                }
            }
            e
        });
    let (texto_salida, codigo) = match (r, s.formato) {
        (Ok(mut e), Formato::Json) => {
            e["schema_version"] = json!(1);
            e["command"] = json!("expediente");
            (format!("{e}\n"), 0)
        }
        (Ok(e), Formato::Texto) => (texto(&e), 0),
        (Err(c), Formato::Json) => (
            format!(
                "{}\n",
                json!({"schema_version":1,"command":"expediente","status":"error",
                       "errors":[{"code": c}]})
            ),
            1,
        ),
        (Err(c), Formato::Texto) => {
            let _ = error.write_all(format!("felix expediente: {c}\n").as_bytes());
            return 1;
        }
    };
    if escribir_salida(salida, error, texto_salida.as_bytes(), "stdout") {
        codigo
    } else {
        1
    }
}
