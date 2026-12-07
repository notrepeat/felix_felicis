//! Lectura del esquema de captura (fase 10 y propuesta 16): criterios, casos y
//! evidencias de un universo, con sus relaciones resueltas a títulos. La usan
//! la escucha (M1), el expediente (M3), el escrutinio (M4), la inducción (M6)
//! y la promoción, para no recorrer átomos en cada comando.
//!
//! Sólo lee: nunca escribe en el bundle.
use std::collections::{BTreeMap, BTreeSet};
use universo_core::{Atomo, Estructura};

/// Un criterio con sus atributos y relaciones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Criterio {
    pub ruta: String,
    pub titulo: String,
    pub cuerpo: String,
    pub estado: Option<String>,
    pub validacion: Option<String>,
    pub fecha: Option<String>,
    pub forma: Option<String>,
    /// Títulos de los proyectos donde se confirmó.
    pub proyectos: Vec<String>,
    /// Rutas de los criterios que contradice.
    pub contradice: Vec<String>,
    /// Rutas de los criterios que reemplaza.
    pub reemplaza: Vec<String>,
}

/// Un caso con sus vínculos resueltos a títulos.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caso {
    pub ruta: String,
    pub titulo: String,
    pub cuerpo: String,
    pub fecha: Option<String>,
    pub a_ciegas: bool,
    pub proyecto: Option<String>,
    pub materia: Option<String>,
    pub decision: Option<String>,
    /// Títulos de sus rasgos.
    pub rasgos: Vec<String>,
    /// Rutas de los criterios que ilustra.
    pub ilustra: Vec<String>,
    /// Rutas de los criterios que contradice.
    pub discrepa: Vec<String>,
}

/// Una evidencia (refuerzo u objeción).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Evidencia {
    pub ruta: String,
    pub titulo: String,
    pub fecha: Option<String>,
    pub validacion: Option<String>,
    pub proyecto: Option<String>,
    pub apoya: Vec<String>,
    pub objeta: Vec<String>,
}

/// El universo leído.
#[derive(Clone, Debug, Default)]
pub struct GrafoCriterio {
    pub criterios: Vec<Criterio>,
    pub casos: Vec<Caso>,
    pub evidencias: Vec<Evidencia>,
    /// Rasgo concreto → rasgos abstractos que instancia (títulos).
    pub instancias: BTreeMap<String, Vec<String>>,
}

impl GrafoCriterio {
    pub fn criterio(&self, ruta: &str) -> Option<&Criterio> {
        self.criterios.iter().find(|c| c.ruta == ruta)
    }

    /// Casos que ilustran (`true`) o contradicen (`false`) un criterio.
    pub fn casos_de(&self, ruta: &str, ilustra: bool) -> Vec<&Caso> {
        self.casos
            .iter()
            .filter(|c| {
                let lista = if ilustra { &c.ilustra } else { &c.discrepa };
                lista.iter().any(|r| r == ruta)
            })
            .collect()
    }

    /// Evidencias que apoyan (`true`) u objetan (`false`) un criterio.
    pub fn evidencias_de(&self, ruta: &str, apoya: bool) -> Vec<&Evidencia> {
        self.evidencias
            .iter()
            .filter(|e| {
                let lista = if apoya { &e.apoya } else { &e.objeta };
                lista.iter().any(|r| r == ruta)
            })
            .collect()
    }

    /// Materias distintas (por título) de los casos que ilustran un criterio.
    pub fn materias_de(&self, ruta: &str) -> BTreeSet<String> {
        self.casos_de(ruta, true)
            .into_iter()
            .filter_map(|c| c.materia.clone())
            .collect()
    }
}

/// Los universos de `repo` que cumplen `filtro`, leídos como grafos de
/// criterio (nombre y grafo). Un universo que no se puede leer se omite.
pub fn grafos_de_repo(
    repo: &crate::criterio::RepoCriterio,
    filtro: impl Fn(&crate::criterio::Universo) -> bool,
) -> Vec<(String, GrafoCriterio)> {
    repo.universos
        .values()
        .filter(|u| filtro(u))
        .filter_map(|u| {
            let vista = crate::transaccion::simulacion::VistaSimulacion::capturar(
                &u.bundle(),
                &u.manifiesto(),
                &u.invariantes(),
            )
            .ok()?;
            Some((u.nombre.clone(), leer(vista.estructura())))
        })
        .collect()
}

/// Lee criterios, casos y evidencias de `e`.
pub fn leer(e: &Estructura) -> GrafoCriterio {
    let mut tipos: BTreeMap<String, String> = BTreeMap::new();
    let mut titulos: BTreeMap<String, String> = BTreeMap::new();
    let mut cuerpos: BTreeMap<String, String> = BTreeMap::new();
    for (id, n) in e.nodos() {
        let ruta = n.path.to_string();
        tipos.insert(ruta.clone(), n.tipo.como_str().to_string());
        titulos.insert(ruta.clone(), n.etiqueta.como_str().to_string());
        if let Some(a) = e.anexo(id) {
            cuerpos.insert(ruta, a.cuerpo.clone());
        }
    }
    let mut atributos: BTreeMap<(String, String), String> = BTreeMap::new();
    let mut aristas: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for a in e.atomos() {
        match a {
            Atomo::Ext {
                predicado,
                sujeto,
                constante,
            } => {
                atributos.insert((sujeto.to_string(), predicado), constante);
            }
            Atomo::Edge {
                origen,
                destino,
                sorte,
                ..
            } => {
                let lista = aristas
                    .entry((origen.to_string(), sorte.to_string()))
                    .or_default();
                let destino = destino.to_string();
                if !lista.contains(&destino) {
                    lista.push(destino);
                }
            }
            _ => {}
        }
    }
    let attr = |ruta: &str, p: &str| atributos.get(&(ruta.to_string(), p.to_string())).cloned();
    let destinos = |ruta: &str, clave: &str| {
        aristas
            .get(&(ruta.to_string(), clave.to_string()))
            .cloned()
            .unwrap_or_default()
    };
    let titulo = |ruta: &String| titulos.get(ruta).cloned().unwrap_or_else(|| ruta.clone());
    let uno = |ruta: &str, clave: &str| destinos(ruta, clave).first().map(titulo);
    let mut g = GrafoCriterio::default();
    for (ruta, tipo) in &tipos {
        let cuerpo = cuerpos.get(ruta).cloned().unwrap_or_default();
        match tipo.as_str() {
            "criterio" => g.criterios.push(Criterio {
                ruta: ruta.clone(),
                titulo: titulo(ruta),
                cuerpo,
                estado: attr(ruta, "Estado"),
                validacion: attr(ruta, "Validacion"),
                fecha: attr(ruta, "Fecha"),
                forma: attr(ruta, "Forma"),
                proyectos: destinos(ruta, "confirmado_en")
                    .iter()
                    .map(&titulo)
                    .collect(),
                contradice: destinos(ruta, "contradice"),
                reemplaza: destinos(ruta, "reemplaza"),
            }),
            "caso" => g.casos.push(Caso {
                ruta: ruta.clone(),
                titulo: titulo(ruta),
                cuerpo,
                fecha: attr(ruta, "Fecha"),
                a_ciegas: attr(ruta, "ACiegas").as_deref() == Some("si"),
                proyecto: uno(ruta, "en_proyecto"),
                materia: uno(ruta, "en_materia"),
                decision: uno(ruta, "decide"),
                rasgos: destinos(ruta, "presenta").iter().map(&titulo).collect(),
                ilustra: destinos(ruta, "ilustra"),
                discrepa: destinos(ruta, "discrepa"),
            }),
            "evidencia" => g.evidencias.push(Evidencia {
                ruta: ruta.clone(),
                titulo: titulo(ruta),
                fecha: attr(ruta, "Fecha"),
                validacion: attr(ruta, "Validacion"),
                proyecto: uno(ruta, "en_proyecto"),
                apoya: destinos(ruta, "apoya"),
                objeta: destinos(ruta, "objeta"),
            }),
            "rasgo" => {
                let abstractos: Vec<String> =
                    destinos(ruta, "instancia").iter().map(&titulo).collect();
                if !abstractos.is_empty() {
                    g.instancias.insert(titulo(ruta), abstractos);
                }
            }
            _ => {}
        }
    }
    g
}
