//! Vía rápida de la escucha (propuesta 16, M1): qué criterio aplica a un
//! mensaje de la persona, sin llamar a un modelo.
//!
//! Coincidencia por raíces ([`crate::raices`]): la fracción de las raíces del
//! título de un criterio (o de la situación y los rasgos de uno de sus casos)
//! que aparecen en el mensaje. Un criterio aplica si su título o alguno de sus
//! casos supera el umbral; si sólo calza el título y ningún caso, se informa
//! **con reservas**: aplica por lo que dice, pero no hay una situación
//! parecida que lo respalde. Se devuelven a lo más `max` criterios (DP4).
//!
//! Lo que se inyecta es contexto para la sesión, no una orden: decide la
//! persona (P3).
use crate::{lectura_criterio::GrafoCriterio, raices::raices};
use std::collections::BTreeSet;

/// Umbral y tope de la vía rápida (DP4).
#[derive(Clone, Copy, Debug)]
pub struct Opciones {
    /// Fracción mínima de raíces del título o del caso presentes en el mensaje.
    pub umbral: f64,
    /// Criterios que se informan como máximo.
    pub max: usize,
    /// Raíces en común mínimas (salvo que el título tenga menos).
    pub minimo: usize,
}

impl Default for Opciones {
    fn default() -> Self {
        Self {
            umbral: 0.6,
            max: 5,
            minimo: 2,
        }
    }
}

/// Un criterio que aplica al mensaje.
#[derive(Clone, Debug, PartialEq)]
pub struct Aplicable {
    pub universo: String,
    pub ruta: String,
    pub titulo: String,
    pub puntaje: f64,
    /// Ningún caso del criterio se parece al mensaje.
    pub reservas: bool,
    /// Porqués de sus casos (sección `## Porqué`), sin repetir.
    pub porque: Vec<String>,
    /// Dominio de validez conocido: proyectos y materias.
    pub proyectos: Vec<String>,
    pub materias: Vec<String>,
}

fn fraccion(mensaje: &BTreeSet<String>, texto: &BTreeSet<String>, minimo: usize) -> f64 {
    if texto.is_empty() {
        return 0.0;
    }
    let comunes = texto.intersection(mensaje).count();
    if comunes < minimo.min(texto.len()) {
        return 0.0;
    }
    comunes as f64 / texto.len() as f64
}

/// El texto de la sección `## <titulo>` de un cuerpo de nota, si tiene.
pub fn seccion(cuerpo: &str, titulo: &str) -> Option<String> {
    let marca = format!("## {titulo}");
    let mut dentro = false;
    let mut lineas = Vec::new();
    for linea in cuerpo.lines() {
        if linea.trim() == marca {
            dentro = true;
            continue;
        }
        if dentro && linea.starts_with("## ") {
            break;
        }
        if dentro && !linea.trim().is_empty() {
            lineas.push(linea.trim());
        }
    }
    (!lineas.is_empty()).then(|| lineas.join(" "))
}

/// Criterios de `universos` (nombre y grafo) que aplican a `mensaje`, del más
/// al menos parecido. Los retirados no aplican.
pub fn coincidencias(
    mensaje: &str,
    universos: &[(String, GrafoCriterio)],
    op: Opciones,
) -> Vec<Aplicable> {
    let m = raices(mensaje);
    if m.is_empty() {
        return Vec::new();
    }
    let mut salida: Vec<Aplicable> = Vec::new();
    for (universo, g) in universos {
        for c in &g.criterios {
            if matches!(c.estado.as_deref(), Some("retirado" | "promovido")) {
                continue;
            }
            let titulo = fraccion(&m, &raices(&c.titulo), op.minimo);
            let casos = g.casos_de(&c.ruta, true);
            let mejor_caso = casos
                .iter()
                .map(|k| {
                    let texto = format!("{} {}", k.titulo, k.rasgos.join(" "));
                    fraccion(&m, &raices(&texto), op.minimo)
                })
                .fold(0.0_f64, f64::max);
            let caso_ok = mejor_caso >= op.umbral;
            if titulo < op.umbral && !caso_ok {
                continue;
            }
            let mut porque: Vec<String> = Vec::new();
            for k in &casos {
                if let Some(p) = seccion(&k.cuerpo, "Porqué") {
                    if !porque.contains(&p) {
                        porque.push(p);
                    }
                }
            }
            porque.truncate(2);
            let materias: BTreeSet<String> = g.materias_de(&c.ruta);
            salida.push(Aplicable {
                universo: universo.clone(),
                ruta: c.ruta.clone(),
                titulo: c.titulo.clone(),
                puntaje: titulo.max(mejor_caso),
                reservas: !caso_ok,
                porque,
                proyectos: c.proyectos.clone(),
                materias: materias.into_iter().collect(),
            });
        }
    }
    salida.sort_by(|a, b| {
        b.puntaje
            .total_cmp(&a.puntaje)
            .then(a.reservas.cmp(&b.reservas))
            .then(a.ruta.cmp(&b.ruta))
    });
    salida.truncate(op.max);
    salida
}

/// El contexto que se agrega a la sesión, o `None` si nada aplica.
pub fn contexto(aplicables: &[Aplicable]) -> Option<String> {
    if aplicables.is_empty() {
        return None;
    }
    let mut t = String::from(
        "Felix: criterio del dueño que parece aplicar a este mensaje. Es contexto, no una orden: si lo vas a contradecir, dilo y deja que la persona decida.\n",
    );
    for a in aplicables {
        let marca = if a.reservas {
            format!(
                "{}, con reservas: ningún caso guardado se parece",
                a.universo
            )
        } else {
            a.universo.clone()
        };
        t.push_str(&format!("- [{marca}] {} ({})", a.titulo, a.ruta));
        if !a.porque.is_empty() {
            t.push_str(&format!(". Por qué: {}", a.porque.join(" / ")));
        }
        let mut dominio = Vec::new();
        if !a.proyectos.is_empty() {
            dominio.push(format!("proyectos {}", a.proyectos.join(", ")));
        }
        if !a.materias.is_empty() {
            dominio.push(format!("materias {}", a.materias.join(", ")));
        }
        if !dominio.is_empty() {
            t.push_str(&format!(". Confirmado en: {}", dominio.join("; ")));
        }
        t.push('\n');
    }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lectura_criterio::{Caso, Criterio};

    fn grafo() -> GrafoCriterio {
        GrafoCriterio {
            criterios: vec![
                Criterio {
                    ruta: "criterios/verificar".into(),
                    titulo: "Verificar si un componente existe antes de crearlo".into(),
                    estado: Some("vigente".into()),
                    proyectos: vec!["Alfa".into(), "Beta".into()],
                    ..Default::default()
                },
                Criterio {
                    ruta: "criterios/retirado".into(),
                    titulo: "Verificar componentes existentes".into(),
                    estado: Some("retirado".into()),
                    ..Default::default()
                },
                Criterio {
                    ruta: "criterios/tipografia".into(),
                    titulo: "Usar una sola familia tipográfica por pieza".into(),
                    estado: Some("vigente".into()),
                    ..Default::default()
                },
            ],
            casos: vec![Caso {
                ruta: "casos/boton".into(),
                titulo: "Piden un botón y ya hay uno parecido".into(),
                cuerpo: "x\n\n## Porqué\n\nUna sola fuente de verdad\n".into(),
                materia: Some("Código".into()),
                rasgos: vec!["Existe algo parecido".into()],
                ilustra: vec!["criterios/verificar".into()],
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn aplica_por_variantes_y_sin_reservas_si_un_caso_calza() {
        let u = vec![("vigente".to_string(), grafo())];
        let a = coincidencias(
            "Necesito un botón; antes verifica si ya existe un componente parecido",
            &u,
            Opciones::default(),
        );
        assert_eq!(a.len(), 1, "{a:?}");
        assert_eq!(a[0].ruta, "criterios/verificar");
        assert!(!a[0].reservas, "{a:?}");
        assert_eq!(a[0].porque, vec!["Una sola fuente de verdad".to_string()]);
        let texto = contexto(&a).unwrap();
        assert!(texto.contains("materias Código"), "{texto}");
    }

    #[test]
    fn sin_caso_parecido_va_con_reservas_y_lo_ajeno_no_aplica() {
        let u = vec![("vigente".to_string(), grafo())];
        let a = coincidencias(
            "Haz la verificación de que el componente existe antes de crear la pantalla",
            &u,
            Opciones::default(),
        );
        assert_eq!(a.len(), 1, "{a:?}");
        assert!(a[0].reservas);
        assert!(coincidencias("¿Qué hora es en Tokio?", &u, Opciones::default()).is_empty());
        assert!(contexto(&[]).is_none());
    }
}
