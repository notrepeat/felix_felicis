//! `universo inducir` (propuesta 16, M6 con M4, M5 y M7): induce principios de
//! los casos anotados a ciegas de un universo y los informa con su soporte,
//! confianza, estabilidad y dominio; además los huecos, el cierre deductivo,
//! las candidatas a axioma y la falsación de lo ya inducido.
//!
//! Sin `--encolar` sólo informa. Con `--encolar`, deja propuestas en
//! `.felix/cola/` con origen `induccion` para `universo revisar`: nada llega a
//! un universo sin la decisión de la persona, y un principio inducido nunca
//! se promueve solo.
use super::{Formato, criterio::resolver_repo_lectura, escribir_salida, historial::visible};
use serde_json::{Value, json};
use std::{collections::BTreeMap, io::Write, path::PathBuf};
use universo_okf::{
    induccion::{
        CasoInd, Implicacion, Opciones, axiomas, casos_ciegos, cierre, falsar, implicacion_json,
        implicaciones, rasgos_comunes, vacios,
    },
    lectura_criterio::grafos_de_repo,
    local,
    transaccion::historial::fecha_hoy,
};

pub(super) const USO: &str = "Uso: universo inducir [--universo <nombre>] [--min-soporte <n>] [--min-confianza <0.5..1>] [--submuestras <n>] [--sin-abstraer] [--encolar] [--criterio <dir>] [--format text|json]\nInduce principios (si la situación tiene estos rasgos, se decide esto) de los casos anotados a ciegas, con soporte, confianza, estabilidad al quitar casos y dominio por materia y proyecto; informa los huecos, el cierre deductivo, las candidatas a axioma (prueba dejando fuera cada materia) y cómo les va a los principios ya inducidos con los casos posteriores. Con --encolar deja las propuestas en la cola para universo revisar; sin él no escribe nada.\n";

pub(super) struct Solicitud {
    universo: Option<String>,
    opciones: Opciones,
    abstraer: bool,
    encolar: bool,
    criterio: Option<PathBuf>,
    formato: Formato,
}

pub(super) fn parsear(args: &[String]) -> Result<Solicitud, String> {
    let fail = || USO.to_string();
    let mut s = Solicitud {
        universo: None,
        opciones: Opciones::default(),
        abstraer: true,
        encolar: false,
        criterio: None,
        formato: Formato::Texto,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--encolar" => {
                s.encolar = true;
                i += 1;
                continue;
            }
            "--sin-abstraer" => {
                s.abstraer = false;
                i += 1;
                continue;
            }
            _ => {}
        }
        let (nombre, valor, consumidos) = match arg.split_once('=') {
            Some((n, v)) => (n, v.to_string(), 1),
            None => (arg, args.get(i + 1).cloned().ok_or_else(fail)?, 2),
        };
        if valor.is_empty() {
            return Err(fail());
        }
        match nombre {
            "--universo" => s.universo = Some(valor),
            "--criterio" => s.criterio = Some(PathBuf::from(valor)),
            "--min-soporte" => {
                s.opciones.min_soporte = valor.parse().map_err(|_| fail())?;
                if s.opciones.min_soporte == 0 {
                    return Err(fail());
                }
            }
            "--min-confianza" => {
                let x: f64 = valor.parse().map_err(|_| fail())?;
                if !(0.5..=1.0).contains(&x) {
                    return Err(fail());
                }
                s.opciones.min_confianza = x;
            }
            "--submuestras" => {
                s.opciones.submuestras = valor.parse().map_err(|_| fail())?;
                if s.opciones.submuestras > 1000 {
                    return Err(fail());
                }
            }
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
    Ok(s)
}

/// El proyecto con más casos que cumplen la implicación (para capturarla).
fn proyecto_de(casos: &[CasoInd], i: &Implicacion) -> Option<String> {
    let mut cuenta: BTreeMap<&str, usize> = BTreeMap::new();
    for c in casos
        .iter()
        .filter(|c| i.antecedente.iter().all(|r| c.rasgos.contains(r)) && c.decision == i.decision)
    {
        if let Some(p) = &c.proyecto {
            *cuenta.entry(p.as_str()).or_default() += 1;
        }
    }
    cuenta
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map(|(p, _)| p.to_string())
}

fn unir(v: &Value) -> String {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default()
}

/// Las propuestas para la cola.
fn propuestas(
    informe: &Value,
    casos: &[CasoInd],
    imps: &[Implicacion],
    titulos: &[String],
) -> Vec<Value> {
    let mut v = Vec::new();
    for i in imps {
        if titulos.contains(&i.enunciado()) {
            continue;
        }
        let j = implicacion_json(i);
        let mut p = json!({"tipo": "candidata", "texto": i.enunciado(), "validacion": "implicita",
            "soporte": i.soporte, "confianza": j["confidence"], "estabilidad": j["stability"],
            "dominio": j["domain"], "falla_en": j["fails_in"]});
        if let Some(pr) = proyecto_de(casos, i) {
            p["proyecto"] = json!(pr);
        }
        v.push(p);
    }
    for h in informe["gaps"].as_array().into_iter().flatten() {
        let decisiones = h["decisions"]
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(d, n)| format!("{d} ({n})"))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        v.push(json!({"tipo": "dificil",
            "situacion": format!("Situaciones con los mismos rasgos ({}) y decisiones distintas: {decisiones}. ¿Qué las distingue?", unir(&h["features"])),
            "decision": "falta nombrar el rasgo que las distingue", "materia": "varias"}));
    }
    for r in informe["common_features"].as_array().into_iter().flatten() {
        v.push(json!({"tipo": "dificil",
            "situacion": format!("Varios rasgos llevan por separado a «{}»: {}. ¿Un rasgo común sin nombre o razones independientes?",
                r["decision"].as_str().unwrap_or_default(), unir(&r["features"])),
            "decision": r["decision"], "materia": "varias"}));
    }
    for a in informe["axioms"].as_array().into_iter().flatten() {
        let ya = titulos
            .iter()
            .any(|t| Some(t.as_str()) == a["principle"].as_str());
        if a["candidate"] == true && !ya {
            let mut p = json!({"tipo": "axioma", "texto": a["principle"], "materias": a["subjects"],
                               "prueba": a["held_out_tests"], "validacion": "implicita"});
            let origen = imps
                .iter()
                .find(|i| a["principle"].as_str() == Some(i.enunciado().as_str()));
            if let Some(pr) = origen.and_then(|i| proyecto_de(casos, i)) {
                p["proyecto"] = json!(pr);
            }
            v.push(p);
        }
    }
    for f in informe["falsification"].as_array().into_iter().flatten() {
        if let Some(r) = f["refinement"].as_str() {
            v.push(
                json!({"tipo": "candidata", "texto": r, "validacion": "implicita",
                          "refina": f["note"]}),
            );
        }
        if f["status"]
            .as_str()
            .is_some_and(|e| e.starts_with("pierde confianza"))
        {
            v.push(json!({"tipo": "dificil",
                "situacion": format!("«{}» perdió confianza en casos posteriores ({} de {} calzan). ¿Cambió el criterio o fueron excepciones?",
                    f["principle"].as_str().unwrap_or_default(), f["concordant"], f["later_cases"]),
                "decision": "preguntar a la persona", "materia": "varias"}));
        }
    }
    v
}

fn clave(p: &Value) -> String {
    format!(
        "{}|{}",
        p["tipo"].as_str().unwrap_or_default(),
        p["texto"]
            .as_str()
            .or(p["situacion"].as_str())
            .unwrap_or_default()
    )
}

/// Encola sin repetir lo que ya está en la cola; devuelve cuántas entraron.
fn encolar(raiz: &std::path::Path, nuevas: Vec<Value>) -> Result<usize, String> {
    let existentes: Vec<String> = local::cola(raiz).iter().map(|(_, p)| clave(p)).collect();
    let dir = local::subdir(raiz, local::COLA).map_err(|e| e.to_string())?;
    let fecha = fecha_hoy();
    let mut n = 0;
    let mut indice = 0usize;
    for mut p in nuevas {
        if existentes.contains(&clave(&p)) {
            continue;
        }
        p["origen"] = json!("induccion");
        p["fecha"] = json!(fecha);
        let ruta = loop {
            let r = dir.join(format!("{fecha}-induccion-{indice:04}.json"));
            indice += 1;
            if !r.exists() {
                break r;
            }
        };
        local::escribir_atomico(&ruta, &p.to_string()).map_err(|e| e.to_string())?;
        n += 1;
    }
    Ok(n)
}

fn correr(s: &Solicitud) -> Result<Value, String> {
    let repo =
        resolver_repo_lectura(s.criterio.clone(), false).map_err(|e| e.codigo().to_string())?;
    let nombre = repo
        .universo(s.universo.as_deref())
        .map_err(|e| e.codigo().to_string())?
        .nombre
        .clone();
    let universos = grafos_de_repo(&repo, |_| true);
    let g = &universos
        .iter()
        .find(|(n, _)| *n == nombre)
        .ok_or("universe_unreadable")?
        .1;
    let (casos, excluidos) = casos_ciegos(g, s.abstraer);
    let op = s.opciones;
    let imps = implicaciones(&casos, op);
    let mut informe = json!({
        "universe": nombre,
        "cases": {"blind": casos.len(), "excluded": excluidos},
        "options": {"min_support": op.min_soporte, "min_confidence": op.min_confianza,
                    "subsamples": op.submuestras, "min_stability": op.min_estabilidad,
                    "abstract_vocabulary": s.abstraer},
        "principles": imps.iter().map(implicacion_json).collect::<Vec<_>>(),
        "gaps": vacios(&casos),
        "common_features": rasgos_comunes(&imps),
        "deductive": cierre(&casos, &imps, op),
        "axioms": axiomas(&casos, &imps, op),
        "falsification": falsar(g, &casos, op),
    });
    if s.encolar {
        let titulos: Vec<String> = universos
            .iter()
            .flat_map(|(_, g)| g.criterios.iter().map(|c| c.titulo.clone()))
            .collect();
        let nuevas = propuestas(&informe, &casos, &imps, &titulos);
        informe["queued"] = json!(encolar(&repo.raiz, nuevas)?);
    }
    Ok(informe)
}

fn texto(v: &Value) -> String {
    let lista = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut t = format!(
        "inducir: {} casos a ciegas en {} ({} excluidos por no ser a ciegas o no tener decisión)\n",
        v["cases"]["blind"],
        v["universe"].as_str().unwrap_or_default(),
        v["cases"]["excluded"]
    );
    t.push_str(&format!("principios: {}\n", lista(&v["principles"]).len()));
    for p in lista(&v["principles"]) {
        t.push_str(&format!(
            "  - {} (soporte {}, confianza {}{}, estabilidad {})\n",
            p["principle"].as_str().unwrap_or_default(),
            p["support"],
            p["confidence"],
            if p["partial"] == true {
                ", parcial"
            } else {
                ""
            },
            p["stability"]
        ));
        if !lista(&p["fails_in"]).is_empty() {
            t.push_str(&format!("    no vale en: {}\n", unir(&p["fails_in"])));
        }
    }
    t.push_str(&format!(
        "huecos (mismos rasgos, decisiones distintas): {}\n",
        lista(&v["gaps"]).len()
    ));
    t.push_str(&format!(
        "decisiones a las que llegan varios rasgos: {}\n",
        lista(&v["common_features"]).len()
    ));
    t.push_str(&format!(
        "deductivo: {} conflictos, {} redundantes\n",
        lista(&v["deductive"]["conflicts"]).len(),
        lista(&v["deductive"]["redundant"]).len()
    ));
    for a in lista(&v["axioms"]) {
        t.push_str(&format!(
            "axioma {}: {} ({})\n",
            if a["candidate"] == true {
                "candidato"
            } else {
                "no"
            },
            a["principle"].as_str().unwrap_or_default(),
            a["reason"].as_str().unwrap_or_default()
        ));
    }
    for f in lista(&v["falsification"]) {
        t.push_str(&format!(
            "posteriores: {} — {} ({} de {})\n",
            f["principle"].as_str().unwrap_or_default(),
            f["status"].as_str().unwrap_or_default(),
            f["concordant"],
            f["later_cases"]
        ));
    }
    if let Some(n) = v["queued"].as_u64() {
        t.push_str(&format!(
            "en la cola: {n} propuesta(s) nuevas (universo revisar)\n"
        ));
    }
    visible(&t)
}

pub(super) fn ejecutar(s: Solicitud, salida: &mut impl Write, error: &mut impl Write) -> i32 {
    let (texto_salida, codigo) = match (correr(&s), s.formato) {
        (Ok(mut v), Formato::Json) => {
            v["schema_version"] = json!(1);
            v["command"] = json!("inducir");
            (format!("{v}\n"), 0)
        }
        (Ok(v), Formato::Texto) => (texto(&v), 0),
        (Err(c), Formato::Json) => (
            format!(
                "{}\n",
                json!({"schema_version":1,"command":"inducir","status":"error","errors":[{"code":c}]})
            ),
            1,
        ),
        (Err(c), Formato::Texto) => {
            let _ = error.write_all(format!("felix inducir: {c}\n").as_bytes());
            return 1;
        }
    };
    if escribir_salida(salida, error, texto_salida.as_bytes(), "stdout") {
        codigo
    } else {
        1
    }
}
