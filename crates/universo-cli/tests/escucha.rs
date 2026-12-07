//! Propuesta 16, M1 (vía rápida): `universo escuchar` como hook
//! `UserPromptSubmit`, sobre un repositorio con un criterio vigente.
use serde_json::Value;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

struct Salida {
    codigo: i32,
    stdout: String,
    stderr: String,
}

fn universo(cwd: &Path, args: &[&str], stdin: Option<&str>, entorno: &[(&str, &str)]) -> Salida {
    let mut c = Command::new(env!("CARGO_BIN_EXE_universo"));
    c.args(args)
        .current_dir(cwd)
        .env_remove("FELIX_CRITERIO")
        .env_remove("FELIX_ANALIZANDO")
        .env("XDG_CONFIG_HOME", "/felix-tests/sin-config")
        .env("APPDATA", "/felix-tests/sin-config")
        .env_remove("FELIX_UNIVERSO")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in entorno {
        c.env(k, v);
    }
    let mut hijo = c.spawn().unwrap();
    if let Some(texto) = stdin {
        hijo.stdin
            .take()
            .unwrap()
            .write_all(texto.as_bytes())
            .unwrap();
    } else {
        drop(hijo.stdin.take());
    }
    let out = hijo.wait_with_output().unwrap();
    Salida {
        codigo: out.status.code().unwrap(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

fn ok(s: Salida) -> Salida {
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    s
}

const NOTA: &str = "criterios/verificar-si-un-componente-existe-antes-de-crearlo";

/// Un repositorio con un criterio vigente y un caso que lo ilustra.
fn repo(dir: &Path) -> PathBuf {
    let repo = dir.join("criterio");
    ok(universo(
        dir,
        &["init", repo.to_str().unwrap(), "--git"],
        None,
        &[],
    ));
    let r = |args: &[&str]| ok(universo(&repo, args, None, &[]));
    r(&[
        "capturar",
        "Verificar si un componente existe antes de crearlo",
        "--proyecto",
        "Alfa",
        "--validacion",
        "explicita",
    ]);
    r(&[
        "reforzar",
        NOTA,
        "--proyecto",
        "Beta",
        "--contexto",
        "se reutilizó",
    ]);
    r(&[
        "caso",
        "Piden un botón y ya hay uno parecido",
        "--decision",
        "reutilizar",
        "--proyecto",
        "Alfa",
        "--materia",
        "Código",
        "--rasgo",
        "Existe algo parecido",
        "--porque",
        "Una sola fuente de verdad",
        "--ilustra",
        NOTA,
    ]);
    r(&["promover", NOTA, "--a", "vigente"]);
    repo
}

fn hook(repo: &Path, prompt: &str) -> String {
    serde_json::json!({"session_id": "s1", "transcript_path": "/no/existe",
        "cwd": repo.display().to_string(), "hook_event_name": "UserPromptSubmit",
        "prompt": prompt})
    .to_string()
}

fn registro(repo: &Path) -> Vec<Value> {
    std::fs::read_to_string(repo.join(".felix/escucha.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn agrega_el_criterio_que_aplica_y_registra_sin_el_texto() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let otro = dir.path();
    let prompt = "Antes de crear el botón, verifica si ya existe un componente parecido";
    let s = ok(universo(
        otro,
        &["escuchar"],
        Some(&hook(&repo, prompt)),
        &[],
    ));
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    let ctx = v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert_eq!(v["hookSpecificOutput"]["hookEventName"], "UserPromptSubmit");
    assert!(ctx.contains("Verificar si un componente existe"), "{ctx}");
    assert!(ctx.contains("Una sola fuente de verdad"), "{ctx}");
    assert!(!ctx.contains("con reservas"), "{ctx}");
    let lineas = registro(&repo);
    assert_eq!(lineas.len(), 1);
    assert_eq!(lineas[0]["coincidencias"], 1);
    assert_eq!(lineas[0]["sesion"], "s1");
    assert!(lineas[0]["ms"].is_u64());
    let crudo = std::fs::read_to_string(repo.join(".felix/escucha.jsonl")).unwrap();
    assert!(!crudo.contains("botón"), "el registro no guarda el mensaje");

    // Un mensaje ajeno no agrega nada y queda como silencio.
    let s = ok(universo(
        otro,
        &["escuchar"],
        Some(&hook(&repo, "¿Cuál es la capital de Mongolia?")),
        &[],
    ));
    assert!(s.stdout.is_empty(), "{}", s.stdout);
    assert_eq!(registro(&repo)[1]["coincidencias"], 0);
    // El .gitignore de init ignora .felix/.
    let gitignore = std::fs::read_to_string(repo.join(".gitignore")).unwrap();
    assert!(gitignore.contains(".felix/"), "{gitignore}");
}

#[test]
fn nunca_bloquea_ni_escucha_al_analizador() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    for entrada in ["no es json", "{}", ""] {
        let s = ok(universo(&repo, &["escuchar"], Some(entrada), &[]));
        assert!(s.stdout.is_empty());
    }
    let prompt = hook(&repo, "verifica si existe un componente antes de crearlo");
    let s = ok(universo(
        &repo,
        &["escuchar"],
        Some(&prompt),
        &[("FELIX_ANALIZANDO", "1")],
    ));
    assert!(s.stdout.is_empty());
    assert!(registro(&repo).is_empty());
    // Fuera de todo repositorio, tampoco.
    let fuera = tempfile::tempdir().unwrap();
    let sin_repo = serde_json::json!({"prompt": "verifica si existe un componente",
        "cwd": fuera.path().display().to_string()})
    .to_string();
    let s = ok(universo(fuera.path(), &["escuchar"], Some(&sin_repo), &[]));
    assert!(s.stdout.is_empty());
}

#[test]
fn texto_y_config() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let s = ok(universo(
        &repo,
        &[
            "escuchar",
            "--texto",
            "haz la verificación del componente existente antes de crearlo",
            "--format",
            "json",
        ],
        None,
        &[],
    ));
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["matches"][0]["note"], NOTA, "{v}");
    assert!(registro(&repo).is_empty(), "--texto no registra");
    let s = ok(universo(&repo, &["escuchar", "--config"], None, &[]));
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    let cmd = v["hooks"]["UserPromptSubmit"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap();
    assert!(cmd.contains("escuchar --criterio"), "{cmd}");
    assert_eq!(v["hooks"]["Notification"][0]["matcher"], "idle_prompt");
    assert!(
        v["hooks"]["SessionEnd"][0]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .contains("analizar --hook")
    );
}

/// `--indexar` pide al modelo (un script falso) mensajes donde el criterio
/// aplica sin nombrarlo, los guarda en `.felix/vocabulario.json` una sola vez,
/// y con ellos `escuchar` encuentra una paráfrasis que antes no encontraba.
#[cfg(unix)]
#[test]
fn indexar_guarda_vocabulario_una_vez_y_encuentra_parafrasis() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let parafrasis = "Necesito un modal de confirmación; mira primero la librería de UI";
    let buscar = |entorno: &[(&str, &str)]| -> Value {
        let s = ok(universo(
            &repo,
            &["escuchar", "--texto", parafrasis, "--format", "json"],
            None,
            entorno,
        ));
        serde_json::from_str(&s.stdout).unwrap()
    };
    assert_eq!(buscar(&[])["matches"].as_array().unwrap().len(), 0);

    let respuesta = "1. Necesito un modal de confirmación, mira primero la librería de UI\n\
        - Agrega un dropdown nuevo al formulario de alta\n\
        * Haz un spinner para la carga del listado\n\
        corto\n";
    let envoltura = serde_json::json!({"result": respuesta}).to_string();
    let llamadas = dir.path().join("llamadas.txt");
    let script = dir.path().join("modelo.sh");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\ncat > /dev/null\necho x >> '{}'\nprintf '%s' '{}'\n",
            llamadas.display(),
            envoltura.replace('\'', "'\\''")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let modelo = script.display().to_string();
    let entorno = [("FELIX_ANALIZADOR", modelo.as_str())];

    let s = ok(universo(
        &repo,
        &["escuchar", "--indexar", "--format", "json"],
        None,
        &entorno,
    ));
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["indexed"], 1, "{v}");
    let guardado: Value = serde_json::from_str(
        &std::fs::read_to_string(repo.join(".felix/vocabulario.json")).unwrap(),
    )
    .unwrap();
    let lineas =
        &guardado["criterios"]["Verificar si un componente existe antes de crearlo"]["lineas"];
    assert_eq!(
        lineas.as_array().unwrap().len(),
        3,
        "sin viñetas ni cortas: {lineas}"
    );
    assert_eq!(lineas[1], "Agrega un dropdown nuevo al formulario de alta");

    // Una segunda vez no vuelve a llamar al modelo; con --rehacer, sí.
    let s = ok(universo(
        &repo,
        &["escuchar", "--indexar", "--format", "json"],
        None,
        &entorno,
    ));
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["indexed"], 0, "{v}");
    assert_eq!(v["skipped"], 1, "{v}");
    ok(universo(
        &repo,
        &["escuchar", "--indexar", "--rehacer"],
        None,
        &entorno,
    ));
    assert_eq!(
        std::fs::read_to_string(&llamadas).unwrap().lines().count(),
        2
    );

    // Escuchar no llama al modelo: sólo lee el vocabulario guardado.
    let v = buscar(&[("FELIX_ANALIZADOR", "/no/existe")]);
    assert_eq!(v["matches"][0]["note"], NOTA, "{v}");
}
