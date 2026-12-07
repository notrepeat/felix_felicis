//! Expediente de una propuesta (propuesta 16, M3): la evidencia a favor y en
//! contra de promover un criterio, armada **sólo con datos del repositorio**.
//!
//! El orden es deliberado: primero lo que está en contra (objeciones, casos
//! que discrepan, contradicciones y rivales), después lo que está a favor
//! (casos que lo ilustran, refuerzos, proyectos y materias), después qué
//! cambia si se acepta, y al final el escrutinio (M4), con cada resultado
//! marcado por su método: `deductivo` (sobre reglas formalizadas), `datos`
//! (conteos del repositorio) o `busqueda` (parecido de texto). Ningún
//! resultado decide: decide la persona (P3).
use crate::{
    escucha::seccion,
    lectura_criterio::{Caso, Criterio, GrafoCriterio},
    raices::raices,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Parecido mínimo de títulos para listar un criterio como rival o duplicado.
pub const PARECIDO: f64 = 0.5;

/// Fracción de Jaccard entre las raíces de dos textos.
pub fn parecido(a: &str, b: &str) -> f64 {
    let (ra, rb) = (raices(a), raices(b));
    if ra.is_empty() || rb.is_empty() {
        return 0.0;
    }
    let comun = ra.intersection(&rb).count() as f64;
    comun / ra.union(&rb).count() as f64
}

fn caso_json(k: &Caso) -> Value {
    json!({"note": k.ruta, "title": k.titulo, "date": k.fecha, "subject": k.materia,
           "project": k.proyecto, "decision": k.decision, "blind": k.a_ciegas,
           "why": seccion(&k.cuerpo, "Porqué")})
}

/// Casos posteriores a `fecha` (estrictamente), los únicos que cuentan para
/// evaluar un principio (M7: lo anterior lo originó).
pub fn posteriores<'a>(casos: &[&'a Caso], fecha: Option<&str>) -> Vec<&'a Caso> {
    casos
        .iter()
        .filter(|k| match (fecha, k.fecha.as_deref()) {
            (Some(f), Some(fk)) => fk > f,
            _ => false,
        })
        .copied()
        .collect()
}

/// Confianza sobre casos posteriores: ilustran / (ilustran + discrepan), con
/// sus conteos; `None` si no hay casos posteriores.
pub fn confianza_posterior(g: &GrafoCriterio, c: &Criterio) -> (Option<f64>, usize, usize) {
    let a = posteriores(&g.casos_de(&c.ruta, true), c.fecha.as_deref()).len();
    let d = posteriores(&g.casos_de(&c.ruta, false), c.fecha.as_deref()).len();
    let total = a + d;
    ((total > 0).then(|| a as f64 / total as f64), a, d)
}

/// Prueba de falsación (M7) sobre los casos posteriores al criterio.
pub fn prueba_posteriores(g: &GrafoCriterio, c: &Criterio) -> Value {
    let (confianza, a_favor, en_contra) = confianza_posterior(g, c);
    let resultado = match confianza {
        None => "sin casos posteriores: no se ha puesto a prueba".to_string(),
        Some(_) if en_contra > 0 => format!(
            "{en_contra} caso(s) posterior(es) lo contradicen y {a_favor} lo ilustran: refinar o acotar"
        ),
        Some(_) => format!("{a_favor} caso(s) posterior(es) lo ilustran; ninguno lo contradice"),
    };
    json!({"test": "casos posteriores", "method": "datos", "result": resultado})
}

/// Criterios vivos de `otros` (universo y grafo) cuyo título se parece al de `c`.
pub fn rivales(c: &Criterio, otros: &[(String, GrafoCriterio)]) -> Vec<Value> {
    let mut salida = Vec::new();
    for (universo, g) in otros {
        for o in &g.criterios {
            if matches!(o.estado.as_deref(), Some("retirado" | "promovido")) {
                continue;
            }
            let p = parecido(&c.titulo, &o.titulo);
            if p >= PARECIDO {
                salida.push(json!({"universe": universo, "note": o.ruta, "title": o.titulo,
                                   "similarity": (p * 100.0).round() / 100.0, "method": "busqueda"}));
            }
        }
    }
    salida
}

/// El expediente de promover `ruta` de `origen` a `destino`.
///
/// `universos` son todos los del repositorio (nombre y grafo); `escrutinio`
/// son resultados ya calculados (M4) que se agregan tal cual.
pub fn armar(
    ruta: &str,
    origen: &str,
    destino: Option<&str>,
    universos: &[(String, GrafoCriterio)],
    escrutinio: Vec<Value>,
) -> Option<Value> {
    let g = &universos.iter().find(|(n, _)| n == origen)?.1;
    let c = g.criterio(ruta)?;
    let evid = |apoya: bool| -> Vec<Value> {
        g.evidencias_de(ruta, apoya)
            .iter()
            .map(|e| json!({"note": e.ruta, "title": e.titulo, "date": e.fecha, "project": e.proyecto}))
            .collect()
    };
    let discrepan = g.casos_de(ruta, false);
    let ilustran = g.casos_de(ruta, true);
    // Contradicciones declaradas, en ambos sentidos.
    let contradicciones: Vec<Value> = g
        .criterios
        .iter()
        .filter(|o| c.contradice.contains(&o.ruta) || o.contradice.contains(&c.ruta))
        .map(|o| json!({"note": o.ruta, "title": o.titulo, "state": o.estado, "method": "datos"}))
        .collect();
    // Rivales: criterios parecidos en el destino (posible duplicado o choque)
    // y en el propio universo (sin él mismo).
    let buscar: Vec<(String, GrafoCriterio)> = universos
        .iter()
        .filter(|(n, _)| Some(n.as_str()) == destino || n == origen)
        .map(|(n, gg)| {
            let mut gg = gg.clone();
            if n == origen {
                gg.criterios.retain(|o| o.ruta != c.ruta);
            }
            (n.clone(), gg)
        })
        .collect();
    let rivales = rivales(c, &buscar);
    let (confianza, post_a, post_d) = confianza_posterior(g, c);
    let materias: BTreeSet<String> = ilustran.iter().filter_map(|k| k.materia.clone()).collect();
    let proyectos_casos: BTreeSet<String> =
        ilustran.iter().filter_map(|k| k.proyecto.clone()).collect();
    let reemplaza: Vec<Value> = c
        .reemplaza
        .iter()
        .map(|r| json!({"note": r, "title": g.criterio(r).map(|x| x.titulo.clone())}))
        .collect();
    Some(json!({
        "proposal": {"kind": "promote", "note": ruta, "title": c.titulo, "from": origen,
                      "to": destino, "state": c.estado, "form": c.forma, "date": c.fecha},
        "against": {
            "objections": evid(false),
            "contradicting_cases": discrepan.iter().map(|k| caso_json(k)).collect::<Vec<_>>(),
            "contradictions": contradicciones,
            "rivals": rivales,
        },
        "for": {
            "illustrating_cases": ilustran.iter().map(|k| caso_json(k)).collect::<Vec<_>>(),
            "reinforcements": evid(true),
            "projects": c.proyectos,
            "case_projects": proyectos_casos,
            "subjects": materias,
            "later_cases": {"illustrate": post_a, "contradict": post_d,
                            "confidence": confianza.map(|x| (x * 100.0).round() / 100.0)},
        },
        "if_accepted": {
            "replaces": reemplaza,
            "domain": {"projects": c.proyectos, "subjects": materias},
        },
        "scrutiny": escrutinio,
        "options": ["aceptar", "rechazar", "acotar dominio", "dar contraejemplo"],
    }))
}

fn lista(t: &mut String, titulo: &str, v: &Value, vacio: &str) {
    let items = v.as_array().cloned().unwrap_or_default();
    t.push_str(&format!("  {titulo}: {}\n", items.len()));
    if items.is_empty() {
        t.push_str(&format!("    ({vacio})\n"));
    }
    for i in items {
        let extra = ["date", "project", "subject", "state", "universe"]
            .iter()
            .filter_map(|k| i[*k].as_str().map(|x| format!("{k}: {x}")))
            .collect::<Vec<_>>()
            .join(", ");
        let metodo = i["method"]
            .as_str()
            .map(|m| format!(" [{m}]"))
            .unwrap_or_default();
        let extra = if extra.is_empty() {
            String::new()
        } else {
            format!(" — {extra}")
        };
        t.push_str(&format!(
            "    - {} ({}){extra}{metodo}\n",
            i["title"].as_str().unwrap_or_default(),
            i["note"].as_str().unwrap_or_default(),
        ));
    }
}

fn unir(v: &Value) -> String {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
}

/// El expediente como texto, con lo que está en contra primero.
pub fn texto(e: &Value) -> String {
    let mut t = String::new();
    let p = &e["proposal"];
    t.push_str(&format!(
        "PROPUESTA: promover \"{}\" ({}) de {} a {}\n",
        p["title"].as_str().unwrap_or_default(),
        p["note"].as_str().unwrap_or_default(),
        p["from"].as_str().unwrap_or_default(),
        p["to"].as_str().unwrap_or("(sin destino)")
    ));
    t.push_str("EN CONTRA\n");
    lista(&mut t, "Objeciones", &e["against"]["objections"], "ninguna");
    lista(
        &mut t,
        "Casos que discrepan",
        &e["against"]["contradicting_cases"],
        "ninguno",
    );
    lista(
        &mut t,
        "Contradicciones declaradas",
        &e["against"]["contradictions"],
        "ninguna",
    );
    lista(
        &mut t,
        "Rivales o duplicados por parecido",
        &e["against"]["rivals"],
        "ninguno",
    );
    t.push_str("A FAVOR\n");
    lista(
        &mut t,
        "Casos que lo ilustran",
        &e["for"]["illustrating_cases"],
        "ninguno",
    );
    lista(&mut t, "Refuerzos", &e["for"]["reinforcements"], "ninguno");
    t.push_str(&format!("  Proyectos: {}\n", unir(&e["for"]["projects"])));
    t.push_str(&format!("  Materias: {}\n", unir(&e["for"]["subjects"])));
    let post = &e["for"]["later_cases"];
    t.push_str(&format!(
        "  Casos posteriores: {} lo ilustran, {} discrepan; confianza {}\n",
        post["illustrate"],
        post["contradict"],
        post["confidence"]
            .as_f64()
            .map(|x| format!("{x:.2}"))
            .unwrap_or_else(|| "sin datos".into())
    ));
    t.push_str("SI SE ACEPTA\n");
    lista(&mut t, "Reemplaza", &e["if_accepted"]["replaces"], "nada");
    t.push_str(&format!(
        "  Dominio: proyectos {}; materias {}\n",
        unir(&e["if_accepted"]["domain"]["projects"]),
        unir(&e["if_accepted"]["domain"]["subjects"])
    ));
    t.push_str("ESCRUTINIO (ningún resultado decide)\n");
    let esc = e["scrutiny"].as_array().cloned().unwrap_or_default();
    if esc.is_empty() {
        t.push_str("  (sin pruebas aplicables)\n");
    }
    for r in esc {
        t.push_str(&format!(
            "  - {} [{}]: {}\n",
            r["test"].as_str().unwrap_or_default(),
            r["method"].as_str().unwrap_or_default(),
            r["result"].as_str().unwrap_or_default()
        ));
    }
    t.push_str("OPCIONES: [Aceptar] [Rechazar] [Acotar dominio] [Dar contraejemplo]\n");
    t.push_str(
        "  Decidir es de la persona: universo promover, universo objetar o universo caso --discrepa.\n",
    );
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lectura_criterio::Evidencia;

    #[test]
    fn arma_con_lo_en_contra_primero_y_confianza_posterior() {
        let g = GrafoCriterio {
            criterios: vec![
                Criterio {
                    ruta: "criterios/a".into(),
                    titulo: "Reutilizar componentes antes de crear".into(),
                    fecha: Some("2026-12-01".into()),
                    estado: Some("candidato".into()),
                    ..Default::default()
                },
                Criterio {
                    ruta: "criterios/b".into(),
                    titulo: "Reutilizar componentes existentes antes de crear nuevos".into(),
                    estado: Some("candidato".into()),
                    contradice: vec!["criterios/a".into()],
                    ..Default::default()
                },
            ],
            casos: vec![
                Caso {
                    ruta: "casos/1".into(),
                    titulo: "uno".into(),
                    fecha: Some("2026-11-30".into()),
                    materia: Some("Código".into()),
                    ilustra: vec!["criterios/a".into()],
                    ..Default::default()
                },
                Caso {
                    ruta: "casos/2".into(),
                    titulo: "dos".into(),
                    fecha: Some("2026-12-03".into()),
                    materia: Some("Diseño".into()),
                    ilustra: vec!["criterios/a".into()],
                    ..Default::default()
                },
                Caso {
                    ruta: "casos/3".into(),
                    titulo: "tres".into(),
                    fecha: Some("2026-12-04".into()),
                    discrepa: vec!["criterios/a".into()],
                    ..Default::default()
                },
            ],
            evidencias: vec![Evidencia {
                ruta: "evidencias/o".into(),
                titulo: "Objeción".into(),
                objeta: vec!["criterios/a".into()],
                ..Default::default()
            }],
            ..Default::default()
        };
        let u = vec![("candidatos".to_string(), g)];
        let e = armar("criterios/a", "candidatos", Some("vigente"), &u, vec![]).unwrap();
        assert_eq!(e["against"]["objections"].as_array().unwrap().len(), 1);
        assert_eq!(e["against"]["contradictions"][0]["note"], "criterios/b");
        assert_eq!(e["against"]["rivals"][0]["note"], "criterios/b");
        assert_eq!(e["for"]["later_cases"]["illustrate"], 1);
        assert_eq!(e["for"]["later_cases"]["contradict"], 1);
        assert_eq!(e["for"]["later_cases"]["confidence"], 0.5);
        assert_eq!(e["for"]["subjects"], json!(["Código", "Diseño"]));
        let t = texto(&e);
        assert!(t.find("EN CONTRA").unwrap() < t.find("A FAVOR").unwrap());
        assert!(armar("criterios/x", "candidatos", None, &u, vec![]).is_none());
    }
}
