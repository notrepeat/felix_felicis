//! Inducción de principios (propuesta 16, M6), su escrutinio deductivo (M4),
//! axiomas transversales (M5) y falsación (M7), sobre los casos de un
//! universo. Funciones puras: no escriben; `universo inducir` decide qué se
//! encola para la revisión de la persona.
//!
//! - **Capa formal mínima.** Cada caso es un conjunto de rasgos y una
//!   decisión; un principio es una implicación «si la situación tiene estos
//!   rasgos (uno o dos), se decide esto», con soporte (casos que la cumplen) y
//!   confianza (cumplen / tienen los rasgos). Sólo cuentan los casos anotados
//!   a ciegas, y se descartan rasgos que nombran un proyecto o una fecha.
//! - **Estabilidad.** Se recalcula sobre submuestras al azar (semilla fija) y
//!   se retienen las implicaciones que reaparecen.
//! - **Dominio.** Cada implicación se prueba en cada materia y proyecto con
//!   datos; si falla en uno se acota su dominio, no se rechaza.
//! - **Huecos.** Situaciones con los mismos rasgos y decisiones distintas, y
//!   decisiones a las que llegan varios rasgos (¿un rasgo común sin nombre?).
//! - **Cierre de Horn.** Implicaciones entre rasgos más las de decisión: un
//!   rasgo que por cierre lleva a dos decisiones es un conflicto; una
//!   implicación que ya se deduce de otras es redundante. Son resultados
//!   deductivos sobre lo inducido.
//! - **Axiomas (M5).** Candidata a axioma: vale en al menos dos materias y,
//!   dejando fuera cada materia con datos, se recupera con las demás y
//!   predice la que no vio. Con menos de tres materias no hay prueba fuera de
//!   muestra y no es candidata (el banco de M9 mostró que dos materias
//!   admiten axiomas falsos).
//! - **Falsación (M7).** Un principio inducido se evalúa sólo contra casos
//!   posteriores a su fecha; si las discordancias comparten un rasgo, se
//!   propone refinarlo «salvo con» ese rasgo.
use crate::lectura_criterio::GrafoCriterio;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Un caso en la capa formal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CasoInd {
    pub ruta: String,
    pub fecha: Option<String>,
    pub materia: Option<String>,
    pub proyecto: Option<String>,
    pub rasgos: BTreeSet<String>,
    pub decision: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Opciones {
    pub min_soporte: usize,
    pub min_confianza: f64,
    pub submuestras: usize,
    /// Fracción de casos de cada submuestra.
    pub fraccion: f64,
    pub min_estabilidad: f64,
    pub semilla: u64,
}

impl Default for Opciones {
    fn default() -> Self {
        Self {
            min_soporte: 3,
            min_confianza: 0.8,
            submuestras: 50,
            fraccion: 0.8,
            min_estabilidad: 0.7,
            semilla: 1206,
        }
    }
}

/// Una implicación inducida.
#[derive(Clone, Debug, PartialEq)]
pub struct Implicacion {
    pub antecedente: Vec<String>,
    pub decision: String,
    pub soporte: usize,
    pub cubiertos: usize,
    pub confianza: f64,
    pub estabilidad: f64,
    /// Materias y proyectos donde vale (con al menos dos casos).
    pub dominio: Vec<String>,
    /// Materias y proyectos con datos donde no vale.
    pub falla_en: Vec<String>,
}

impl Implicacion {
    pub fn clave(&self) -> (Vec<String>, String) {
        (self.antecedente.clone(), self.decision.clone())
    }
    pub fn enunciado(&self) -> String {
        enunciado(&self.antecedente, &self.decision)
    }
}

/// El texto de un principio inducido; [`leer_enunciado`] lo invierte.
pub fn enunciado(antecedente: &[String], decision: &str) -> String {
    format!("Cuando {}, se decide {}", antecedente.join(" y "), decision)
}

/// Antecedente y decisión de un título con la forma de [`enunciado`] (sin
/// «salvo con»), resolviendo los rasgos contra los conocidos.
pub fn leer_enunciado(titulo: &str, rasgos: &BTreeSet<String>) -> Option<(Vec<String>, String)> {
    let resto = titulo.strip_prefix("Cuando ")?;
    let (antes, decision) = resto.split_once(", se decide ")?;
    if decision.contains(", salvo con ") {
        return None;
    }
    let partes: Vec<String> = antes.split(" y ").map(str::to_string).collect();
    let antecedente = if partes.iter().all(|p| rasgos.contains(p)) {
        partes
    } else if rasgos.contains(antes) {
        vec![antes.to_string()]
    } else {
        return None;
    };
    Some((antecedente, decision.to_string()))
}

fn parece_fecha(r: &str) -> bool {
    let b = r.as_bytes();
    b.windows(7).any(|w| {
        w[..4].iter().all(u8::is_ascii_digit)
            && w[4] == b'-'
            && w[5..].iter().all(u8::is_ascii_digit)
    })
}

/// Los casos a ciegas de `g` en la capa formal, y cuántos se excluyeron por
/// no ser a ciegas o no tener decisión. Con `abstraer`, cada rasgo suma los
/// rasgos abstractos que instancia (vocabulario de M5).
pub fn casos_ciegos(g: &GrafoCriterio, abstraer: bool) -> (Vec<CasoInd>, usize) {
    let proyectos: BTreeSet<String> = g
        .casos
        .iter()
        .filter_map(|k| k.proyecto.as_ref().map(|p| p.to_lowercase()))
        .collect();
    let nombra_caso = |r: &str| {
        let r = r.to_lowercase();
        parece_fecha(&r)
            || proyectos
                .iter()
                .any(|p| p.len() >= 3 && r.contains(p.as_str()))
    };
    let mut excluidos = 0;
    let mut salida = Vec::new();
    for k in &g.casos {
        let Some(decision) = k.decision.clone().filter(|_| k.a_ciegas) else {
            excluidos += 1;
            continue;
        };
        let mut rasgos: BTreeSet<String> = k
            .rasgos
            .iter()
            .filter(|r| !nombra_caso(r))
            .cloned()
            .collect();
        if abstraer {
            let abstractos: Vec<String> = rasgos
                .iter()
                .flat_map(|r| g.instancias.get(r).cloned().unwrap_or_default())
                .collect();
            rasgos.extend(abstractos);
        }
        salida.push(CasoInd {
            ruta: k.ruta.clone(),
            fecha: k.fecha.clone(),
            materia: k.materia.clone(),
            proyecto: k.proyecto.clone(),
            rasgos,
            decision,
        });
    }
    (salida, excluidos)
}

fn cubre(c: &CasoInd, antecedente: &[String]) -> bool {
    antecedente.iter().all(|r| c.rasgos.contains(r))
}

/// La mejor decisión entre los casos que cubre `antecedente`: (decisión,
/// soporte, cubiertos).
fn mejor(casos: &[&CasoInd], antecedente: &[String]) -> Option<(String, usize, usize)> {
    let mut cuenta: BTreeMap<&str, usize> = BTreeMap::new();
    let mut cubiertos = 0;
    for c in casos.iter().filter(|c| cubre(c, antecedente)) {
        cubiertos += 1;
        *cuenta.entry(c.decision.as_str()).or_default() += 1;
    }
    let (d, n) = cuenta.into_iter().max_by_key(|(_, n)| *n)?;
    Some((d.to_string(), n, cubiertos))
}

/// Implicaciones de uno y dos rasgos que superan soporte y confianza, sin
/// estabilidad ni dominio. Un par se omite si uno de sus rasgos solo ya da
/// la misma decisión con al menos su confianza (antecedente mínimo).
fn base(casos: &[&CasoInd], op: Opciones) -> Vec<Implicacion> {
    let mut frecuencia: BTreeMap<&str, usize> = BTreeMap::new();
    for c in casos {
        for r in &c.rasgos {
            *frecuencia.entry(r.as_str()).or_default() += 1;
        }
    }
    let frecuentes: Vec<&str> = frecuencia
        .into_iter()
        .filter(|(_, n)| *n >= op.min_soporte)
        .map(|(r, _)| r)
        .collect();
    let mut salida: Vec<Implicacion> = Vec::new();
    let mut simples: BTreeMap<String, (String, f64)> = BTreeMap::new();
    let probar = |antecedente: Vec<String>, salida: &mut Vec<Implicacion>| {
        let (d, soporte, cubiertos) = mejor(casos, &antecedente)?;
        let confianza = soporte as f64 / cubiertos as f64;
        (soporte >= op.min_soporte && confianza >= op.min_confianza).then(|| {
            salida.push(Implicacion {
                antecedente,
                decision: d.clone(),
                soporte,
                cubiertos,
                confianza,
                estabilidad: 1.0,
                dominio: Vec::new(),
                falla_en: Vec::new(),
            });
            (d, confianza)
        })
    };
    for r in &frecuentes {
        if let Some(x) = probar(vec![r.to_string()], &mut salida) {
            simples.insert(r.to_string(), x);
        }
    }
    for (i, a) in frecuentes.iter().enumerate() {
        for b in &frecuentes[i + 1..] {
            let mut par = Vec::new();
            if let Some(x) = probar(vec![a.to_string(), b.to_string()], &mut par) {
                let cubierto = [a, b].iter().any(|r| {
                    simples
                        .get(**r)
                        .is_some_and(|(d, conf)| *d == x.0 && *conf >= x.1)
                });
                if !cubierto {
                    salida.extend(par);
                }
            }
        }
    }
    salida
}

/// Generador pseudoaleatorio determinista (xorshift64*).
struct Azar(u64);
impl Azar {
    fn real(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Las implicaciones estables, con su dominio.
pub fn implicaciones(casos: &[CasoInd], op: Opciones) -> Vec<Implicacion> {
    let todos: Vec<&CasoInd> = casos.iter().collect();
    let mut imps = base(&todos, op);
    if op.submuestras > 0 {
        let mut azar = Azar(op.semilla.max(1));
        let mut vistas: BTreeMap<(Vec<String>, String), usize> = BTreeMap::new();
        for _ in 0..op.submuestras {
            let muestra: Vec<&CasoInd> =
                casos.iter().filter(|_| azar.real() < op.fraccion).collect();
            for i in base(&muestra, op) {
                *vistas.entry(i.clave()).or_default() += 1;
            }
        }
        for i in &mut imps {
            i.estabilidad = *vistas.get(&i.clave()).unwrap_or(&0) as f64 / op.submuestras as f64;
        }
        imps.retain(|i| i.estabilidad >= op.min_estabilidad);
    }
    for i in &mut imps {
        let (dominio, falla) = dominio(casos, &i.antecedente, &i.decision, op);
        i.dominio = dominio;
        i.falla_en = falla;
    }
    imps
}

/// Contextos (materia y proyecto) con al menos dos casos cubiertos, donde la
/// implicación vale o falla.
fn dominio(casos: &[CasoInd], ant: &[String], d: &str, op: Opciones) -> (Vec<String>, Vec<String>) {
    let mut por: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for c in casos.iter().filter(|c| cubre(c, ant)) {
        let contextos = [
            c.materia.as_ref().map(|m| format!("materia {m}")),
            c.proyecto.as_ref().map(|p| format!("proyecto {p}")),
        ];
        for k in contextos.into_iter().flatten() {
            let e = por.entry(k).or_default();
            e.0 += 1;
            e.1 += usize::from(c.decision == d);
        }
    }
    let (mut vale, mut falla) = (Vec::new(), Vec::new());
    for (k, (n, a)) in por {
        if n >= 2 {
            if a as f64 / n as f64 >= op.min_confianza {
                vale.push(k);
            } else {
                falla.push(k);
            }
        }
    }
    (vale, falla)
}

/// Situaciones con los mismos rasgos y decisiones distintas.
pub fn vacios(casos: &[CasoInd]) -> Vec<Value> {
    let mut grupos: BTreeMap<&BTreeSet<String>, Vec<&CasoInd>> = BTreeMap::new();
    for c in casos.iter().filter(|c| !c.rasgos.is_empty()) {
        grupos.entry(&c.rasgos).or_default().push(c);
    }
    grupos
        .into_iter()
        .filter_map(|(rasgos, cs)| {
            let mut decisiones: BTreeMap<&str, usize> = BTreeMap::new();
            for c in &cs {
                *decisiones.entry(c.decision.as_str()).or_default() += 1;
            }
            (decisiones.len() > 1).then(|| {
                json!({"features": rasgos, "decisions": decisiones,
                       "cases": cs.iter().map(|c| c.ruta.clone()).collect::<Vec<_>>()})
            })
        })
        .collect()
}

/// Decisiones a las que llegan dos o más rasgos distintos por separado: quizá
/// un rasgo común sin nombre, o razones independientes (el análisis no los
/// distingue; nombrarlo es de la persona).
pub fn rasgos_comunes(imps: &[Implicacion]) -> Vec<Value> {
    let mut por: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for i in imps.iter().filter(|i| i.antecedente.len() == 1) {
        por.entry(i.decision.as_str())
            .or_default()
            .push(i.antecedente[0].as_str());
    }
    por.into_iter()
        .filter(|(_, rs)| rs.len() >= 2)
        .map(|(d, rs)| json!({"decision": d, "features": rs}))
        .collect()
}

/// Cierre de Horn (M4, deductivo) sobre lo inducido: implicaciones entre
/// rasgos (todo caso con `a` tiene `b`, con soporte) más las de decisión.
/// Devuelve los conflictos (un rasgo que por cierre lleva a dos decisiones) y
/// las implicaciones redundantes (ya se deducen de otras).
pub fn cierre(casos: &[CasoInd], imps: &[Implicacion], op: Opciones) -> Value {
    let rasgos: BTreeSet<&String> = casos.iter().flat_map(|c| &c.rasgos).collect();
    let con = |r: &str| {
        casos
            .iter()
            .filter(|c| c.rasgos.contains(r))
            .collect::<Vec<_>>()
    };
    let mut lleva: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for a in &rasgos {
        let ca = con(a);
        if ca.len() < op.min_soporte {
            continue;
        }
        for b in &rasgos {
            if a != b && ca.iter().all(|c| c.rasgos.contains(*b)) {
                lleva.entry(a.as_str()).or_default().insert(b.as_str());
            }
        }
    }
    fn alcanzables<'a>(
        lleva: &BTreeMap<&'a str, BTreeSet<&'a str>>,
        r: &'a str,
    ) -> BTreeSet<&'a str> {
        let mut visto: BTreeSet<&str> = BTreeSet::new();
        visto.insert(r);
        let mut pila = vec![r];
        while let Some(x) = pila.pop() {
            for y in lleva.get(x).into_iter().flatten() {
                if visto.insert(y) {
                    pila.push(y);
                }
            }
        }
        visto
    }
    let alcance = |r: &'_ str| -> BTreeSet<&str> {
        let r = rasgos
            .iter()
            .find(|x| x.as_str() == r)
            .map_or("", |x| x.as_str());
        alcanzables(&lleva, r)
    };
    let deduce = |hechos: &BTreeSet<&str>, sin: Option<&Implicacion>| -> BTreeSet<String> {
        imps.iter()
            .filter(|i| Some(*i) != sin)
            .filter(|i| i.antecedente.iter().all(|a| hechos.contains(a.as_str())))
            .map(|i| i.decision.clone())
            .collect()
    };
    let mut conflictos = Vec::new();
    for r in &rasgos {
        let d = deduce(&alcance(r), None);
        if d.len() > 1 {
            conflictos.push(json!({"feature": r, "decisions": d, "method": "deductivo"}));
        }
    }
    let mut redundantes = Vec::new();
    for i in imps {
        let mut hechos: BTreeSet<&str> = BTreeSet::new();
        for a in &i.antecedente {
            hechos.extend(alcance(a));
        }
        if deduce(&hechos, Some(i)).contains(&i.decision) {
            redundantes.push(json!({"principle": i.enunciado(), "method": "deductivo"}));
        }
    }
    json!({"feature_implications": lleva, "conflicts": conflictos, "redundant": redundantes})
}

/// M5: candidatas a axioma. Una implicación que vale en dos o más materias se
/// prueba dejando fuera cada materia con datos: se induce con las demás y se
/// mide si predice la que no vio.
pub fn axiomas(casos: &[CasoInd], imps: &[Implicacion], op: Opciones) -> Vec<Value> {
    let mut salida = Vec::new();
    for i in imps {
        let mut por: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for c in casos.iter().filter(|c| cubre(c, &i.antecedente)) {
            if let Some(m) = &c.materia {
                let e = por.entry(m.as_str()).or_default();
                e.0 += 1;
                e.1 += usize::from(c.decision == i.decision);
            }
        }
        let con_datos: Vec<&str> = por
            .iter()
            .filter(|(_, (n, _))| *n >= 2)
            .map(|(m, _)| *m)
            .collect();
        let vale: Vec<&str> = con_datos
            .iter()
            .filter(|m| {
                let (n, a) = por[**m];
                a as f64 / n as f64 >= op.min_confianza
            })
            .copied()
            .collect();
        if vale.len() < 2 {
            continue;
        }
        let mut prueba = Vec::new();
        for m in &con_datos {
            let resto: Vec<&CasoInd> = casos
                .iter()
                .filter(|c| c.materia.as_deref() != Some(m))
                .collect();
            let recuperada = base(&resto, op).iter().any(|x| x.clave() == i.clave());
            let (n, a) = por[*m];
            let acierto = a as f64 / n as f64;
            prueba.push(json!({"held_out": m, "recovered": recuperada,
                               "accuracy": (acierto * 1000.0).round() / 1000.0,
                               "passes": recuperada && acierto >= op.min_confianza}));
        }
        let suficiente = con_datos.len() >= 3;
        let pasa = suficiente && prueba.iter().all(|p| p["passes"] == true);
        let razon = if !suficiente {
            "menos de tres materias con datos: sin prueba fuera de muestra"
        } else if pasa {
            "vale en cada materia dejada fuera"
        } else {
            "falla en alguna materia dejada fuera"
        };
        salida.push(
            json!({"principle": i.enunciado(), "subjects": vale, "held_out_tests": prueba,
            "candidate": pasa, "reason": razon}),
        );
    }
    salida
}

/// M7: los principios inducidos (títulos con la forma de [`enunciado`]) de
/// `g`, evaluados sólo contra casos posteriores a su fecha.
pub fn falsar(g: &GrafoCriterio, casos: &[CasoInd], op: Opciones) -> Vec<Value> {
    let rasgos: BTreeSet<String> = casos.iter().flat_map(|c| c.rasgos.clone()).collect();
    let mut salida = Vec::new();
    for c in &g.criterios {
        if matches!(c.estado.as_deref(), Some("retirado" | "promovido")) {
            continue;
        }
        let Some((ant, d)) = leer_enunciado(&c.titulo, &rasgos) else {
            continue;
        };
        let Some(desde) = c.fecha.as_deref() else {
            continue;
        };
        let post: Vec<&CasoInd> = casos
            .iter()
            .filter(|k| k.fecha.as_deref().is_some_and(|f| f > desde) && cubre(k, &ant))
            .collect();
        let (calzan, discordes): (Vec<&CasoInd>, Vec<&CasoInd>) =
            post.iter().partition(|k| k.decision == d);
        let total = post.len();
        let confianza = (total > 0).then(|| calzan.len() as f64 / total as f64);
        // Un rasgo común a todas las discordancias y ausente en las que calzan.
        let refinar: Vec<String> = if discordes.len() >= 2 {
            discordes
                .iter()
                .map(|k| k.rasgos.clone())
                .reduce(|a, b| a.intersection(&b).cloned().collect())
                .unwrap_or_default()
                .into_iter()
                .filter(|r| !ant.contains(r) && !calzan.iter().any(|k| k.rasgos.contains(r)))
                .collect()
        } else {
            Vec::new()
        };
        let estado = match confianza {
            None => "sin casos posteriores",
            Some(x) if total >= op.min_soporte && x < op.min_confianza => {
                "pierde confianza: preguntar a la persona"
            }
            Some(_) if !discordes.is_empty() => "observaciones discordantes",
            Some(_) => "se sostiene",
        };
        let mut v = json!({"note": c.ruta, "principle": c.titulo, "later_cases": total,
            "concordant": calzan.len(), "discordant": discordes.len(),
            "confidence": confianza.map(|x| (x * 1000.0).round() / 1000.0), "status": estado});
        if !refinar.is_empty() {
            v["refinement"] = json!(format!("{}, salvo con {}", c.titulo, refinar.join(" y ")));
        }
        salida.push(v);
    }
    salida
}

pub fn implicacion_json(i: &Implicacion) -> Value {
    let r = |x: f64| (x * 1000.0).round() / 1000.0;
    json!({"principle": i.enunciado(), "if": i.antecedente, "then": i.decision,
           "support": i.soporte, "covered": i.cubiertos, "confidence": r(i.confianza),
           "partial": i.confianza < 1.0, "stability": r(i.estabilidad),
           "domain": i.dominio, "fails_in": i.falla_en})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caso(i: usize, materia: &str, rasgos: &[&str], d: &str) -> CasoInd {
        CasoInd {
            ruta: format!("casos/{i}"),
            fecha: Some(format!("2026-12-{:02}", 1 + i % 28)),
            materia: Some(materia.into()),
            proyecto: Some(format!("P{}", i % 2)),
            rasgos: rasgos.iter().map(|r| r.to_string()).collect(),
            decision: d.into(),
        }
    }

    fn sin_azar() -> Opciones {
        Opciones {
            submuestras: 0,
            ..Default::default()
        }
    }

    #[test]
    fn induce_la_implicacion_plantada_y_su_dominio() {
        let mut casos = Vec::new();
        for i in 0..12 {
            let m = ["código", "diseño", "escritura"][i % 3];
            casos.push(caso(
                i,
                m,
                &["existe algo parecido", "cambio pequeño"],
                "reutilizar",
            ));
            casos.push(caso(100 + i, m, &["nada parecido"], "crear"));
        }
        let imps = implicaciones(&casos, Opciones::default());
        let p = imps
            .iter()
            .find(|i| i.antecedente == ["existe algo parecido"])
            .expect("la implicación plantada");
        assert_eq!(p.decision, "reutilizar");
        assert_eq!(p.confianza, 1.0);
        assert!(p.estabilidad >= 0.7);
        assert!(p.dominio.contains(&"materia diseño".to_string()));
        // El par no se agrega: un rasgo solo ya lo da.
        assert!(imps.iter().all(|i| i.antecedente.len() == 1), "{imps:?}");
        // Y el enunciado se puede leer de vuelta.
        let rasgos: BTreeSet<String> = casos.iter().flat_map(|c| c.rasgos.clone()).collect();
        assert_eq!(
            leer_enunciado(&p.enunciado(), &rasgos),
            Some((p.antecedente.clone(), p.decision.clone()))
        );
        // Axioma: tres materias, cada una dejada fuera se predice.
        let ax = axiomas(&casos, &imps, sin_azar());
        let a = ax.iter().find(|a| a["principle"] == p.enunciado()).unwrap();
        assert_eq!(a["candidate"], true, "{a}");
    }

    #[test]
    fn con_dos_materias_no_hay_axioma_y_un_falso_se_detecta() {
        let mut casos = Vec::new();
        for i in 0..8 {
            let m = ["código", "diseño"][i % 2];
            casos.push(caso(i, m, &["p"], "g"));
        }
        let imps = implicaciones(&casos, sin_azar());
        let ax = axiomas(&casos, &imps, sin_azar());
        assert_eq!(ax[0]["candidate"], false, "{ax:?}");
        // Una tercera materia donde p no lleva a g: falla fuera de muestra.
        for i in 8..12 {
            casos.push(caso(i, "escritura", &["p"], "h"));
        }
        let op = Opciones {
            min_confianza: 0.6,
            ..sin_azar()
        };
        let imps = implicaciones(&casos, op);
        let ax = axiomas(&casos, &imps, op);
        let a = ax
            .iter()
            .find(|a| a["principle"] == "Cuando p, se decide g")
            .unwrap();
        assert_eq!(a["candidate"], false, "{a}");
        assert!(imps[0].falla_en.contains(&"materia escritura".to_string()));
    }

    #[test]
    fn huecos_cierre_y_falsacion() {
        let mut casos = vec![
            caso(1, "código", &["a", "b"], "x"),
            caso(2, "código", &["a", "b"], "y"),
        ];
        assert_eq!(vacios(&casos).len(), 1);
        // a → b siempre; a → x y b → y: por cierre, a lleva a x e y.
        casos.clear();
        for i in 0..4 {
            casos.push(caso(i, "código", &["a", "b"], "x"));
            casos.push(caso(10 + i, "código", &["b"], "y"));
        }
        let imp = |a: &str, d: &str, conf: f64| Implicacion {
            antecedente: vec![a.into()],
            decision: d.into(),
            soporte: 4,
            cubiertos: 4,
            confianza: conf,
            estabilidad: 1.0,
            dominio: vec![],
            falla_en: vec![],
        };
        let imps = vec![imp("a", "x", 1.0), imp("b", "y", 0.5)];
        let c = cierre(&casos, &imps, sin_azar());
        assert_eq!(c["conflicts"][0]["feature"], "a", "{c}");
        assert_eq!(rasgos_comunes(&imps).len(), 0);

        // Falsación: sólo cuentan los posteriores; dos discordes con un rasgo común.
        let g = GrafoCriterio {
            criterios: vec![crate::lectura_criterio::Criterio {
                ruta: "criterios/p".into(),
                titulo: "Cuando a, se decide x".into(),
                fecha: Some("2026-12-10".into()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut k = vec![caso(1, "código", &["a"], "y")]; // anterior: no cuenta
        for (i, r, d) in [
            (1, vec!["a"], "x"),
            (2, vec!["a", "urgente"], "y"),
            (3, vec!["a", "urgente"], "y"),
        ] {
            let mut c = caso(i, "código", &r, d);
            c.fecha = Some(format!("2026-12-{}", 11 + i));
            k.push(c);
        }
        let f = falsar(&g, &k, sin_azar());
        assert_eq!(f[0]["later_cases"], 3, "{f:?}");
        assert_eq!(f[0]["discordant"], 2);
        assert_eq!(
            f[0]["refinement"],
            "Cuando a, se decide x, salvo con urgente"
        );
    }

    #[test]
    fn excluye_casos_no_ciegos_y_rasgos_que_nombran_el_caso() {
        let g = GrafoCriterio {
            casos: vec![
                crate::lectura_criterio::Caso {
                    ruta: "casos/1".into(),
                    a_ciegas: true,
                    decision: Some("x".into()),
                    proyecto: Some("Alfa".into()),
                    rasgos: vec![
                        "pedido de Alfa".into(),
                        "plazo 2026-12".into(),
                        "urgente".into(),
                    ],
                    ..Default::default()
                },
                crate::lectura_criterio::Caso {
                    ruta: "casos/2".into(),
                    a_ciegas: false,
                    decision: Some("x".into()),
                    ..Default::default()
                },
            ],
            instancias: BTreeMap::from([(
                "urgente".to_string(),
                vec!["presión de tiempo".to_string()],
            )]),
            ..Default::default()
        };
        let (c, excluidos) = casos_ciegos(&g, true);
        assert_eq!(excluidos, 1);
        assert_eq!(
            c[0].rasgos,
            BTreeSet::from(["urgente".to_string(), "presión de tiempo".to_string()])
        );
    }
}
