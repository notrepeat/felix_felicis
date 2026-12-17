use crate::{
    dominio::{ESCRITURA, ServerConfig, UniversoMcp, herramientas},
    interfaz::{self, EstadoSkill, Problema, UniversoInfo},
    transporte::Acotado,
    worker,
};
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt, model::*, service::RequestContext};
use serde_json::{Map, Value, json};
use std::{borrow::Cow, sync::Arc};

/// Nombre reservado: `search` con `universe: "todos"` busca en todos.
const TODOS: &str = "todos";

struct Servidor {
    /// Universo por defecto (o el único, con rutas explícitas).
    config: ServerConfig,
    /// Con `--criterio`: cada universo del repositorio; vacío con rutas.
    universos: Vec<UniversoMcp>,
    por_defecto: Option<String>,
    ocupado: Arc<tokio::sync::Semaphore>,
    /// `instructions` de `initialize`, armadas al arrancar.
    instrucciones: String,
}

impl Servidor {
    /// Las definiciones que anuncia `tools/list`: la fuente de la validación
    /// de argumentos y de las `instructions`.
    fn definiciones(&self) -> Vec<Value> {
        let mut definiciones = herramientas(!self.universos.is_empty(), self.escritura());
        if crate::metricas::activa() {
            definiciones.push(crate::metricas::definicion());
            definiciones.push(crate::expediente::definicion());
        }
        definiciones
    }

    /// Problemas de forma de una llamada a una herramienta anunciada, contra
    /// su propia definición. `universe: "todos"` sólo vale en `search`.
    fn problemas(&self, herramienta: &str, argumentos: &Map<String, Value>) -> Vec<Problema> {
        let Some(definicion) = self
            .definiciones()
            .into_iter()
            .find(|d| d["name"] == herramienta)
        else {
            return Vec::new();
        };
        let mut problemas = interfaz::validar(&definicion, argumentos);
        if herramienta != "search"
            && argumentos.get("universe").and_then(Value::as_str) == Some(TODOS)
        {
            problemas.push(Problema {
                campo: "universe".into(),
                problema: "invalid_value",
                esperado: Some("a universe name; \"todos\" is only for search".into()),
            });
        }
        problemas
    }

    fn escritura(&self) -> bool {
        self.universos.iter().any(|u| u.escritura)
    }

    /// Universos sobre los que corre la herramienta, con su nombre si el
    /// servidor tiene varios.
    fn destinos(
        &self,
        herramienta: &str,
        universo: Option<Value>,
    ) -> Result<Vec<(Option<String>, ServerConfig)>, &'static str> {
        let escribe = ESCRITURA.contains(&herramienta);
        if self.universos.is_empty() {
            return match universo {
                None => Ok(vec![(None, self.config.clone())]),
                Some(_) => Err("invalid_tool_arguments"),
            };
        }
        let nombre = match universo {
            None => self.por_defecto.clone().unwrap_or_default(),
            Some(Value::String(nombre)) => nombre,
            Some(_) => return Err("invalid_tool_arguments"),
        };
        if nombre == TODOS {
            if herramienta != "search" {
                return Err("invalid_tool_arguments");
            }
            return Ok(self
                .universos
                .iter()
                .map(|u| (Some(u.nombre.clone()), u.config.clone()))
                .collect());
        }
        let universo = self
            .universos
            .iter()
            .find(|u| u.nombre == nombre)
            .ok_or("universe_not_found")?;
        if escribe && !universo.escritura {
            return Err("universe_read_only");
        }
        Ok(vec![(
            Some(universo.nombre.clone()),
            universo.config.clone(),
        )])
    }
}

fn error(code: &str) -> (Value, bool) {
    (
        json!({"schema":"felix-mcp-v1","status":"error","code":code}),
        true,
    )
}

/// Un `invalid_tool_arguments` que llega de la herramienta (la forma ya pasó
/// la validación) se completa con su pista: el motor rechazó un valor.
fn completar_error(herramienta: &str, value: Value) -> Value {
    if value["code"] == "invalid_tool_arguments" && value.get("problems").is_none() {
        let mut completo = interfaz::error_argumentos(herramienta, &[]);
        if let Some(universo) = value.get("universe") {
            completo["universe"] = universo.clone();
        }
        return completo;
    }
    value
}

/// El código de error de una respuesta, para el registro de uso.
fn codigo(value: &Value, error: bool) -> Option<&str> {
    error.then(|| value["code"].as_str()).flatten()
}

/// Una llamada a la vez: si el worker está ocupado, `server_busy`.
fn turno(
    ocupado: &Arc<tokio::sync::Semaphore>,
    herramienta: &str,
    universo: Option<&str>,
) -> Result<tokio::sync::OwnedSemaphorePermit, ErrorData> {
    Arc::clone(ocupado).try_acquire_owned().map_err(|_| {
        crate::uso::anotar(herramienta, universo, false, Some("server_busy"));
        ErrorData::internal_error("server_busy", None)
    })
}

/// El contenido textual de una respuesta; `response_invalid` si no se puede serializar.
fn texto<T: serde::Serialize>(valor: &T) -> Result<String, ErrorData> {
    serde_json::to_string(valor).map_err(|_| ErrorData::internal_error("response_invalid", None))
}

/// Las definiciones de `tools/list`; `tool_schema_invalid` si alguna no es una `Tool`.
fn a_tools(definiciones: Vec<Value>) -> Result<Vec<Tool>, ErrorData> {
    definiciones
        .into_iter()
        .map(serde_json::from_value)
        .collect::<Result<Vec<Tool>, _>>()
        .map_err(|_| ErrorData::internal_error("tool_schema_invalid", None))
}

fn respuesta(resultado: Result<worker::Respuesta, &'static str>) -> (Value, bool) {
    match resultado {
        Ok(worker::Respuesta {
            resultado: Some(value),
            error: None,
        }) => (value, false),
        Ok(worker::Respuesta {
            error: Some(code), ..
        }) => error(&code),
        Err(code) => error(code),
        _ => error("worker_failed"),
    }
}

/// `search` en todos los universos: une los resultados por puntaje, con el
/// universo de cada uno, y respeta `limit`.
fn unir_busquedas(resultados: Vec<(Option<String>, Value)>, limite: usize) -> Value {
    let mut total = 0;
    let mut coincidencias = Vec::new();
    for (universo, valor) in resultados {
        total += valor["summary"]["total"].as_u64().unwrap_or(0);
        for mut m in valor["matches"].as_array().cloned().unwrap_or_default() {
            m["universe"] = json!(universo);
            coincidencias.push(m);
        }
    }
    coincidencias.sort_by(|a, b| {
        b["score"]
            .as_u64()
            .cmp(&a["score"].as_u64())
            .then_with(|| a["universe"].as_str().cmp(&b["universe"].as_str()))
            .then_with(|| a["path"].as_str().cmp(&b["path"].as_str()))
    });
    coincidencias.truncate(limite);
    json!({"schema":"felix-mcp-v1","tool":"search","status":"ok",
           "summary":{"total":total,"returned":coincidencias.len()},
           "values_included":true,"matches":coincidencias,"persisted":false})
}

impl ServerHandler for Servidor {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_protocol_version(ProtocolVersion::V_2025_11_25)
            .with_instructions(self.instrucciones.clone())
    }
    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Owned(vec![ProtocolVersion::V_2025_11_25])
    }
    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        if request.is_some_and(|p| p.cursor.is_some()) {
            return Err(ErrorData::invalid_params("pagination_not_supported", None));
        }
        let tools = a_tools(self.definiciones())?;
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let nombre = request.name.into_owned();
        if matches!(nombre.as_str(), "metrics" | "dossier") && crate::metricas::activa() {
            let argumentos: Map<String, Value> = request.arguments.unwrap_or_default();
            let problemas = self.problemas(&nombre, &argumentos);
            if !problemas.is_empty() {
                return resultado(
                    &nombre,
                    None,
                    (interfaz::error_argumentos(&nombre, &problemas), true),
                );
            }
            // Mismo límite de concurrencia que las demás herramientas.
            let permit = turno(&self.ocupado, &nombre, None)?;
            let es_metrica = nombre == "metrics";
            let (value, error) = tokio::task::spawn_blocking(move || {
                let _permit = permit;
                if es_metrica {
                    crate::metricas::ejecutar(&argumentos)
                } else {
                    crate::expediente::ejecutar(&argumentos)
                }
            })
            .await
            .unwrap_or_else(|_| {
                (
                    json!({"schema":"felix-mcp-v1","status":"error","code":"worker_failed"}),
                    true,
                )
            });
            let value = if error {
                completar_error(&nombre, value)
            } else {
                value
            };
            return resultado(&nombre, None, (value, error));
        }
        let consulta = matches!(
            nombre.as_str(),
            "context" | "propose" | "check" | "why" | "search"
        );
        let escritura = ESCRITURA.contains(&nombre.as_str()) && self.escritura();
        if !(consulta || escritura) {
            crate::uso::anotar("desconocida", None, false, Some("unknown_tool"));
            return Err(ErrorData::invalid_params("unknown_tool", None));
        }
        let mut argumentos: Map<String, Value> = request.arguments.unwrap_or_default();
        let problemas = self.problemas(&nombre, &argumentos);
        let universo = argumentos.remove("universe");
        let herramienta = nombre.clone();
        // Sólo un universo conocido (o «todos») se anota tal cual: el
        // argumento es texto libre y el registro no guarda contenido.
        let universo_pedido = universo.as_ref().and_then(Value::as_str).map(|u| {
            if u == "todos" || self.universos.iter().any(|x| x.nombre == u) {
                u.to_string()
            } else {
                "otro".to_string()
            }
        });
        // Como en el worker: 5.0 es un entero válido en JSON Schema.
        let limite = argumentos
            .get("limit")
            .and_then(|v| {
                v.as_u64().or_else(|| {
                    v.as_f64()
                        .filter(|f| f.fract() == 0.0 && *f >= 0.0)
                        .map(|f| f as u64)
                })
            })
            .unwrap_or(20) as usize;
        let destinos = if problemas.is_empty() {
            self.destinos(&nombre, universo).map_err(error)
        } else {
            Err((interfaz::error_argumentos(&nombre, &problemas), true))
        };
        let (value, error) = match destinos {
            Err(fallo) => fallo,
            Ok(destinos) => {
                let permit = turno(&self.ocupado, &herramienta, universo_pedido.as_deref())?;
                let varios = destinos.len() > 1;
                let con_nombre = !self.universos.is_empty();
                let corrida = tokio::task::spawn_blocking(move || {
                    let _permit = permit;
                    destinos
                        .into_iter()
                        .map(|(universo, config)| {
                            let peticion = worker::Peticion {
                                nombre: nombre.clone(),
                                argumentos: Value::Object(argumentos.clone()),
                            };
                            (universo, worker::consultar(config, peticion))
                        })
                        .collect::<Vec<_>>()
                })
                .await;
                match corrida {
                    Err(_) => error("worker_failed"),
                    Ok(resultados) => {
                        let mut bien = Vec::new();
                        let mut fallo = None;
                        for (universo, resultado) in resultados {
                            match respuesta(resultado) {
                                (value, false) => bien.push((universo, value)),
                                (mut value, true) => {
                                    // Con varios universos, decir cuál falló.
                                    if con_nombre {
                                        value["universe"] = json!(universo);
                                    }
                                    fallo.get_or_insert((value, true));
                                }
                            }
                        }
                        match fallo {
                            Some(otro) => otro,
                            None if varios => (unir_busquedas(bien, limite), false),
                            None => {
                                let (universo, mut value) =
                                    bien.pop().unwrap_or((None, Value::Null));
                                if con_nombre {
                                    value["universe"] = json!(universo);
                                }
                                (value, false)
                            }
                        }
                    }
                }
            }
        };
        let value = if error {
            completar_error(&herramienta, value)
        } else {
            value
        };
        resultado(&herramienta, universo_pedido.as_deref(), (value, error))
    }
}

/// Anota la llamada (con su código si falló) y arma el resultado MCP.
fn resultado(
    herramienta: &str,
    universo: Option<&str>,
    (value, error): (Value, bool),
) -> Result<CallToolResponse, ErrorData> {
    crate::uso::anotar(herramienta, universo, !error, codigo(&value, error));
    let text = texto(&value)?;
    let mut result = if error {
        CallToolResult::error(vec![ContentBlock::text(text)])
    } else {
        CallToolResult::success(vec![ContentBlock::text(text)])
    };
    result.structured_content = Some(value);
    Ok(result.into())
}

/// Sirve por stdio. `universos` vacío: rutas explícitas (`config`); con
/// `--criterio`, cada universo y el nombre del por defecto.
pub async fn servir(
    config: ServerConfig,
    universos: Vec<UniversoMcp>,
    por_defecto: Option<String>,
) -> Result<(), ()> {
    let mut server = Servidor {
        config,
        universos,
        por_defecto,
        ocupado: Arc::new(tokio::sync::Semaphore::new(1)),
        instrucciones: String::new(),
    };
    // La skill instalada sólo se compara con `--criterio`, que es como la
    // instala `universo conectar`.
    let skill = if server.universos.is_empty() {
        EstadoSkill::Ausente
    } else {
        let instalada = interfaz::ruta_skill_claude().and_then(|r| std::fs::read_to_string(r).ok());
        interfaz::estado_skill(instalada.as_deref())
    };
    let info: Vec<UniversoInfo> = server
        .universos
        .iter()
        .map(|u| UniversoInfo {
            nombre: &u.nombre,
            escritura: u.escritura,
            por_defecto: server.por_defecto.as_deref() == Some(u.nombre.as_str()),
        })
        .collect();
    let instrucciones = interfaz::instrucciones(&server.definiciones(), &info, skill);
    drop(info);
    server.instrucciones = instrucciones;
    let service = server
        .serve(Acotado::new(tokio::io::stdin(), tokio::io::stdout()))
        .await
        .map_err(|_| ())?;
    service.waiting().await.map_err(|_| ())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_segunda_llamada_concurrente_es_server_busy() {
        let ocupado = Arc::new(tokio::sync::Semaphore::new(1));
        let primera = turno(&ocupado, "check", None).unwrap();
        let error = turno(&ocupado, "check", None).unwrap_err();
        assert_eq!(error.message, "server_busy");
        drop(primera);
        assert!(turno(&ocupado, "check", None).is_ok());
    }

    #[test]
    fn una_respuesta_que_no_se_serializa_es_response_invalid() {
        struct Rota;
        impl serde::Serialize for Rota {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("rota"))
            }
        }
        assert_eq!(texto(&Rota).unwrap_err().message, "response_invalid");
        assert_eq!(texto(&json!({"a": 1})).unwrap(), r#"{"a":1}"#);
    }

    #[test]
    fn las_definiciones_anunciadas_son_tools_validas() {
        for (criterio, escritura) in [(false, false), (true, false), (true, true)] {
            let mut definiciones = herramientas(criterio, escritura);
            definiciones.push(crate::metricas::definicion());
            assert!(a_tools(definiciones).is_ok());
        }
        let rota = vec![json!({"name": 5})];
        assert_eq!(a_tools(rota).unwrap_err().message, "tool_schema_invalid");
    }
}
