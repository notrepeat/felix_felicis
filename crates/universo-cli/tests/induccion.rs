//! Propuesta 16, M5 a M7: `universo inducir` induce de los casos a ciegas sin
//! escribir; con `--encolar` deja propuestas para `revisar` sin repetirlas; los
//! axiomas se revisan de a uno; y un principio aceptado se pone a prueba sólo
//! con casos posteriores.
use serde_json::Value;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn universo_en(cwd: &Path, args: &[&str], entrada: &str) -> (i32, String, String) {
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_universo"))
        .args(args)
        .current_dir(cwd)
        .env_remove("FELIX_CRITERIO")
        .env("XDG_CONFIG_HOME", "/felix-tests/sin-config")
        .env("APPDATA", "/felix-tests/sin-config")
        .env_remove("FELIX_UNIVERSO")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    hijo.stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    let out = hijo.wait_with_output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn ok(cwd: &Path, args: &[&str], entrada: &str) -> Value {
    let (codigo, stdout, stderr) = universo_en(cwd, args, entrada);
    assert_eq!(codigo, 0, "{args:?}\n{stdout}{stderr}");
    serde_json::from_str(&stdout).unwrap_or_else(|_| panic!("{stdout}{stderr}"))
}

fn repo(dir: &Path) -> PathBuf {
    let repo = dir.join("mi-criterio");
    let (c, o, e) = universo_en(dir, &["init", repo.to_str().unwrap(), "--git"], "");
    assert_eq!(c, 0, "{o}{e}");
    repo
}

fn caso(
    repo: &Path,
    i: usize,
    materia: &str,
    rasgos: &[&str],
    decision: &str,
    fecha: &str,
    ciegas: bool,
) {
    let situacion = format!("Situación número {i} de la materia {materia}");
    let mut args = vec![
        "caso",
        situacion.as_str(),
        "--decision",
        decision,
        "--proyecto",
        if i % 2 == 0 { "Alfa" } else { "Beta" },
        "--materia",
        materia,
        "--fecha",
        fecha,
        "--format",
        "json",
    ];
    for r in rasgos {
        args.extend(["--rasgo", r]);
    }
    if ciegas {
        args.push("--a-ciegas");
    }
    ok(repo, &args, "");
}

#[test]
fn induce_encola_sin_repetir_y_falsa_con_casos_posteriores() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    for i in 0..12 {
        let m = ["Código", "Diseño", "Escritura"][i % 3];
        caso(
            &repo,
            i,
            m,
            &["Existe algo parecido"],
            "Reutilizar",
            "2026-11-01",
            true,
        );
        caso(
            &repo,
            100 + i,
            m,
            &["Nada parecido"],
            "Crear",
            "2026-11-01",
            true,
        );
    }
    // Un caso anotado viendo la decisión no cuenta.
    caso(
        &repo,
        999,
        "Código",
        &["Existe algo parecido"],
        "Crear",
        "2026-11-01",
        false,
    );
    let log_antes = universo_en(&repo, &["log", "--format=json"], "").1;

    let v = ok(&repo, &["inducir", "--format", "json"], "");
    assert_eq!(v["cases"]["blind"], 24, "{v}");
    assert_eq!(v["cases"]["excluded"], 1, "{v}");
    let principios: Vec<&str> = v["principles"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["principle"].as_str())
        .collect();
    assert!(
        principios.contains(&"Cuando Existe algo parecido, se decide Reutilizar"),
        "{v}"
    );
    let axioma = v["axioms"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["principle"] == "Cuando Existe algo parecido, se decide Reutilizar")
        .unwrap();
    assert_eq!(axioma["candidate"], true, "{axioma}");
    // Sin --encolar no escribe nada.
    assert_eq!(
        universo_en(&repo, &["log", "--format=json"], "").1,
        log_antes
    );
    assert!(!repo.join(".felix/cola").exists());

    // Con --encolar, las propuestas van a la cola, una sola vez.
    let v = ok(&repo, &["inducir", "--encolar", "--format", "json"], "");
    let encoladas = v["queued"].as_u64().unwrap();
    assert!(encoladas >= 3, "{v}");
    let v = ok(&repo, &["inducir", "--encolar", "--format", "json"], "");
    assert_eq!(v["queued"], 0, "no repite: {v}");
    let cola = ok(&repo, &["revisar", "--listar", "--format", "json"], "");
    let items = cola["queue"].as_array().unwrap();
    assert!(items.iter().all(|p| p["origen"] == "induccion"));
    let candidata = items
        .iter()
        .find(|p| {
            p["tipo"] == "candidata"
                && p["texto"] == "Cuando Existe algo parecido, se decide Reutilizar"
        })
        .unwrap();
    assert!(candidata["proyecto"].is_string(), "{candidata}");
    assert!(items.iter().any(|p| p["tipo"] == "axioma"));

    // El lote no muestra axiomas; --axiomas muestra uno y lo acepta.
    let (_, lote, _) = universo_en(&repo, &["revisar"], "q\n");
    assert!(!lote.contains("axioma (origen"), "{lote}");
    let axiomas = |repo: &Path| {
        ok(repo, &["revisar", "--listar", "--format", "json"], "")["queue"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["tipo"] == "axioma")
            .count()
    };
    let antes = axiomas(&repo);
    // De a uno: aunque se respondan dos líneas, sólo se decide uno.
    let r = ok(
        &repo,
        &["revisar", "--axiomas", "--format", "json"],
        "a\na\n",
    );
    assert_eq!(r["accepted"], 1, "{r}");
    assert_eq!(axiomas(&repo), antes - 1);
    let (_, texto, _) = universo_en(&repo, &["revisar", "--axiomas"], "");
    assert!(texto.contains("materia dejada fuera"), "{texto}");

    // El principio aceptado (con la fecha de hoy) se pone a prueba con casos
    // posteriores: dos discordancias con un rasgo común proponen refinarlo.
    for (i, rasgos, d) in [
        (500, vec!["Existe algo parecido"], "Reutilizar"),
        (501, vec!["Existe algo parecido", "Urgente"], "Crear"),
        (502, vec!["Existe algo parecido", "Urgente"], "Crear"),
    ] {
        caso(&repo, i, "Código", &rasgos, d, "2099-01-01", true);
    }
    let v = ok(&repo, &["inducir", "--format", "json"], "");
    let f = v["falsification"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["principle"] == "Cuando Existe algo parecido, se decide Reutilizar")
        .unwrap_or_else(|| panic!("{v}"));
    assert_eq!(f["later_cases"], 3, "{f}");
    assert_eq!(f["discordant"], 2, "{f}");
    assert_eq!(
        f["refinement"],
        "Cuando Existe algo parecido, se decide Reutilizar, salvo con Urgente"
    );
}
