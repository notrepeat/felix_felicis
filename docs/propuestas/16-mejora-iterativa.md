# Propuesta 16 — Mejora iterativa: escuchar, decidir con datos y subir a los axiomas

Estado: **implementada en la rama `mejora-iterativa`** (2026-12-06), sin
publicar en una versión. Las decisiones de diseño DP1–DP5 se tomaron antes;
las que surgieron al implementar están en
[Implementación](#implementación). Extiende la
[fase 10](../plan/10-criterio-distribuible.md) (la escalera de universos y la
detección de criterio, U13) y enmienda dos de sus decisiones, D7 y U12; la
sección [Enmiendas a la fase 10](#enmiendas-a-la-fase-10) las detalla. Los
ejemplos son ficticios o ya públicos en la fase 10.

## Por qué

La fase 10 dejó las piezas: un repositorio de criterio con universos de
exigencia creciente, captura, refuerzo, objeción y promoción, y una skill
que detecta criterio en la conversación. Falta lo que las convierte en un
sistema que mejora con el uso. Tres hechos lo muestran:

- **Lo opcional no se usa.** En el
  [estudio de cuatro brazos](../../evaluation/four_arms_report.md), el
  agente tuvo el MCP disponible en 24 corridas y no hizo ninguna llamada.
  Un criterio que la sesión debe acordarse de consultar no participa. El
  mismo estudio muestra que lo que funcionó fue un veredicto obligatorio que
  dice qué falla y dónde, no más información; que inyectar criterio ayude es
  una **hipótesis** de esta propuesta, y M8 la mide.
- **Capturar no es el cuello de botella; revisar sí.** Cada candidata pide
  una decisión de la persona, una por una. Si revisar cuesta más que lo que
  la base devuelve, la base no sube de `candidatos`.
- **La escalera no tiene cómo subir sola.** Hoy un criterio llega a
  `axiomas` por tiempo, proyectos y confirmación (fase 10, D7). Nada
  descubre que varias reglas son casos de un principio más general, ni
  prueba que ese principio vale fuera de donde nació.

## Lo que se pretende

Felix es el criterio de la IA: un cerebro externo, coherente y con base
matemática, que guarda cómo la persona quiere que se hagan las cosas. La IA
deja de adivinar o buscar cómo hacerlo, y la persona deja de repetirlo.
Cuando Felix no sabe, aprende, y con el uso se vuelve más fundamental.

```text
                 ┌────────────────────────────────────────────┐
                 │        CONVERSACIÓN CON EL AGENTE          │
                 │   (cualquier proyecto, cualquier materia)  │
                 └──────────────────────┬─────────────────────┘
                                        │ Felix escucha la sesión
                                        ▼
                         ┌──────────────────────────────┐
                         │  ¿Hay criterio para esto?    │
                         └──────┬───────────────┬───────┘
                            SÍ  │               │  NO (silencio)
                                ▼               ▼
       ┌───────────────────────────┐   ┌──────────────────────────────┐
       │ INFORMAR A LA SESIÓN      │   │ INSTAR A CONCRETARLO         │
       │ "aquí se hace X, por Y"   │   │ pregunta junto al caso       │
       │ meta: menos tokens y      │   └──────────────┬───────────────┘
       │ tiempo (por medir)        │                  │
       └─────────────┬─────────────┘                  │
                     │ ¿la persona corrige?           ▼
                     │  sí ─────────────────► ┌──────────────────────┐
                     │                        │  CASO + CANDIDATA    │
                     │                        └──────────┬───────────┘
                     │                                   ▼
                     │        ┌─────────────────────────────────────────┐
                     │        │ ESCRUTINIO ADVERSARIAL                  │
                     │        │ contra lo vigente y contra los axiomas: │
                     │        │ ¿contradice? ¿ya se deduce?             │
                     │        │ ¿lo explica algo más general?           │
                     │        └──────────────────┬──────────────────────┘
                     │                           ▼ EXPEDIENTE
                     │                     la persona decide con datos
                     │   ┌───────────────────────────────────────────────┐
                     │   │ UNIVERSOS: candidatos → vigente → … → axiomas │
                     │   │  axiomas      transversales a las materias  ▲ │
                     │   │  principios                       inducción │ │
                     │   │  reglas       se deducen de arriba          │ │
                     │   │  casos        lo que no cabe en reglas        │
                     │   └───────────────────────┬───────────────────────┘
                     └───────────────────────────┘ cada vuelta, más nitidez
```

Tres movimientos se refuerzan:

1. **Hacia los lados (uso).** Cada conversación consulta el criterio o
   descubre que falta.
2. **Hacia adentro (escrutinio).** Todo criterio nuevo se enfrenta a lo
   que ya hay antes de entrar, y la base sigue coherente.
3. **Hacia arriba (inducción).** Muchas reglas parecidas revelan un
   principio; principios que valen en varias materias revelan un axioma.
   Con menos piezas se cubre más.

Éxito significa **menos correcciones y menos silencios por sesión**: el
agente decide como la persona decidiría, antes y con más detalle.

## Decisiones ya tomadas

Confirmadas por el dueño el 2026-12-06:

| # | Decisión |
|---|---|
| P1 | **Felix escucha toda la sesión.** Analiza la conversación por tramos o en los tiempos muertos. El criterio nace de esas conversaciones; no depende de que el agente lo consulte. |
| P2 | **Los axiomas son transversales.** Son la base lógica común a cualquier materia: ingeniería, diseño gráfico u otra. Un axioma que sirve a varias materias es el resultado que se busca. |
| P3 | **La última palabra es humana y con datos.** La persona decide cada promoción y cada retiro, sobre un expediente con la evidencia a favor y en contra. |

## Enmiendas a la fase 10

- **D7, escalera.** Para entrar en `axiomas` hace falta, además de lo que
  pide la fase 10, ser transversal (M5). Un criterio muy firme que solo vale
  en una materia se queda en `consolidado`. Como D7 empieza con dos
  escalones, `consolidado` y `axiomas` se crean cuando haya criterio que los
  merezca; M5 y M6 producen candidatos a ellos, no los suponen.
- **Axiomas fuera del lote.** La revisión en lote (M3) no vale para
  `axiomas`: entrar ahí sigue pidiendo la confirmación explícita y razonada
  de la fase 10, una por una.
- **U12, objeciones.** No cambia: una objeción no retira ni degrada sola.
  Esta propuesta agrega que la objeción abre además una propuesta de retiro
  o de acotación con su expediente (M7).

## Resumen

| Unidad | Tema | Etapa | Costo |
|---|---|---|---|
| M1 | Escucha: vía rápida en cada mensaje, vía lenta por tramos | 1 | M |
| M2 | Casos: situación, decisión, resultado y porqué, además de reglas | 1 | M |
| M3 | Expediente y revisión por excepción | 1 | M |
| M4 | Escrutinio adversarial de cada candidata | 2 | M |
| M5 | Axiomas transversales: la materia como contexto | 3 | L |
| M6 | Inducción de principios desde los casos | 3 | L |
| M7 | Falsación, refinamiento y retiro | 3 | M |
| M8 | Medir si el sistema mejora | 1–3 | S–M |
| M9 | Publicar el fundamento: inducción y epistemología | 1 | M |

Costo: S, hasta 2 días; M, de 3 a 7 días; L, más.

La **etapa 1** habilita el uso real: sin escucha, casos y expediente no hay
datos para nada de lo demás. La etapa 2 protege la coherencia mientras la
base crece. La etapa 3 necesita casos acumulados en más de una materia.

---

## M1 — Escucha: dos velocidades

**Qué.** Dos vías, porque informar debe ser inmediato y analizar puede
esperar.

- **Vía rápida, síncrona y sin modelo.** Un hook `UserPromptSubmit` de
  Claude Code recibe cada mensaje de la persona, busca en `vigente` y en
  los escalones superiores el criterio que aplica, y lo agrega como contexto
  de la sesión con su porqué y su dominio de validez. Solo ve los mensajes
  de la persona, no las decisiones que el agente toma a mitad de turno; esas
  las cubre la vía lenta.
  - **Coincidencia:** solapamiento de términos normalizados entre el
    mensaje y el texto de cada criterio y de sus casos, con un umbral
    (DP4). La normalización es una lematización ligera (un stemmer Snowball
    para español e inglés), porque la búsqueda actual es por prefijo y no
    encuentra variantes: «verificar» no encuentra «verificación».
  - **Con reservas:** si ningún caso del criterio supera el umbral, se
    informa como aplicable con reservas, no como decisión.
- **Vía lenta, por tramos y en segundo plano.** El analizador lee el
  transcript (los hooks reciben su ruta, `transcript_path`) desde su última
  marca, incluidos los turnos del agente, y produce tres cosas:
  **candidatas** de criterio, con la guía de U13; **casos difíciles**, los
  momentos en que la persona corrigió o rechazó lo que hizo el agente; y
  **decisiones sin criterio**, las que el agente tomó sin que hubiera
  criterio aplicable. Todo va a una cola local; nada se escribe en un
  universo sin pasar por M3.
  - **Cuándo corre:** con la notificación de inactividad de Claude Code
    (`Notification` con `idle_prompt`, en sesiones interactivas) y al
    cerrar la sesión (`SessionEnd`). Como `SessionEnd` no espera trabajo
    largo, el analizador se lanza desacoplado (DP2).
  - **Dónde queda la cola:** en `.felix/cola/` dentro del repositorio de
    criterio, ignorada por el `.gitignore` que genera `init --git`, para que
    `git status` siga mostrando solo lo versionable (U2).

**Instalación.** Los hooks van en la configuración de Claude Code de la
persona. Felix entrega el bloque de configuración y lo documenta; la
persona lo aplica (fase 10, D4: Felix no toca configuración más allá de lo
aprobado). Falta verificar que funcione en Windows.

**Condiciones.**

- **Costo medido.** El analizador gasta tokens, y la inyección también, en
  cada mensaje. M8 compara lo gastado con lo que se ahorra. Si cuesta más de
  lo que ahorra, se reduce la frecuencia, el contexto inyectado o el modelo.
- **Privacidad.** El transcript no se copia al repositorio. El analizador lo
  envía solo al mismo proveedor que ya atiende la sesión. Al repositorio
  llegan paráfrasis y casos redactados, sin fragmentos de conversación, como
  exige la fase 10 (M2 lo prueba).
- **Convive.** No reemplaza otros mecanismos de memoria o aprendizaje que
  la persona use.

**Aceptación.**
- [x] El hook agrega el criterio aplicable sin llamar a un modelo, y se
      mide su tiempo por mensaje (`universo escuchar`, `ms` en
      `.felix/escucha.jsonl`).
- [x] El analizador procesa un transcript ficticio por tramos, reanuda
      desde su marca y no repite un tramo (`tests/analisis.rs`).
- [x] Ninguna salida del analizador llega a un universo sin decisión humana:
      va a `.felix/cola/` y solo `universo revisar` la captura.

## M2 — Casos además de reglas

**Qué.** Un tipo de nota `caso`: la situación con sus rasgos, la decisión
que tomó la persona, el resultado si se conoce y el porqué si lo dio. Cada
caso registra su **materia** y su proyecto, y cada rasgo registra si se
anotó **sin ver la decisión**, según un protocolo explícito. Una arista
`ilustra` une cada caso con los criterios que confirma, y otra arista,
`discrepa`, con los que contradice.

**Por qué.** Parte del criterio nunca será regla: los expertos deciden
reconociendo situaciones típicas, no aplicando reglas explícitas. Lo que no
se deja escribir como regla se guarda como caso y se recupera por
semejanza. Además, los casos son el dato del que se inducen principios (M6)
y contra el que se falsan (M7).

**Esquema.** Hace falta extender la plantilla: el tipo `caso`; los
atributos `materia` y `a_ciegas`; y las aristas `ilustra` y `discrepa`.
Los enlaces se resuelven por nombre dentro de un universo, así que un caso y
el criterio que ilustra deben convivir en el mismo universo, o hace falta
una referencia entre universos (DP1).

**Aceptación.**
- [x] La plantilla trae el tipo `caso`, sus atributos y sus aristas
      (esquema de captura v2).
- [x] Capturar un caso es un comando de la CLI (`universo caso`) y una
      herramienta del MCP (`capture_case`).
- [x] Ningún caso guardado repite un tramo de cinco palabras del transcript
      del que salió: es la misma prueba que U13 aplica entre la skill y el
      corpus.

## M3 — Expediente y revisión por excepción

**Qué.** Para cada propuesta (promover, retirar, acotar o refinar), Felix
arma un expediente:

```text
PROPUESTA: "Antes de crear algo, verifica si existe y reutilízalo"
├─ En contra:  discrepancias · contradicciones con lo vigente · rivales
├─ A favor:    casos donde se decidió así · confianza en casos posteriores · materias
├─ Si se acepta: qué reglas subsume · qué retira · en qué dominio vale
└─ Escrutinio adversarial (M4)
      [ Aceptar ]  [ Rechazar ]  [ Acotar dominio ]  [ Dar contraejemplo ]
```

La evidencia en contra va primero, para no invitar a aceptar sin leer.

La revisión es **por excepción**: Felix muestra varias propuestas juntas,
la persona acepta en lote y dedica su tiempo a donde discrepa. **El
silencio no es evidencia**: lo que no se respondió no se promueve.

**Quién decide.** Como en U11, Felix no distingue a una persona de un
agente en la CLI. Por eso armar el expediente está en la CLI y en el MCP,
pero **decidir solo está en la CLI**: el MCP no promueve ni retira, y que
decide la persona es una convención documentada, no una garantía.

**Aceptación.**
- [x] `universo expediente <nota>` y su herramienta MCP (`dossier`) arman el expediente
      solo con datos del repositorio.
- [x] `universo revisar` presenta un lote, registra cada respuesta como
      evidencia, mide el tiempo de la revisión y deja intactas las
      propuestas no respondidas. La respuesta queda en
      `.felix/revision.jsonl`, sin el texto de la sesión; la aceptada entra
      además en `candidatos` con la persona como autora.

## M4 — Escrutinio adversarial

**Qué.** Antes del expediente, cada candidata pasa estas pruebas. Felix
solo deduce sobre lo formalizado: un criterio en prosa no se puede verificar
por deducción, así que para la prosa las pruebas son búsqueda más el juicio
de un modelo, y el expediente las marca como tales.

| Prueba | Sobre reglas formalizadas | Sobre prosa |
|---|---|---|
| ¿Contradice lo vigente? | `propose` contra las reglas del escalón destino, con su testigo | búsqueda de criterios cercanos y juicio del modelo |
| ¿Ya se deduce? | cierre en la capa de implicaciones de M6, en tiempo lineal | búsqueda y juicio del modelo |
| ¿Lo explica algo más general? | ¿se deduce de un principio o axioma de la capa? | juicio del modelo |
| ¿Resiste contraejemplos? | casos con `discrepa` | un juez (Claude) busca casos que la contradigan |

Si la candidata es redundante, se propone reforzar el criterio existente en
vez de crear uno nuevo. Ningún veredicto de un modelo decide: es un dato del
expediente.

**Aceptación.**
- [x] Las pruebas corren sobre un repositorio ficticio, y el expediente
      distingue los resultados deductivos de los del modelo.

## M5 — Axiomas transversales

**Qué.** La materia (ingeniería, diseño, escritura…) es un contexto más de
cada caso. Un principio es **candidato a axioma** cuando vale, con soporte
suficiente, en al menos dos materias. La prueba fuerte deja una materia
fuera: se induce con los casos de dos materias y se mide si el principio
predice las decisiones de una tercera que no vio.

Hace falta un **vocabulario abstracto** de rasgos que se instancie en cada
materia: «reutilizar un componente» en diseño y «reutilizar un módulo» en
código son el mismo rasgo abstracto. Esa correspondencia es curaduría: la
propone Felix y la confirma la persona.

**Riesgo.** Un axioma muy abstracto («haz las cosas bien») vale en todas
partes porque no dice nada. Por eso cada axioma debe tener reglas concretas
que se deduzcan de él en cada materia donde vale, y debe poder fallar.

**Aceptación.**
- [x] La regla de entrada a `axiomas` exige casos confirmados en al menos
      dos materias, además de las condiciones de la fase 10.
- [x] En la variante del banco con materias (M9), un axioma plantado se
      recupera desde dos materias y acierta en al menos el 95 % de las
      situaciones de la tercera, con 20 semillas.

## M6 — Inducción de principios

**Qué.** Sobre los casos, una capa formal mínima: rasgos y decisiones como
atributos, y principios como implicaciones (si la situación tiene estos
rasgos, se decide esto). Felix calcula la base de implicaciones válidas en
lo observado, propone las que se repiten con soporte y confianza
suficientes, y señala dos huecos: situaciones iguales con decisiones
distintas («¿qué las distingue?») y grupos de reglas que piden un rasgo
común que aún no tiene nombre. Nombrar ese rasgo es trabajo de la persona:
el análisis no distingue un principio sin nombre de dos razones
independientes.

Toda implicación inducida entra en `candidatos` con origen de inferencia,
pasa M4 y M3, y nunca se promueve sola.

**Pruebas indirectas de que un rasgo generaliza**, porque ningún criterio lo
garantiza:

- solo se usan rasgos anotados sin ver la decisión;
- la implicación se prueba por separado en cada proyecto, materia y periodo
  que tenga datos suficientes; si falla en uno, se acota su dominio en vez
  de rechazarla;
- se recalcula quitando casos al azar y se retienen las implicaciones que
  reaparecen;
- ningún rasgo nombra un caso concreto (una fecha, una persona, un
  proyecto).

**Aceptación** (en el banco de M9, 20 semillas, 320 situaciones):
- [x] Sin ruido, la teoría visible se recupera con al menos 95 % de acierto.
- [x] Con 5 % de ruido, las implicaciones parciales conservan el principio
      escondido, anotado a ciegas, en al menos el 90 % de las corridas.
- [x] La señal del principio escondido aparece en al menos el 90 % de las
      corridas, y se informa tal cual que también aparece en el control de
      dos razones independientes.

## M7 — Falsación, refinamiento y retiro

**Qué.** Un principio inducido se evalúa solo contra casos **posteriores**
a su inducción: evaluarlo contra los que lo originaron es circular.

- Un caso que no calza es una **observación discordante**: baja la
  confianza del principio, pero no lo retira por sí sola.
- Una **objeción explícita** de la persona lo marca para revisión (U12) y
  abre una propuesta de retiro o de acotación con su expediente. Nada baja
  de escalón sin la decisión de la persona.
- Si las discordancias se concentran en situaciones con un rasgo común,
  Felix propone un **refinamiento** (el principio salvo ese rasgo) como
  hipótesis nueva, con su propio expediente.
- Un principio que sobrevive a fuerza de excepciones que no predicen casos
  posteriores se marca para revisión. Una excepción se juzga solo cuando
  acumula casos posteriores suficientes.
- Si un principio pierde confianza, o aparece un rival que explica más
  decisiones, se pregunta a la persona si cambió el criterio o si fueron
  excepciones.

## M8 — Medir si el sistema mejora

Se extiende `universo metricas` (y la herramienta `metrics`), que ya mide
capturas, precisión de los agentes y uso del MCP.

| Medida | Qué responde | Cómo se cuenta sin depender del analizador |
|---|---|---|
| Correcciones por sesión | ¿El agente decide como la persona? | casos difíciles confirmados por la persona en la revisión |
| Silencios por sesión | ¿Felix sabe más? | mensajes de la persona para los que la vía rápida no encontró criterio |
| Tokens del analizador y de la inyección frente a los ahorrados | ¿La escucha se paga? | contadores de cada vía |
| Principios confirmados por minuto de revisión | ¿Revisar cuesta poco? | tiempo que registra `universo revisar` |
| Precisión del analizador | ¿La cola tiene ruido? | candidatas aceptadas sobre propuestas |

**La hipótesis de la inyección se mide antes de darla por buena:** un brazo
nuevo en la evaluación de [criterio de uso](../plan/11-evaluacion-criterio.md)
compara la misma tarea con y sin el hook de la vía rápida, sobre tareas
ficticias.

Las metas se fijan después de un periodo de uso real, no antes. Los valores
de uso real viven en el repositorio privado de criterio; aquí solo se
publican los mecanismos y los resultados sobre datos ficticios.

## M9 — Publicar el fundamento

El estudio matemático de este repositorio ([00](../00-indice.md) a
[07](../07-memoria-documental.md)) cubre el universo, la contradicción, la
revisión, la recuperación, la evolución y la memoria documental. Falta la
subida: cómo se inducen principios desde lo guardado, y qué dicen la
epistemología y la psicología de la pericia sobre la curaduría que la
matemática no cubre. Existen como borradores fuera de este repositorio, con
ejemplos que hay que reemplazar por otros neutros.

**Qué.**

- Capítulo 08, **inducción**: la capa formal de rasgos y decisiones, la base
  canónica de implicaciones (Guigues–Duquenne), la exploración de atributos
  (Ganter), las implicaciones parciales para el ruido y el lazo con
  falsación sobre casos posteriores.
- Capítulo 09, **epistemología**: proyectabilidad de rasgos (Goodman),
  extracción de criterio tácito (Hoffman, rejilla de repertorio, TEIRESIAS),
  anomalías (Lakatos, Duhem, revisión no priorizada) y límites de lo
  explicitable (Klein, Kahneman y Klein, Polanyi). Cada sección termina en
  qué cambia en Felix.
- El **banco de la teoría plantada**: una teoría conocida con un principio
  escondido, situaciones generadas desde ella y el principio borrado del
  dato. Mide si la inducción lo recupera. Datos ficticios, sin dependencias
  fuera de la biblioteca estándar de Python. Se agrega una **variante con
  materias** para M5: tres materias con vocabularios propios que instancian
  un mismo rasgo abstracto.

Resultados **preliminares** del banco con los borradores (20 semillas, sin
intervalos todavía; se publican completos junto con el banco):

- sin ruido, la teoría visible se recupera (99 % de acierto con 320
  situaciones);
- factorizar con el principio anotado a ciegas mejora la predicción en
  casos nuevos (de 87 % a 99 %);
- con 5 % de ruido, la lectura exacta pierde el principio a medida que
  crecen los datos (sobrevive en el 35 % de las corridas con 320), y las
  implicaciones parciales lo conservan, aunque rinden peor con pocos datos;
- el análisis no distingue un principio sin nombre de dos razones
  independientes.

**Aceptación.**
- [x] Los capítulos 08 y 09 y el banco, con su variante con materias, están
      en este repositorio, sin contenido de ninguna instancia privada, y
      pasan `tools/check_public_boundary.py`.
- [x] Los resultados del banco se publican con intervalos
      ([RESULTADOS](../../evaluation/teoria-plantada/RESULTADOS.md)). Con 20
      semillas, en M6.2 y M6.3 la estimación cumple el umbral pero el límite
      inferior del intervalo no lo supera: falta potencia para afirmarlo
      con ese intervalo.

## Riesgos

- **La escucha cuesta.** Analizar cada sesión e inyectar en cada mensaje
  gasta tokens. Mitigado con las dos vías y la medición de M8.
- **Escuchar es sensible.** El transcript contiene todo. Mitigado: no se
  copia al repositorio, va solo al proveedor que ya atiende la sesión, y lo
  guardado pasa la prueba de M2.
- **Inyectar criterio puede sesgar o no servir.** Un criterio aplicado fuera
  de su dominio empeora la decisión, y el estudio de cuatro brazos no mostró
  que más información ayude. Mitigado con el dominio de validez, la
  inyección con reservas y el brazo de M8.
- **Válido en lo observado no es verdadero.** La inducción solo propone; la
  persona decide (P3), y la falsación sigue después de promover.
- **Axiomas vacíos.** Mitigado en M5: cada axioma tiene reglas concretas por
  materia y puede fallar.
- **La revisión en lote invita a aceptar sin leer.** Mitigado a medias: lo
  que está en contra va primero, los axiomas quedan fuera del lote, y se
  mide si las aceptaciones rápidas se objetan después.

## Decisiones de diseño

Aceptadas por el dueño el 2026-12-06, tal como se recomendaron:

| # | Decisión | Alternativa descartada | Decidido |
|---|---|---|---|
| DP1 | Dónde viven los casos | un universo `casos` con referencias entre universos | en el mismo universo que sus criterios durante la etapa 1, copiándolos al promover como se copian los proyectos (U11); las referencias entre universos se diseñan si el volumen lo pide |
| DP2 | Cuándo corre la vía lenta | cada N mensajes | con `idle_prompt` y al cerrar, lanzado desacoplado |
| DP3 | Modelo del analizador | el mismo de la sesión | uno más barato de la familia Claude, medido antes con el corpus de U13 |
| DP4 | Qué inyecta la vía rápida | todo lo que coincide | solo lo que supera el umbral, con un máximo de líneas |
| DP5 | Cuándo se pregunta por un silencio | en la sesión | en la revisión en lote, salvo que el agente esté bloqueado |

## Implementación

Decisiones tomadas al implementar, sin cambiar DP1–DP5:

- **Materia, rasgo y decisión son notas**, no atributos: un caso las enlaza
  con `en_materia`, `presenta` y `decide`, y `instancia` une un rasgo
  concreto con su rasgo abstracto (M5). Así se buscan y se cuentan con las
  mismas reglas que el resto del grafo. `a_ciegas` es un atributo **por
  caso**, no por rasgo: el protocolo anota todos los rasgos de un caso a la
  vez.
- **Esquema de captura v2.** Un repositorio anterior se actualiza con
  `universo manifiesto aplicar` y `universo reglas aplicar`, como con D2;
  `universo plantilla <candidatos|vigente|axiomas|manifiesto>` imprime las
  plantillas de esta versión.
- **La búsqueda de la vía rápida usa un lematizador liviano** (raíces por
  sufijos), sin dependencias nuevas.
- **El universo `axiomas` es opcional** y no lo crea `init` (D7): se añade a
  mano con la plantilla `axiomas`, que son las reglas de `vigente` más la
  regla `axioma-en-dos-materias`. Como toda promoción parte de un candidato,
  un axioma se promueve desde `candidatos`.
- **El cierre de Horn de M4** corre sobre la capa de implicaciones inducidas
  (`universo inducir`, salida `deductive`); para un criterio en prosa, el
  expediente usa búsqueda y, con `--juez`, la opinión de un modelo, marcada
  como tal.
- **La inyección no recupera las tareas de la evaluación.** Antes de correr
  el brazo de M8 se midió la vía rápida sobre las tareas del plan 11: no
  recupera el criterio aplicable en ninguna (0 de 12) y queda en silencio en
  las 16. No es cuestión de umbral, y no se ajustó contra esos datos. Las 192
  corridas con Claude no se justifican hasta mejorar la recuperación
  ([plan 11](../plan/11-evaluacion-criterio.md)).
- **Vocabulario de la vía rápida, local y generado una vez.** Para encontrar
  un criterio sin que el mensaje repita sus palabras, `universo escuchar
  --indexar` pide a un modelo (`FELIX_ANALIZADOR`, por omisión Haiku) mensajes
  típicos donde aplica y los guarda en `.felix/vocabulario.json`, fuera de los
  universos: los agentes no escriben en `vigente`, y el índice se rehace con
  `--rehacer`. También cuenta una sección `## Cuándo aplica` de la nota. Al
  escuchar no hay llamada a un modelo. Ajustado sólo con el banco de
  desarrollo `evaluation/escucha/` (`run_escucha_banco.py`): recall de 0,12 a
  0,54–0,62 con 4–12 % de controles con inyección; la meta de 0,70 no se
  alcanzó y el resultado varía 0,08 entre generaciones del vocabulario. En
  las tareas del plan 11, medido una vez: 2 de 12 (antes 0), nada en
  control. Coincidir por palabras tiene ese techo; pasarlo pide otra
  representación, que cambia la promesa de la vía rápida.
- **Embeddings locales, probados y descartados.** `potion-multilingual-128M`
  y `multilingual-e5-small` (int8) en el mismo banco: 0,32 y 0,50; ordenan
  bien pero no separan los controles. El híbrido palabras + e5 dio 0,68 con un
  vocabulario y 0,44 con otro: no es estable, y sumaría onnxruntime y ~135 MB
  de modelo. Los casos implícitos quedan para la vía lenta y el MCP; un juez
  con modelo en el hook queda como opción del dueño, con su costo por mensaje.

## Fuera de alcance

- Promover o retirar sin decisión humana.
- Que el analizador escriba directamente en un universo.
- Enviar transcripts a un proveedor distinto del que ya atiende la sesión.
- Garantizar que un axioma es verdadero: Felix verifica coherencia y mide
  predicción, no verdad.
