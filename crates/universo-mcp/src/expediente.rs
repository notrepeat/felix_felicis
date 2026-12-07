//! Herramienta `dossier` (propuesta 16, M3): el expediente de promover un
//! criterio, con lo que está en contra primero. Sólo lee y sólo existe cuando
//! el servidor corre con `--criterio`. Revela títulos y rutas del repositorio,
//! así que exige `include_values: true`, como `search`. Decidir no es del
//! agente: la herramienta sólo informa (P3).
use serde_json::{Map, Value, json};
use universo_okf::{
    expediente::{armar, prueba_posteriores},
    lectura_criterio::grafos_de_repo,
};

pub(crate) fn definicion() -> Value {
    json!({"name": "dossier",
        "description": "Dossier for promoting a criterion of the owner's criterio repository: first the evidence against it (objections, contradicting cases, declared contradictions, similar rivals), then the evidence for it (illustrating cases, reinforcements, projects, subjects), what changes if accepted, and the scrutiny, each result labelled by method (datos, busqueda). Read-only: deciding is the owner's, with the CLI. Discloses repository titles and paths, so it requires include_values:true. The deductive check against the destination rules is in `universo expediente`.",
        "inputSchema": {"type": "object", "properties": {
            "schema": {"type": "string", "const": "felix-mcp-v1"},
            "note": {"type": "string", "minLength": 1, "maxLength": 4096},
            "from": {"type": "string", "minLength": 1, "maxLength": 64},
            "to": {"type": "string", "minLength": 1, "maxLength": 64},
            "include_values": {"type": "boolean", "const": true}},
            "required": ["schema", "note", "include_values"], "additionalProperties": false},
        "annotations": {"readOnlyHint": true, "destructiveHint": false,
            "idempotentHint": true, "openWorldHint": false}})
}

/// (respuesta, es error).
pub(crate) fn ejecutar(argumentos: &Map<String, Value>) -> (Value, bool) {
    let error = |codigo: &str| {
        (
            json!({"schema": "felix-mcp-v1", "status": "error", "code": codigo}),
            true,
        )
    };
    let Some(raiz) = crate::metricas::raiz() else {
        return error("unknown_tool");
    };
    let permitidos = ["schema", "note", "from", "to", "include_values"];
    let texto = |k: &str| argumentos.get(k).and_then(Value::as_str);
    if texto("schema") != Some("felix-mcp-v1")
        || argumentos.keys().any(|k| !permitidos.contains(&k.as_str()))
        || argumentos.get("include_values").and_then(Value::as_bool) != Some(true)
    {
        return error("invalid_tool_arguments");
    }
    let Some(nota) = texto("note").filter(|n| !n.is_empty() && n.len() <= 4096) else {
        return error("invalid_tool_arguments");
    };
    let nota = nota.trim_end_matches(".md");
    for k in ["from", "to"] {
        if argumentos.contains_key(k) && texto(k).is_none_or(|v| v.is_empty() || v.len() > 64) {
            return error("invalid_tool_arguments");
        }
    }
    let repo = match universo_okf::criterio::RepoCriterio::cargar(raiz) {
        Ok(repo) => repo,
        Err(e) => return error(e.codigo()),
    };
    let origen = match repo.universo(texto("from")) {
        Ok(u) => u.nombre.clone(),
        Err(e) => return error(e.codigo()),
    };
    let destino = texto("to").map(str::to_string).or_else(|| {
        if origen != "vigente" && repo.universos.contains_key("vigente") {
            Some("vigente".into())
        } else {
            repo.universos
                .values()
                .find(|u| !u.escritura_agentes && u.nombre != origen)
                .map(|u| u.nombre.clone())
        }
    });
    let universos = grafos_de_repo(&repo, |_| true);
    let escrutinio = universos
        .iter()
        .find(|(n, _)| *n == origen)
        .and_then(|(_, g)| g.criterio(nota).map(|c| vec![prueba_posteriores(g, c)]))
        .unwrap_or_default();
    match armar(nota, &origen, destino.as_deref(), &universos, escrutinio) {
        Some(e) => (
            json!({"schema": "felix-mcp-v1", "status": "ok", "dossier": e}),
            false,
        ),
        None => error("note_not_found"),
    }
}
