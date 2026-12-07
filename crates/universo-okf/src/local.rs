//! Estado local de un repositorio de criterio (propuesta 16): `.felix/` en su
//! raíz, ignorado por el `.gitignore` de `init --git`. Guarda la cola del
//! analizador, las marcas de cada sesión y los registros de la escucha y de
//! la revisión. Nada de esto se versiona ni es parte de un universo.
//!
//! Los registros son JSONL de sólo agregar, legibles sólo por su dueño. No
//! llevan texto de la conversación: rutas de notas, conteos y tiempos.
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub const DIR: &str = ".felix";
/// Registro de la vía rápida: una línea por mensaje escuchado.
pub const ESCUCHA: &str = "escucha.jsonl";
/// Registro del analizador: una línea por tramo analizado.
pub const ANALISIS: &str = "analisis.jsonl";
/// Registro de `universo revisar`: una línea por respuesta y por lote.
pub const REVISION: &str = "revision.jsonl";
/// Cola de propuestas del analizador, una por archivo JSON.
pub const COLA: &str = "cola";
/// Marcas de avance del analizador, una por sesión.
pub const MARCAS: &str = "marcas";
/// Vocabulario de la vía rápida (`universo escuchar --indexar`): por título
/// de criterio, situaciones típicas en que aplica. Se puede editar a mano.
pub const VOCABULARIO: &str = "vocabulario.json";
/// Tamaño máximo que se lee de un registro.
const MAX_REGISTRO: u64 = 64 * 1024 * 1024;

pub fn dir(raiz: &Path) -> PathBuf {
    raiz.join(DIR)
}

fn crear_dir(ruta: &Path) -> std::io::Result<()> {
    fs::create_dir_all(ruta)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(ruta, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Un subdirectorio de `.felix/`, creado si falta.
pub fn subdir(raiz: &Path, nombre: &str) -> std::io::Result<PathBuf> {
    let base = dir(raiz);
    crear_dir(&base)?;
    let ruta = base.join(nombre);
    crear_dir(&ruta)?;
    Ok(ruta)
}

/// Escribe `contenido` en `ruta` de forma atómica (temporal y renombrado),
/// legible sólo por su dueño.
pub fn escribir_atomico(ruta: &Path, contenido: &str) -> std::io::Result<()> {
    let tmp = ruta.with_extension(format!("tmp{}", std::process::id()));
    {
        let mut opciones = fs::OpenOptions::new();
        opciones.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opciones.mode(0o600);
        }
        let mut f = opciones.open(&tmp)?;
        f.write_all(contenido.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, ruta)
}

/// Agrega una línea JSON a `.felix/<archivo>`.
pub fn anexar(raiz: &Path, archivo: &str, linea: &Value) -> std::io::Result<()> {
    let base = dir(raiz);
    crear_dir(&base)?;
    let mut opciones = fs::OpenOptions::new();
    opciones.append(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opciones.mode(0o600);
    }
    let mut f = opciones.open(base.join(archivo))?;
    // Una sola escritura por línea: dos procesos no intercalan medias líneas.
    f.write_all(format!("{linea}\n").as_bytes())
}

/// Las líneas JSON válidas de `.felix/<archivo>`; las dañadas se saltan.
pub fn leer(raiz: &Path, archivo: &str) -> Vec<Value> {
    let ruta = dir(raiz).join(archivo);
    match fs::metadata(&ruta) {
        Ok(m) if m.is_file() && m.len() <= MAX_REGISTRO => {}
        _ => return Vec::new(),
    }
    fs::read_to_string(&ruta)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Las entradas de la cola (ruta y contenido), en orden de nombre.
pub fn cola(raiz: &Path) -> Vec<(PathBuf, Value)> {
    let Ok(lectura) = fs::read_dir(dir(raiz).join(COLA)) else {
        return Vec::new();
    };
    let mut entradas: Vec<(PathBuf, Value)> = lectura
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| {
            let texto = fs::read_to_string(&p).ok()?;
            Some((p, serde_json::from_str(&texto).ok()?))
        })
        .collect();
    entradas.sort_by(|a, b| a.0.cmp(&b.0));
    entradas
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn anexa_y_lee_saltando_lineas_dañadas() {
        let d = tempfile::tempdir().unwrap();
        anexar(d.path(), ESCUCHA, &json!({"n": 1})).unwrap();
        fs::write(
            dir(d.path()).join(ESCUCHA),
            format!(
                "{}\n{{roto\n",
                fs::read_to_string(dir(d.path()).join(ESCUCHA))
                    .unwrap()
                    .trim_end()
            ),
        )
        .unwrap();
        anexar(d.path(), ESCUCHA, &json!({"n": 2})).unwrap();
        let lineas = leer(d.path(), ESCUCHA);
        assert_eq!(lineas, vec![json!({"n": 1}), json!({"n": 2})]);
        let cola_dir = subdir(d.path(), COLA).unwrap();
        escribir_atomico(&cola_dir.join("b.json"), "{\"x\":2}").unwrap();
        escribir_atomico(&cola_dir.join("a.json"), "{\"x\":1}").unwrap();
        let c = cola(d.path());
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].1, json!({"x": 1}));
    }
}
