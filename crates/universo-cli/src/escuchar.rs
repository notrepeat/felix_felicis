//! `universo escuchar` (propuesta 16, M1, vía rápida): hook `UserPromptSubmit`
//! de Claude Code. Lee el JSON del hook por stdin, busca sin modelo el
//! criterio que aplica al mensaje en los universos que no admiten escritura
//! de agentes (`vigente` y los escalones superiores) y lo devuelve como
//! `additionalContext`.
//!
//! **Nunca bloquea el mensaje**: ante cualquier error termina con 0 y sin
//! salida. Registra en `.felix/escucha.jsonl` la sesión, cuántos criterios
//! aplicaron, cuáles (rutas) y el tiempo, sin texto del mensaje; un mensaje
//! sin coincidencias es un **silencio** para `universo metricas` (M8).
//!
//! `--texto <t>` prueba la coincidencia a mano, sin registrar. `--config`
//! imprime el bloque de hooks para la configuración de Claude Code; Felix no lo
//! aplica (fase 10, D4): lo aplica la persona.
use super::{Formato, criterio::sin_prefijo_verbatim, escribir_salida};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use universo_okf::{
    criterio::{RepoCriterio, buscar_hacia_arriba, repo_usuario},
    escucha::{Opciones, coincidencias, contexto},
    lectura_criterio::{GrafoCriterio, grafos_de_repo},
    local,
    transaccion::historial::fecha_hoy,
};

pub(super) const USO: &str = "Uso:\n  universo escuchar [--criterio <dir>] [--umbral <0..1>] [--max <n>]   (hook UserPromptSubmit: JSON por stdin)\n  universo escuchar --texto <mensaje> [--criterio <dir>] [--universo <nombre>] [--umbral <0..1>] [--max <n>] [--format text|json]\n  universo escuchar --config [--criterio <dir>]\nVía rápida de la escucha: agrega a la sesión el criterio que aplica a cada mensaje, sin llamar a un modelo. Nunca bloquea el mensaje. --config imprime los hooks para la configuración de Claude Code (la persona los aplica). --universo consulta sólo ese universo (por defecto, los que no admiten escritura de agentes).\n";

/// Lo más que se lee del JSON del hook.
const MAX_ENTRADA: u64 = 1024 * 1024;

#[derive(PartialEq, Eq)]
enum Modo {
    Hook,
    Texto(String),
    Config,
}

pub(super) struct Solicitud {
    modo: Modo,
    criterio: Option<PathBuf>,
    universo: Option<String>,
    opciones: Opciones,
    formato: Formato,
}

pub(super) fn parsear(args: &[String]) -> Result<Solicitud, String> {
    let fail = || USO.to_string();
    let mut s = Solicitud {
        modo: Modo::Hook,
        criterio: None,
        universo: None,
        opciones: Opciones::default(),
        formato: Formato::Texto,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--config" {
            if s.modo != Modo::Hook {
                return Err(fail());
            }
            s.modo = Modo::Config;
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
            "--criterio" => s.criterio = Some(PathBuf::from(valor)),
            "--universo" => s.universo = Some(valor),
            "--texto" if s.modo == Modo::Hook => s.modo = Modo::Texto(valor),
            "--umbral" => {
                let u: f64 = valor.parse().map_err(|_| fail())?;
                if !(0.0..=1.0).contains(&u) {
                    return Err(fail());
                }
                s.opciones.umbral = u;
            }
            "--max" => {
                let n: usize = valor.parse().map_err(|_| fail())?;
                if n == 0 || n > 50 {
                    return Err(fail());
                }
                s.opciones.max = n;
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

/// El repositorio: `--criterio`, `FELIX_CRITERIO`, el `felix.toml` más
/// cercano a `cwd` (o al directorio actual) o el que registró `conectar`.
pub(super) fn repo(criterio: Option<&Path>, cwd: Option<&Path>) -> Option<RepoCriterio> {
    let raiz = criterio
        .map(Path::to_path_buf)
        .or_else(|| {
            std::env::var_os("FELIX_CRITERIO")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
        .or_else(|| cwd.and_then(buscar_hacia_arriba))
        .or_else(|| {
            std::env::current_dir()
                .ok()
                .and_then(|d| buscar_hacia_arriba(&d))
        })
        .or_else(repo_usuario)?;
    RepoCriterio::cargar(&raiz).ok()
}

/// Los universos que se consultan: `universo` si se pidió; si no, los que no
/// admiten escritura de agentes.
fn grafos(repo: &RepoCriterio, universo: Option<&str>) -> Vec<(String, GrafoCriterio)> {
    match universo {
        Some(nombre) => grafos_de_repo(repo, |u| u.nombre == nombre),
        None => grafos_de_repo(repo, |u| !u.escritura_agentes),
    }
}

pub(super) fn citar(texto: &str) -> String {
    if !texto.is_empty()
        && texto
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-+:=,@".contains(c))
    {
        texto.to_string()
    } else {
        format!("'{}'", texto.replace('\'', "'\\''"))
    }
}

/// El bloque de hooks de Claude Code para este repositorio y este binario.
fn config(repo: Option<&RepoCriterio>) -> Value {
    let exe = std::env::current_exe()
        .ok()
        .map(|p| sin_prefijo_verbatim(p.canonicalize().unwrap_or(p)))
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "universo".into());
    let criterio = repo
        .map(|r| format!(" --criterio {}", citar(&r.raiz.display().to_string())))
        .unwrap_or_default();
    let escuchar = format!("{} escuchar{criterio}", citar(&exe));
    let analizar = format!("{} analizar --hook{criterio}", citar(&exe));
    json!({"hooks": {
        "UserPromptSubmit": [{"hooks": [{"type": "command", "command": escuchar, "timeout": 10}]}],
        "Notification": [{"matcher": "idle_prompt", "hooks": [{"type": "command", "command": analizar, "timeout": 10}]}],
        "SessionEnd": [{"hooks": [{"type": "command", "command": analizar, "timeout": 10}]}]
    }})
}

fn ejecutar_hook(s: &Solicitud, salida: &mut impl Write, error: &mut impl Write) -> i32 {
    // El analizador corre Claude en modo no interactivo: sus propios hooks no
    // deben volver a escuchar.
    if std::env::var_os("FELIX_ANALIZANDO").is_some() {
        return 0;
    }
    let inicio = Instant::now();
    let mut entrada = String::new();
    if std::io::stdin()
        .take(MAX_ENTRADA)
        .read_to_string(&mut entrada)
        .is_err()
    {
        return 0;
    }
    let Ok(hook) = serde_json::from_str::<Value>(&entrada) else {
        return 0;
    };
    let Some(mensaje) = hook["prompt"].as_str() else {
        return 0;
    };
    let cwd = hook["cwd"].as_str().map(PathBuf::from);
    let Some(repo) = repo(s.criterio.as_deref(), cwd.as_deref()) else {
        return 0;
    };
    let aplicables = coincidencias(mensaje, &grafos(&repo, s.universo.as_deref()), s.opciones);
    let ms = inicio.elapsed().as_millis() as u64;
    let registro = json!({
        "fecha": fecha_hoy(),
        "sesion": hook["session_id"].as_str().unwrap_or_default(),
        "coincidencias": aplicables.len(),
        "reservas": aplicables.iter().filter(|a| a.reservas).count(),
        "criterios": aplicables.iter().map(|a| format!("{}/{}", a.universo, a.ruta)).collect::<Vec<_>>(),
        "ms": ms,
    });
    if let Err(e) = local::anexar(&repo.raiz, local::ESCUCHA, &registro) {
        let _ = writeln!(error, "felix escuchar: no se pudo registrar ({e})");
    }
    if let Some(texto) = contexto(&aplicables) {
        let respuesta = json!({"hookSpecificOutput": {
            "hookEventName": "UserPromptSubmit", "additionalContext": texto}});
        let _ = escribir_salida(salida, error, format!("{respuesta}\n").as_bytes(), "stdout");
    }
    0
}

pub(super) fn ejecutar(s: Solicitud, salida: &mut impl Write, error: &mut impl Write) -> i32 {
    match &s.modo {
        Modo::Hook => ejecutar_hook(&s, salida, error),
        Modo::Config => {
            let texto = format!(
                "{}\n",
                serde_json::to_string_pretty(&config(repo(s.criterio.as_deref(), None).as_ref()))
                    .unwrap_or_default()
            );
            if escribir_salida(salida, error, texto.as_bytes(), "stdout") {
                0
            } else {
                1
            }
        }
        Modo::Texto(mensaje) => {
            let Some(repo) = repo(s.criterio.as_deref(), None) else {
                let _ =
                    error.write_all(b"felix escuchar: no se encontro un repositorio de criterio\n");
                return 1;
            };
            let inicio = Instant::now();
            let aplicables =
                coincidencias(mensaje, &grafos(&repo, s.universo.as_deref()), s.opciones);
            let ms = inicio.elapsed().as_millis() as u64;
            let texto = match s.formato {
                Formato::Json => format!(
                    "{}\n",
                    json!({"schema_version":1,"command":"escuchar","ms":ms,
                        "matches": aplicables.iter().map(|a| json!({
                            "universe": a.universo, "note": a.ruta, "title": a.titulo,
                            "score": a.puntaje, "with_reservations": a.reservas,
                            "why": a.porque, "projects": a.proyectos, "subjects": a.materias,
                        })).collect::<Vec<_>>()})
                ),
                Formato::Texto => {
                    contexto(&aplicables).unwrap_or_else(|| "(ningún criterio aplica)\n".into())
                }
            };
            if escribir_salida(salida, error, texto.as_bytes(), "stdout") {
                0
            } else {
                1
            }
        }
    }
}
