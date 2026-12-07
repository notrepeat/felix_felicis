//! Propuesta 16, M3 y M4: `universo expediente` arma la evidencia con lo que
//! está en contra primero y el escrutinio marcado por método, sin escribir; y
//! `universo revisar` decide la cola por lotes a nombre de la persona.
use serde_json::{Value, json};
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

fn universo_en(cwd: &Path, args: &[&str], entrada: &str) -> Salida {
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
    Salida {
        codigo: out.status.code().unwrap(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

fn ok(cwd: &Path, args: &[&str]) -> Value {
    let s = universo_en(cwd, args, "");
    assert_eq!(s.codigo, 0, "{args:?}\n{}{}", s.stdout, s.stderr);
    serde_json::from_str(&s.stdout).unwrap_or_else(|_| panic!("{}{}", s.stdout, s.stderr))
}

fn repo(dir: &Path) -> PathBuf {
    let repo = dir.join("mi-criterio");
    let s = universo_en(dir, &["init", repo.to_str().unwrap(), "--git"], "");
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    repo
}

fn caso(repo: &Path, fecha: &str, relacion: &str, nota: &str) {
    ok(
        repo,
        &[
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
            "--a-ciegas",
            relacion,
            nota,
            "--fecha",
            fecha,
            "--format",
            "json",
        ],
    );
}

#[test]
fn el_expediente_pone_lo_en_contra_primero_y_no_escribe() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let nota = ok(
        &repo,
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
    )["note"]
        .as_str()
        .unwrap()
        .to_string();
    caso(&repo, "2026-12-02", "--ilustra", &nota);
    caso(&repo, "2026-12-03", "--discrepa", &nota);
    ok(
        &repo,
        &[
            "objetar",
            &nota,
            "--proyecto",
            "Beta",
            "--contexto",
            "En un prototipo desechable no valió la pena",
            "--format",
            "json",
        ],
    );
    let log_antes = universo_en(&repo, &["log", "--format=json"], "").stdout;

    let e = ok(&repo, &["expediente", &nota, "--format", "json"]);
    assert_eq!(e["proposal"]["to"], "vigente", "{e}");
    assert_eq!(e["against"]["objections"].as_array().unwrap().len(), 1);
    assert_eq!(
        e["against"]["contradicting_cases"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(e["for"]["illustrating_cases"].as_array().unwrap().len(), 1);
    assert_eq!(e["for"]["later_cases"]["contradict"], 1);
    assert_eq!(e["for"]["subjects"], json!(["Código"]));
    let metodos: Vec<&str> = e["scrutiny"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["method"].as_str())
        .collect();
    assert_eq!(metodos, ["deductivo", "datos"], "{e}");
    assert!(
        e["scrutiny"][1]["result"]
            .as_str()
            .unwrap()
            .contains("lo contradicen"),
        "{e}"
    );

    let t = universo_en(&repo, &["expediente", &nota], "");
    assert_eq!(t.codigo, 0, "{}", t.stderr);
    let (contra, favor) = (
        t.stdout.find("EN CONTRA").unwrap(),
        t.stdout.find("A FAVOR").unwrap(),
    );
    assert!(
        contra < favor && t.stdout.contains("[deductivo]"),
        "{}",
        t.stdout
    );

    // Sólo leyó: el historial no cambió.
    assert_eq!(
        universo_en(&repo, &["log", "--format=json"], "").stdout,
        log_antes
    );
    let falta = universo_en(
        &repo,
        &["expediente", "criterios/no-existe", "--format", "json"],
        "",
    );
    assert_eq!(falta.codigo, 1);
}

fn encolar(repo: &Path, nombre: &str, p: Value) {
    let cola = repo.join(".felix/cola");
    std::fs::create_dir_all(&cola).unwrap();
    std::fs::write(cola.join(nombre), p.to_string()).unwrap();
}

#[test]
fn revisar_decide_por_lotes_a_nombre_de_la_persona() {
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    encolar(
        &repo,
        "01.json",
        json!({"tipo": "candidata", "texto": "Los tests se separan por módulo",
               "validacion": "explicita", "origen": "analizador", "sesion": "s-1"}),
    );
    encolar(
        &repo,
        "02.json",
        json!({"tipo": "caso", "situacion": "Pedido de un formulario parecido a otro",
               "decision": "Reutilizar", "materia": "Código", "rasgos": ["existe algo parecido"],
               "origen": "analizador", "sesion": "s-1"}),
    );
    encolar(
        &repo,
        "03.json",
        json!({"tipo": "dificil", "situacion": "Dos criterios chocan en un caso",
               "decision": "Se eligió el más reciente", "materia": "Código",
               "origen": "analizador", "sesion": "s-1"}),
    );
    encolar(
        &repo,
        "04.json",
        json!({"tipo": "axioma", "texto": "Lo simple antes que lo completo", "origen": "induccion"}),
    );
    encolar(
        &repo,
        "05.json",
        json!({"tipo": "caso", "situacion": "Pedido de una tabla nueva",
               "decision": "Crear", "materia": "Código", "origen": "analizador"}),
    );

    // Sin proyecto, aceptar no guarda: la propuesta queda en la cola.
    let s = universo_en(&repo, &["revisar", "--format", "json"], "a\n");
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["failed"], 1, "{v}");
    assert_eq!(v["pending"], 4, "el axioma no entra en el lote: {v}");

    // a: acepta la candidata, e: corrige y acepta el caso, Enter: deja el
    // difícil, r: rechaza el último caso.
    let s = universo_en(
        &repo,
        &["revisar", "--proyecto", "Alfa", "--format", "json"],
        "a\ne Pedido de un formulario casi igual a uno existente\n\nr\n",
    );
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    let v: Value = serde_json::from_str(&s.stdout).unwrap();
    assert_eq!(v["accepted"], 2, "{v}");
    assert_eq!(v["rejected"], 1, "{v}");
    assert_eq!(v["pending"], 1, "{v}");
    let notas: Vec<&str> = v["notes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n.as_str())
        .collect();
    assert!(notas[0].starts_with("criterios/"), "{v}");
    assert!(notas[1].starts_with("casos/"), "{v}");

    // Quedan el difícil y el axioma.
    let lista = ok(&repo, &["revisar", "--listar", "--format", "json"]);
    let tipos: Vec<&str> = lista["queue"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p["tipo"].as_str())
        .collect();
    assert_eq!(tipos, ["dificil", "axioma"]);

    // El historial lo atribuye a la persona; el registro no guarda texto.
    let log = universo_en(&repo, &["log", "--format=json"], "").stdout;
    assert!(log.contains("persona"), "{log}");
    let registro = std::fs::read_to_string(repo.join(".felix/revision.jsonl")).unwrap();
    let lineas: Vec<Value> = registro
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lineas.len(), 5);
    assert!(lineas.iter().all(|l| l["ms"].is_u64()));
    assert_eq!(lineas[2]["respuesta"], "editar");
    // Sólo la ruta de lo aceptado; nada del texto rechazado.
    assert!(!registro.contains("tabla"), "{registro}");

    // M8: la revisión alimenta las métricas de mejora.
    let m = ok(&repo, &["metricas", "--format", "json"]);
    let r = &m["mejora"]["revision"];
    assert_eq!(r["aceptadas"], 2, "{m}");
    assert_eq!(r["editadas"], 1, "{m}");
    assert_eq!(r["rechazadas"], 1, "{m}");
    assert_eq!(r["principios"], 1, "{m}");
    assert_eq!(r["precision_analizador"], 0.667, "{m}");
    assert_eq!(m["mejora"]["cola_pendiente"], 2, "{m}");
    let t = universo_en(&repo, &["metricas"], "").stdout;
    assert!(t.contains("precisión del analizador 0.667"), "{t}");
}

/// M4: el juez opcional recibe sólo el expediente y su resultado va marcado
/// como opinión de un modelo; si falla, el expediente sale igual.
#[cfg(unix)]
#[test]
fn el_juez_opina_marcado_como_modelo_y_no_rompe_el_expediente() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let repo = repo(dir.path());
    let nota = ok(
        &repo,
        &[
            "capturar",
            "Reutilizar antes de crear",
            "--proyecto",
            "Alfa",
            "--format",
            "json",
        ],
    )["note"]
        .as_str()
        .unwrap()
        .to_string();
    let pedido = dir.path().join("pedido.txt");
    let script = dir.path().join("juez.sh");
    let respuesta = json!({"result": json!({"contraargumento": "Sólo un proyecto lo respalda",
        "caso_que_lo_romperia": "Un prototipo desechable"}).to_string(),
        "usage": {"input_tokens": 50, "output_tokens": 10}})
    .to_string();
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\ncat > '{}'\nprintf '%s' '{}'\n",
            pedido.display(),
            respuesta.replace('\'', "'\\''")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let correr = |modelo: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_universo"))
            .args(["expediente", &nota, "--juez", "--format", "json"])
            .current_dir(&repo)
            .env_remove("FELIX_CRITERIO")
            .env("XDG_CONFIG_HOME", "/felix-tests/sin-config")
            .env("FELIX_ANALIZADOR", modelo)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let e = correr(script.to_str().unwrap());
    let juez = e["scrutiny"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["test"] == "juez")
        .unwrap()
        .clone();
    assert_eq!(juez["method"], "modelo", "{e}");
    assert!(
        juez["result"]
            .as_str()
            .unwrap()
            .contains("Sólo un proyecto"),
        "{juez}"
    );
    assert_eq!(juez["tokens_in"], 50);
    let enviado = std::fs::read_to_string(&pedido).unwrap();
    assert!(
        enviado.contains("Reutilizar antes de crear"),
        "el juez ve el expediente"
    );
    // Un modelo que no existe: el expediente sale igual, con el juez no disponible.
    let e = correr("/felix-tests/no-existe");
    let juez = e["scrutiny"].as_array().unwrap().last().unwrap().clone();
    assert!(
        juez["result"]
            .as_str()
            .unwrap()
            .starts_with("no disponible"),
        "{juez}"
    );
}
