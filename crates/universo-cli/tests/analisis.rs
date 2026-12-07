//! Propuesta 16, M1 (vía lenta): `universo analizar` procesa un transcript
//! ficticio por tramos, reanuda desde su marca sin repetir un tramo y deja todo
//! en la cola: ningún universo cambia. El modelo es un script falso.
#![cfg(unix)]
use serde_json::Value;
use std::{
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

struct Salida {
    codigo: i32,
    stdout: String,
    stderr: String,
}

fn universo(cwd: &Path, args: &[&str], entorno: &[(&str, &str)]) -> Salida {
    let mut c = Command::new(env!("CARGO_BIN_EXE_universo"));
    c.args(args)
        .current_dir(cwd)
        .env_remove("FELIX_CRITERIO")
        .env_remove("FELIX_ANALIZANDO")
        .env_remove("FELIX_ANALIZADOR")
        .env("XDG_CONFIG_HOME", "/felix-tests/sin-config")
        .env_remove("FELIX_UNIVERSO");
    for (k, v) in entorno {
        c.env(k, v);
    }
    let out = c.output().unwrap();
    Salida {
        codigo: out.status.code().unwrap(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

fn repo(dir: &Path) -> PathBuf {
    let repo = dir.join("criterio");
    let s = universo(dir, &["init", repo.to_str().unwrap(), "--git"], &[]);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    repo
}

/// Un modelo falso: anota cada llamada (y que corre con FELIX_ANALIZANDO) y
/// responde con la envoltura de `claude -p --output-format json`.
fn modelo(dir: &Path, respuesta: &str, codigo: i32) -> String {
    let llamadas = dir.join("llamadas.txt");
    let script = dir.join(format!("modelo-{codigo}.sh"));
    let envoltura = serde_json::json!({"result": respuesta,
        "usage": {"input_tokens": 100, "output_tokens": 20}})
    .to_string();
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\ncat > /dev/null\necho \"llamada ${{FELIX_ANALIZANDO}}\" >> '{}'\nprintf '%s' '{}'\nexit {codigo}\n",
            llamadas.display(),
            envoltura.replace('\'', "'\\''")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script.display().to_string()
}

fn llamadas(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("llamadas.txt"))
        .map(|t| t.lines().filter(|l| *l == "llamada 1").count())
        .unwrap_or(0)
}

fn linea(tipo: &str, texto: &str) -> String {
    let v = if tipo == "user" {
        serde_json::json!({"type": "user", "message": {"role": "user", "content": texto}})
    } else {
        serde_json::json!({"type": "assistant", "message": {"content": [{"type": "text", "text": texto}]}})
    };
    format!("{v}\n")
}

fn cola(repo: &Path) -> Vec<Value> {
    let Ok(dir) = std::fs::read_dir(repo.join(".felix/cola")) else {
        return Vec::new();
    };
    let mut v: Vec<(String, Value)> = dir
        .map(|e| e.unwrap().path())
        .map(|p| {
            (
                p.display().to_string(),
                serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap(),
            )
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v.into_iter().map(|(_, x)| x).collect()
}

const RESPUESTA: &str = r#"{"propuestas": [
  {"tipo": "candidata", "texto": "Se reutiliza lo existente antes de crear", "validacion": "explicita"},
  {"tipo": "caso", "situacion": "Pedido de un botón con otro parecido disponible",
   "decision": "reutilizar", "rasgos": ["existe algo parecido"], "materia": "código"},
  {"tipo": "candidata", "texto": "quiero que siempre reutilices los componentes"}
]}"#;

#[test]
fn analiza_por_tramos_reanuda_sin_repetir_y_no_toca_los_universos() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let transcript = dir.path().join("sesion.jsonl");
    let mut texto = String::new();
    texto.push_str(&linea(
        "user",
        "quiero que siempre reutilices los componentes",
    ));
    texto.push_str(&linea("assistant", "De acuerdo"));
    texto.push_str(&linea("user", "haz el botón"));
    texto.push_str(&linea("assistant", "Listo"));
    std::fs::write(&transcript, &texto).unwrap();
    let modelo = modelo(dir.path(), RESPUESTA, 0);
    let log_antes = universo(&repo, &["log", "--format=json"], &[]).stdout;
    let args = [
        "analizar",
        "--transcript",
        transcript.to_str().unwrap(),
        "--sesion",
        "s-1",
        "--max-lineas",
        "2",
        "--format",
        "json",
    ];
    let s = universo(&repo, &args, &[("FELIX_ANALIZADOR", &modelo)]);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["segments"], 2, "{v}");
    assert_eq!(v["mark"], 4);
    // De 3 propuestas por tramo, la que copia la conversación se descarta
    // en el tramo donde aparece.
    assert_eq!(v["discarded_copy"], 1, "{v}");
    assert_eq!(v["proposals"], 5, "{v}");
    assert_eq!(v["tokens_in"], 200);
    assert_eq!(
        llamadas(dir.path()),
        2,
        "el modelo corre con FELIX_ANALIZANDO=1"
    );
    let c = cola(&repo);
    assert_eq!(c.len(), 5);
    assert!(
        c.iter()
            .all(|p| p["origen"] == "analizador" && p["sesion"] == "s-1")
    );

    // Otra vez sin líneas nuevas: no repite ningún tramo.
    let s = universo(&repo, &args, &[("FELIX_ANALIZADOR", &modelo)]);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    assert_eq!(llamadas(dir.path()), 2);

    // Con líneas nuevas (y una final a medio escribir), sólo el tramo nuevo.
    texto.push_str(&linea("user", "ahora el formulario"));
    texto.push_str("{\"type\":\"user\",\"mess");
    std::fs::write(&transcript, &texto).unwrap();
    let s = universo(&repo, &args, &[("FELIX_ANALIZADOR", &modelo)]);
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["mark"], 5, "{v}");
    assert_eq!(llamadas(dir.path()), 3);

    // Ningún universo cambió y el registro no guarda texto de la sesión.
    assert_eq!(
        universo(&repo, &["log", "--format=json"], &[]).stdout,
        log_antes
    );
    let registro = std::fs::read_to_string(repo.join(".felix/analisis.jsonl")).unwrap();
    assert!(!registro.contains("formulario"), "{registro}");
}

#[test]
fn si_el_modelo_falla_la_marca_no_avanza() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let transcript = dir.path().join("sesion.jsonl");
    std::fs::write(&transcript, linea("user", "prefiero tests por módulo")).unwrap();
    let falla = modelo(dir.path(), "{}", 3);
    let args = [
        "analizar",
        "--transcript",
        transcript.to_str().unwrap(),
        "--sesion",
        "s-2",
        "--format",
        "json",
    ];
    let s = universo(&repo, &args, &[("FELIX_ANALIZADOR", &falla)]);
    assert_eq!(s.codigo, 1, "{}{}", s.stdout, s.stderr);
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["mark"], 0, "{v}");
    assert!(v["error"].is_string());
    // Al volver a correr con un modelo que responde, se analiza.
    let bien = modelo(dir.path(), r#"{"propuestas": []}"#, 0);
    let s = universo(&repo, &args, &[("FELIX_ANALIZADOR", &bien)]);
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["mark"], 1, "{v}");
    assert_eq!(v["segments"], 1);
}

#[test]
fn el_hook_no_corre_dentro_del_analizador() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let mut c = Command::new(env!("CARGO_BIN_EXE_universo"));
    let out = c
        .args(["analizar", "--hook", "--criterio", repo.to_str().unwrap()])
        .env("FELIX_ANALIZANDO", "1")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
    assert!(!repo.join(".felix").exists());
}
