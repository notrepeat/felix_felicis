//! `propose --apply` no reserializa lo que no cambió (OKF v0.3 §4, propuesta
//! 15 nivel 2, I19): las notas que el delta no toca conservan sus bytes, y en
//! la que cambia sólo se reescriben las claves que cambiaron.
use std::{fs, path::Path, process::Command};

const MANIFIESTO: &str = "version = \"conserva/1\"\n[nodos]\nsortes = [\"x\", \"Retirado\", \"Patrón\"]\n[[aristas]]\nclave = \"k\"\n[[predicados]]\nnombre = \"Orden\"\nclave = \"orden\"\ndominio = [\"o1\", \"o2\", \"o3\"]\n[layout]\ndirectorios = [\"n\"]\n";

/// Formato no canónico a propósito: títulos entre comillas, una clave que el
/// motor no administra y la lista en bloque.
const A: &str = "---\ntype: x\ntitle: \"Nota A\"\nx-acme-owner: \"datos\"\norden: o1\nk:\n  - \"[[b]]\"\n---\n\nCuerpo de A.\n";
const B: &str = "---\ntype: x\ntitle: \"Nota B\"\norden: o2\n---\n\nCuerpo de B.\n";

fn universo(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_universo"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn el_apply_conserva_los_bytes_de_lo_que_no_cambia() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    fs::create_dir_all(d.join("bundle/n")).unwrap();
    fs::write(d.join("bundle/n/a.md"), A).unwrap();
    fs::write(d.join("bundle/n/b.md"), B).unwrap();
    fs::write(d.join("manifest.toml"), MANIFIESTO).unwrap();
    fs::write(d.join("invariants.sx"), "(forall ((v N)) (Type v x))\n").unwrap();
    fs::write(
        d.join("delta.json"),
        r#"{"schema":"felix-delta-v1","add":["Orden(n/a, o3)"],"remove":["Orden(n/a, o1)"]}"#,
    )
    .unwrap();
    let ctx = [
        "bundle",
        "--manifiesto",
        "manifest.toml",
        "--invariantes",
        "invariants.sx",
    ];
    let con = |orden: &str, extra: &[&str]| {
        let mut args = vec![orden];
        args.extend_from_slice(&ctx);
        args.extend_from_slice(extra);
        universo(d, &args)
    };
    assert_eq!(con("seal", &[]).0, 0);
    let (_, salida) = con(
        "propose",
        &[
            "--delta",
            "delta.json",
            "--emit-snapshot-token",
            "--format",
            "json",
        ],
    );
    let token = serde_json::from_str::<serde_json::Value>(&salida).unwrap()["snapshot_token"]
        .as_str()
        .unwrap()
        .to_string();
    let (codigo, salida) = con(
        "propose",
        &[
            "--delta",
            "delta.json",
            "--apply",
            "--expect-snapshot",
            &token,
        ],
    );
    assert_eq!(codigo, 0, "{salida}");

    // La nota que el delta no toca queda byte a byte.
    assert_eq!(fs::read_to_string(d.join("bundle/n/b.md")).unwrap(), B);
    // En la que cambia, sólo la línea de `orden`.
    assert_eq!(
        fs::read_to_string(d.join("bundle/n/a.md")).unwrap(),
        A.replace("orden: o1", "orden: o3")
    );
    let (codigo, salida) = con("guard", &[]);
    assert_eq!(codigo, 0, "{salida}");
}
