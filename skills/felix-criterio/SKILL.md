---
name: felix-criterio
description: Detecta el criterio que el dueño expresa en la conversación (instrucciones generales, validaciones explícitas o implícitas) y lo guarda como candidato en su repositorio de criterio de Felix. Úsala al trabajar en un proyecto con un repositorio de criterio (felix.toml) o con el MCP de Felix conectado, y al cerrar una sesión.
---

# Detectar y guardar criterio

El dueño guarda su criterio (decisiones, principios, preferencias) en un
repositorio de Felix. Tu trabajo es notar cuándo lo expresa y guardarlo como
**candidato**, sin llenar la base de ruido: un falso positivo ensucia la base
más de lo que ayuda una captura de más.

## Qué es criterio

Una frase del dueño es criterio si vale **más allá de la tarea de hoy**: dice
cómo quiere que se hagan las cosas en general.

- **Instrucción general:** «quiero que…», «siempre…», «nunca…»,
  «prefiero…», «en mis proyectos…», «la regla es…». Categoría `explicita`.
- **Validación explícita de un enfoque general:** tú propusiste o aplicaste
  una forma general de trabajar y el dueño la aprueba con palabras («así sí»,
  «eso es lo que quiero siempre», «quedó bien, hazlo así de ahora en
  adelante»). Categoría `explicita`.
- **Validación implícita:** tú anunciaste que seguirás una forma general de
  trabajar («de ahora en adelante separo los tests por módulo») y el dueño
  sigue con otro tema sin objetar. Categoría `implicita`. Sólo cuenta si lo
  que anunciaste es general y el dueño tuvo ocasión de leerlo.

Una forma general de trabajar cuenta aunque se diga dentro de un proyecto
(«documento cada función pública con un ejemplo»); lo que no cuenta son los
hechos que sólo describen ese proyecto.

## Qué no es criterio

Categoría `ninguna`:

- **Órdenes puntuales de la tarea:** «sube el tamaño del título», «corrige
  la errata del README», «mueve este archivo a utils».
- **Datos del proyecto:** nombres, fechas, versiones, credenciales,
  decisiones que sólo describen este proyecto («el servidor de pruebas está en Fráncfort»).
- **Excepciones y alcance local:** «sólo esta vez…», «sólo aquí…», «de
  momento…», «en esta función…».
- **«Siempre» o «nunca» sin instrucción:** «siempre pasa lo mismo con este
  servidor», «nunca me había pasado».
- **Hipótesis, preguntas y lluvia de ideas:** «¿convendría…?», «tal vez…».
- **Lo que otro dijo:** «el cliente pidió…» sin que el dueño lo
  haga suyo.
- **Aprobaciones de un resultado concreto** que no dicen nada general
  («genial», «está bien así»).
- **Frases ambiguas.** Si no sabes si es general, no la clasifiques como
  criterio: pregunta.

## Ante la duda, pregunta

Si una frase podría ser criterio pero no estás seguro de que sea general,
pregunta en una línea antes de capturar: «¿Lo guardo como criterio general
(…paráfrasis…) o es sólo para esta tarea?». No captures sin respuesta.

## Cómo guardar

Guarda una **paráfrasis concisa** en tercera persona impersonal, no la
conversación. Con el MCP, `capture`; sus argumentos están en «Interfaz del
MCP», al final, y no son los flags de la CLI. Con la CLI, dentro del
repositorio de criterio:

```sh
universo capturar "<paráfrasis>" --proyecto <proyecto> --tarea <tarea> \
  --validacion explicita|implicita --autor agente:<nombre>
```

Si `capture` responde `similar` (la CLI: `capture_similar`), ya existe: **refuerza** esa nota
(`reinforce`, o `universo reforzar <nota> --proyecto <p> --contexto <c>`) en
vez de duplicarla. Si el dueño contradice un criterio guardado: `object`
(`universo objetar`).

**Una captura que falla no se pierde en silencio.** Si el MCP responde con
error, corrige lo que diga y reintenta una vez; si vuelve a fallar, guarda con
la CLI. Si tampoco puedes, dile al dueño qué criterio no se guardó y por qué.

Antes de decidir algo sobre lo que el dueño podría tener opinión, consulta
primero `vigente` y luego `candidatos`: con el MCP, `search` en todos los
universos a la vez; con la CLI, `universo search <términos> --universo
vigente` y después `--universo candidatos`.

## Cómo va el criterio

Si el dueño pregunta cómo va su criterio (qué se capturó, qué está listo para
promover, si los agentes lo consultan), usa la herramienta `metrics` del MCP o
`universo metricas`, y resúmelo en pocas líneas: actividad reciente, precisión
de lo que capturaron los agentes, candidatas estancadas y qué conviene revisar.

## Captura al cerrar

Al final de una sesión, si el dueño lo pide o lo acepta:

1. Repasa la conversación con las reglas de arriba.
2. Lista las candidatas: paráfrasis, categoría y la frase que la origina.
3. **Espera su confirmación de cada una.** Guarda sólo las que acepte, con los
   cambios que pida. Ninguna captura al cierre se escribe sin confirmación.

Esto convive con otros mecanismos de memoria o aprendizaje que el dueño use;
no los reemplaza.

## Lo que no haces

- No promueves (`universo promover`): lo decide el dueño.
- No escribes fuera de `candidatos`, no editas a mano los archivos de
  `universos/` y no ejecutas `universo seal`.
- No guardas secretos, credenciales ni datos personales de terceros.

<!-- interfaz-mcp:inicio (generada desde universo-mcp; no editar a mano) -->
## Interfaz del MCP

Los argumentos del MCP **no son los flags de la CLI**: van en inglés, todos llevan `schema: "felix-mcp-v1"` y no se acepta ningún campo de más. Si tu cliente difiere las herramientas, carga el esquema antes de llamar (en Claude Code: `ToolSearch` con `select:mcp__felix-criterio__<herramienta>`).

| Herramienta | Obligatorios | Opcionales |
|---|---|---|
| `context` | `schema: "felix-mcp-v1"`, `node` | `depth`, `include_values`, `universe` |
| `propose` | `schema: "felix-mcp-v1"`, `delta` | `universe` |
| `check` | `schema: "felix-mcp-v1"` | `delta`, `universe` |
| `why` | `schema: "felix-mcp-v1"` | `delta`, `universe` |
| `search` | `schema: "felix-mcp-v1"`, `query`, `include_values: true` | `limit`, `universe` |
| `capture` | `schema: "felix-mcp-v1"`, `text`, `project`, `author` | `reason`, `task`, `universe`, `validation` (explicita \| implicita \| pendiente) |
| `reinforce` | `schema: "felix-mcp-v1"`, `note`, `project`, `context`, `author` | `reason`, `universe`, `validation` (explicita \| implicita \| pendiente) |
| `object` | `schema: "felix-mcp-v1"`, `note`, `project`, `context`, `author` | `reason`, `universe`, `validation` (explicita \| implicita \| pendiente) |
| `capture_case` | `schema: "felix-mcp-v1"`, `situation`, `decision`, `project`, `subject`, `author` | `blind`, `contradicts`, `features`, `illustrates`, `outcome`, `reason`, `universe`, `why` |
| `metrics` | `schema: "felix-mcp-v1"` | `include_values`, `stale_days`, `until` |
| `dossier` | `schema: "felix-mcp-v1"`, `note`, `include_values: true` | `from`, `to` |

- `author` es el nombre del agente, sin prefijo: el servidor lo guarda como `agente:<author>`.
- `universe` elige el universo de `felix.toml`; sin él, el por defecto. Sólo `search` acepta `"todos"`.
- Si la respuesta es `invalid_tool_arguments`, `problems` dice qué campo falta (`missing`), sobra (`unknown`, con el nombre correcto si usaste uno de la CLI) o no vale (`invalid_value`). Corrige y reintenta una vez; si vuelve a fallar, guarda con la CLI y avísale al dueño. Nunca dejes una captura fallida sin decirlo.
<!-- interfaz-mcp:fin -->
