//! Vía rápida de la escucha (propuesta 16, M1): qué criterio aplica a un
//! mensaje de la persona, sin llamar a un modelo.
//!
//! Coincidencia por raíces ([`crate::raices`]): la fracción de las raíces de un
//! texto del criterio que aparecen en el mensaje. Los textos son su título, la
//! situación y los rasgos de cada caso que lo ilustra, y las líneas de su
//! **vocabulario**: situaciones típicas en que aplica, de la sección
//! `## Cuándo aplica` de la nota o del índice local que arma
//! `universo escuchar --indexar` ([`crate::local::VOCABULARIO`]).
//!
//! Un criterio aplica si su título o uno de sus casos supera el umbral, o por
//! vocabulario: todos sus textos forman una bolsa de raíces, cada raíz pesa
//! según lo rara que es entre los criterios, y aplica si la bolsa cubre al
//! menos `vocabulario_umbral` del peso del mensaje, con `vocabulario_minimo` raíces en
//! común y `vocabulario_margen` veces el peso que cubre el siguiente criterio.
//! Si ningún caso calza, se
//! informa **con reservas**: aplica por lo que dice, pero no hay una situación
//! guardada que lo respalde. Se devuelven a lo más `max` criterios (DP4).
//!
//! Lo que se inyecta es contexto para la sesión, no una orden: decide la
//! persona (P3).
use crate::{lectura_criterio::GrafoCriterio, raices::raices};
use std::collections::{BTreeMap, BTreeSet};

/// Vocabulario de cada criterio, por título: líneas con situaciones típicas en
/// que aplica.
pub type Vocabulario = BTreeMap<String, Vec<String>>;

/// Umbral y tope de la vía rápida (DP4).
#[derive(Clone, Copy, Debug)]
pub struct Opciones {
    /// Fracción mínima de raíces del título o del caso presentes en el mensaje.
    pub umbral: f64,
    /// Criterios que se informan como máximo.
    pub max: usize,
    /// Raíces en común mínimas (salvo que el título tenga menos).
    pub minimo: usize,
    /// Por vocabulario: raíces del mensaje mínimas en la bolsa del criterio.
    pub vocabulario_minimo: usize,
    /// Por vocabulario: fracción mínima del peso del mensaje que cubre la
    /// bolsa del criterio.
    pub vocabulario_umbral: f64,
    /// Por vocabulario: cuántas veces el peso cubierto debe superar al del
    /// criterio que le sigue; un mensaje que reparte su peso entre varios no
    /// apunta a ninguno.
    pub vocabulario_margen: f64,
}

impl Default for Opciones {
    fn default() -> Self {
        Self {
            umbral: 0.6,
            max: 5,
            minimo: 2,
            vocabulario_minimo: 4,
            vocabulario_umbral: 0.6,
            vocabulario_margen: 1.5,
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

/// Las líneas de vocabulario de un criterio: su sección `## Cuándo aplica`
/// (una situación por línea) y las del índice local.
pub fn lineas_de(c: &crate::lectura_criterio::Criterio, vocabulario: &Vocabulario) -> Vec<String> {
    let mut lineas: Vec<String> = seccion_lineas(&c.cuerpo, "Cuándo aplica");
    lineas.extend(vocabulario.get(&c.titulo).cloned().unwrap_or_default());
    lineas
}

/// Las líneas no vacías de la sección `## <titulo>`, sin viñetas.
fn seccion_lineas(cuerpo: &str, titulo: &str) -> Vec<String> {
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
        let l = linea.trim().trim_start_matches(['-', '*', '•']).trim();
        if dentro && !l.is_empty() {
            lineas.push(l.to_string());
        }
    }
    lineas
}

/// Criterios de `universos` (nombre y grafo) que aplican a `mensaje`, del más
/// al menos parecido. Los retirados no aplican.
pub fn coincidencias(
    mensaje: &str,
    universos: &[(String, GrafoCriterio)],
    vocabulario: &Vocabulario,
    op: Opciones,
) -> Vec<Aplicable> {
    let m = raices(mensaje);
    if m.is_empty() {
        return Vec::new();
    }
    // Primera pasada: cada criterio con su coincidencia por título y por caso,
    // y su bolsa de raíces (título, casos y vocabulario).
    let mut todos = Vec::new();
    for (universo, g) in universos {
        for c in &g.criterios {
            if matches!(c.estado.as_deref(), Some("retirado" | "promovido")) {
                continue;
            }
            let titulo = fraccion(&m, &raices(&c.titulo), op.minimo);
            let casos = g.casos_de(&c.ruta, true);
            let mut bolsa = raices(&c.titulo);
            let mut mejor_caso = 0.0_f64;
            for k in &casos {
                let r = raices(&format!("{} {}", k.titulo, k.rasgos.join(" ")));
                mejor_caso = mejor_caso.max(fraccion(&m, &r, op.minimo));
                bolsa.extend(r);
            }
            for l in lineas_de(c, vocabulario) {
                bolsa.extend(raices(&l));
            }
            todos.push((universo, g, c, casos, titulo, mejor_caso, bolsa));
        }
    }
    // Rareza de cada raíz entre los criterios: una palabra que comparten
    // muchos criterios dice poco de cuál aplica.
    let mut df: BTreeMap<&str, usize> = BTreeMap::new();
    for t in &todos {
        for r in &t.6 {
            *df.entry(r.as_str()).or_default() += 1;
        }
    }
    let n = todos.len() as f64;
    let idf = |r: &str| {
        df.get(r)
            .map_or(0.0, |d| ((n + 1.0) / (*d as f64 + 0.5)).ln())
    };
    let total: f64 = m.iter().map(|r| idf(r)).sum();
    // Por vocabulario: el peso del mensaje que cubre la bolsa de cada criterio.
    let masas: Vec<(usize, f64)> = todos
        .iter()
        .map(|t| {
            let comunes: Vec<&String> = t.6.intersection(&m).collect();
            (comunes.len(), comunes.iter().map(|r| idf(r)).sum())
        })
        .collect();
    let segunda = |i: usize| {
        masas
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, x)| x.1)
            .fold(0.0_f64, f64::max)
    };

    let mut salida: Vec<Aplicable> = Vec::new();
    for (i, (universo, g, c, casos, titulo, mejor_caso, _)) in todos.iter().enumerate() {
        let caso_ok = *mejor_caso >= op.umbral;
        let (comunes, masa) = masas[i];
        let por_vocabulario = if total > 0.0
            && comunes >= op.vocabulario_minimo
            && masa >= op.vocabulario_margen * segunda(i)
            && masa >= op.vocabulario_umbral * total
        {
            masa / total
        } else {
            0.0
        };
        if *titulo < op.umbral && !caso_ok && por_vocabulario < op.vocabulario_umbral {
            continue;
        }
        let mut porque: Vec<String> = Vec::new();
        for k in casos {
            if let Some(p) = seccion(&k.cuerpo, "Porqué") {
                if !porque.contains(&p) {
                    porque.push(p);
                }
            }
        }
        porque.truncate(2);
        let materias: BTreeSet<String> = g.materias_de(&c.ruta);
        salida.push(Aplicable {
            universo: (*universo).clone(),
            ruta: c.ruta.clone(),
            titulo: c.titulo.clone(),
            puntaje: titulo.max(*mejor_caso).max(por_vocabulario),
            reservas: !caso_ok,
            porque,
            proyectos: c.proyectos.clone(),
            materias: materias.into_iter().collect(),
        });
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
            &Vocabulario::new(),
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
    fn el_vocabulario_encuentra_una_parafrasis_sin_palabras_del_titulo() {
        let u = vec![("vigente".to_string(), grafo())];
        let mensaje = "Escribe las instrucciones para los textos de cada pieza gráfica";
        assert!(coincidencias(mensaje, &u, &Vocabulario::new(), Opciones::default()).is_empty());
        let mut v = Vocabulario::new();
        v.insert(
            "Usar una sola familia tipográfica por pieza".into(),
            vec!["Escribe instrucciones claras para los textos de una pieza gráfica".into()],
        );
        let a = coincidencias(mensaje, &u, &v, Opciones::default());
        assert_eq!(a.len(), 1, "{a:?}");
        assert_eq!(a[0].ruta, "criterios/tipografia");
        assert!(a[0].reservas, "el vocabulario no es un caso: {a:?}");
        // La sección `## Cuándo aplica` de la nota cuenta igual.
        let mut g = grafo();
        g.criterios[2].cuerpo = "x\n\n## Cuándo aplica\n\n- Escribe instrucciones claras para los textos de una pieza gráfica\n".into();
        let u = vec![("vigente".to_string(), g)];
        assert_eq!(
            coincidencias(mensaje, &u, &Vocabulario::new(), Opciones::default()).len(),
            1
        );
    }

    #[test]
    fn sin_caso_parecido_va_con_reservas_y_lo_ajeno_no_aplica() {
        let u = vec![("vigente".to_string(), grafo())];
        let a = coincidencias(
            "Haz la verificación de que el componente existe antes de crear la pantalla",
            &u,
            &Vocabulario::new(),
            Opciones::default(),
        );
        assert_eq!(a.len(), 1, "{a:?}");
        assert!(a[0].reservas);
        assert!(
            coincidencias(
                "¿Qué hora es en Tokio?",
                &u,
                &Vocabulario::new(),
                Opciones::default()
            )
            .is_empty()
        );
        assert!(contexto(&[]).is_none());
    }
}
