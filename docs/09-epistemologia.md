# 09 — Epistemología: lo que la matemática deja a la curaduría

El [capítulo 06](06-limites.md) cierra el estudio matemático con una
frase: el sistema no genera corrección, la filtra. La verdad de los axiomas, la elección del
vocabulario, el orden $\preceq$ y la calidad del porqué quedan "del lado del
juicio humano". El [capítulo 08](08-induccion.md) añade lo mismo para la
subida: el vocabulario
de rasgos es curaduría, la anotación debe ser independiente de la decisión y
las máquinas no nombran principios.

Este capítulo no añade teoremas. Reúne lo que la filosofía del conocimiento,
la psicología de la pericia y la ingeniería del conocimiento dicen sobre esa
curaduría, para que deje de ser un hueco con nombre y pase a tener criterios.
Responde cuatro preguntas, y cada sección termina con **qué cambia en
Felix**.

1. ¿Qué hace que un rasgo sirva para generalizar?
2. ¿Cómo se extrae el criterio tácito de una persona con el menor esfuerzo
   para ella?
3. ¿Cuándo una anomalía debe derribar un principio y cuándo debe absorberse?
4. ¿Qué parte del criterio no se puede hacer explícita, y qué se hace con
   ella?

**Cómo se verificaron las fuentes.** Cada referencia se comprobó contra una
fuente abierta: el texto completo, el resumen en Crossref u OpenAlex, o una
entrada de la *Stanford Encyclopedia of Philosophy* (SEP) que la cita con
página. La sección Fuentes, al final, dice en qué nivel quedó cada una. Las
implicaciones para Felix son **inferencia nuestra** salvo donde se indica
otra cosa.

## 1. Qué hace proyectable un rasgo

### Lo que dice la literatura

**No hay criterio que lo garantice.** Nelson Goodman (*Fact, Fiction, and
Forecast*, 1955) definió el predicado *grue*: verde si se examina antes de
cierto momento, azul si después. Todas las esmeraldas observadas confirman
"son verdes" y "son grue" exactamente igual, y las dos hipótesis predicen
cosas opuestas. El intento de Carnap de excluir los predicados
"posicionales" fracasa: si se parte de *grue* y *bleen* como términos
básicos, el posicional pasa a ser *verde*. Goodman concluye que ningún
criterio sintáctico ni semántico separa los predicados buenos de los
malos; la tesis sigue discutida, pero ninguna respuesta se ha impuesto.

La respuesta de Goodman describe la práctica en vez de justificarla: se
proyecta el predicado **atrincherado**, el que ya se ha proyectado con éxito
más veces. Una hipótesis es proyectable si tiene apoyo, ningún caso la
contradice, le quedan casos por examinar y sus rivales quedan desplazadas;
si dos rivales empatan, ninguna lo es.

Quine ("Natural Kinds", 1969) traslada el problema a las clases naturales:
se induce bien sobre cosas de la misma clase, y la ciencia madura reemplaza
la semejanza intuitiva por nociones teóricas. Sober ("No Model, No
Inference", 1994) sostiene que la proyectabilidad depende de un modelo de
fondo.

**El aprendizaje automático llegó al mismo lugar por otro camino.**

- La **fuga de información** (Kaufman et al., 2012) es usar datos sobre el
  objetivo que no deberían estar disponibles al aprender. Es exactamente el
  riesgo que el capítulo 08 llamó "renombrar la decisión".
- El **aprendizaje por atajos** (Geirhos et al., 2020) describe reglas que
  rinden en las pruebas habituales y no se transfieren a condiciones nuevas.
- La **invarianza entre entornos** (Peters, Bühlmann y Meinshausen, 2016)
  propone aceptar una relación solo si se mantiene igual en varios
  contextos. La idea es aceptada; un método derivado para aprendizaje
  profundo, la minimización del riesgo invariante (IRM), fue cuestionado
  (Rosenfeld et al., 2021).
- Dentro del propio análisis formal de conceptos, la **estabilidad** de un
  concepto (Kuznetsov, 2007) mide si se reconstruye desde distintas partes
  de los datos.

OntoClean (Guarino y Welty, 2002) sirve para revisar la jerarquía de un
vocabulario — que una clase cambiante no englobe a una rígida —, no para
decidir si un rasgo generaliza.

**Disputado:** si el atrincheramiento justifica algo o solo describe lo que
hacemos.

### Qué cambia en Felix

Como no hay garantía, Felix necesita **pruebas indirectas**, todas baratas
sobre los datos que ya tiene:

1. **Anotación a ciegas declarada.** Cada rasgo de cada situación registra
   si se anotó sin ver la decisión, según un protocolo explícito; una fecha
   no basta, porque anotar después no prueba haber mirado, ni anotar antes
   prueba no haberlo hecho. Los rasgos anotados viendo la decisión no
   entran a la inducción. Es la forma operativa de la anotación
   independiente del 08, y la defensa principal contra la fuga. Felix lo
   registra por caso (`--a-ciegas`), no por rasgo: el protocolo anota todos
   los rasgos de una situación a la vez, antes de ver la decisión.
2. **Coincidencia de extensión como aviso, no como veto.** Que un rasgo
   cubra exactamente las situaciones de una decisión es lo esperado en un
   rasgo inventado legítimo: en el ejemplo del 08, $h$ cubre exactamente la
   extensión de $c$. Por eso la coincidencia no bloquea; solo baja la
   prioridad del principio cuando la anotación de ese rasgo no fue a
   ciegas.
3. **Invarianza por contexto, donde hay datos.** Una implicación inducida
   se prueba por separado en cada proyecto, materia y periodo que tenga
   soporte al menos $s$; los estratos sin soporte no cuentan. Si falla en un estrato,
   no se rechaza: se restringe su dominio de validez (sección 4). Un
   criterio que cambió con el tiempo aparece así como un dominio por
   periodo, no como un principio falso. Que valga en dos contextos no
   basta: en la variante con materias del banco de la teoría plantada, una
   regla que vale en dos materias y no en la tercera pasa esta prueba
   cuando esas dos son las únicas con datos, y solo la tercera la refuta.
4. **Estabilidad por submuestreo.** Se recalcula la base quitando
   situaciones al azar y se retienen las implicaciones que reaparecen.
   Filtra ruido, no rasgos absurdos que se repiten siempre.
5. **Arraigo del rasgo.** Cada rasgo acumula cuántas implicaciones
   confirmadas ha sostenido; lo llamamos **arraigo** para no confundirlo
   con el atrincheramiento $\preceq$ del capítulo 03 ni con la confianza de
   la Definición 14. Entre dos principios rivales que se contradicen, se
   prefiere el de rasgos con más arraigo, como en Goodman; si empatan,
   ninguno se promueve y el empate sube a la persona como pregunta.
6. **Nada de rasgos que nombran casos.** Un rasgo no puede definirse por
   una fecha, una persona o un proyecto concreto. Goodman muestra que esto
   no basta en general; en un vocabulario curado es una regla útil.

## 2. Cómo se extrae el criterio tácito

### Lo que dice la literatura

**El problema es viejo y tiene nombre.** Feigenbaum (1977) llamó a la
adquisición de conocimiento "the bottleneck problem" de los sistemas
expertos. Polanyi (*The Tacit Dimension*, 1966) había formulado el
principio de fondo: sabemos más de lo que podemos decir. Hoffman y colegas
(1995) matizan que nunca se ha demostrado que exista conocimiento experto
imposible de verbalizar, y que en la práctica el cuello de botella fue
menor de lo temido. **Disputado.**

**Lo que rinde es acotar la tarea.** Hoffman (1987) midió proposiciones
nuevas por minuto del tiempo total de trabajo, contando preparación, sesión
y análisis. La entrevista no estructurada quedó muy por debajo de una por
minuto, cerca de 0,13. Las tareas con información limitada o con
restricciones de procesamiento rindieron bastante más. Como referencia,
Hoffman toma unas dos proposiciones por minuto como buen rendimiento y tres
como excepcional.

Los estudios de Nottingham (Burton y colegas, según el resumen de Hoffman
et al. 1995) apuntan en la misma dirección. Pensar en voz alta fue lo más lento.
Las técnicas forzadas, como la rejilla y la clasificación de tarjetas,
tardaron menos y rindieron parecido, pero solo dan conocimiento específico
y necesitan una entrevista que dé la visión general. Y un hallazgo
incómodo: **lo que el experto cree que le será útil no predice lo que
rinde.**

**Tres técnicas calzan con Felix:**

- **Rejilla de repertorio** (Kelly, 1955; Gaines y Shaw, 1993). Se toman
  tres casos y se pregunta en qué se parecen dos y en qué difiere el
  tercero: el constructo que sale es un rasgo. El análisis en vivo hace dos
  preguntas automáticas. Si dos casos parecen iguales en todo, pide un
  rasgo que los distinga. Si dos rasgos van siempre juntos, pide un caso que
  los separe. Así se detectan correlaciones espurias antes de convertirlas
  en reglas.
- **Método de decisiones críticas** (Klein, Calderwood y MacGregor, 1989).
  Se pide un caso real y difícil, y se pregunta por las pistas que
  importaron, las distinciones que se hicieron y qué lo hacía típico o no.
- **TEIRESIAS** (descrito en Feigenbaum, 1977), el sistema que adquiría
  conocimiento para MYCIN. Mostraba al experto un diagnóstico con el que no
  estaba de acuerdo, recorría con él el razonamiento hasta el punto donde
  falló y corregía la regla, hasta obtener la conformidad del experto. El
  trabajo del experto se concentraba donde discrepaba.

**Límites de la evidencia:** muestras pequeñas de los años 80 y 90, en
dominios de clasificación, y midiendo la productividad del entrevistador,
no el esfuerzo del experto.

### Qué cambia en Felix

Felix tiene el mismo cuello de botella: capturar candidatas es barato, y
cada una pide una decisión de la persona
([propuesta 16](propuestas/16-mejora-iterativa.md)). Si revisar cuesta más
de lo que la base devuelve, la base no sube.

1. **Revisar por excepción.** Al estilo de TEIRESIAS, Felix muestra lo que
   predice en situaciones reales y la persona concentra su trabajo donde no
   está de acuerdo; el desacuerdo señala qué principio corregir. **El
   silencio no es evidencia:** una predicción solo cuenta como confirmada
   con una aceptación explícita de la persona, que puede darse en lote y en
   un gesto. Así se conserva la regla del 08 de que solo la evidencia
   humana promueve.
2. **Preguntas ancladas a un caso.** La pregunta de exploración del 08,
   "¿en toda situación con X, decides Y?", se mantiene con su formato —
   aceptar o dar un contraejemplo —, del que depende el teorema de
   terminación de Ganter. Lo que cambia es que se presenta junto al caso
   que la motiva, porque la evidencia favorece trabajar sobre casos
   concretos.
3. **Las dos preguntas de la rejilla, automáticas.** Dos situaciones con
   los mismos rasgos y distinta decisión generan "¿qué las distingue?". Dos
   rasgos que siempre van juntos generan "¿hay un caso que los separe?". La
   primera es la precondición fallida de la generalización de silencios del
   08; la segunda ataca los rasgos espurios.
4. **Los casos difíciles primero.** En una conversación, el caso crítico es
   el momento en que la persona corrigió o rechazó lo que hizo el agente.
   Esas situaciones son las que más información dan y las primeras que
   deben entrar al contexto de conducta.
5. **Medir el esfuerzo, no preguntarlo.** La métrica es principios
   confirmados por minuto de la persona. Es una adaptación nuestra: Hoffman
   midió la productividad del entrevistador, no el esfuerzo del experto. Si
   baja, se cambia de técnica. No se pregunta a la persona qué técnica
   prefiere: su impresión no predice el rendimiento.

## 3. Cuándo una anomalía derriba un principio

### Lo que dice la literatura

**Ninguna observación refuta sola.** Duhem (1914) mostró que un experimento
solo prueba que hay al menos un error en el grupo de hipótesis que se puso
a prueba, no cuál. Popper aceptó que ajustar las hipótesis auxiliares es
legítimo, y condenó solo el ajuste *ad hoc*; además pidió que la anomalía
fuera un efecto reproducible, no un hecho aislado.

**Lakatos (1970)** evalúa series de teorías que comparten un **núcleo
duro**. Las refutaciones se dirigen contra un **cinturón protector** de
hipótesis auxiliares, no contra el núcleo. Un programa es **progresivo** si
cada ajuste predice hechos nuevos y parte de ellos se corrobora; es
**degenerativo** si sus ajustes solo se fabrican después del hecho. Para
Lakatos, la refutación no es el criterio de abandono; el progreso sí.
**Disputado:** si hay que abandonar un programa degenerativo cuando no
existe rival.

**Quine (1951)** describe las creencias como una red que toca la
experiencia solo por los bordes: cualquier creencia puede salvarse
ajustando el resto, y ninguna es inmune. Elige qué revisar por
conservadurismo — el menor cambio, lo menos central —. El atrincheramiento
de Gärdenfors y Makinson (1988), que el capítulo 03 usa, formaliza esa
centralidad.

**Kuhn (1962)** describe la ciencia normal: las anomalías se ignoran o se
explican, y la crisis llega cuando se acumulan y paralizan la práctica. No
da reglas para pesarlas.

**La revisión de creencias no priorizada** (Hansson, 1999) estudia
operaciones que, a diferencia de la revisión AGM clásica, no aceptan
siempre la entrada nueva (el postulado de Éxito). Dos ejemplos:

- **Semirrevisión:** se añade la entrada y luego se consolida el conjunto,
  de modo que la entrada puede no quedar.
- **Revisión filtrada** (Makinson, 1997): hay un núcleo de creencias que
  nunca se abandona, y una entrada que lo contradice se rechaza.

### Qué cambia en Felix

1. **La distinción del 08 tiene parientes formales.** En el 08, una
   observación discordante baja la confianza del axioma (Definición 14) y
   solo propone retirarlo si la confianza sobre situaciones posteriores cae
   bajo $\theta$; una objeción explícita abre una propuesta de retiro o de
   acotación, que aceptada degrada un nivel (en `hypothesis`, el retiro); y
   la decisión es siempre de la persona. La revisión no priorizada respalda la idea general — no
   toda entrada nueva debe imponerse —, pero el retiro del 08 es una
   operación propia, no una de las de Hansson. Es una analogía, no una
   derivación.
2. **Discordancias concentradas: proponer un refinamiento.** Una
   discordancia aislada no refuta; un patrón sí dice algo. Si las
   discordancias contra $h \Rightarrow c$ se concentran en situaciones con
   otro rasgo $r$, Felix propone el principio refinado — $h \Rightarrow c$
   salvo $r$, como relación `qualifies` o con un rasgo complemento de $r$
   — como **hipótesis inducida nueva**, con su propia confianza y sujeta
   al punto 3. La confianza del principio original no se corrige por
   decreto; se compara con la del refinado.
3. **Detectar principios degenerativos.** Un principio que sobrevive a
   fuerza de excepciones degenera, aunque su confianza siga alta: es la
   misma falla que el banco del 08 mostró con ruido, donde la lectura
   exacta cambió el principio por parches específicos. La prueba es la de
   Lakatos: cada excepción debe predecir decisiones en situaciones
   **posteriores** a ella. Se juzga solo cuando acumula soporte al menos
   $s$ en esas situaciones; antes queda pendiente, no degenerada. Si varias
   excepciones con soporte no predicen nada, son parches *ad hoc* y el
   principio se marca para revisión.
4. **Firme no es inmune.** Un principio `firm` resiste más porque tiene
   evidencia humana, y por eso su retiro sube a la persona (la Prioridad
   del 08). La analogía con el núcleo de la revisión filtrada es parcial:
   allí el núcleo nunca se abandona, y en Felix ningún nivel de standing
   bloquea la revisión.
5. **Comparar con rivales.** Cuando un rival explica más decisiones en
   situaciones posteriores, la comparación sube a la persona como pregunta.
   Es un disparador más, que se suma a la caída de confianza y a la
   objeción explícita; no los reemplaza.

## 4. Qué parte del criterio no se puede hacer explícita

### Lo que dice la literatura

**Los expertos deciden reconociendo, no comparando.** Klein, Calderwood y
Clinton-Cirocco (1986) estudiaron jefes de bomberos: en menos del 12 % de
los puntos de decisión hubo comparación de dos o más opciones. Lo habitual
era reconocer la situación como típica y aplicar la acción propia de ese
prototipo. De ahí salió el modelo de decisión por reconocimiento (RPD), que
Klein desarrolla en *Sources of Power* (1998). Es **compatible** con la
forma "rasgos → decisión" de la Definición 9 (inferencia nuestra). Pero el modelo tiene una etapa más: antes
de actuar, el experto **simula mentalmente** si la acción funcionará aquí,
y el reconocimiento genera **expectativas** sobre lo que debería pasar.

**La intuición experta solo es fiable en ciertas condiciones.** Kahneman y
Klein (2009) concluyen que juzgar una intuición exige valorar si el entorno
es lo bastante regular y si la persona tuvo ocasión de aprender sus
regularidades. Y, según su resumen: "Subjective experience is not a
reliable indicator of judgment accuracy."

**Hay criterio que no cabe en reglas.** Dreyfus y Dreyfus (*Mind over
Machine*, 1986) describen cinco etapas de pericia: el novato sigue reglas
sin contexto; el experto actúa con fluidez, sin reglas explícitas. Hubert
Dreyfus extendió esto a una crítica de la inteligencia artificial basada
en reglas. **Disputado:** la crítica tuvo réplicas, y en dominios como la
medicina se observa una mezcla de lo implícito y lo explícito.

**El paso de tácito a explícito tiene evidencia débil.** El modelo SECI de
Nonaka y Takeuchi (1995) describe cuatro conversiones: socialización,
externalización, combinación e internalización. Gourlay (2006) objeta que
la evidencia de esas conversiones admite explicaciones más simples, y que
el modelo ignora el conocimiento inherentemente tácito.

**Guardar casos, no solo reglas.** El razonamiento basado en casos (Aamodt
y Plaza, 1994) sigue un ciclo de cuatro pasos: recuperar el caso más
parecido, reusarlo, revisar la solución y retener lo aprendido. Retener una
experiencia concreta suele ser más fácil que generalizar desde ella, y hay
sistemas híbridos de reglas y casos.

### Qué cambia en Felix

1. **Guardar casos además de reglas.** Cada situación con decisión humana
   se guarda como caso: rasgos, decisión, resultado y el porqué si lo hubo.
   Las reglas inducidas enlazan a los casos de los que salieron. El criterio
   que nunca será regla vive en los casos y se recupera por semejanza.
2. **Comprobar tipicidad antes de aplicar.** Es el análogo pobre de la
   simulación mental: antes de informar "aplica el axioma X", Felix
   comprueba si la situación se parece a los casos del axioma. Si tiene
   rasgos que no aparecieron en ninguno, lo informa como aplicable con
   reservas, no como decisión.
3. **Expectativas que escalan.** Un axioma puede declarar qué se espera que
   ocurra al aplicarlo. Si la expectativa no se cumple, la situación sube a
   la persona en vez de resolverse sola.
4. **Dominio de validez por principio.** Cada principio guarda en qué
   contextos se confirmó y si hubo retroalimentación sobre el resultado.
   Fuera de ese dominio se informa con menor confianza. La seguridad con
   que la persona afirma un principio no cuenta como validación.
5. **Contrastar lo declarado con lo decidido.** Una regla que la persona
   formula puede no ser la que de verdad usa. Toda regla declarada se
   contrasta con las decisiones reales antes de promoverse, que es lo que
   el lazo de falsación del 08 ya exige.

## Síntesis: el lazo de mejora con estos ajustes

| Paso del lazo | Ajuste que aporta la literatura | Sección |
|---|---|---|
| Reconocer | Comprobar tipicidad y dominio de validez | 4 |
| Informar | Con reservas fuera de lo típico; expectativas declaradas | 4 |
| Capturar | Guardar el caso completo; registrar si sus rasgos se anotaron a ciegas | 1, 4 |
| Inducir | Anotación a ciegas, invarianza donde hay datos, estabilidad por submuestreo, sin rasgos que nombran casos | 1 |
| Preguntar | Por excepción y con aceptación explícita, junto al caso; las dos preguntas de la rejilla; casos difíciles primero | 2 |
| Promover | Contrastar lo declarado con lo decidido; los empates de arraigo no se promueven | 1, 4 |
| Falsar | Refinamientos como hipótesis nuevas; detectar parches que no predicen; comparar con rivales | 3 |
| Medirse | Principios confirmados por minuto de la persona | 2 |

Dos observaciones sobre el diseño en conjunto. El lazo de uso — reconocer,
informar, capturar — es casi paso por paso el ciclo del razonamiento basado
en casos, y el lazo de inducción añade lo que ese ciclo no tiene: subir a
principios y falsarlos. Y el recorrido completo se parece a las
conversiones de SECI — capturar es externalizar, inducir es combinar,
informar es internalizar —, con la advertencia de que la evidencia de SECI
es débil: sirve como mapa, no como respaldo.

## Lo que este capítulo no afirma

- **No valida el diseño.** Las implicaciones para Felix son inferencias
  razonadas desde la literatura, no resultados medidos. Cada una es una
  hipótesis que el banco de la
  [teoría plantada](../evaluation/teoria-plantada/README.md) o el uso real
  tienen que poner a prueba.
- **Muchas fuentes se leyeron de segunda mano.** Solo las marcadas **[T]**
  se leyeron completas. Las **[S]** (Goodman, Quine, Lakatos, Duhem,
  Popper, Kuhn, Sober, Makinson, Gärdenfors y Makinson) se conocen por la
  SEP; las **[R]**, por su resumen; y el contenido de las **[M]**
  (Kuznetsov, Guarino y Welty, Polanyi, Klein 1998, Burton et al.) se
  describe desde la literatura secundaria.
- **La evidencia empírica es de otros dominios.** Bomberos, diagnóstico y
  tareas de clasificación, con muestras pequeñas de los años 80 y 90. Que
  se traslade al criterio de una persona que trabaja con agentes de IA es
  una suposición.
- **No resuelve el problema de la inducción.** Ninguna prueba indirecta de
  la sección 1 garantiza que un rasgo generalice.

## Veredicto

**Orientación fundada, no garantía.** La literatura no da a Felix ningún
teorema nuevo, pero convierte la "curaduría humana" del capítulo 06 en
prácticas concretas: pruebas indirectas de proyectabilidad, técnicas de
extracción con rendimiento medido, una teoría de cuándo absorber una
anomalía, y un límite claro: parte del criterio vivirá siempre en casos y
no en reglas. Ese límite es el hallazgo con más consecuencias para el
diseño: **Felix necesita guardar casos además de reglas**, y recuperar por
semejanza lo que no se deja escribir como implicación.

## Fuentes

Nivel de verificación: **[T]** texto completo leído; **[R]** resumen leído
(Crossref, OpenAlex o editorial); **[S]** comprobado a través de una
entrada de la SEP que lo cita; **[M]** solo metadatos bibliográficos.

- Aamodt, A. y Plaza, E. (1994). Case-based reasoning: foundational issues,
  methodological variations, and system approaches. *AI Communications*
  7(1), 39–59. **[T]**
- Duhem, P. ([1914] 1954). *The Aim and Structure of Physical Theory*.
  Princeton University Press. **[S]**
- Dreyfus, H. L. y Dreyfus, S. E. (1986). *Mind over Machine*. Free Press.
  Vía Dreyfus, S. E. (2004), *Bulletin of Science, Technology & Society*
  24(3), 177–181. **[R]**
- Burton, A. M., Shadbolt, N. R., Rugg, G. y Hedgecock, A. P. (1990). The
  efficacy of knowledge elicitation techniques: a comparison across
  domains and levels of expertise. *Knowledge Acquisition* 2(2), 167–178.
  **[M]**; hallazgos vía Hoffman et al. (1995).
- Feigenbaum, E. A. (1977). The Art of Artificial Intelligence: I. Themes
  and case studies of knowledge engineering. *IJCAI-77*, 1014–1029. **[T]**
- Gaines, B. R. y Shaw, M. L. G. (1993). Knowledge acquisition tools based
  on personal construct psychology. *Knowledge Engineering Review* 8(1),
  49–85. **[T]**
- Gärdenfors, P. y Makinson, D. (1988). Revisions of knowledge systems using
  epistemic entrenchment. *TARK II*, 83–95. **[S]**
- Geirhos, R. et al. (2020). Shortcut learning in deep neural networks.
  *Nature Machine Intelligence* 2, 665–673. **[R]**
- Goodman, N. (1955). *Fact, Fiction, and Forecast*. Harvard University
  Press. **[S]**
- Gourlay, S. (2006). Conceptualizing knowledge creation: a critique of
  Nonaka's theory. *Journal of Management Studies* 43(7), 1415–1436.
  **[R]**
- Guarino, N. y Welty, C. (2002). Evaluating ontological decisions with
  OntoClean. *Communications of the ACM* 45(2), 61–65. **[M]**
- Hansson, S. O. (1999). A survey of non-prioritized belief revision.
  *Erkenntnis* 50, 413–427. **[R]**; operaciones **[S]**
- Hoffman, R. R. (1987). The problem of extracting the knowledge of experts
  from the perspective of experimental psychology. *AI Magazine* 8(2),
  53–67. **[T]**
- Hoffman, R. R., Shadbolt, N. R., Burton, A. M. y Klein, G. (1995).
  Eliciting knowledge from experts: a methodological analysis.
  *Organizational Behavior and Human Decision Processes* 62(2), 129–158.
  **[T]**
- Kahneman, D. y Klein, G. (2009). Conditions for intuitive expertise: a
  failure to disagree. *American Psychologist* 64(6), 515–526. **[R]**
- Kaufman, S., Rosset, S., Perlich, C. y Stitelman, O. (2012). Leakage in
  data mining. *ACM TKDD* 6(4). **[R]**
- Kelly, G. A. (1955). *The Psychology of Personal Constructs*. Norton. Vía
  Gaines y Shaw (1993) **[T]**.
- Klein, G. A., Calderwood, R. y Clinton-Cirocco, A. (1986). Rapid decision
  making on the fire ground. *Proceedings of the Human Factors Society
  Annual Meeting* 30(6), 576–580. **[R]**
- Klein, G. A., Calderwood, R. y MacGregor, D. (1989). Critical decision
  method for eliciting knowledge. *IEEE Transactions on Systems, Man, and
  Cybernetics* 19(3), 462–472. **[R]**
- Klein, G. (1998). *Sources of Power*. MIT Press. **[M]**
- Kuhn, T. (1962). *The Structure of Scientific Revolutions*. University of
  Chicago Press. **[S]**
- Kuznetsov, S. O. (2007). On stability of a formal concept. *Annals of
  Mathematics and Artificial Intelligence* 49, 101–115. **[M]**
- Lakatos, I. (1970). Falsification and the methodology of scientific
  research programmes. En Lakatos y Musgrave (eds.), *Criticism and the
  Growth of Knowledge*, Cambridge University Press, 91–196. **[S]**
- Makinson, D. (1997). Screened revision. *Theoria* 63, 14–23. **[S]**
- Nonaka, I. y Takeuchi, H. (1995). *The Knowledge-Creating Company*. Oxford
  University Press. **[R]**
- Peters, J., Bühlmann, P. y Meinshausen, N. (2016). Causal inference by
  using invariant prediction. *Journal of the Royal Statistical Society B*
  78(5), 947–1012. **[R]**
- Polanyi, M. (1966). *The Tacit Dimension*. Doubleday; reimpresión de
  University of Chicago Press, 2009. **[M]**
- Popper, K. ([1934] 1959). *The Logic of Scientific Discovery*. Hutchinson.
  **[S]**
- Quine, W. V. O. (1951). Two dogmas of empiricism. *Philosophical Review*
  60, 20–43. **[S]**
- Quine, W. V. O. (1969). Natural kinds. En *Ontological Relativity and
  Other Essays*, Columbia University Press. **[S]**
- Rosenfeld, E., Ravikumar, P. y Risteski, A. (2021). The risks of invariant
  risk minimization. *ICLR 2021*. **[R]**
- Sober, E. (1994). No model, no inference. En Stalker (ed.), *Grue!*, Open
  Court. **[S]**
