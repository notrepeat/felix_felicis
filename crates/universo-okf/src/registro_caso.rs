//! Casos (propuesta 16, M2): la situación con sus rasgos, la decisión que tomó
//! la persona, el resultado si se conoce y el porqué si lo dio. Compartido por
//! la CLI (`universo caso`) y el MCP (`capture_case`).
//!
//! Un caso es una nota `caso` con aristas a su `proyecto`, su `materia`, su
//! `decision` y sus `rasgo`s, y opcionalmente `ilustra` (los criterios que
//! confirma) y `discrepa` (los que contradice). Materias, rasgos y decisiones
//! son notas, como los proyectos, porque su dominio es abierto: el mismo
//! nombre (sin mayúsculas ni tildes) reutiliza la nota existente.
//!
//! `a_ciegas` se registra por caso: dice si todos sus rasgos se anotaron sin
//! ver la decisión. Sólo esos casos sirven para inducir principios (M6).
//!
//! Lo guardado no puede repetir un tramo de cinco palabras de la fuente de la
//! que salió ([`tramo_repetido`]): al repositorio llegan paráfrasis, no
//! fragmentos de conversación.
use crate::{
    busqueda::normalizar,
    registro_criterio::{
        Fallo, Plan, Rutas, Veredicto, arista, base_de_nota, con_prefijo, fallo, linea_valida,
        ruta_libre, simular_y_aplicar, slug,
    },
    transaccion::{
        historial::{Procedencia, fecha_hoy},
        simulacion::VistaSimulacion,
    },
};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use universo_core::{BundlePath, Estructura};

pub const MAX_SITUACION: usize = 300;
pub const MAX_CAMPO: usize = 300;
pub const MAX_RASGO: usize = 100;
pub const MAX_RASGOS: usize = 30;
/// Palabras seguidas que no pueden coincidir con la fuente.
pub const TRAMO: usize = 5;

/// Qué caso guardar; la validación de los campos la hace [`validar`].
#[derive(Clone, Debug, Default)]
pub struct PeticionCaso {
    pub situacion: String,
    pub decision: String,
    pub proyecto: String,
    pub materia: String,
    pub rasgos: Vec<String>,
    pub a_ciegas: bool,
    pub resultado: Option<String>,
    pub porque: Option<String>,
    /// Rutas de criterios que el caso confirma.
    pub ilustra: Vec<String>,
    /// Rutas de criterios que el caso contradice.
    pub discrepa: Vec<String>,
    pub fecha: Option<String>,
}

/// Campos bien formados: líneas imprimibles dentro de sus máximos, sin rasgos
/// repetidos y sin un criterio a la vez ilustrado y contradicho.
pub fn validar(p: &PeticionCaso) -> bool {
    let opcional = |c: &Option<String>| c.as_deref().is_none_or(|t| linea_valida(t, MAX_CAMPO));
    let rasgos: BTreeSet<String> = p.rasgos.iter().map(|r| slug(r)).collect();
    let ilustra: BTreeSet<&String> = p.ilustra.iter().collect();
    linea_valida(&p.situacion, MAX_SITUACION)
        && !slug(&p.situacion).is_empty()
        && linea_valida(&p.decision, MAX_CAMPO)
        && linea_valida(&p.proyecto, crate::registro_criterio::MAX_PROYECTO)
        && linea_valida(&p.materia, crate::registro_criterio::MAX_PROYECTO)
        && p.rasgos.len() <= MAX_RASGOS
        && p.rasgos.iter().all(|r| linea_valida(r, MAX_RASGO))
        && rasgos.len() == p.rasgos.len()
        && opcional(&p.resultado)
        && opcional(&p.porque)
        && p.discrepa.iter().all(|d| !ilustra.contains(d))
        && p.fecha
            .as_deref()
            .is_none_or(universo_core::manifiesto::es_fecha_iso)
}

/// Palabras normalizadas (minúsculas, sin tildes) de un texto.
fn palabras(texto: &str) -> Vec<String> {
    normalizar(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// El primer tramo de `n` palabras seguidas de `texto` que también aparece en
/// `fuente`, sin distinguir mayúsculas, tildes ni puntuación. Es la prueba de
/// U13 entre la skill y el corpus, aplicada a lo que se guarda.
pub fn tramo_repetido(texto: &str, fuente: &str, n: usize) -> Option<String> {
    let fuente = palabras(fuente);
    if n == 0 || fuente.len() < n {
        return None;
    }
    let tramos: BTreeSet<&[String]> = fuente.windows(n).collect();
    let propias = palabras(texto);
    propias
        .windows(n)
        .find(|w| tramos.contains(w))
        .map(|w| w.join(" "))
}

/// Los textos de un caso que se guardan, para la prueba de la fuente.
pub fn textos(p: &PeticionCaso) -> Vec<&str> {
    let mut lista = vec![p.situacion.as_str(), p.decision.as_str()];
    lista.extend(p.resultado.as_deref());
    lista.extend(p.porque.as_deref());
    lista.extend(p.rasgos.iter().map(String::as_str));
    lista
}

/// Un tramo de [`TRAMO`] palabras que algún texto del caso copia de `fuente`.
pub fn copia_de_fuente(p: &PeticionCaso, fuente: &str) -> Option<String> {
    textos(p)
        .into_iter()
        .find_map(|t| tramo_repetido(t, fuente, TRAMO))
}

/// Nota de tipo `tipo` con ese título (sin distinguir mayúsculas, tildes ni
/// puntuación), o la ruta que tendrá si hay que crearla.
pub fn nota_por_titulo(
    e: &Estructura,
    tipo: &str,
    dir: &str,
    prefijo: &str,
    titulo: &str,
    reservados: &BTreeSet<String>,
) -> (String, bool) {
    let buscado = normalizar(titulo.trim());
    let buscado_slug = slug(titulo);
    if let Some((_, nodo)) = e.nodos().find(|(_, n)| {
        let t = n.etiqueta.como_str();
        n.tipo.como_str() == tipo
            && (normalizar(t.trim()) == buscado
                || (!buscado_slug.is_empty() && slug(t) == buscado_slug))
    }) {
        return (nodo.path.to_string(), false);
    }
    (
        ruta_libre(e, dir, &con_prefijo(prefijo, titulo), reservados),
        true,
    )
}

fn stem(ruta: &str) -> String {
    ruta.rsplit('/').next().unwrap_or_default().to_lowercase()
}

/// Notas que crea (`true`) o reutiliza (`false`) un caso, además de la suya.
#[derive(Clone, Debug, Default)]
pub struct Vinculos {
    pub proyecto: (String, bool),
    pub materia: (String, bool),
    pub decision: (String, bool),
    pub rasgos: Vec<(String, bool)>,
}

/// Lo que se va a escribir para un caso.
pub struct PlanCaso {
    pub plan: Plan,
    pub vinculos: Vinculos,
}

fn criterio_existente(e: &Estructura, ruta: &str) -> Result<String, Fallo> {
    let no_esta = || Fallo {
        codigo: "note_not_found",
        detalle: json!([ruta]),
    };
    let path = BundlePath::nuevo(ruta).map_err(|_| no_esta())?;
    e.por_path(&path)
        .and_then(|id| e.nodo(id))
        .filter(|n| n.tipo.como_str() == "criterio")
        .map(|n| n.path.to_string())
        .ok_or_else(no_esta)
}

/// Arma el delta de un caso sobre `e`.
pub fn planificar_caso(p: &PeticionCaso, e: &Estructura) -> Result<PlanCaso, Fallo> {
    if !validar(p) {
        return Err(fallo("case_invalid"));
    }
    let fecha = p.fecha.clone().unwrap_or_else(fecha_hoy);
    let ilustra = p
        .ilustra
        .iter()
        .map(|r| criterio_existente(e, r))
        .collect::<Result<Vec<_>, _>>()?;
    let discrepa = p
        .discrepa
        .iter()
        .map(|r| criterio_existente(e, r))
        .collect::<Result<Vec<_>, _>>()?;
    let mut reservados = BTreeSet::new();
    let mut crear: Vec<Value> = Vec::new();
    let mut agregar: Vec<String> = Vec::new();

    let nota = ruta_libre(
        e,
        "casos",
        &base_de_nota(con_prefijo(&format!("caso-{fecha}"), &p.situacion)),
        &reservados,
    );
    reservados.insert(stem(&nota));
    let mut cuerpo = format!(
        "{}\n\n## Decisión\n\n{}\n",
        p.situacion.trim(),
        p.decision.trim()
    );
    if let Some(r) = &p.resultado {
        cuerpo.push_str(&format!("\n## Resultado\n\n{}\n", r.trim()));
    }
    if let Some(r) = &p.porque {
        cuerpo.push_str(&format!("\n## Porqué\n\n{}\n", r.trim()));
    }
    if !p.rasgos.is_empty() {
        cuerpo.push_str("\n## Rasgos\n\n");
        for r in &p.rasgos {
            cuerpo.push_str(&format!("- {}\n", r.trim()));
        }
    }
    cuerpo.push_str(&format!(
        "\n## Contexto\n\n- Proyecto: {}\n- Materia: {}\n- Fecha: {fecha}\n- Anotado a ciegas: {}\n",
        p.proyecto.trim(),
        p.materia.trim(),
        if p.a_ciegas { "sí" } else { "no" }
    ));
    crear.push(json!({"path": nota, "type": "caso", "title": p.situacion.trim(), "body": cuerpo}));
    agregar.push(format!("Fecha({nota}, {fecha})"));
    agregar.push(format!(
        "ACiegas({nota}, {})",
        if p.a_ciegas { "si" } else { "no" }
    ));

    let mut vincular = |tipo: &str, dir: &str, prefijo: &str, titulo: &str, clave: &str| {
        let (ruta, nueva) = nota_por_titulo(e, tipo, dir, prefijo, titulo, &reservados);
        if nueva {
            reservados.insert(stem(&ruta));
            crear.push(json!({"path": ruta, "type": tipo, "title": titulo.trim()}));
        }
        agregar.extend(arista(e, &nota, &ruta, clave));
        (ruta, nueva)
    };
    let proyecto = vincular(
        "proyecto",
        "proyectos",
        "proyecto",
        &p.proyecto,
        "en_proyecto",
    );
    let materia = vincular("materia", "materias", "materia", &p.materia, "en_materia");
    let decision = vincular("decision", "decisiones", "decision", &p.decision, "decide");
    let rasgos: Vec<(String, bool)> = p
        .rasgos
        .iter()
        .map(|r| vincular("rasgo", "rasgos", "rasgo", r, "presenta"))
        .collect();
    for (lista, clave) in [(&ilustra, "ilustra"), (&discrepa, "discrepa")] {
        let mut vistos = BTreeSet::new();
        for criterio in lista {
            if vistos.insert(criterio.clone()) {
                agregar.extend(arista(e, &nota, criterio, clave));
            }
        }
    }
    Ok(PlanCaso {
        plan: Plan {
            delta: json!({"schema":"felix-delta-v2","create":crear,"update":[],"add":agregar,"remove":[]}),
            nota,
            proyecto: proyecto.0.clone(),
            proyecto_creado: proyecto.1,
            evidencia: None,
        },
        vinculos: Vinculos {
            proyecto,
            materia,
            decision,
            rasgos,
        },
    })
}

/// Lo que falta del esquema v2 para guardar casos.
pub fn esquema_faltante_caso(e: &Estructura) -> Vec<String> {
    let m = e.manifiesto();
    let mut falta = Vec::new();
    for tipo in ["caso", "proyecto", "materia", "rasgo", "decision"] {
        if !m.sortes_nodo.iter().any(|s| s.como_str() == tipo) {
            falta.push(format!("tipo {tipo}"));
        }
    }
    for clave in [
        "en_proyecto",
        "en_materia",
        "presenta",
        "decide",
        "ilustra",
        "discrepa",
    ] {
        if !m.aristas.iter().any(|a| a.clave == clave) {
            falta.push(format!("arista {clave}"));
        }
    }
    for (nombre, valor) in [("ACiegas", "si"), ("Fecha", "")] {
        let ok = m.predicados.iter().any(|p| {
            p.nombre == nombre
                && (valor.is_empty() || p.dominio.contains(valor))
                && (nombre != "Fecha" || p.fecha)
        });
        if !ok {
            falta.push(format!("predicado {nombre}"));
        }
    }
    for dir in ["casos", "proyectos", "materias", "rasgos", "decisiones"] {
        if !m.layout.directorios.iter().any(|d| d == dir) {
            falta.push(format!("directorio {dir}"));
        }
    }
    falta
}

/// Guarda un caso completo: comprueba que nada copie la `fuente`, lee el
/// universo, comprueba el esquema, arma el delta y lo simula y aplica (o sólo
/// simula, con `dry_run`).
pub fn registrar_caso(
    rutas: &Rutas<'_>,
    peticion: &PeticionCaso,
    fuente: Option<&str>,
    procedencia: &Procedencia,
    dry_run: bool,
) -> Result<(PlanCaso, Veredicto), Fallo> {
    if let Some(tramo) = fuente.and_then(|f| copia_de_fuente(peticion, f)) {
        return Err(Fallo {
            codigo: "case_copies_source",
            detalle: json!([format!("repite «{tramo}»: guarda una paráfrasis")]),
        });
    }
    let vista = VistaSimulacion::capturar(rutas.raiz, rutas.manifiesto, rutas.invariantes)
        .map_err(|e| fallo(e.codigo()))?;
    let falta = esquema_faltante_caso(vista.estructura());
    if !falta.is_empty() {
        return Err(Fallo {
            codigo: "capture_schema_missing",
            detalle: json!(falta),
        });
    }
    let plan = planificar_caso(peticion, vista.estructura())?;
    let veredicto = simular_y_aplicar(&vista, rutas, &plan.plan.delta, procedencia, dry_run)?;
    Ok((plan, veredicto))
}

/// Lo que acumula una copia de casos dentro de un delta (DP1: los casos viven
/// en el universo de sus criterios y se copian al promover, como los
/// proyectos).
#[derive(Default)]
pub struct Copia {
    pub reservados: BTreeSet<String>,
    pub crear: Vec<Value>,
    pub agregar: Vec<String>,
    /// (tipo, slug del título) → ruta de las notas creadas en este delta.
    creadas: std::collections::BTreeMap<(String, String), String>,
}

impl Copia {
    pub fn con_reservados(reservados: BTreeSet<String>) -> Self {
        Self {
            reservados,
            ..Self::default()
        }
    }

    fn nota(
        &mut self,
        e: &Estructura,
        tipo: &str,
        dir: &str,
        prefijo: &str,
        titulo: &str,
    ) -> String {
        let clave = (tipo.to_string(), slug(titulo));
        if let Some(ruta) = self.creadas.get(&clave) {
            return ruta.clone();
        }
        let (ruta, nueva) = nota_por_titulo(e, tipo, dir, prefijo, titulo, &self.reservados);
        if nueva {
            self.reservados.insert(stem(&ruta));
            self.crear
                .push(json!({"path": ruta, "type": tipo, "title": titulo.trim()}));
            self.creadas.insert(clave, ruta.clone());
        }
        ruta
    }
}

/// Copia `caso` (leído de otro universo) a `e`, ligado a `criterio` con
/// `clave` (`ilustra` o `discrepa`). Si `e` ya tiene un caso con el mismo
/// título, sólo agrega la arista. Devuelve la ruta del caso en `e` y si se
/// creó.
pub fn copiar_caso(
    e: &Estructura,
    caso: &crate::lectura_criterio::Caso,
    criterio: &str,
    clave: &str,
    copia: &mut Copia,
) -> (String, bool) {
    let existente = e
        .nodos()
        .find(|(_, n)| {
            n.tipo.como_str() == "caso"
                && normalizar(n.etiqueta.como_str().trim()) == normalizar(caso.titulo.trim())
        })
        .map(|(_, n)| n.path.to_string());
    let (ruta, creada) = match existente {
        Some(ruta) => (ruta, false),
        None => {
            let base = caso.ruta.rsplit('/').next().unwrap_or("caso").to_string();
            let ruta = ruta_libre(e, "casos", &base, &copia.reservados);
            copia.reservados.insert(stem(&ruta));
            copia.crear.push(
                json!({"path": ruta, "type": "caso", "title": caso.titulo, "body": caso.cuerpo}),
            );
            if let Some(f) = &caso.fecha {
                copia.agregar.push(format!("Fecha({ruta}, {f})"));
            }
            copia.agregar.push(format!(
                "ACiegas({ruta}, {})",
                if caso.a_ciegas { "si" } else { "no" }
            ));
            let vinculos = [
                (
                    "proyecto",
                    "proyectos",
                    "proyecto",
                    &caso.proyecto,
                    "en_proyecto",
                ),
                (
                    "materia",
                    "materias",
                    "materia",
                    &caso.materia,
                    "en_materia",
                ),
                (
                    "decision",
                    "decisiones",
                    "decision",
                    &caso.decision,
                    "decide",
                ),
            ];
            for (tipo, dir, prefijo, titulo, arista_clave) in vinculos {
                if let Some(t) = titulo {
                    let destino = copia.nota(e, tipo, dir, prefijo, t);
                    copia
                        .agregar
                        .extend(arista(e, &ruta, &destino, arista_clave));
                }
            }
            for r in &caso.rasgos {
                let destino = copia.nota(e, "rasgo", "rasgos", "rasgo", r);
                copia.agregar.extend(arista(e, &ruta, &destino, "presenta"));
            }
            (ruta, true)
        }
    };
    copia.agregar.extend(arista(e, &ruta, criterio, clave));
    (ruta, creada)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_un_tramo_de_cinco_palabras_sin_tildes_ni_puntuacion() {
        let fuente =
            "Mira, la verdad es que prefiero reutilizar el módulo existente antes de crear otro.";
        assert_eq!(
            tramo_repetido("Prefiero reutilizar el modulo existente.", fuente, 5),
            Some("prefiero reutilizar el modulo existente".into())
        );
        assert_eq!(
            tramo_repetido(
                "Se reutiliza lo que ya existe antes de inventar algo",
                fuente,
                5
            ),
            None
        );
        assert_eq!(tramo_repetido("uno dos", "uno dos", 5), None);
    }

    #[test]
    fn valida_rasgos_repetidos_y_criterio_en_ambos_lados() {
        let base = PeticionCaso {
            situacion: "Hay un componente parecido".into(),
            decision: "reutilizar".into(),
            proyecto: "Alfa".into(),
            materia: "código".into(),
            ..Default::default()
        };
        assert!(validar(&base));
        let mut repetidos = base.clone();
        repetidos.rasgos = vec!["Existe algo parecido".into(), "existe algo parecido".into()];
        assert!(!validar(&repetidos));
        let mut ambos = base.clone();
        ambos.ilustra = vec!["criterios/x".into()];
        ambos.discrepa = vec!["criterios/x".into()];
        assert!(!validar(&ambos));
    }
}
