//! `universo caso` (propuesta 16, M2): guarda un caso con su situación,
//! decisión, rasgos, materia y proyecto. La lógica vive en
//! `universo_okf::registro_caso`, compartida con el MCP. **Su salida incluye
//! datos del bundle** (rutas).
use super::{Formato, escribir_salida, historial::visible};
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
};
use universo_okf::{
    registro_caso::{PeticionCaso, registrar_caso, validar},
    registro_criterio::{Fallo, Rutas, Veredicto},
    transaccion::historial::Procedencia,
};

pub(super) const USO: &str = "Uso:\n  universo caso <situación> --decision <d> --proyecto <p> --materia <m> [--rasgo <r>]... [--a-ciegas] [--resultado <r>] [--porque <p>] [--ilustra <nota>]... [--discrepa <nota>]... [--fuente <archivo>] [--fecha AAAA-MM-DD] [--autor <a>] [--motivo <m>] [--dry-run] [--format text|json]\nGuarda un caso: la situación, la decisión que se tomó, sus rasgos y, si se conocen, el resultado y el porqué. --a-ciegas declara que los rasgos se anotaron sin ver la decisión. Con --fuente, rechaza el caso si repite cinco palabras seguidas de ese archivo (guarda paráfrasis, no fragmentos).\nDentro de un repositorio de criterio no hacen falta la raíz ni --manifiesto/--invariantes.\n";

/// Tamaño máximo de la fuente que se compara.
const MAX_FUENTE: u64 = 16 * 1024 * 1024;

pub(super) struct Solicitud {
    raiz: PathBuf,
    manifiesto: PathBuf,
    invariantes: PathBuf,
    peticion: PeticionCaso,
    fuente: Option<PathBuf>,
    autor: Option<String>,
    motivo: Option<String>,
    dry_run: bool,
    formato: Formato,
}

pub(super) fn parsear(args: &[String]) -> Result<Solicitud, String> {
    let fail = || USO.to_string();
    let mut posicionales = Vec::new();
    let mut p = PeticionCaso::default();
    let (mut manifiesto, mut invariantes, mut fuente, mut autor, mut motivo, mut formato) =
        (None, None, None, None, None, None);
    let (mut decision, mut proyecto, mut materia) = (None, None, None);
    let (mut a_ciegas, mut dry_run) = (false, false);
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let bandera = match arg.as_str() {
            "--a-ciegas" => Some(&mut a_ciegas),
            "--dry-run" => Some(&mut dry_run),
            _ => None,
        };
        if let Some(b) = bandera {
            if std::mem::replace(b, true) {
                return Err(fail());
            }
            i += 1;
            continue;
        }
        if !arg.starts_with('-') {
            posicionales.push(arg.clone());
            i += 1;
            continue;
        }
        let (nombre, valor, consumidos) = match arg.split_once('=') {
            Some((n, v)) => (n, v.to_string(), 1),
            None => (arg.as_str(), args.get(i + 1).cloned().ok_or_else(fail)?, 2),
        };
        if valor.is_empty() {
            return Err(fail());
        }
        let unico = |destino: &mut Option<String>| destino.replace(valor.clone()).is_none();
        let ok = match nombre {
            "--manifiesto" => unico(&mut manifiesto),
            "--invariantes" => unico(&mut invariantes),
            "--decision" => unico(&mut decision),
            "--proyecto" => unico(&mut proyecto),
            "--materia" => unico(&mut materia),
            "--resultado" => unico(&mut p.resultado),
            "--porque" => unico(&mut p.porque),
            "--fecha" => unico(&mut p.fecha),
            "--fuente" => unico(&mut fuente),
            "--autor" => unico(&mut autor),
            "--motivo" => unico(&mut motivo),
            "--format" => unico(&mut formato),
            "--rasgo" => {
                p.rasgos.push(valor.clone());
                true
            }
            "--ilustra" => {
                p.ilustra.push(valor.clone());
                true
            }
            "--discrepa" => {
                p.discrepa.push(valor.clone());
                true
            }
            _ => false,
        };
        if !ok {
            return Err(fail());
        }
        i += consumidos;
    }
    let (raiz, resto) = posicionales.split_first().ok_or_else(fail)?;
    p.situacion = resto.join(" ");
    p.decision = decision.ok_or_else(fail)?;
    p.proyecto = proyecto.ok_or_else(fail)?;
    p.materia = materia.ok_or_else(fail)?;
    p.a_ciegas = a_ciegas;
    let formato = match formato.as_deref() {
        None | Some("text") => Formato::Texto,
        Some("json") => Formato::Json,
        Some(_) => return Err(fail()),
    };
    if !validar(&p) {
        return Err(fail());
    }
    Ok(Solicitud {
        raiz: PathBuf::from(raiz),
        manifiesto: PathBuf::from(manifiesto.ok_or_else(fail)?),
        invariantes: PathBuf::from(invariantes.ok_or_else(fail)?),
        peticion: p,
        fuente: fuente.map(PathBuf::from),
        autor,
        motivo,
        dry_run,
        formato,
    })
}

fn leer_fuente(ruta: &Path) -> Result<String, Fallo> {
    let error = || Fallo {
        codigo: "case_source_io",
        detalle: json!([ruta.display().to_string()]),
    };
    let meta = std::fs::metadata(ruta).map_err(|_| error())?;
    if !meta.is_file() || meta.len() > MAX_FUENTE {
        return Err(error());
    }
    let bytes = std::fs::read(ruta).map_err(|_| error())?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn texto_ruta(par: &(String, bool)) -> String {
    let estado = if par.1 { "created" } else { "existing" };
    format!("{} ({estado})", par.0)
}

fn salida_error(f: &Fallo, formato: Formato) -> String {
    match formato {
        Formato::Json => format!(
            "{}\n",
            json!({"schema_version":1,"command":"caso","status":"error",
                   "errors":[{"code":f.codigo,"detail":f.detalle}]})
        ),
        Formato::Texto => {
            let mut t = format!("caso: error\ncode: {}\n", f.codigo);
            if let Some(lista) = f.detalle.as_array() {
                for item in lista {
                    t.push_str(&format!("- {}\n", item.as_str().unwrap_or_default()));
                }
            }
            if f.codigo == "capture_schema_missing" {
                t.push_str("hint: actualiza el esquema con `universo manifiesto aplicar` y `universo reglas aplicar` (plantillas de esta versión)\n");
            }
            visible(&t)
        }
    }
}

pub(super) fn ejecutar(s: Solicitud, salida: &mut impl Write, error: &mut impl Write) -> i32 {
    let rutas = Rutas {
        raiz: &s.raiz,
        manifiesto: &s.manifiesto,
        invariantes: &s.invariantes,
    };
    let motivo = s.motivo.clone().unwrap_or_else(|| {
        format!("caso: {}", s.peticion.situacion.trim())
            .chars()
            .take(500)
            .collect()
    });
    let procedencia = Procedencia {
        autor: s.autor.clone(),
        motivo: Some(motivo),
    };
    let resultado = s
        .fuente
        .as_deref()
        .map(leer_fuente)
        .transpose()
        .and_then(|fuente| {
            registrar_caso(
                &rutas,
                &s.peticion,
                fuente.as_deref(),
                &procedencia,
                s.dry_run,
            )
        });
    let (payload, codigo) = match resultado {
        Ok((
            plan,
            Veredicto::Admitido {
                aplicado,
                sellado,
                registrado,
            },
        )) => {
            let v = &plan.vinculos;
            match s.formato {
                Formato::Json => (
                    format!(
                        "{}\n",
                        json!({"schema_version":1,"command":"caso",
                               "status": if aplicado { "applied" } else { "admit" },
                               "dry_run": s.dry_run, "note": plan.plan.nota,
                               "project": v.proyecto.0, "project_created": v.proyecto.1,
                               "subject": v.materia.0, "subject_created": v.materia.1,
                               "decision": v.decision.0, "decision_created": v.decision.1,
                               "features": v.rasgos.iter().map(|(r, c)| json!({"note": r, "created": c})).collect::<Vec<Value>>(),
                               "blind": s.peticion.a_ciegas,
                               "sealed": sellado, "logged": registrado, "errors":[]})
                    ),
                    0,
                ),
                Formato::Texto => {
                    let mut t = if aplicado {
                        "caso: applied\n".to_string()
                    } else {
                        "caso: admit (dry run, nothing written)\n".to_string()
                    };
                    t.push_str(&format!("note: {}\n", plan.plan.nota));
                    t.push_str(&format!("project: {}\n", texto_ruta(&v.proyecto)));
                    t.push_str(&format!("subject: {}\n", texto_ruta(&v.materia)));
                    t.push_str(&format!("decision: {}\n", texto_ruta(&v.decision)));
                    for r in &v.rasgos {
                        t.push_str(&format!("feature: {}\n", texto_ruta(r)));
                    }
                    t.push_str(&format!(
                        "blind: {}\n",
                        if s.peticion.a_ciegas { "yes" } else { "no" }
                    ));
                    if aplicado {
                        t.push_str(&format!("sealed: {}\n", if sellado { "yes" } else { "no" }));
                        if !registrado {
                            t.push_str("history: not recorded (el cambio se aplicó, pero falta su entrada en el log)\n");
                        }
                    }
                    (visible(&t), 0)
                }
            }
        }
        Ok((_, Veredicto::Rechazado { reglas, conflictos })) => match s.formato {
            Formato::Json => (
                format!(
                    "{}\n",
                    json!({"schema_version":1,"command":"caso","status":"reject",
                           "rules":reglas,"conflicts":conflictos,"errors":[]})
                ),
                1,
            ),
            Formato::Texto => {
                let mut t = "caso: reject\n".to_string();
                for regla in &reglas {
                    t.push_str(&format!(
                        "rule: {} — {}\n",
                        regla["rule_id"].as_str().unwrap_or("(sin id)"),
                        regla["rule_message"].as_str().unwrap_or("")
                    ));
                }
                if conflictos > 0 {
                    t.push_str(&format!("conflicts: {conflictos}\n"));
                }
                (visible(&t), 1)
            }
        },
        Err(f) => (salida_error(&f, s.formato), 1),
    };
    if !escribir_salida(salida, error, payload.as_bytes(), "stdout") {
        return 1;
    }
    codigo
}
