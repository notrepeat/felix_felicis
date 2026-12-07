//! `universo analizar` (propuesta 16, M1, vía lenta): analiza el transcript de
//! una sesión por tramos, desde su última marca, y deja propuestas en
//! `.felix/cola/` para `universo revisar`. Nada llega a un universo sin la
//! decisión de la persona.
//!
//! Con `--hook` es el hook `Notification` (`idle_prompt`) y `SessionEnd` de
//! Claude Code: lee el JSON del hook, se lanza a sí mismo **desacoplado** y
//! termina enseguida, porque `SessionEnd` no espera trabajo largo (DP2).
//!
//! El modelo es el de `FELIX_ANALIZADOR` (un comando que recibe el pedido por
//! stdin) o, por defecto, `claude -p` con un modelo barato de la familia
//! Claude (DP3): el transcript va sólo al proveedor que ya atiende la sesión.
//! El proceso del modelo corre con `FELIX_ANALIZANDO=1`, para que sus propios
//! hooks no vuelvan a escuchar ni a analizar.
use super::{Formato, escribir_salida, escuchar};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use universo_okf::{
    analisis::{leer_respuesta, pedido, propuestas, tramo, turnos},
    criterio::RepoCriterio,
    lectura_criterio::leer,
    local,
    transaccion::{historial::fecha_hoy, simulacion::VistaSimulacion},
};

pub(super) const USO: &str = "Uso:\n  universo analizar --hook [--criterio <dir>]   (hook idle_prompt y SessionEnd: JSON por stdin)\n  universo analizar --transcript <archivo.jsonl> --sesion <id> [--criterio <dir>] [--max-lineas <n>] [--format text|json]\nVía lenta de la escucha: analiza la sesión por tramos desde su última marca y deja propuestas en .felix/cola/ para universo revisar. FELIX_ANALIZADOR elige el comando del modelo (por defecto, claude -p con un modelo barato).\n";

/// Comando por defecto del modelo (DP3: uno barato de la familia Claude).
const ANALIZADOR: &str = "claude -p --model claude-haiku-5-5 --output-format json";
/// Tiempo máximo de una llamada al modelo.
const LIMITE: Duration = Duration::from_secs(300);
/// Un bloqueo más viejo que esto se considera abandonado.
const BLOQUEO_VENCIDO: Duration = Duration::from_secs(1800);
const MAX_ENTRADA: u64 = 1024 * 1024;
/// Tamaño máximo del transcript que se lee.
const MAX_TRANSCRIPT: u64 = 256 * 1024 * 1024;
/// Caracteres máximos de un tramo enviado al modelo.
const MAX_TRAMO: usize = 60_000;
const GUIA: &str = include_str!("../../../skills/felix-criterio/SKILL.md");

pub(super) struct Solicitud {
    hook: bool,
    transcript: Option<PathBuf>,
    sesion: Option<String>,
    criterio: Option<PathBuf>,
    max_lineas: usize,
    formato: Formato,
}

pub(super) fn parsear(args: &[String]) -> Result<Solicitud, String> {
    let fail = || USO.to_string();
    let mut s = Solicitud {
        hook: false,
        transcript: None,
        sesion: None,
        criterio: None,
        max_lineas: 400,
        formato: Formato::Texto,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--hook" {
            if std::mem::replace(&mut s.hook, true) {
                return Err(fail());
            }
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
            "--transcript" => s.transcript = Some(PathBuf::from(valor)),
            "--sesion" => s.sesion = Some(valor),
            "--criterio" => s.criterio = Some(PathBuf::from(valor)),
            "--max-lineas" => {
                s.max_lineas = valor.parse().map_err(|_| fail())?;
                if s.max_lineas == 0 {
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
    if !s.hook && (s.transcript.is_none() || s.sesion.is_none()) {
        return Err(fail());
    }
    Ok(s)
}

/// Un id de sesión apto para nombre de archivo.
fn id_sesion(sesion: &str) -> String {
    let limpio: String = sesion
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    if limpio.is_empty() {
        "sesion".into()
    } else {
        limpio
    }
}

/// `--hook`: lanza el análisis desacoplado y termina.
fn lanzar(s: &Solicitud, error: &mut impl Write) -> i32 {
    if std::env::var_os("FELIX_ANALIZANDO").is_some() {
        return 0;
    }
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
    let (Some(transcript), Some(sesion)) = (
        hook["transcript_path"].as_str(),
        hook["session_id"].as_str(),
    ) else {
        return 0;
    };
    let cwd = hook["cwd"].as_str().map(PathBuf::from);
    let Some(repo) = escuchar::repo(s.criterio.as_deref(), cwd.as_deref()) else {
        return 0;
    };
    let Ok(exe) = std::env::current_exe() else {
        return 0;
    };
    let mut c = Command::new(exe);
    c.args(["analizar", "--transcript", transcript, "--sesion", sesion])
        .arg("--criterio")
        .arg(&repo.raiz)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Su propio grupo de procesos: el hook puede terminar sin llevárselo.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    if let Err(e) = c.spawn() {
        let _ = writeln!(error, "felix analizar: no se pudo lanzar ({e})");
    }
    0
}

/// Bloqueo por sesión: un archivo creado con `create_new`.
struct Bloqueo(PathBuf);

impl Bloqueo {
    fn tomar(ruta: PathBuf) -> Option<Self> {
        let vencido = fs::metadata(&ruta)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|e| e > BLOQUEO_VENCIDO);
        if vencido {
            let _ = fs::remove_file(&ruta);
        }
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&ruta)
            .ok()
            .map(|_| Self(ruta))
    }
}

impl Drop for Bloqueo {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Corre el modelo con `pedido` por stdin y devuelve su salida.
pub(super) fn correr_modelo(pedido: &str) -> Result<String, String> {
    let comando = std::env::var("FELIX_ANALIZADOR")
        .ok()
        .filter(|c| !c.trim().is_empty())
        .unwrap_or_else(|| ANALIZADOR.to_string());
    let partes: Vec<&str> = comando.split_whitespace().collect();
    let (programa, args) = partes.split_first().ok_or("analizador vacío")?;
    let mut hijo = Command::new(programa)
        .args(args)
        .env("FELIX_ANALIZANDO", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("no se pudo correr {programa}: {e}"))?;
    let mut stdin = hijo.stdin.take().ok_or("sin stdin")?;
    let texto = pedido.to_string();
    let escritor = std::thread::spawn(move || {
        let _ = stdin.write_all(texto.as_bytes());
    });
    let mut stdout = hijo.stdout.take().ok_or("sin stdout")?;
    let lector = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stdout.read_to_string(&mut s);
        s
    });
    let inicio = Instant::now();
    let estado = loop {
        if let Some(estado) = hijo.try_wait().map_err(|e| e.to_string())? {
            break estado;
        }
        if inicio.elapsed() > LIMITE {
            let _ = hijo.kill();
            let _ = hijo.wait();
            return Err("el analizador no respondió a tiempo".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let _ = escritor.join();
    let salida = lector.join().unwrap_or_default();
    if !estado.success() {
        return Err(format!("el analizador terminó con {estado}"));
    }
    Ok(salida)
}

/// Títulos de los criterios no retirados de todos los universos.
fn titulos(repo: &RepoCriterio) -> Vec<String> {
    let mut t = Vec::new();
    for u in repo.universos.values() {
        if let Ok(v) = VistaSimulacion::capturar(&u.bundle(), &u.manifiesto(), &u.invariantes()) {
            for c in leer(v.estructura()).criterios {
                if !matches!(c.estado.as_deref(), Some("retirado" | "promovido"))
                    && !t.contains(&c.titulo)
                {
                    t.push(c.titulo);
                }
            }
        }
    }
    t
}

/// Resumen de una corrida.
#[derive(Default)]
struct Corrida {
    tramos: usize,
    propuestas: usize,
    descartadas_invalidas: usize,
    descartadas_copia: usize,
    tokens_entrada: u64,
    tokens_salida: u64,
    marca: usize,
    error: Option<String>,
}

fn analizar(s: &Solicitud, repo: &RepoCriterio) -> Result<Corrida, String> {
    let transcript = s.transcript.as_deref().ok_or("falta --transcript")?;
    let sesion = id_sesion(s.sesion.as_deref().unwrap_or_default());
    let marcas = local::subdir(&repo.raiz, local::MARCAS).map_err(|e| e.to_string())?;
    let cola = local::subdir(&repo.raiz, local::COLA).map_err(|e| e.to_string())?;
    let _bloqueo = Bloqueo::tomar(marcas.join(format!("{sesion}.lock")))
        .ok_or("otro análisis de esta sesión está en curso")?;
    let ruta_marca = marcas.join(format!("{sesion}.json"));
    let mut marca = fs::read_to_string(&ruta_marca)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["lineas"].as_u64())
        .unwrap_or(0) as usize;
    let meta = fs::metadata(transcript).map_err(|e| format!("transcript: {e}"))?;
    if meta.len() > MAX_TRANSCRIPT {
        return Err("el transcript es demasiado grande".into());
    }
    let contenido = fs::read_to_string(transcript).map_err(|e| format!("transcript: {e}"))?;
    let lineas: Vec<&str> = contenido.lines().collect();
    // Una línea final sin salto puede estar a medio escribir: se deja para la
    // próxima vez.
    let completas = if contenido.ends_with('\n') {
        lineas.len()
    } else {
        lineas.len().saturating_sub(1)
    };
    let criterios = titulos(repo);
    let mut r = Corrida {
        marca,
        ..Corrida::default()
    };
    while marca < completas {
        let hasta = (marca + s.max_lineas).min(completas);
        let ts = turnos(&lineas[marca..hasta]);
        let texto = tramo(&ts);
        if ts.iter().any(|t| t.quien == "persona") {
            let texto: String = texto.chars().take(MAX_TRAMO).collect();
            let inicio = Instant::now();
            let salida = match correr_modelo(&pedido(GUIA, &criterios, &texto)) {
                Ok(salida) => salida,
                Err(e) => {
                    r.error = Some(e);
                    break;
                }
            };
            let (respuesta, entrada, salida_t) = leer_respuesta(&salida);
            let Some(respuesta) = respuesta else {
                r.error = Some("la respuesta del analizador no es JSON".into());
                break;
            };
            let (validas, invalidas, copias) = propuestas(&respuesta, &texto);
            let fecha = fecha_hoy();
            for (i, p) in validas.iter().enumerate() {
                let mut p = p.clone();
                p["origen"] = json!("analizador");
                p["sesion"] = json!(sesion);
                p["fecha"] = json!(fecha);
                p["tramo"] = json!([marca, hasta]);
                let nombre = format!("{fecha}-{sesion}-{marca:07}-{i:02}.json");
                local::escribir_atomico(&cola.join(nombre), &p.to_string())
                    .map_err(|e| e.to_string())?;
            }
            let _ = local::anexar(
                &repo.raiz,
                local::ANALISIS,
                &json!({"fecha": fecha, "sesion": sesion, "desde": marca, "hasta": hasta,
                    "propuestas": validas.len(), "invalidas": invalidas, "copias": copias,
                    "tokens_entrada": entrada, "tokens_salida": salida_t,
                    "ms": inicio.elapsed().as_millis() as u64}),
            );
            r.tramos += 1;
            r.propuestas += validas.len();
            r.descartadas_invalidas += invalidas;
            r.descartadas_copia += copias;
            r.tokens_entrada += entrada;
            r.tokens_salida += salida_t;
        }
        marca = hasta;
        local::escribir_atomico(&ruta_marca, &json!({"lineas": marca}).to_string())
            .map_err(|e| e.to_string())?;
        r.marca = marca;
    }
    Ok(r)
}

pub(super) fn ejecutar(s: Solicitud, salida: &mut impl Write, error: &mut impl Write) -> i32 {
    if s.hook {
        return lanzar(&s, error);
    }
    let Some(repo) = escuchar::repo(s.criterio.as_deref(), None) else {
        let _ = error.write_all(b"felix analizar: no se encontro un repositorio de criterio\n");
        return 1;
    };
    let (texto, codigo) = match analizar(&s, &repo) {
        Ok(r) => {
            let codigo = i32::from(r.error.is_some());
            let texto = match s.formato {
                Formato::Json => format!(
                    "{}\n",
                    json!({"schema_version":1,"command":"analizar",
                        "status": if r.error.is_some() { "partial" } else { "done" },
                        "segments": r.tramos, "proposals": r.propuestas,
                        "discarded_invalid": r.descartadas_invalidas,
                        "discarded_copy": r.descartadas_copia,
                        "tokens_in": r.tokens_entrada, "tokens_out": r.tokens_salida,
                        "mark": r.marca, "error": r.error})
                ),
                Formato::Texto => {
                    let mut t = format!(
                        "analizar: {} tramo(s), {} propuesta(s) en la cola; descartadas: {} inválidas, {} por copiar la conversación\nmarca: línea {}\n",
                        r.tramos,
                        r.propuestas,
                        r.descartadas_invalidas,
                        r.descartadas_copia,
                        r.marca
                    );
                    if let Some(e) = &r.error {
                        t.push_str(&format!("error: {e} (se reintenta desde la marca)\n"));
                    }
                    t
                }
            };
            (texto, codigo)
        }
        Err(e) => match s.formato {
            Formato::Json => (
                format!(
                    "{}\n",
                    json!({"schema_version":1,"command":"analizar","status":"error","error":e})
                ),
                1,
            ),
            Formato::Texto => (format!("analizar: error\n{e}\n"), 1),
        },
    };
    if !escribir_salida(salida, error, texto.as_bytes(), "stdout") {
        return 1;
    }
    codigo
}
