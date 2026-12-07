//! `universo revisar` (propuesta 16, M3): revisión por lotes de la cola de
//! propuestas (`.felix/cola/`), que llenan el analizador (M1) y la inducción
//! (M6). Decidir es de la persona y sólo por la CLI: aceptar guarda el
//! candidato o el caso **a su nombre** en el universo por defecto; rechazar
//! lo saca de la cola; lo que no responde queda en la cola.
//!
//! Respuestas por stdin, una línea por propuesta: `a` acepta, `e <texto>`
//! acepta con el texto corregido (la afirmación de una candidata o la
//! situación de un caso), `r` rechaza, línea vacía la deja para después y `q`
//! termina. Cada respuesta queda en `.felix/revision.jsonl` con el tipo, el
//! origen, la respuesta, el resultado y los milisegundos que tomó decidir, sin
//! texto de la sesión: con eso `universo metricas` mide la precisión del
//! analizador y los principios por minuto de revisión (M8).
//!
//! Los axiomas nunca entran en un lote (M5): se deciden uno a uno, con
//! `--axiomas`, que muestra uno por vez con su prueba por materia.
use super::{Formato, criterio::resolver_repo, escribir_salida, historial::visible};
use serde_json::{Value, json};
use std::{
    io::{BufRead, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use universo_okf::{
    criterio::RepoCriterio,
    expediente::{PARECIDO, parecido},
    lectura_criterio::grafos_de_repo,
    local,
    registro_caso::{PeticionCaso, registrar_caso},
    registro_criterio::{Accion, Peticion, Rutas, Veredicto, registrar},
    transaccion::historial::{Procedencia, fecha_hoy},
};

pub(super) const USO: &str = "Uso: universo revisar [--proyecto <p>] [--max <n>] [--listar | --axiomas] [--autor <a>] [--criterio <dir>] [--format text|json]\nRevisa por lotes la cola de propuestas (.felix/cola). Por cada una, una línea por stdin: a (aceptar), e <texto> (aceptar con el texto corregido), r (rechazar), vacía (dejar para después) o q (terminar). Aceptar guarda la candidata o el caso a nombre de la persona (--autor, por defecto «persona») en el universo por defecto; --proyecto es el proyecto de las propuestas que no traen uno. Con --listar sólo muestra la cola. Los axiomas no entran en el lote: --axiomas muestra uno por vez, con su prueba por materia.\n";

/// Propuestas por lote, por omisión.
const LOTE: usize = 20;

pub(super) struct Solicitud {
    proyecto: Option<String>,
    max: usize,
    listar: bool,
    axiomas: bool,
    autor: String,
    criterio: Option<PathBuf>,
    formato: Formato,
}

pub(super) fn parsear(args: &[String]) -> Result<Solicitud, String> {
    let fail = || USO.to_string();
    let mut s = Solicitud {
        proyecto: None,
        max: LOTE,
        listar: false,
        axiomas: false,
        autor: "persona".into(),
        criterio: None,
        formato: Formato::Texto,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--listar" || arg == "--axiomas" {
            if s.listar || s.axiomas {
                return Err(fail());
            }
            s.listar = arg == "--listar";
            s.axiomas = arg == "--axiomas";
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
            "--proyecto" => s.proyecto = Some(valor),
            "--autor" => s.autor = valor,
            "--criterio" => s.criterio = Some(PathBuf::from(valor)),
            "--max" => {
                s.max = valor.parse().map_err(|_| fail())?;
                if s.max == 0 || s.max > 200 {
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

/// Una respuesta de la persona.
#[derive(Debug, PartialEq, Eq)]
enum Respuesta {
    Aceptar(Option<String>),
    Rechazar,
    Omitir,
    Terminar,
}

fn respuesta(linea: &str) -> Option<Respuesta> {
    let l = linea.trim();
    Some(match l {
        "" | "s" => Respuesta::Omitir,
        "a" | "aceptar" => Respuesta::Aceptar(None),
        "r" | "rechazar" => Respuesta::Rechazar,
        "q" | "terminar" => Respuesta::Terminar,
        _ => {
            let texto = l.strip_prefix("e ")?.trim();
            if texto.is_empty() {
                return None;
            }
            Respuesta::Aceptar(Some(texto.to_string()))
        }
    })
}

fn campo(p: &Value, k: &str) -> String {
    p[k].as_str().unwrap_or_default().to_string()
}

/// La propuesta como texto para decidir, con los criterios parecidos que ya
/// existen (posibles duplicados).
fn mostrar(n: usize, total: usize, p: &Value, parecidos: &[String]) -> String {
    let tipo = p["tipo"].as_str().unwrap_or_default();
    let mut t = format!(
        "[{n}/{total}] {tipo} (origen: {}{})\n",
        p["origen"].as_str().unwrap_or("?"),
        p["sesion"]
            .as_str()
            .map(|s| format!(", sesión {s}"))
            .unwrap_or_default()
    );
    match tipo {
        "candidata" | "axioma" => {
            t.push_str(&format!("  afirmación: {}\n", campo(p, "texto")));
            if let Some(n) = p["refina"].as_str() {
                t.push_str(&format!("  refina: {n}\n"));
            }
            for prueba in p["prueba"].as_array().into_iter().flatten() {
                t.push_str(&format!(
                    "  materia dejada fuera: {} — recuperado {}, acierto {}\n",
                    prueba["held_out"].as_str().unwrap_or_default(),
                    if prueba["recovered"] == true {
                        "sí"
                    } else {
                        "no"
                    },
                    prueba["accuracy"]
                ));
            }
            t.push_str(&format!("  validación: {}\n", campo(p, "validacion")));
            if let Some(s) = p["soporte"].as_u64() {
                t.push_str(&format!(
                    "  soporte: {s} caso(s), confianza {}\n",
                    p["confianza"]
                ));
            }
        }
        "caso" | "dificil" => {
            t.push_str(&format!("  situación: {}\n", campo(p, "situacion")));
            t.push_str(&format!("  decisión: {}\n", campo(p, "decision")));
            t.push_str(&format!("  materia: {}\n", campo(p, "materia")));
            let rasgos: Vec<&str> = p["rasgos"]
                .as_array()
                .map(|r| r.iter().filter_map(|x| x.as_str()).collect())
                .unwrap_or_default();
            if !rasgos.is_empty() {
                t.push_str(&format!("  rasgos: {}\n", rasgos.join("; ")));
            }
            for k in ["porque", "resultado"] {
                if p[k].is_string() {
                    t.push_str(&format!("  {k}: {}\n", campo(p, k)));
                }
            }
        }
        _ => {
            t.push_str(&format!(
                "  decisión sin criterio: {}\n",
                campo(p, "decision")
            ));
            t.push_str(&format!("  materia: {}\n", campo(p, "materia")));
        }
    }
    for x in parecidos {
        t.push_str(&format!("  ya existe parecido: {x}\n"));
    }
    t.push_str("  [a] aceptar  [e <texto>] corregir y aceptar  [r] rechazar  [Enter] después  [q] terminar\n> ");
    t
}

/// Criterios vivos cuyo título se parece a la afirmación.
fn parecidos(repo: &RepoCriterio, texto: &str) -> Vec<String> {
    let mut v = Vec::new();
    for (universo, g) in grafos_de_repo(repo, |_| true) {
        for c in g.criterios {
            if matches!(c.estado.as_deref(), Some("retirado" | "promovido")) {
                continue;
            }
            if parecido(texto, &c.titulo) >= PARECIDO {
                v.push(format!("{} ({}, {universo})", c.titulo, c.ruta));
            }
        }
    }
    v.truncate(3);
    v
}

/// Guarda la propuesta aceptada; devuelve la nota creada (vacía si sólo se
/// confirma) o el código de error.
fn aceptar(
    repo: &RepoCriterio,
    p: &Value,
    texto: Option<String>,
    proyecto: Option<&str>,
    autor: &str,
) -> Result<String, String> {
    let tipo = p["tipo"].as_str().unwrap_or_default();
    if !matches!(tipo, "candidata" | "caso" | "axioma") {
        // Difíciles y decisiones sin criterio: se confirman, no se guardan.
        return Ok(String::new());
    }
    let proyecto = p["proyecto"]
        .as_str()
        .or(proyecto)
        .ok_or("review_project_missing")?
        .to_string();
    let u = repo.universo(None).map_err(|e| e.codigo().to_string())?;
    let (bundle, manifiesto, invariantes) = (u.bundle(), u.manifiesto(), u.invariantes());
    let rutas = Rutas {
        raiz: &bundle,
        manifiesto: &manifiesto,
        invariantes: &invariantes,
    };
    let procedencia = Procedencia {
        autor: Some(autor.to_string()),
        motivo: Some(format!(
            "revisar: propuesta de {}",
            p["origen"].as_str().unwrap_or("la cola")
        )),
    };
    let rechazo = |reglas: Vec<Value>| {
        format!(
            "reject: {}",
            reglas
                .iter()
                .filter_map(|r| r["rule_id"].as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    if tipo != "caso" {
        let peticion = Peticion {
            accion: Accion::Capturar,
            objetivo: texto.unwrap_or_else(|| campo(p, "texto")),
            proyecto,
            detalle: Some(if tipo == "axioma" {
                "revisión de un axioma propuesto".into()
            } else {
                "revisión de propuestas".into()
            }),
            validacion: p["validacion"].as_str().unwrap_or("implicita").to_string(),
            fecha: None,
            forzar: false,
        };
        return match registrar(&rutas, &peticion, &procedencia, false) {
            Ok((plan, Veredicto::Admitido { .. })) => Ok(plan.nota),
            Ok((_, Veredicto::Rechazado { reglas, .. })) => Err(rechazo(reglas)),
            Err(f) => Err(f.codigo.to_string()),
        };
    }
    let lista = |k: &str| -> Vec<String> {
        p[k].as_array()
            .map(|r| {
                r.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let opcional = |k: &str| p[k].as_str().map(str::to_string);
    let peticion = PeticionCaso {
        situacion: texto.unwrap_or_else(|| campo(p, "situacion")),
        decision: campo(p, "decision"),
        proyecto,
        materia: campo(p, "materia"),
        rasgos: lista("rasgos"),
        a_ciegas: p["a_ciegas"].as_bool().unwrap_or(false),
        resultado: opcional("resultado"),
        porque: opcional("porque"),
        ilustra: lista("ilustra"),
        discrepa: lista("discrepa"),
        fecha: None,
    };
    match registrar_caso(&rutas, &peticion, None, &procedencia, false) {
        Ok((plan, Veredicto::Admitido { .. })) => Ok(plan.plan.nota),
        Ok((_, Veredicto::Rechazado { reglas, .. })) => Err(rechazo(reglas)),
        Err(f) => Err(f.codigo.to_string()),
    }
}

#[derive(Default)]
struct Cuenta {
    aceptadas: usize,
    rechazadas: usize,
    pendientes: usize,
    fallidas: usize,
    ms: u64,
    notas: Vec<String>,
}

fn nombre(ruta: &Path) -> String {
    ruta.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn revisar(
    s: &Solicitud,
    repo: &RepoCriterio,
    entrada: &mut impl BufRead,
    salida: &mut impl Write,
) -> Cuenta {
    let cola: Vec<(PathBuf, Value)> = local::cola(&repo.raiz)
        .into_iter()
        .filter(|(_, p)| (p["tipo"] == "axioma") == s.axiomas)
        .collect();
    // Los axiomas se deciden de a uno.
    let total = cola.len().min(if s.axiomas { 1 } else { s.max });
    let mut c = Cuenta {
        pendientes: cola.len(),
        ..Default::default()
    };
    let texto = s.formato == Formato::Texto;
    for (n, (ruta, p)) in cola.iter().take(total).enumerate() {
        let parecidos = match p["tipo"].as_str() {
            Some("candidata" | "axioma") => parecidos(repo, &campo(p, "texto")),
            _ => Vec::new(),
        };
        if texto {
            let _ = salida.write_all(visible(&mostrar(n + 1, total, p, &parecidos)).as_bytes());
            let _ = salida.flush();
        }
        let inicio = Instant::now();
        let mut linea = String::new();
        let leida = entrada.read_line(&mut linea).unwrap_or(0);
        let ms = inicio.elapsed().as_millis() as u64;
        let r = if leida == 0 {
            Respuesta::Terminar
        } else {
            respuesta(&linea).unwrap_or(Respuesta::Omitir)
        };
        let (nombre_resp, resultado) = match r {
            Respuesta::Terminar => break,
            Respuesta::Omitir => ("omitir", None),
            Respuesta::Rechazar => {
                let _ = std::fs::remove_file(ruta);
                c.rechazadas += 1;
                c.pendientes -= 1;
                ("rechazar", None)
            }
            Respuesta::Aceptar(t) => {
                let editada = t.is_some();
                match aceptar(repo, p, t, s.proyecto.as_deref(), &s.autor) {
                    Ok(nota) => {
                        let _ = std::fs::remove_file(ruta);
                        c.aceptadas += 1;
                        c.pendientes -= 1;
                        if !nota.is_empty() {
                            c.notas.push(nota.clone());
                        }
                        (if editada { "editar" } else { "aceptar" }, Some(Ok(nota)))
                    }
                    Err(e) => {
                        c.fallidas += 1;
                        ("aceptar", Some(Err(e)))
                    }
                }
            }
        };
        c.ms += ms;
        let mut registro = json!({"fecha": fecha_hoy(), "item": nombre(ruta),
            "tipo": p["tipo"], "origen": p["origen"], "sesion": p["sesion"],
            "respuesta": nombre_resp, "ms": ms});
        match &resultado {
            Some(Ok(nota)) if !nota.is_empty() => registro["nota"] = json!(nota),
            Some(Err(e)) => registro["error"] = json!(e),
            _ => {}
        }
        let _ = local::anexar(&repo.raiz, local::REVISION, &registro);
        if texto {
            let linea = match resultado {
                Some(Ok(nota)) if !nota.is_empty() => format!("  guardada: {nota}\n"),
                Some(Ok(_)) => "  confirmada\n".into(),
                Some(Err(e)) => format!("  no se guardó ({e}); queda en la cola\n"),
                None if nombre_resp == "rechazar" => "  rechazada\n".into(),
                None => "  queda para después\n".into(),
            };
            let _ = salida.write_all(linea.as_bytes());
        }
    }
    c
}

fn listar(repo: &RepoCriterio, formato: Formato) -> String {
    let cola = local::cola(&repo.raiz);
    match formato {
        Formato::Json => format!(
            "{}\n",
            json!({"schema_version":1,"command":"revisar","queue": cola.iter()
                .map(|(r, p)| { let mut p = p.clone(); p["item"] = json!(nombre(r)); p })
                .collect::<Vec<_>>()})
        ),
        Formato::Texto => {
            let mut t = format!("cola: {} propuesta(s)\n", cola.len());
            for (i, (_, p)) in cola.iter().enumerate() {
                let resumen = ["texto", "situacion", "decision"]
                    .iter()
                    .find_map(|k| p[*k].as_str())
                    .unwrap_or_default();
                t.push_str(&format!(
                    "{}. {} — {resumen}\n",
                    i + 1,
                    p["tipo"].as_str().unwrap_or_default()
                ));
            }
            visible(&t)
        }
    }
}

pub(super) fn ejecutar(s: Solicitud, salida: &mut impl Write, error: &mut impl Write) -> i32 {
    let repo = match resolver_repo(s.criterio.clone(), false) {
        Ok(r) => r,
        Err(e) => {
            let _ = error.write_all(format!("felix revisar: {}\n", e.codigo()).as_bytes());
            return 1;
        }
    };
    let texto = if s.listar {
        listar(&repo, s.formato)
    } else {
        let stdin = std::io::stdin();
        let c = revisar(&s, &repo, &mut stdin.lock(), salida);
        match s.formato {
            Formato::Json => format!(
                "{}\n",
                json!({"schema_version":1,"command":"revisar","accepted":c.aceptadas,
                       "rejected":c.rechazadas,"failed":c.fallidas,"pending":c.pendientes,
                       "ms":c.ms,"notes":c.notas})
            ),
            Formato::Texto => format!(
                "revisar: {} aceptada(s), {} rechazada(s), {} sin guardar, {} en la cola\n",
                c.aceptadas, c.rechazadas, c.fallidas, c.pendientes
            ),
        }
    };
    if escribir_salida(salida, error, texto.as_bytes(), "stdout") {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpreta_respuestas() {
        assert_eq!(respuesta("a\n"), Some(Respuesta::Aceptar(None)));
        assert_eq!(respuesta(""), Some(Respuesta::Omitir));
        assert_eq!(respuesta("r"), Some(Respuesta::Rechazar));
        assert_eq!(respuesta("q"), Some(Respuesta::Terminar));
        assert_eq!(
            respuesta("e Otro texto"),
            Some(Respuesta::Aceptar(Some("Otro texto".into())))
        );
        assert_eq!(respuesta("e "), None);
        assert_eq!(respuesta("x"), None);
    }
}
