//! Lectura de OKF v0.3 (propuesta 15, nivel 1): `index.md` y `log.md`
//! reservados, `.md` sin frontmatter o sin `type` omitidos con aviso, caminos
//! con punto fuera del bundle y claves duplicadas rechazadas. Las tres
//! primeras reglas sólo rigen si el bundle declara `okf_version` 0.3 o
//! posterior; un bundle anterior se lee como antes.
use std::fs;
use std::path::Path;

use universo_okf::bundle::{cargar_bundle_con_avisos, lee_como_okf_v03, okf_version_declarada};
use universo_okf::{Regla, cargar_manifiesto};

const MANIFIESTO: &str = "version = \"okf3/1\"\n[nodos]\nsortes = [\"x\", \"Retirado\", \"Patrón\"]\n[layout]\ndirectorios = [\"n\"]\n";

fn escribir(raiz: &Path, ruta: &str, texto: &str) {
    let destino = raiz.join(ruta);
    fs::create_dir_all(destino.parent().unwrap()).unwrap();
    fs::write(destino, texto).unwrap();
}

/// Bundle con dos notas y todos los casos que la v0.3 excluye.
fn bundle(okf_version: Option<&str>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let raiz = dir.path();
    escribir(raiz, "n/a.md", "---\ntype: x\ntitle: A\n---\n");
    escribir(raiz, "n/b.md", "---\ntype: x\ntitle: B\n---\n");
    escribir(raiz, "n/sub/index.md", "---\ntype: x\ntitle: Índice\n---\n");
    escribir(raiz, "n/log.md", "## 2026-11-29\n\nCambio.\n");
    escribir(raiz, "n/README.md", "# Léeme\n");
    escribir(raiz, "n/sin-tipo.md", "---\ntitle: Sin tipo\n---\n");
    escribir(raiz, "n/.oculto/c.md", "---\ntype: x\n---\n");
    if let Some(version) = okf_version {
        escribir(
            raiz,
            "index.md",
            &format!("---\nokf_version: \"{version}\"\ntitle: Bundle\n---\n\n* [A](n/a.md)\n"),
        );
    }
    dir
}

fn manifiesto(dir: &Path) -> universo_core::Manifiesto {
    let ruta = dir.join("manifest.toml");
    fs::write(&ruta, MANIFIESTO).unwrap();
    cargar_manifiesto(&ruta).unwrap()
}

#[test]
fn un_bundle_v03_omite_reservados_no_conceptos_y_caminos_con_punto() {
    let dir = bundle(Some("0.3"));
    let fuera = tempfile::tempdir().unwrap();
    assert_eq!(okf_version_declarada(dir.path()).as_deref(), Some("0.3"));
    let (estructura, avisos) =
        cargar_bundle_con_avisos(dir.path(), manifiesto(fuera.path())).unwrap();
    let mut paths: Vec<String> = estructura
        .nodos()
        .map(|(_, n)| n.path.como_str().to_string())
        .collect();
    paths.sort();
    assert_eq!(paths, ["n/a", "n/b"]);
    let avisos: Vec<(String, &str)> = avisos.into_iter().map(|a| (a.path, a.motivo)).collect();
    assert_eq!(
        avisos,
        [
            ("n/README".to_string(), "sin_frontmatter"),
            ("n/sin-tipo".to_string(), "sin_type")
        ]
    );
}

#[test]
fn un_bundle_sin_version_se_lee_como_antes() {
    let dir = bundle(None);
    let fuera = tempfile::tempdir().unwrap();
    assert_eq!(okf_version_declarada(dir.path()), None);
    let errores = cargar_bundle_con_avisos(dir.path(), manifiesto(fuera.path())).unwrap_err();
    let reglas: Vec<Regla> = errores.iter().map(|e| e.regla.clone()).collect();
    assert!(reglas.contains(&Regla::FrontmatterAusente), "{errores:?}");
    assert!(reglas.contains(&Regla::TypeAusente), "{errores:?}");
}

#[test]
fn con_version_02_tambien_se_lee_como_antes() {
    let dir = bundle(Some("0.2"));
    let fuera = tempfile::tempdir().unwrap();
    assert!(cargar_bundle_con_avisos(dir.path(), manifiesto(fuera.path())).is_err());
}

#[test]
fn una_clave_duplicada_se_rechaza_en_cualquier_version() {
    for version in [None, Some("0.3")] {
        let dir = tempfile::tempdir().unwrap();
        escribir(
            dir.path(),
            "n/a.md",
            "---\ntype: x\ntitle: A\nnota: uno\nnota: dos\n---\n",
        );
        if let Some(version) = version {
            escribir(
                dir.path(),
                "index.md",
                &format!("---\nokf_version: \"{version}\"\n---\n"),
            );
        }
        let fuera = tempfile::tempdir().unwrap();
        let errores = cargar_bundle_con_avisos(dir.path(), manifiesto(fuera.path())).unwrap_err();
        assert!(
            errores
                .iter()
                .any(|e| e.regla == Regla::ClaveDuplicada && e.linea == Some(5)),
            "{errores:?}"
        );
    }
}

#[test]
fn decide_por_la_version_declarada() {
    assert!(!lee_como_okf_v03(None));
    assert!(!lee_como_okf_v03(Some("0.1")));
    assert!(!lee_como_okf_v03(Some("0.2")));
    assert!(lee_como_okf_v03(Some("0.3")));
    assert!(lee_como_okf_v03(Some("0.4")));
    assert!(lee_como_okf_v03(Some("1.0")));
    // Una versión que no se entiende se lee con las reglas más recientes.
    assert!(lee_como_okf_v03(Some("borrador")));
}
