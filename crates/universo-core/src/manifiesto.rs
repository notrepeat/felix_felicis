//! `Manifiesto`: parámetros de instanciación (alfabetos $K_V$, $K_E$,
//! predicados de extensión y layout de disco) y su validación (spec §3.3,
//! entregable 6).

use std::collections::{BTreeMap, BTreeSet};

use crate::path::{LIMITE_SEGMENTO_UTF16, clave_case_ruta, validar_segmento_portable_windows};
use crate::tipos::Sorte;

/// Sortes de nodo reservados por el motor (plan 07: `Retirado`, lápida con
/// identidad; plan 05: `Patrón`, nodo de patrón). Todo manifiesto debe
/// declararlos exactamente una vez.
pub const SORTES_RESERVADOS: [&str; 2] = ["Retirado", "Patrón"];

/// Nombres de predicado reservados para los átomos base del motor; un
/// `DeclPredicado` de extensión no puede reutilizarlos.
pub const PREDICADOS_BASE: [&str; 4] = ["Type", "Edge", "Parent", "HasLab"];

/// Claves de frontmatter que el motor interpreta de forma especial y que
/// ninguna clave de arista o de predicado puede reutilizar.
const CLAVES_FRONTMATTER_RESERVADAS: [&str; 2] = ["type", "title"];

/// El parser de frontmatter acepta esta misma gramática para las claves.
fn clave_frontmatter_valida(clave: &str) -> bool {
    let mut caracteres = clave.chars();
    let Some(primera) = caracteres.next() else {
        return false;
    };
    (primera.is_ascii_alphabetic() || primera == '_')
        && caracteres
            .all(|caracter| caracter.is_ascii_alphanumeric() || matches!(caracter, '_' | '-'))
}

/// Parámetros de instanciación del motor sobre un bundle concreto: los
/// alfabetos $K_V$ (sortes de nodo) y $K_E$ (declaraciones de arista), los
/// predicados de extensión y el layout de disco.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifiesto {
    /// Versión del manifiesto; obligatoria, no vacía.
    pub version: String,
    /// $K_V$: alfabeto de sortes de nodo, incluye los reservados.
    pub sortes_nodo: Vec<Sorte>,
    /// Sorte de nodo → valor de `type:` en disco, cuando difiere del
    /// nombre de la sorte.
    pub sortes_nodo_disco: BTreeMap<Sorte, String>,
    /// `(clave, valor)` de frontmatter que marca un nodo como `Retirado`.
    pub retirado_en_disco: Option<(String, String)>,
    /// $K_E$: declaraciones de arista, en el orden canónico de escritura.
    pub aristas: Vec<DeclArista>,
    /// Predicados de extensión declarados por la instanciación.
    pub predicados: Vec<DeclPredicado>,
    /// Layout de disco del bundle.
    pub layout: Layout,
}

/// Declaración de un tipo de arista. `clave` ES el tipo de arista (D5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclArista {
    /// Clave de la arista; también su tipo ($K_E$).
    pub clave: String,
    /// Si es simétrica: no puede tener `inversa`.
    pub simetrica: bool,
    /// Clave de la arista inversa recíproca, si la hay.
    pub inversa: Option<String>,
    /// Clave del campo de destino, para la forma de lista de mappings.
    pub destino: Option<String>,
    /// Clave del campo de etiqueta, para la forma de lista de mappings.
    pub etiqueta: Option<String>,
}

/// Declaración de un predicado de extensión: atributo unario de nodo con
/// dominio cerrado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclPredicado {
    /// Nombre del predicado tal como aparece en los átomos `Ext`.
    pub nombre: String,
    /// Clave de frontmatter que lo declara en disco.
    pub clave: String,
    /// Dominio cerrado de constantes admitidas.
    pub dominio: BTreeSet<String>,
    /// Orden total declarado del dominio (de menor a mayor), o vacío si el
    /// predicado no es ordenado. Si no está vacío es una permutación del
    /// dominio y habilita las comparaciones `<`, `<=`, `>`, `>=`.
    pub orden: Vec<String>,
    /// `true`: un nodo puede tener varios valores del dominio a la vez (lista
    /// en el frontmatter); cada valor es un átomo `Ext`. Incompatible con
    /// `orden`.
    pub multivalor: bool,
    /// `true`: valores fecha ISO `AAAA-MM-DD` (dominio abierto, `dominio`
    /// vacío), comparables cronológicamente con `<`, `<=`, `>`, `>=`.
    pub fecha: bool,
}

/// `AAAA-MM-DD` con mes y día válidos (años bisiestos incluidos).
pub fn es_fecha_iso(valor: &str) -> bool {
    let b = valor.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digitos = |r: std::ops::Range<usize>| -> Option<u32> {
        valor
            .get(r)
            .filter(|t| t.bytes().all(|c| c.is_ascii_digit()))?
            .parse()
            .ok()
    };
    let (Some(anio), Some(mes), Some(dia)) = (digitos(0..4), digitos(5..7), digitos(8..10)) else {
        return false;
    };
    let bisiesto = anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0);
    let dias = match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bisiesto => 29,
        2 => 28,
        _ => return false,
    };
    (1..=dias).contains(&dia)
}

impl DeclPredicado {
    /// Si `valor` es admisible: fecha ISO válida o constante del dominio.
    pub fn admite(&self, valor: &str) -> bool {
        if self.fecha {
            es_fecha_iso(valor)
        } else {
            self.dominio.contains(valor)
        }
    }

    /// Si admite comparaciones de orden (`orden` declarado o fecha).
    pub fn es_comparable(&self) -> bool {
        self.fecha || !self.orden.is_empty()
    }

    /// Compara dos valores admisibles según el orden del predicado.
    pub fn comparar(&self, a: &str, b: &str) -> Option<std::cmp::Ordering> {
        if self.fecha {
            (es_fecha_iso(a) && es_fecha_iso(b)).then(|| a.cmp(b))
        } else {
            Some(self.rango(a)?.cmp(&self.rango(b)?))
        }
    }
    /// Posición de `valor` en el orden declarado; `None` si el predicado no
    /// es ordenado o el valor no está en el dominio.
    pub fn rango(&self, valor: &str) -> Option<usize> {
        self.orden.iter().position(|v| v == valor)
    }
}

/// Cabezas de fórmula reservadas para comparaciones; ningún predicado de
/// extensión puede llamarse así.
pub const FORMAS_COMPARACION: [&str; 4] = ["<", "<=", ">", ">="];

/// Layout de disco del bundle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Directorios del bundle que el motor recorre. Deben ser únicos y no
    /// pueden contenerse unos a otros por componentes.
    pub directorios: Vec<String>,
    /// Subconjunto de `directorios` (o subrutas suyas) sin nodo $\iota$
    /// implícito.
    pub sin_iota: Vec<String>,
    /// Rutas ignoradas por el motor.
    pub ignorados: Vec<String>,
    /// Clave optativa de frontmatter cuyo escalar declara el `BundlePath`
    /// lógico del padre; una cadena vacía declara una raíz explícita.
    pub parent_key: Option<String>,
    /// OKF v0.3 §4.1: `title` es opcional. Con `true`, una nota sin `title`
    /// toma como etiqueta λ el nombre de su archivo, y al escribirla no se
    /// agrega `title` si la etiqueta es ese nombre. Por omisión, `false`:
    /// `title` es obligatorio en un universo de Felix.
    pub titulo_opcional: bool,
    /// OKF v0.3 §6: escribir las aristas como rutas desde la raíz del bundle
    /// (`"/n/x.md"`), que cualquier consumidor OKF ve como enlaces, en vez de
    /// `"[[x]]"`. Se leen las dos formas en cualquier caso.
    pub aristas_como_rutas: bool,
}

/// Motivo de rechazo de un `Manifiesto` por `validar`.
///
/// Este enum público es exhaustivo; agregar variantes puede requerir cambios
/// en `match` exhaustivos de consumidores. El crate sigue en pre-1.0.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ErrorManifiesto {
    /// `version` está vacía.
    VersionVacia,
    /// Falta un sorte reservado (`Retirado`, `Patrón`) en `sortes_nodo`.
    ReservadoAusente(String),
    /// Un sorte reservado aparece más de una vez en `sortes_nodo`.
    ReservadoDuplicado(String),
    /// Una sorte de nodo aparece más de una vez en `sortes_nodo`.
    SorteDuplicado(String),
    /// Una clave de arista aparece más de una vez en `aristas`.
    AristaDuplicada(String),
    /// Un nombre aparece a la vez en $K_V$ y en $K_E$.
    SorteEnAmbosAlfabetos(String),
    /// Una arista simétrica declara `inversa`.
    SimetricaConInversa(String),
    /// `inversa` nombra una clave de arista no declarada.
    InversaDesconocida(String),
    /// `inversa` nombra la propia clave de la arista.
    InversaASiMisma(String),
    /// La arista destino de `inversa` no apunta de vuelta a la original.
    InversaNoReciproca(String),
    /// `etiqueta` declarada sin `destino`.
    EtiquetaSinDestino(String),
    /// `destino` declarada sin `etiqueta`: el cargador lee las listas de
    /// mappings como pares (destino, etiqueta); una forma de mapping sin
    /// campo de etiqueta queda indefinida en v1.
    DestinoSinEtiqueta(String),
    /// Un predicado usa un nombre de `PREDICADOS_BASE`.
    PredicadoReservado(String),
    /// Un nombre de predicado aparece más de una vez.
    PredicadoDuplicado(String),
    /// El `orden` de un predicado no es una permutación de su dominio.
    OrdenInvalido(String),
    /// Un predicado declara a la vez `orden` y `multivalor`.
    OrdenMultivalor(String),
    /// Un predicado fecha declara dominio, orden o multivalor.
    FechaInvalida(String),
    /// El dominio de un predicado está vacío.
    DominioVacio(String),
    /// Una clave de arista o de predicado coincide con `type`, `title` o
    /// la clave de `retirado_en_disco`.
    ClaveReservada(String),
    /// Dos declaraciones (arista o predicado) comparten la misma clave.
    ClaveDuplicada(String),
    /// Una entrada de `sin_iota` no está contenida en `directorios`.
    SinIotaFueraDeLayout(String),
    /// `directorios` contiene la misma ruta más de una vez.
    DirectoriosDuplicados,
    /// Una ruta de `directorios` está contenida en otra ruta declarada.
    DirectoriosSolapados,
    /// `directorios` está vacío.
    DirectoriosVacio,
    /// Alguna ruta de `layout.directorios` no es relativa o portable.
    DirectoriosRutaInvalida,
    /// Alguna ruta de `layout.sin_iota` no es relativa o portable.
    SinIotaRutaInvalida,
    /// Algún nombre de `layout.ignorados` no es portable o contiene separadores.
    IgnoradosRutaInvalida,
    /// `layout.parent_key` se declaró vacío.
    ParentKeyVacia,
    /// `layout.parent_key` no coincide con la gramática de claves frontmatter.
    ParentKeyInvalida,
    /// Un valor de `sortes_nodo_disco` coincide con el nombre de otro
    /// sorte de `sortes_nodo` distinto de su propia clave.
    AliasDeDiscoColisiona(String),
    /// Una clave de `sortes_nodo_disco` no está declarada en `sortes_nodo`.
    AliasDeSorteDesconocida(String),
    /// Un nombre de sorte, clave de arista, nombre o clave de predicado,
    /// constante de dominio, o alias de disco no es válido: está vacío o
    /// contiene un blanco, un carácter de control, o uno de
    /// `, ( ) " \ # → : [ ]`.
    NombreInvalido(String),
}

impl std::fmt::Display for ErrorManifiesto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorManifiesto::VersionVacia => write!(f, "la versión del manifiesto está vacía"),
            ErrorManifiesto::ReservadoAusente(s) => {
                write!(f, "falta el sorte reservado {s:?} en sortes_nodo")
            }
            ErrorManifiesto::ReservadoDuplicado(s) => {
                write!(f, "el sorte reservado {s:?} está duplicado en sortes_nodo")
            }
            ErrorManifiesto::SorteDuplicado(s) => {
                write!(f, "el sorte de nodo {s:?} está duplicado")
            }
            ErrorManifiesto::AristaDuplicada(c) => {
                write!(f, "la clave de arista {c:?} está duplicada")
            }
            ErrorManifiesto::SorteEnAmbosAlfabetos(n) => {
                write!(f, "{n:?} es a la vez sorte de nodo y clave de arista")
            }
            ErrorManifiesto::SimetricaConInversa(c) => {
                write!(f, "la arista simétrica {c:?} declara una inversa")
            }
            ErrorManifiesto::InversaDesconocida(c) => {
                write!(f, "la inversa {c:?} no está declarada")
            }
            ErrorManifiesto::InversaASiMisma(c) => {
                write!(f, "la arista {c:?} declara su propia clave como inversa")
            }
            ErrorManifiesto::InversaNoReciproca(c) => {
                write!(f, "la inversa de {c:?} no es recíproca")
            }
            ErrorManifiesto::EtiquetaSinDestino(c) => {
                write!(f, "la arista {c:?} declara etiqueta sin destino")
            }
            ErrorManifiesto::DestinoSinEtiqueta(c) => {
                write!(f, "la arista {c:?} declara destino sin etiqueta")
            }
            ErrorManifiesto::PredicadoReservado(n) => {
                write!(f, "{n:?} es un nombre de predicado base reservado")
            }
            ErrorManifiesto::PredicadoDuplicado(n) => {
                write!(f, "el predicado {n:?} está duplicado")
            }
            ErrorManifiesto::FechaInvalida(n) => {
                write!(
                    f,
                    "el predicado fecha {n:?} no admite dominio, orden ni multivalor"
                )
            }
            ErrorManifiesto::OrdenMultivalor(n) => {
                write!(
                    f,
                    "el predicado {n:?} no puede ser a la vez ordenado y multivalor"
                )
            }
            ErrorManifiesto::OrdenInvalido(n) => {
                write!(
                    f,
                    "el orden del predicado {n:?} no es una permutación de su dominio"
                )
            }
            ErrorManifiesto::DominioVacio(n) => {
                write!(f, "el predicado {n:?} tiene el dominio vacío")
            }
            ErrorManifiesto::ClaveReservada(c) => {
                write!(f, "la clave {c:?} está reservada por el frontmatter")
            }
            ErrorManifiesto::ClaveDuplicada(c) => {
                write!(f, "la clave {c:?} está duplicada entre declaraciones")
            }
            ErrorManifiesto::SinIotaFueraDeLayout(p) => {
                write!(f, "{p:?} en sin_iota no está contenido en directorios")
            }
            ErrorManifiesto::DirectoriosDuplicados => {
                write!(f, "layout.directorios contiene rutas duplicadas")
            }
            ErrorManifiesto::DirectoriosSolapados => {
                write!(f, "layout.directorios contiene rutas solapadas")
            }
            ErrorManifiesto::DirectoriosVacio => write!(f, "layout.directorios está vacío"),
            ErrorManifiesto::DirectoriosRutaInvalida => {
                write!(f, "layout.directorios contiene una ruta no portable")
            }
            ErrorManifiesto::SinIotaRutaInvalida => {
                write!(f, "layout.sin_iota contiene una ruta no portable")
            }
            ErrorManifiesto::IgnoradosRutaInvalida => {
                write!(f, "layout.ignorados contiene un nombre no portable")
            }
            ErrorManifiesto::ParentKeyVacia => write!(f, "layout.parent_key está vacío"),
            ErrorManifiesto::ParentKeyInvalida => {
                write!(f, "layout.parent_key no es una clave frontmatter válida")
            }
            ErrorManifiesto::AliasDeDiscoColisiona(v) => write!(
                f,
                "el alias de disco {v:?} coincide con el nombre de otro sorte declarado"
            ),
            ErrorManifiesto::AliasDeSorteDesconocida(s) => write!(
                f,
                "sortes_nodo_disco declara un alias para la sorte desconocida {s:?}"
            ),
            ErrorManifiesto::NombreInvalido(n) => write!(
                f,
                "{n:?} no es un nombre válido: no puede estar vacío ni contener un blanco, \
                 un carácter de control, o uno de `, ( ) \" \\ # → : [ ]`"
            ),
        }
    }
}

impl std::error::Error for ErrorManifiesto {}

fn ruta_layout_portable(ruta: &str, permite_directorios: bool) -> bool {
    if ruta.is_empty() || ruta.starts_with('/') || ruta.contains('\\') {
        return false;
    }
    if !permite_directorios && ruta.contains('/') {
        return false;
    }
    ruta.split('/').all(|segmento| {
        !segmento.is_empty()
            && segmento != "."
            && segmento != ".."
            && validar_segmento_portable_windows(segmento, LIMITE_SEGMENTO_UTF16).is_ok()
    })
}

/// `true` si `nombre` está vacío o contiene un blanco, un carácter de
/// control, o uno de `, ( ) " \ # → : [ ]`: cualquiera de esos caracteres
/// rompería el texto canónico de un átomo (`Nombre(sujeto, constante)`) o
/// el id de una arista (`origen→destino#sorte#ordinal`).
fn nombre_invalido(nombre: &str) -> bool {
    nombre.is_empty()
        || nombre.chars().any(|c| {
            c.is_whitespace()
                || c.is_control()
                || matches!(
                    c,
                    ',' | '(' | ')' | '"' | '\\' | '#' | '→' | ':' | '[' | ']'
                )
        })
}

#[derive(Default)]
struct ConflictosDirectorios {
    duplicados: bool,
    solapados: bool,
}

/// El separador ordena antes que cualquier otro byte: así, una ruta seguida
/// por `/` queda antes que sus hermanos (`a/x` antes que `a-`) y el primer
/// descendiente de cualquier ruta es su vecino inmediato en el índice.
fn clave_byte_ruta(byte: u8) -> u16 {
    if byte == b'/' { 0 } else { u16::from(byte) + 1 }
}

fn comparar_rutas(a: &str, b: &str) -> std::cmp::Ordering {
    a.bytes()
        .map(clave_byte_ruta)
        .cmp(b.bytes().map(clave_byte_ruta))
}

fn rutas_solapadas(a: &str, b: &str) -> bool {
    let es_ancestro = |posible_ancestro: &str, posible_descendiente: &str| {
        posible_descendiente
            .strip_prefix(posible_ancestro)
            .is_some_and(|resto| resto.starts_with('/'))
    };
    es_ancestro(a, b) || es_ancestro(b, a)
}

/// Índice compacto de rutas declaradas. Retiene solo una referencia prestada
/// por ruta; las búsquedas estrechan un intervalo ordenado por byte, sin nodos
/// por byte ni materializar prefijos.
struct IndiceRutas<'a> {
    rutas: Vec<&'a str>,
    conflictos: ConflictosDirectorios,
}

impl<'a> IndiceRutas<'a> {
    fn nuevo(directorios: &'a [String], mut observar_comparacion: impl FnMut()) -> Self {
        let mut rutas: Vec<&str> = directorios.iter().map(String::as_str).collect();
        rutas.sort_unstable_by(|a, b| {
            observar_comparacion();
            comparar_rutas(a, b)
        });

        let mut conflictos = ConflictosDirectorios::default();
        for par in rutas.windows(2) {
            conflictos.duplicados |= par[0] == par[1];
            conflictos.solapados |= rutas_solapadas(par[0], par[1]);
        }
        let mut rutas_case: Vec<String> = directorios
            .iter()
            .map(|ruta| clave_case_ruta(ruta))
            .collect();
        rutas_case.sort_unstable_by(|a, b| {
            observar_comparacion();
            comparar_rutas(a, b)
        });
        for par in rutas_case.windows(2) {
            conflictos.duplicados |= par[0] == par[1];
            conflictos.solapados |= rutas_solapadas(&par[0], &par[1]);
        }

        Self { rutas, conflictos }
    }

    fn contiene_prefijo_de(&self, ruta: &str, mut observar_comparacion: impl FnMut()) -> bool {
        let bytes = ruta.as_bytes();
        let mut inicio = 0;
        let mut fin = self.rutas.len();

        for (indice, &byte) in bytes.iter().enumerate() {
            // En el intervalo actual todas las rutas comparten los bytes ya
            // recorridos; la más corta termina aquí si la ruta está declarada.
            if byte == b'/' && inicio < fin && self.rutas[inicio].len() == indice {
                return true;
            }

            let intervalo = &self.rutas[inicio..fin];
            let desplazamiento = intervalo.partition_point(|candidato| {
                observar_comparacion();
                candidato
                    .as_bytes()
                    .get(indice)
                    .copied()
                    .map(clave_byte_ruta)
                    < Some(clave_byte_ruta(byte))
            });
            inicio += desplazamiento;
            let intervalo = &self.rutas[inicio..fin];
            let cantidad_iguales = intervalo.partition_point(|candidato| {
                observar_comparacion();
                candidato.as_bytes().get(indice).copied() == Some(byte)
            });
            fin = inicio + cantidad_iguales;

            if inicio == fin {
                return false;
            }
        }

        inicio < fin && self.rutas[inicio].len() == bytes.len()
    }
}

impl Manifiesto {
    /// Valida el manifiesto, acumulando todos los errores encontrados en
    /// vez de detenerse en el primero.
    pub fn validar(&self) -> Result<(), Vec<ErrorManifiesto>> {
        let mut errores = Vec::new();

        if self.version.is_empty() {
            errores.push(ErrorManifiesto::VersionVacia);
        }

        for reservado in SORTES_RESERVADOS {
            let apariciones = self
                .sortes_nodo
                .iter()
                .filter(|s| s.como_str() == reservado)
                .count();
            if apariciones == 0 {
                errores.push(ErrorManifiesto::ReservadoAusente(reservado.to_string()));
            } else if apariciones > 1 {
                errores.push(ErrorManifiesto::ReservadoDuplicado(reservado.to_string()));
            }
        }

        let mut vistos_nodo: BTreeSet<&str> = BTreeSet::new();
        let mut reportados_nodo: BTreeSet<&str> = BTreeSet::new();
        for s in &self.sortes_nodo {
            if !vistos_nodo.insert(s.como_str()) && reportados_nodo.insert(s.como_str()) {
                errores.push(ErrorManifiesto::SorteDuplicado(s.como_str().to_string()));
            }
        }

        let mut vistas_arista: BTreeSet<&str> = BTreeSet::new();
        let mut reportadas_arista: BTreeSet<&str> = BTreeSet::new();
        let mut primera_arista_por_clave: BTreeMap<&str, &DeclArista> = BTreeMap::new();
        for a in &self.aristas {
            if !vistas_arista.insert(&a.clave) && reportadas_arista.insert(&a.clave) {
                errores.push(ErrorManifiesto::AristaDuplicada(a.clave.clone()));
            }
            primera_arista_por_clave
                .entry(a.clave.as_str())
                .or_insert(a);
        }

        let mut reportados_ambos: BTreeSet<&str> = BTreeSet::new();
        for s in &self.sortes_nodo {
            if primera_arista_por_clave.contains_key(s.como_str())
                && reportados_ambos.insert(s.como_str())
            {
                errores.push(ErrorManifiesto::SorteEnAmbosAlfabetos(
                    s.como_str().to_string(),
                ));
            }
        }

        for a in &self.aristas {
            if a.simetrica && a.inversa.is_some() {
                errores.push(ErrorManifiesto::SimetricaConInversa(a.clave.clone()));
            }
            if let Some(inversa) = &a.inversa {
                if inversa == &a.clave {
                    errores.push(ErrorManifiesto::InversaASiMisma(a.clave.clone()));
                } else if let Some(destino) = primera_arista_por_clave.get(inversa.as_str()) {
                    if destino.inversa.as_deref() != Some(a.clave.as_str()) {
                        errores.push(ErrorManifiesto::InversaNoReciproca(a.clave.clone()));
                    }
                } else {
                    errores.push(ErrorManifiesto::InversaDesconocida(inversa.clone()));
                }
            }
            if a.etiqueta.is_some() && a.destino.is_none() {
                errores.push(ErrorManifiesto::EtiquetaSinDestino(a.clave.clone()));
            }
            if a.destino.is_some() && a.etiqueta.is_none() {
                errores.push(ErrorManifiesto::DestinoSinEtiqueta(a.clave.clone()));
            }
        }

        let mut vistos_predicado: BTreeSet<&str> = BTreeSet::new();
        let mut reportados_predicado: BTreeSet<&str> = BTreeSet::new();
        for p in &self.predicados {
            if PREDICADOS_BASE.contains(&p.nombre.as_str())
                || FORMAS_COMPARACION.contains(&p.nombre.as_str())
            {
                errores.push(ErrorManifiesto::PredicadoReservado(p.nombre.clone()));
            }
            if !p.orden.is_empty() && p.multivalor {
                errores.push(ErrorManifiesto::OrdenMultivalor(p.nombre.clone()));
            }
            if !p.orden.is_empty() {
                let unicos: BTreeSet<&String> = p.orden.iter().collect();
                if unicos.len() != p.orden.len()
                    || p.orden.len() != p.dominio.len()
                    || p.orden.iter().any(|v| !p.dominio.contains(v))
                {
                    errores.push(ErrorManifiesto::OrdenInvalido(p.nombre.clone()));
                }
            }
            if !vistos_predicado.insert(&p.nombre) && reportados_predicado.insert(&p.nombre) {
                errores.push(ErrorManifiesto::PredicadoDuplicado(p.nombre.clone()));
            }
            if p.fecha {
                if !p.dominio.is_empty() || !p.orden.is_empty() || p.multivalor {
                    errores.push(ErrorManifiesto::FechaInvalida(p.nombre.clone()));
                }
            } else if p.dominio.is_empty() {
                errores.push(ErrorManifiesto::DominioVacio(p.nombre.clone()));
            }
        }

        let clave_retirado = self
            .retirado_en_disco
            .as_ref()
            .map(|(clave, _)| clave.as_str());
        let mut reportadas_reservadas: BTreeSet<&str> = BTreeSet::new();
        let claves_declaradas = self
            .aristas
            .iter()
            .map(|a| a.clave.as_str())
            .chain(self.predicados.iter().map(|p| p.clave.as_str()))
            .chain(self.layout.parent_key.as_deref());
        for clave in claves_declaradas {
            let es_reservada =
                CLAVES_FRONTMATTER_RESERVADAS.contains(&clave) || clave_retirado == Some(clave);
            if es_reservada && reportadas_reservadas.insert(clave) {
                errores.push(ErrorManifiesto::ClaveReservada(clave.to_string()));
            }
        }

        let mut vistas_clave: BTreeSet<&str> = BTreeSet::new();
        let mut reportadas_clave: BTreeSet<&str> = BTreeSet::new();
        let todas_las_claves = self
            .aristas
            .iter()
            .map(|a| a.clave.as_str())
            .chain(self.predicados.iter().map(|p| p.clave.as_str()))
            .chain(self.layout.parent_key.as_deref());
        for clave in todas_las_claves {
            if !vistas_clave.insert(clave) && reportadas_clave.insert(clave) {
                errores.push(ErrorManifiesto::ClaveDuplicada(clave.to_string()));
            }
        }

        let indice_directorios = IndiceRutas::nuevo(&self.layout.directorios, || {});
        if self
            .layout
            .directorios
            .iter()
            .any(|ruta| !ruta_layout_portable(ruta, true))
        {
            errores.push(ErrorManifiesto::DirectoriosRutaInvalida);
        }
        if self
            .layout
            .ignorados
            .iter()
            .any(|nombre| !ruta_layout_portable(nombre, false))
        {
            errores.push(ErrorManifiesto::IgnoradosRutaInvalida);
        }
        let mut sin_iota_ruta_invalida = false;
        for entrada in &self.layout.sin_iota {
            if !ruta_layout_portable(entrada, true) {
                sin_iota_ruta_invalida = true;
                continue;
            }
            let contenido = indice_directorios.contiene_prefijo_de(entrada, || {});
            if !contenido {
                errores.push(ErrorManifiesto::SinIotaFueraDeLayout(entrada.clone()));
            }
        }
        if sin_iota_ruta_invalida {
            errores.push(ErrorManifiesto::SinIotaRutaInvalida);
        }

        if indice_directorios.conflictos.duplicados {
            errores.push(ErrorManifiesto::DirectoriosDuplicados);
        }
        if indice_directorios.conflictos.solapados {
            errores.push(ErrorManifiesto::DirectoriosSolapados);
        }

        if self.layout.directorios.is_empty() {
            errores.push(ErrorManifiesto::DirectoriosVacio);
        }
        if self.layout.parent_key.as_deref() == Some("") {
            errores.push(ErrorManifiesto::ParentKeyVacia);
        } else if self
            .layout
            .parent_key
            .as_deref()
            .is_some_and(|clave| !clave_frontmatter_valida(clave))
        {
            errores.push(ErrorManifiesto::ParentKeyInvalida);
        }

        let mut reportados_alias_colision: BTreeSet<&str> = BTreeSet::new();
        for (sorte, valor) in &self.sortes_nodo_disco {
            if !vistos_nodo.contains(sorte.como_str()) {
                errores.push(ErrorManifiesto::AliasDeSorteDesconocida(
                    sorte.como_str().to_string(),
                ));
            }
            let colisiona = valor != sorte.como_str() && vistos_nodo.contains(valor.as_str());
            if colisiona && reportados_alias_colision.insert(valor.as_str()) {
                errores.push(ErrorManifiesto::AliasDeDiscoColisiona(valor.clone()));
            }
        }

        let mut nombres_a_validar: Vec<&str> = Vec::new();
        for s in &self.sortes_nodo {
            nombres_a_validar.push(s.como_str());
        }
        for a in &self.aristas {
            nombres_a_validar.push(a.clave.as_str());
        }
        for p in &self.predicados {
            nombres_a_validar.push(p.nombre.as_str());
            nombres_a_validar.push(p.clave.as_str());
            for c in &p.dominio {
                nombres_a_validar.push(c.as_str());
            }
        }
        for v in self.sortes_nodo_disco.values() {
            nombres_a_validar.push(v.as_str());
        }
        if let Some(parent_key) = self.layout.parent_key.as_deref() {
            if !parent_key.is_empty() {
                nombres_a_validar.push(parent_key);
            }
        }
        let mut reportados_nombre: BTreeSet<&str> = BTreeSet::new();
        for nombre in nombres_a_validar {
            if nombre_invalido(nombre) && reportados_nombre.insert(nombre) {
                errores.push(ErrorManifiesto::NombreInvalido(nombre.to_string()));
            }
        }

        if errores.is_empty() {
            Ok(())
        } else {
            Err(errores)
        }
    }

    /// `true` si `sorte` está declarada en `sortes_nodo` ($K_V$).
    pub fn es_sorte_nodo(&self, sorte: &Sorte) -> bool {
        self.sortes_nodo.contains(sorte)
    }

    /// `true` si `clave` está declarada como clave de arista ($K_E$).
    pub fn es_sorte_arista(&self, clave: &str) -> bool {
        self.aristas.iter().any(|a| a.clave == clave)
    }

    /// Declaración de la arista de clave `clave`, si existe.
    pub fn arista(&self, clave: &str) -> Option<&DeclArista> {
        self.aristas.iter().find(|a| a.clave == clave)
    }

    /// Declaración del predicado de nombre `nombre`, si existe.
    pub fn predicado(&self, nombre: &str) -> Option<&DeclPredicado> {
        self.predicados.iter().find(|p| p.nombre == nombre)
    }

    /// Declaración del predicado cuya clave de frontmatter es `clave`, si
    /// existe.
    pub fn predicado_por_clave(&self, clave: &str) -> Option<&DeclPredicado> {
        self.predicados.iter().find(|p| p.clave == clave)
    }

    /// Sorte de nodo correspondiente a un valor de `type:` en disco: si
    /// `valor` es un alias declarado en `sortes_nodo_disco`, devuelve la
    /// sorte que lo tiene como alias; si no, y `valor` nombra una sorte
    /// declarada, la devuelve tal cual; si no, `None`.
    pub fn sorte_desde_disco(&self, valor: &str) -> Option<Sorte> {
        if let Some((sorte, _)) = self
            .sortes_nodo_disco
            .iter()
            .find(|(_, v)| v.as_str() == valor)
        {
            return Some(sorte.clone());
        }
        self.sortes_nodo
            .iter()
            .find(|s| s.como_str() == valor)
            .cloned()
    }

    /// Valor de `type:` en disco para `sorte`: su alias si lo tiene, si no
    /// el propio nombre de la sorte.
    pub fn sorte_a_disco<'a>(&'a self, sorte: &'a Sorte) -> &'a str {
        self.sortes_nodo_disco
            .get(sorte)
            .map(String::as_str)
            .unwrap_or_else(|| sorte.como_str())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn base() -> Manifiesto {
        Manifiesto {
            version: "test/1".into(),
            sortes_nodo: vec![
                Sorte::nuevo("a"),
                Sorte::nuevo("Retirado"),
                Sorte::nuevo("Patrón"),
            ],
            sortes_nodo_disco: Default::default(),
            retirado_en_disco: None,
            aristas: vec![
                DeclArista {
                    clave: "rel".into(),
                    simetrica: true,
                    inversa: None,
                    destino: None,
                    etiqueta: None,
                },
                DeclArista {
                    clave: "sub".into(),
                    simetrica: false,
                    inversa: Some("sup".into()),
                    destino: None,
                    etiqueta: None,
                },
                DeclArista {
                    clave: "sup".into(),
                    simetrica: false,
                    inversa: Some("sub".into()),
                    destino: None,
                    etiqueta: None,
                },
            ],
            predicados: vec![DeclPredicado {
                nombre: "Nivel".into(),
                clave: "nivel".into(),
                dominio: ["bajo", "alto"].into_iter().map(String::from).collect(),
                orden: Vec::new(),
                multivalor: false,
                fecha: false,
            }],
            layout: Layout {
                directorios: vec!["n".into()],
                sin_iota: vec![],
                ignorados: vec!["log.md".into()],
                parent_key: None,
                titulo_opcional: false,
                aristas_como_rutas: false,
            },
        }
    }

    #[test]
    fn manifiesto_valido_pasa() {
        base().validar().unwrap();
    }

    #[test]
    fn rechaza_version_vacia() {
        let mut m = base();
        m.version.clear();
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::VersionVacia)
        );
    }
    #[test]
    fn rechaza_sorte_reservado_ausente() {
        let mut m = base();
        m.sortes_nodo.retain(|s| s.como_str() != "Patrón");
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::ReservadoAusente("Patrón".into()))
        );
    }
    #[test]
    fn rechaza_kv_y_ke_no_disjuntos() {
        let mut m = base();
        m.sortes_nodo.push(Sorte::nuevo("rel"));
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::SorteEnAmbosAlfabetos("rel".into()))
        );
    }
    #[test]
    fn rechaza_inversa_no_reciproca() {
        let mut m = base();
        m.aristas[2].inversa = None;
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::InversaNoReciproca("sub".into()))
        );
    }
    #[test]
    fn rechaza_simetrica_con_inversa() {
        let mut m = base();
        m.aristas[0].inversa = Some("sub".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::SimetricaConInversa("rel".into()))
        );
    }
    #[test]
    fn rechaza_etiqueta_sin_destino() {
        let mut m = base();
        m.aristas[0].etiqueta = Some("scope".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::EtiquetaSinDestino("rel".into()))
        );
    }
    #[test]
    fn rechaza_destino_sin_etiqueta() {
        let mut m = base();
        m.aristas[0].destino = Some("with".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::DestinoSinEtiqueta("rel".into()))
        );
    }
    #[test]
    fn rechaza_predicado_base_o_dominio_vacio() {
        let mut m = base();
        m.predicados[0].nombre = "Type".into();
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::PredicadoReservado("Type".into()))
        );
        let mut m = base();
        m.predicados[0].dominio.clear();
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::DominioVacio("Nivel".into()))
        );
    }
    #[test]
    fn rechaza_clave_de_frontmatter_en_conflicto() {
        let mut m = base();
        m.predicados[0].clave = "title".into();
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::ClaveReservada("title".into()))
        );
        let mut m = base();
        m.predicados[0].clave = "rel".into();
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::ClaveDuplicada("rel".into()))
        );
    }
    #[test]
    fn rechaza_sin_iota_fuera_de_directorios() {
        let mut m = base();
        m.layout.sin_iota.push("otro".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::SinIotaFueraDeLayout("otro".into()))
        );
    }
    #[test]
    fn validar_sin_iota_consulta_prefijos_segun_componentes_de_ruta() {
        let mut directorios = Vec::new();
        for indice in 0..8192 {
            directorios.push(format!("externo/{indice:04}"));
        }
        directorios.push("root".into());
        directorios.push("root/".into());
        let indice = IndiceRutas::nuevo(&directorios, || {});

        assert!(!indice.contiene_prefijo_de("raiz/sub/hoja", || {}));
        assert!(indice.contiene_prefijo_de("root/sub", || {}));
        assert!(indice.contiene_prefijo_de("root//sub", || {}));
        assert!(!indice.contiene_prefijo_de("rooted/sub", || {}));
    }

    #[test]
    fn consulta_sin_iota_halla_ancestro_aunque_no_sea_el_predecessor() {
        let directorios = ["a".into(), "a/b".into()];
        let indice = IndiceRutas::nuevo(&directorios, || {});
        assert!(indice.contiene_prefijo_de("a/c", || {}));

        let solo_a = ["a".into()];
        let indice = IndiceRutas::nuevo(&solo_a, || {});
        assert!(!indice.contiene_prefijo_de("ab/c", || {}));
        assert!(indice.contiene_prefijo_de("a/bc", || {}));
    }

    #[test]
    fn muchas_rutas_largas_disjuntas_usan_busquedas_logaritmicas() {
        const DIRECTORIOS: usize = 1024;
        let prefijo = std::iter::repeat_n("segmento", 64)
            .collect::<Vec<_>>()
            .join("/");
        let rutas: Vec<String> = (0..DIRECTORIOS)
            .map(|indice| format!("{prefijo}/ruta-{indice:04}"))
            .collect();
        let mut comparaciones_ordenamiento = 0;
        let indice = IndiceRutas::nuevo(&rutas, || comparaciones_ordenamiento += 1);
        assert_eq!(indice.rutas.len(), DIRECTORIOS);
        assert!(comparaciones_ordenamiento < 4 * DIRECTORIOS * 11);

        let consulta = format!("{prefijo}/ruta-z");
        let mut comparaciones_busqueda = 0;
        assert!(!indice.contiene_prefijo_de(&consulta, || comparaciones_busqueda += 1));
        assert!(comparaciones_busqueda <= 2 * consulta.len() * 11);
    }

    #[test]
    fn rechaza_directorios_duplicados_y_solapados_con_errores_redactados() {
        let mut duplicados = base();
        duplicados.layout.directorios = vec!["secreto/ruta".into(), "secreto/ruta".into()];
        let error = duplicados
            .validar()
            .unwrap_err()
            .into_iter()
            .find(|error| *error == ErrorManifiesto::DirectoriosDuplicados)
            .unwrap();
        assert_eq!(
            error.to_string(),
            "layout.directorios contiene rutas duplicadas"
        );
        assert!(!error.to_string().contains("secreto"));

        let mut solapados = base();
        solapados.layout.directorios = vec!["secreto".into(), "secreto/sub".into()];
        let error = solapados
            .validar()
            .unwrap_err()
            .into_iter()
            .find(|error| *error == ErrorManifiesto::DirectoriosSolapados)
            .unwrap();
        assert_eq!(
            error.to_string(),
            "layout.directorios contiene rutas solapadas"
        );
        assert!(!error.to_string().contains("secreto"));
    }

    #[test]
    fn acepta_directorios_disjuntos_con_prefijos_de_nombre_compartidos() {
        let mut m = base();
        m.layout.directorios = vec!["n".into(), "notes".into()];
        m.layout.sin_iota = vec!["n/sub".into()];
        m.validar().unwrap();

        let mut case_insensitive_near_miss = base();
        case_insensitive_near_miss.layout.directorios = vec!["Docs".into(), "docs-extra".into()];
        case_insensitive_near_miss.layout.sin_iota = vec!["Docs/sub".into()];
        case_insensitive_near_miss
            .validar()
            .expect("prefijo de nombre no es solapamiento de componente");
    }

    #[test]
    fn rechaza_duplicados_y_solapamientos_case_insensitive_en_directorios() {
        let mut duplicados = base();
        duplicados.layout.directorios = vec!["Docs".into(), "docs".into()];
        let errores = duplicados.validar().unwrap_err();
        assert!(errores.contains(&ErrorManifiesto::DirectoriosDuplicados));
        assert!(!errores.contains(&ErrorManifiesto::DirectoriosSolapados));

        let mut solapados = base();
        solapados.layout.directorios = vec!["Docs".into(), "docs/sub".into()];
        let errores = solapados.validar().unwrap_err();
        assert!(errores.contains(&ErrorManifiesto::DirectoriosSolapados));
    }

    #[test]
    fn claves_portables_detectan_sigma_final_y_preservan_el_caso_i_con_punto() {
        let mut sigma = base();
        sigma.layout.directorios = vec!["Σ".into(), "ς".into()];
        sigma.layout.sin_iota.clear();
        assert!(
            sigma
                .validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::DirectoriosDuplicados)
        );

        let mut alfa_con_iota = base();
        alfa_con_iota.layout.directorios = vec!["ᾀ".into(), "ᾈ".into()];
        alfa_con_iota.layout.sin_iota.clear();
        assert!(
            alfa_con_iota
                .validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::DirectoriosDuplicados)
        );

        let mut i_con_punto = base();
        i_con_punto.layout.directorios = vec!["İ".into(), "i\u{307}".into()];
        i_con_punto.layout.sin_iota.clear();
        i_con_punto
            .validar()
            .expect("la clave conservadora mantiene este near-miss");
    }

    #[test]
    fn valida_portabilidad_de_cada_campo_de_ruta_del_layout() {
        let mut directorios = base();
        directorios.layout.directorios = vec!["docs/CON.txt".into()];
        let error = directorios.validar().unwrap_err();
        assert!(error.contains(&ErrorManifiesto::DirectoriosRutaInvalida));

        let mut dispositivo_superscript = base();
        dispositivo_superscript.layout.directorios = vec!["docs/LPT³".into()];
        let error = dispositivo_superscript.validar().unwrap_err();
        assert!(error.contains(&ErrorManifiesto::DirectoriosRutaInvalida));

        let mut sin_iota = base();
        sin_iota.layout.sin_iota = vec!["n/com1".into()];
        let error = sin_iota.validar().unwrap_err();
        assert!(error.contains(&ErrorManifiesto::SinIotaRutaInvalida));
        assert!(!error.contains(&ErrorManifiesto::SinIotaFueraDeLayout("n/com1".into())));

        let mut ignorados = base();
        ignorados.layout.ignorados = vec!["bad?/name.md".into()];
        let error = ignorados.validar().unwrap_err();
        assert!(error.contains(&ErrorManifiesto::IgnoradosRutaInvalida));

        let mut validos = base();
        validos.layout.directorios = vec!["docs/COM0".into()];
        validos.layout.sin_iota = vec!["docs/COM0/sub".into()];
        validos.layout.ignorados = vec!["read me.md".into()];
        validos.validar().unwrap();
    }

    #[test]
    fn limita_segmentos_del_layout_a_255_unidades_utf16() {
        let segmento_255 = "a".repeat(255);
        let segmento_256 = "a".repeat(256);
        let astrales_255 = format!("{}a", "😀".repeat(127));
        let astrales_256 = "😀".repeat(128);

        for segmento in [&segmento_255, &astrales_255] {
            for campo in 0..3 {
                let mut manifiesto = base();
                match campo {
                    0 => manifiesto.layout.directorios = vec![format!("docs/{segmento}")],
                    1 => manifiesto.layout.sin_iota = vec![format!("n/{segmento}")],
                    _ => manifiesto.layout.ignorados = vec![segmento.to_string()],
                }
                manifiesto.validar().unwrap();
            }
        }

        for segmento in [&segmento_256, &astrales_256] {
            for (campo, esperado) in [
                (0, ErrorManifiesto::DirectoriosRutaInvalida),
                (1, ErrorManifiesto::SinIotaRutaInvalida),
                (2, ErrorManifiesto::IgnoradosRutaInvalida),
            ] {
                let mut manifiesto = base();
                match campo {
                    0 => manifiesto.layout.directorios = vec![format!("docs/{segmento}")],
                    1 => manifiesto.layout.sin_iota = vec![format!("n/{segmento}")],
                    _ => manifiesto.layout.ignorados = vec![segmento.to_string()],
                }
                let errores = manifiesto.validar().unwrap_err();
                assert!(errores.contains(&esperado), "campo {campo}: {errores:?}");
                if campo == 1 {
                    assert!(
                        !errores.contains(&ErrorManifiesto::SinIotaFueraDeLayout(format!(
                            "n/{segmento}"
                        )))
                    );
                }
            }
        }
    }

    #[test]
    fn detecta_solapamiento_aunque_haya_un_hermano_lexico_entre_ambos() {
        let mut m = base();
        m.layout.directorios = vec!["a".into(), "a-".into(), "a/x".into()];
        m.layout.sin_iota.clear();
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::DirectoriosSolapados)
        );
    }

    #[test]
    fn diez_mil_directorios_repetidos_producen_un_error_estable() {
        let mut m = base();
        m.layout.directorios = vec!["ruta".into(); 10_000];
        let errores = m.validar().unwrap_err();
        assert_eq!(
            errores
                .iter()
                .filter(|error| **error == ErrorManifiesto::DirectoriosDuplicados)
                .count(),
            1
        );
        assert!(errores.contains(&ErrorManifiesto::DirectoriosDuplicados));
        assert!(!errores.contains(&ErrorManifiesto::DirectoriosSolapados));
    }
    #[test]
    fn rechaza_duplicados_y_directorios_vacio() {
        let mut m = base();
        m.sortes_nodo.push(Sorte::nuevo("a"));
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::SorteDuplicado("a".into()))
        );
        let mut m = base();
        m.aristas.push(m.aristas[0].clone());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::AristaDuplicada("rel".into()))
        );
        let mut m = base();
        m.layout.directorios.clear();
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::DirectoriosVacio)
        );
        let mut m = base();
        m.aristas[1].inversa = Some("sub".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::InversaASiMisma("sub".into()))
        );
        let mut m = base();
        m.aristas[1].inversa = Some("nope".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::InversaDesconocida("nope".into()))
        );
    }

    #[test]
    fn indice_de_inversas_preserva_la_primera_declaracion_duplicada() {
        let mut m = base();
        m.aristas[2].inversa = None;
        m.aristas.push(DeclArista {
            clave: "sup".into(),
            simetrica: false,
            inversa: Some("sub".into()),
            destino: None,
            etiqueta: None,
        });

        let errores = m.validar().unwrap_err();
        assert!(errores.contains(&ErrorManifiesto::AristaDuplicada("sup".into())));
        assert!(errores.contains(&ErrorManifiesto::InversaNoReciproca("sub".into())));
    }

    #[test]
    fn valida_muchas_inversas_y_aliases_con_indice() {
        const PARES: usize = 1024;
        let mut m = base();
        for indice in 0..PARES {
            let ida = format!("edge-{indice:04}");
            let vuelta = format!("edge-inverse-{indice:04}");
            m.aristas.push(DeclArista {
                clave: ida.clone(),
                simetrica: false,
                inversa: Some(vuelta.clone()),
                destino: None,
                etiqueta: None,
            });
            m.aristas.push(DeclArista {
                clave: vuelta,
                simetrica: false,
                inversa: Some(ida),
                destino: None,
                etiqueta: None,
            });

            let nombre = format!("tipo-{indice:04}");
            let sorte = Sorte::nuevo(&nombre);
            m.sortes_nodo.push(sorte.clone());
            m.sortes_nodo_disco
                .insert(sorte, format!("disk-{indice:04}"));
        }

        assert_eq!(m.aristas.len(), 3 + PARES * 2);
        assert_eq!(m.sortes_nodo_disco.len(), PARES);
        m.validar().unwrap();
    }

    #[test]
    fn rechaza_alias_de_disco_colisionante() {
        let mut m = base();
        m.sortes_nodo_disco
            .insert(Sorte::nuevo("Patrón"), "a".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::AliasDeDiscoColisiona("a".into()))
        );
    }
    #[test]
    fn rechaza_alias_de_sorte_desconocida() {
        let mut m = base();
        m.sortes_nodo_disco.insert(Sorte::nuevo("zzz"), "z".into());
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::AliasDeSorteDesconocida("zzz".into()))
        );
    }
    #[test]
    fn rechaza_nombres_invalidos() {
        let mut m = base();
        m.sortes_nodo.push(Sorte::nuevo("a b"));
        m.aristas.push(DeclArista {
            clave: "re,l".into(),
            simetrica: false,
            inversa: None,
            destino: None,
            etiqueta: None,
        });
        m.predicados.push(DeclPredicado {
            nombre: "Ni(vel".into(),
            clave: "otro".into(),
            dominio: ["alto, medio"].into_iter().map(String::from).collect(),
            orden: Vec::new(),
            multivalor: false,
            fecha: false,
        });
        let errores = m.validar().unwrap_err();
        for esperado in [
            ErrorManifiesto::NombreInvalido("a b".into()),
            ErrorManifiesto::NombreInvalido("re,l".into()),
            ErrorManifiesto::NombreInvalido("Ni(vel".into()),
            ErrorManifiesto::NombreInvalido("alto, medio".into()),
        ] {
            assert!(
                errores.contains(&esperado),
                "falta {esperado:?} en {errores:?}"
            );
        }
    }
    #[test]
    fn rechaza_reservado_duplicado() {
        let mut m = base();
        m.sortes_nodo.push(Sorte::nuevo("Retirado"));
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::ReservadoDuplicado("Retirado".into()))
        );
    }
    #[test]
    fn rechaza_predicado_duplicado() {
        let mut m = base();
        m.predicados.push(DeclPredicado {
            nombre: "Nivel".into(),
            clave: "nivel2".into(),
            dominio: ["bajo", "alto"].into_iter().map(String::from).collect(),
            orden: Vec::new(),
            multivalor: false,
            fecha: false,
        });
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::PredicadoDuplicado("Nivel".into()))
        );
    }
    #[test]
    fn rechaza_clave_de_retirado_en_disco() {
        let mut m = base();
        m.retirado_en_disco = Some(("nivel".into(), "x".into()));
        assert!(
            m.validar()
                .unwrap_err()
                .contains(&ErrorManifiesto::ClaveReservada("nivel".into()))
        );
    }
    #[test]
    fn consultas() {
        let mut m = base();
        m.sortes_nodo_disco
            .insert(Sorte::nuevo("Patrón"), "pattern".into());
        assert!(m.es_sorte_nodo(&Sorte::nuevo("a")));
        assert!(!m.es_sorte_nodo(&Sorte::nuevo("rel")));
        assert!(m.es_sorte_arista("rel"));
        assert_eq!(m.arista("sub").unwrap().inversa.as_deref(), Some("sup"));
        assert_eq!(m.predicado("Nivel").unwrap().clave, "nivel");
        assert_eq!(m.predicado_por_clave("nivel").unwrap().nombre, "Nivel");
        assert_eq!(m.sorte_desde_disco("a").unwrap().como_str(), "a");
        assert_eq!(m.sorte_desde_disco("pattern").unwrap().como_str(), "Patrón");
        assert_eq!(m.sorte_desde_disco("nope"), None);
        assert_eq!(m.sorte_a_disco(&Sorte::nuevo("Patrón")), "pattern");
        assert_eq!(m.sorte_a_disco(&Sorte::nuevo("a")), "a");
    }
}
