//! Propuesta 16, M2: `universo caso` en un repositorio de criterio creado con
//! `init --git`.
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

struct Salida {
    codigo: i32,
    stdout: String,
    stderr: String,
}

fn universo_en(cwd: &Path, args: &[&str]) -> Salida {
    let out = Command::new(env!("CARGO_BIN_EXE_universo"))
        .args(args)
        .current_dir(cwd)
        .env_remove("FELIX_CRITERIO")
        .env("XDG_CONFIG_HOME", "/felix-tests/sin-config")
        .env("APPDATA", "/felix-tests/sin-config")
        .env_remove("FELIX_UNIVERSO")
        .output()
        .unwrap();
    Salida {
        codigo: out.status.code().unwrap(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

fn repo(dir: &Path) -> PathBuf {
    let repo = dir.join("mi-criterio");
    let s = universo_en(dir, &["init", repo.to_str().unwrap(), "--git"]);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    repo
}

fn json(s: &Salida) -> Value {
    serde_json::from_str(&s.stdout).unwrap_or_else(|_| panic!("{}{}", s.stdout, s.stderr))
}

fn capturar_criterio(repo: &Path) -> String {
    let s = universo_en(
        repo,
        &[
            "capturar",
            "Antes de crear algo, verificar si existe y reutilizarlo",
            "--proyecto",
            "Alfa",
            "--validacion",
            "explicita",
            "--fecha",
            "2026-12-01",
            "--format",
            "json",
        ],
    );
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    json(&s)["note"].as_str().unwrap().to_string()
}

fn caso(repo: &Path, extra: &[&str]) -> Salida {
    let mut args = vec![
        "caso",
        "Hay un componente de botón casi igual al pedido",
        "--decision",
        "Reutilizar",
        "--proyecto",
        "Alfa",
        "--materia",
        "Código",
        "--rasgo",
        "Existe algo parecido",
        "--rasgo",
        "Cambio pequeño",
        "--a-ciegas",
        "--fecha",
        "2026-12-02",
        "--format",
        "json",
    ];
    args.extend(extra);
    universo_en(repo, &args)
}

#[test]
fn guarda_el_caso_con_sus_notas_y_reutiliza_las_existentes() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let criterio = capturar_criterio(&repo);
    let s = caso(
        &repo,
        &[
            "--ilustra",
            &criterio,
            "--porque",
            "Mantener una sola fuente",
        ],
    );
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    let v = json(&s);
    assert_eq!(v["status"], "applied");
    assert_eq!(
        v["project_created"], false,
        "Alfa ya existía por la captura"
    );
    assert_eq!(v["subject_created"], true);
    assert_eq!(v["decision_created"], true);
    assert_eq!(v["features"].as_array().unwrap().len(), 2);
    assert_eq!(v["blind"], true);
    let nota = v["note"].as_str().unwrap();
    let texto = std::fs::read_to_string(
        repo.join("universos/candidatos/bundle")
            .join(format!("{nota}.md")),
    )
    .unwrap();
    assert!(texto.contains("type: caso"), "{texto}");
    assert!(texto.contains("a_ciegas: si"), "{texto}");
    assert!(texto.contains("## Porqué"), "{texto}");
    assert!(texto.contains("ilustra:"), "{texto}");

    // Un segundo caso con la misma materia, decisión y un rasgo repetido
    // reutiliza esas notas.
    let s = universo_en(
        &repo,
        &[
            "caso",
            "Piden un formulario y ya hay uno parecido",
            "--decision",
            "reutilizar",
            "--proyecto",
            "Beta",
            "--materia",
            "codigo",
            "--rasgo",
            "existe algo parecido",
            "--format",
            "json",
        ],
    );
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    let v = json(&s);
    assert_eq!(v["subject_created"], false);
    assert_eq!(v["decision_created"], false);
    assert_eq!(v["features"][0]["created"], false);
    assert_eq!(v["blind"], false);
    let s = universo_en(&repo, &["guard"]);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
}

#[test]
fn rechaza_un_caso_que_copia_cinco_palabras_de_la_fuente() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let fuente = dir.path().join("transcript.txt");
    std::fs::write(
        &fuente,
        "usuario: mira, hay un componente de botón casi igual al pedido, úsalo",
    )
    .unwrap();
    let s = caso(&repo, &["--fuente", fuente.to_str().unwrap()]);
    assert_eq!(s.codigo, 1, "{}{}", s.stdout, s.stderr);
    assert_eq!(json(&s)["errors"][0]["code"], "case_copies_source");
    // Nada se escribió.
    assert!(
        std::fs::read_dir(repo.join("universos/candidatos/bundle/casos"))
            .unwrap()
            .all(|e| e.unwrap().file_name() == ".gitkeep")
    );
    // Con una paráfrasis en la fuente, pasa.
    std::fs::write(&fuente, "usuario: usa el que ya tenemos").unwrap();
    let s = caso(&repo, &["--fuente", fuente.to_str().unwrap()]);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);

    // Una fuente que no se puede leer (o que no es un archivo) rechaza el caso.
    for ilegible in [dir.path().join("no-existe.txt"), dir.path().to_path_buf()] {
        let s = caso(&repo, &["--fuente", ilegible.to_str().unwrap()]);
        assert_eq!(s.codigo, 1, "{}{}", s.stdout, s.stderr);
        assert_eq!(json(&s)["errors"][0]["code"], "case_source_io");
    }
}

#[test]
fn rechaza_un_criterio_inexistente_y_los_campos_mal_formados() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let s = caso(&repo, &["--ilustra", "criterios/no-existe"]);
    assert_eq!(s.codigo, 1);
    assert_eq!(json(&s)["errors"][0]["code"], "note_not_found");
    // Sin materia: uso inválido.
    let s = universo_en(
        &repo,
        &["caso", "Algo", "--decision", "x", "--proyecto", "Alfa"],
    );
    assert_eq!(s.codigo, 2, "{}{}", s.stdout, s.stderr);
    // Rasgo repetido.
    let s = caso(&repo, &["--rasgo", "cambio pequeño"]);
    assert_eq!(s.codigo, 2, "{}{}", s.stdout, s.stderr);
    // --dry-run no escribe.
    let s = caso(&repo, &["--dry-run"]);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    assert_eq!(json(&s)["status"], "admit");
}
