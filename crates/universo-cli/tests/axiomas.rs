//! Propuesta 16, M5: un universo `axiomas` opcional, con las reglas de
//! `universo plantilla axiomas`, sólo admite un criterio que ilustran casos de
//! al menos dos materias distintas.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn universo_en(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_universo"))
        .args(args)
        .current_dir(cwd)
        .env_remove("FELIX_CRITERIO")
        .env("XDG_CONFIG_HOME", "/felix-tests/sin-config")
        .env("APPDATA", "/felix-tests/sin-config")
        .env_remove("FELIX_UNIVERSO")
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn ok(cwd: &Path, args: &[&str]) -> String {
    let (codigo, stdout, stderr) = universo_en(cwd, args);
    assert_eq!(codigo, 0, "{args:?}\n{stdout}{stderr}");
    stdout
}

fn copiar(de: &Path, a: &Path) {
    fs::create_dir_all(a).unwrap();
    for entrada in fs::read_dir(de).unwrap() {
        let entrada = entrada.unwrap();
        let destino = a.join(entrada.file_name());
        if entrada.file_type().unwrap().is_dir() {
            copiar(&entrada.path(), &destino);
        } else {
            fs::copy(entrada.path(), destino).unwrap();
        }
    }
}

/// Un repositorio con el universo `axiomas` añadido justo tras `init`.
fn repo_con_axiomas(dir: &Path) -> PathBuf {
    let repo = dir.join("mi-criterio");
    let (c, o, e) = universo_en(dir, &["init", repo.to_str().unwrap(), "--git"]);
    assert_eq!(c, 0, "{o}{e}");
    copiar(
        &repo.join("universos/vigente"),
        &repo.join("universos/axiomas"),
    );
    let toml = repo.join("felix.toml");
    let mut texto = fs::read_to_string(&toml).unwrap();
    texto.push_str(
        "\n[universos.axiomas]\ndir = \"universos/axiomas\"\nescritura_agentes = false\n",
    );
    fs::write(&toml, texto).unwrap();

    let reglas = ok(&repo, &["plantilla", "axiomas"]);
    assert!(reglas.contains("axioma-en-dos-materias"), "{reglas}");
    let ruta = dir.join("axiomas.sx");
    fs::write(&ruta, reglas).unwrap();
    ok(
        &repo,
        &[
            "reglas",
            "aplicar",
            ruta.to_str().unwrap(),
            "--universo",
            "axiomas",
            "--motivo",
            "axiomas",
        ],
    );
    repo
}

fn criterio(repo: &Path, texto: &str, materias: &[&str]) -> String {
    let salida = ok(
        repo,
        &[
            "capturar",
            texto,
            "--proyecto",
            "Alfa",
            "--validacion",
            "explicita",
            "--format",
            "json",
        ],
    );
    let v: serde_json::Value = serde_json::from_str(&salida).unwrap();
    let nota = v["note"]
        .as_str()
        .or_else(|| v["nota"].as_str())
        .unwrap_or_else(|| panic!("{v}"))
        .to_string();
    ok(
        repo,
        &[
            "reforzar",
            &nota,
            "--proyecto",
            "Beta",
            "--contexto",
            "se aplicó",
        ],
    );
    for (i, m) in materias.iter().enumerate() {
        let situacion = format!("Situación {i} de {texto} en {m}");
        ok(
            repo,
            &[
                "caso",
                &situacion,
                "--decision",
                "reutilizar",
                "--proyecto",
                "Alfa",
                "--materia",
                m,
                "--ilustra",
                &nota,
            ],
        );
    }
    nota
}

#[test]
fn plantilla_imprime_las_reglas_y_rechaza_nombres_desconocidos() {
    let dir = tempfile::tempdir().unwrap();
    for n in ["candidatos", "vigente", "axiomas", "manifiesto"] {
        assert!(!ok(dir.path(), &["plantilla", n]).is_empty(), "{n}");
    }
    let vigente = ok(dir.path(), &["plantilla", "vigente"]);
    let axiomas = ok(dir.path(), &["plantilla", "axiomas"]);
    let cuerpo = |t: &str| {
        t.lines()
            .filter(|l| !l.starts_with(';'))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert!(
        cuerpo(&axiomas).starts_with(cuerpo(&vigente).trim_end()),
        "axiomas extiende vigente"
    );
    assert!(!vigente.contains("axioma-en-dos-materias"));
    let (c, _, e) = universo_en(dir.path(), &["plantilla", "otra"]);
    assert_eq!(c, 2, "{e}");
}

#[test]
fn axiomas_admite_solo_criterio_ilustrado_en_dos_materias() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo_con_axiomas(dir.path());

    let una = criterio(
        &repo,
        "Revisar la entrada antes de procesarla",
        &["Código", "Código"],
    );
    let (c, o, e) = universo_en(&repo, &["promover", &una, "--a", "axiomas"]);
    assert_ne!(c, 0, "una sola materia no basta:\n{o}{e}");
    assert!(
        format!("{o}{e}").contains("axioma-en-dos-materias"),
        "{o}{e}"
    );

    let dos = criterio(
        &repo,
        "Reutilizar lo que ya existe antes de crear",
        &["Código", "Diseño"],
    );
    ok(&repo, &["promover", &dos, "--a", "axiomas"]);
}
