# 08 — Inducción: de lo almacenado a lo fundamental

Los capítulos [02](02-no-contradiccion.md) a [05](05-evolucion.md) y
[07](07-memoria-documental.md) construyen un universo que **baja**: dados unos
invariantes, el check rechaza lo que los viola; dada una prioridad, la
revisión decide qué cede; dada una regla de reescritura, la evolución no deja
estados rotos. Ninguno **sube**: ninguno dice cómo, a partir del conocimiento
ya almacenado, se obtienen principios más fundamentales que lo expliquen y
que retroalimenten el universo. Este capítulo fija ese camino de subida, dice
qué parte de él es teorema y qué parte no puede serlo.

La respuesta corta: subir **no es deducir**. Es inducción, y la inducción no
preserva verdad. Lo que la matemática sí da es (1) una noción exacta de
"principio válido en lo observado", con una base canónica de cardinalidad
mínima que lo resume; (2) un protocolo interactivo que convierte esa base en
completa respecto de lo que el humano sabe; y (3) chequeos por situación de
conflicto, silencio, error y derivabilidad, en tiempo lineal. Todo ello
exige un precio de entrada que el resto del estudio no pagaba: **el
contenido de las reglas tiene que tener una parte formal**.

## El problema

La deducción va de los axiomas a sus consecuencias: dado $\Gamma$, obtiene
$\mathit{Cn}(\Gamma)$. Encontrar algo "más fundamental" que un conocimiento
$\mathcal{K}$ ya almacenado es el problema inverso: hallar $\Gamma$ tal que

$$\Gamma \models \mathcal{K}, \qquad \Gamma \text{ coherente}, \qquad
\Gamma \text{ más simple o más general que } \mathcal{K}.$$

El problema tiene tres rasgos que ningún formalismo elimina:

1. **No preserva verdad.** Que $\Gamma$ explique todo lo observado no
   implica que acierte en lo no observado. Es el problema clásico de la
   inducción, no un defecto de esta construcción.
2. **Está subdeterminado.** Muchos $\Gamma$ distintos explican el mismo
   $\mathcal{K}$, y $\Gamma = \mathcal{K}$ es una solución trivial. Elegir
   exige un criterio declarado — igual que el preorden $\preceq$ del
   capítulo 03 declara qué cede en una revisión.
3. **No puede operar sobre lo que el motor no ve.** Hoy el contenido de una
   regla vive en su cuerpo markdown, que el capítulo 06 deja explícitamente
   fuera de la garantía formal. Desde la prosa solo se puede inducir por
   juicio; para inducir con teoremas, el contenido tiene que estar en
   átomos.

Este capítulo resuelve (3) con una capa formal mínima, acota (2) con
criterios explícitos y deja (1) donde corresponde: en la evidencia humana y
en la falsación.

## La capa formal del contenido

La forma elegida son **cláusulas de Horn proposicionales**, escritas como
implicaciones con conclusión atómica. Es la forma más pobre que todavía
expresa "en esta clase de situación, se decide esto", y es exactamente la
que hace tratables los chequeos de las secciones siguientes.

**Definición 9 (Vocabulario y forma de conducta).** Un **vocabulario de
conducta** es un conjunto finito $M = R \uplus A$, donde $R$ son **rasgos de
situación** y $A$ son **decisiones**. $A$ está cerrado bajo complemento: para
cada decisión $a \in A$ existe su opuesta $\bar a \in A$, con
$\bar{\bar a} = a$. El vocabulario puede declarar además **exclusiones**:
pares de rasgos $\{r_1, r_2\}$ que no coexisten. Una **situación** es un
conjunto $S \subseteq R$; es **admisible** si no contiene ningún par
excluido. Una **implicación** sobre $M$ es un par $P \Rightarrow m$ con
$P \subseteq M$ y $m \in M$; es de **decisión** si $m \in A$ y de
**reconocimiento** si $m \in R$. Una teoría es un conjunto finito $\Gamma$
de implicaciones; $\Gamma_A$ y $\Gamma_R$ son sus partes de decisión y de
reconocimiento. Escribimos $P \Rightarrow Q$, con $Q \subseteq M$, como
abreviatura del conjunto $\{P \Rightarrow m : m \in Q\}$.

La **forma** de una regla de conducta es una implicación de decisión con
premisa en $R$. Una implicación de reconocimiento ("toda situación con
estos rasgos es de tal clase") no es una regla de conducta: es parte del
vocabulario, y se almacena con él (ver Instanciación).

(Advertencia notacional: $M$, $R$ y $A$ son nombres estándar de la
literatura de análisis formal de conceptos. $R$ no tiene relación con el
conjunto de revisión admisible de la Definición 4 (capítulo 03) ni con el
lado derecho de una regla de reescritura (capítulo 05); $A$ no es el
conjunto de átomos retirados de la Definición 3; y la decisión observada
$D_o$ de la Definición 11 no es el grafo intermedio $D$ del doble pushout.
El contexto desambigua.)

Una regla ficticia de cocina como `un-plato-fallido-revisa-su-familia` tiene
por forma $\{\mathit{plato\text{-}fallido}\} \Rightarrow
\mathit{revisar\text{-}la\text{-}familia}$. La prosa sigue existiendo y sigue
fuera de la garantía; la forma es lo que el motor puede razonar. Que la
forma diga lo mismo que la prosa **no lo garantiza ningún teorema** (ver
Límites).

Una teoría $\Gamma$ define un operador de **cierre**: $\Gamma(X)$ es el menor
superconjunto de $X$ que, para cada $P \Rightarrow m \in \Gamma$ con
$P \subseteq \Gamma(X)$, contiene a $m$. El cierre existe, es único, y es
monótono en $X$ ($X \subseteq Y \Rightarrow \Gamma(X) \subseteq
\Gamma(Y)$) y en $\Gamma$ (añadir implicaciones nunca lo achica). Calcularlo
es encadenamiento hacia adelante sobre cláusulas de Horn, **lineal** en el
tamaño de $\Gamma$ (W. F. Dowling, J. H. Gallier, "Linear-time algorithms
for testing the satisfiability of propositional Horn formulae", *Journal of
Logic Programming* 1(3), 1984).

## Las tres fallas del criterio, definidas

Con el cierre, las fallas que una IA sufre al consultar el criterio dejan de
ser impresiones y pasan a ser propiedades decidibles de un par
$(\Gamma, S)$. La definición es **construcción nuestra**; su cómputo es el
cierre citado arriba.

**Definición 10 (Conflicto, silencio, error).** Sea $\Gamma$ una teoría
sobre $M$ y $S$ una situación admisible.

- $\Gamma$ está en **conflicto** en $S$ sii existe $a \in A$ con
  $\{a, \bar a\} \subseteq \Gamma(S)$: el criterio manda una cosa y su
  contraria.
- $\Gamma$ **calla** en $S$ sii $\Gamma(S) \cap A = \emptyset$: el criterio
  no decide nada y la IA tiene que adivinar.
- Si además se conoce la decisión humana $D \subseteq A$ tomada en $S$,
  $\Gamma$ **yerra** en $(S, D)$ sii existe $a \in D$ con
  $\bar a \in \Gamma(S)$: el criterio predice lo contrario de lo que el
  humano decidió.

Para una situación dada, cada una se decide con un cierre: tiempo lineal.

$\Gamma$ es **coherente** sii no está en conflicto en ninguna situación
admisible. Aquí la complejidad depende de las exclusiones:

- **Sin exclusiones**, la coherencia global se decide con **un solo
  cierre**: por monotonía, si alguna $S$ produce conflicto entonces
  $\Gamma(S) \subseteq \Gamma(R)$ también lo contiene, y recíprocamente $R$
  es una situación admisible.
- **Con exclusiones**, decidir la coherencia es **coNP-completo**. Está en
  coNP porque un conflicto se certifica con una situación y un cierre. La
  dureza sale de 3SAT: para cada variable $x$, dos rasgos excluyentes
  $x, \bar x$; para cada cláusula $C_j$ y cada literal $\ell \in C_j$, la
  implicación $\{\ell\} \Rightarrow a_j$; y además
  $\{a_1, \ldots, a_m\} \Rightarrow b$ y $\emptyset \Rightarrow \bar b$.
  Hay una situación admisible en conflicto sii alguna asignación parcial
  satisface todas las cláusulas, es decir, sii la fórmula es satisfacible.
  En ese régimen la coherencia se chequea sobre un **banco finito** de
  situaciones (abajo), y lo que el banco no cubre no está garantizado.

Las excepciones, que en Horn se modelan con rasgos complementarios
excluyentes (Límites), llevan precisamente al régimen con exclusiones. Es
el coste de que el criterio admita "salvo que".

Lectura práctica: un conflicto en una situación admisible son dos reglas
con decisiones opuestas cuyas premisas pueden darse juntas, sin que ninguna
declare en qué dominio vale. Se resuelve declarando la exclusión entre
rasgos (las premisas no coexisten) o estrechando una premisa (acotar el
dominio de una de las reglas). Leer esas dos salidas como las dos maneras
de resolver una tensión entre criterios es **construcción nuestra**.

## Lo observado: el contexto de conducta

La inducción parte de decisiones reales, no de reglas redactadas.

**Definición 11 (Contexto de conducta).** Un **contexto de conducta** es un
contexto formal $\mathbb{C} = (O, M, J)$ en el sentido de B. Ganter y
R. Wille (*Formal Concept Analysis: Mathematical Foundations*, Springer,
1999): $O$ es un conjunto finito de **situaciones observadas**,
$J \subseteq O \times M$ su incidencia, y cada $o \in O$ tiene
$o^J = S_o \uplus D_o$, con $S_o \subseteq R$ los rasgos presentes y
$D_o \subseteq A$ la decisión tomada. Una observación solo entra en $O$ si
su decisión tiene **origen decisión-humana** en el sentido del
[capítulo 03](03-revision.md): una decisión que la persona tomó o aceptó
explícitamente, nunca una que un agente registró por su cuenta. Esta
restricción es **construcción nuestra** y traslada al contexto la regla de
Felix de que el agente nunca se confirma a sí mismo.

Los operadores de derivación son los de Ganter y Wille: para $X \subseteq
O$, $X' = \{m \in M : \forall o \in X,\ (o, m) \in J\}$; para $Y \subseteq
M$, $Y' = \{o \in O : \forall m \in Y,\ (o, m) \in J\}$. Una implicación
$P \Rightarrow Q$ es **válida en $\mathbb{C}$** sii $P' \subseteq Q'$:
toda situación observada que tiene todo $P$ tiene todo $Q$. Un **concepto
formal** es un par $(X, Y)$ con $X' = Y$ e $Y' = X$; $X$ es su extensión
(qué situaciones) e $Y$ su intensión (qué tienen en común).

El teorema central es de J.-L. Guigues y V. Duquenne ("Familles minimales
d'implications informatives résultant d'un tableau de données binaires",
*Mathématiques et Sciences Humaines* 95, 1986; tratamiento de libro en
Ganter y Wille 1999, sec. 2.3): **todo contexto finito tiene una base
canónica de implicaciones**, determinada unívocamente por el contexto, que
es **correcta** (cada implicación suya es válida en $\mathbb{C}$),
**completa** (toda implicación válida en $\mathbb{C}$ se deduce de ella) y
de **cardinalidad mínima entre todos los conjuntos correctos y completos**.
Puede haber otras bases de igual tamaño; la canónica es la que el contexto
fija sin elecciones. Es la respuesta exacta a "¿cuáles son las
implicaciones que valen en lo que hemos visto?", con el énfasis en *lo que
hemos visto*.

## Axioma, teorema y qué es "más fundamental"

Decidir si una implicación individual se deduce del resto es barato: $r =
(P \Rightarrow m) \in \Gamma$ es **redundante** en $\Gamma$ sii $m \in
(\Gamma \setminus \{r\})(P)$, un cierre. Pero la redundancia regla por
regla no da una partición estable en axiomas y teoremas: dos reglas
idénticas son redundantes cada una respecto de la otra, y ninguna quedaría
como axioma. La partición se fija respecto de una **cubierta** elegida.

**Definición 12 (Cubierta, axioma y teorema).** Sea $\Gamma$ una teoría y
$\sigma$ un orden total sobre $\Gamma$. La **cubierta irredundante según
$\sigma$** se obtiene recorriendo $\Gamma$ en el orden $\sigma$ y
descartando cada implicación que sea redundante respecto de las que aún no
se descartaron. Las que quedan son los **axiomas** de $\Gamma$ según
$\sigma$; las descartadas son sus **teoremas**. Cada teorema tiene una
**derivación** — la secuencia de axiomas aplicados en el cierre que lo
deduce —, y esa derivación es una justificación auditable en el sentido del
capítulo 07.

La cubierta es equivalente a $\Gamma$ (cada descarte preserva el cierre) e
irredundante, y su cómputo cuesta un cierre por implicación. **No es
única**: depende de $\sigma$, la misma no-unicidad que el capítulo 03 asume
para la revisión. La construcción es la clásica de cubiertas mínimas de
dependencias funcionales; su uso para separar axiomas de teoremas de
conducta es **construcción nuestra**. En Felix, $\sigma$ es una decisión
declarada: por defecto se intenta descartar primero las **implicaciones de
decisión**, y dentro de ellas lo más específico (premisa más grande); a
igualdad, lo de menor prioridad en $\preceq$. Así la decisión queda en
pocos lugares — una cubierta voraz es irredundante, no mínima — y el
reconocimiento se conserva. La cubierta no es un paso opcional: con $h$ en el
vocabulario, la base canónica entrega $f \Rightarrow \{h, c\}$, y sin
cubierta $f \Rightarrow c$ sobrevive junto a $f \Rightarrow h$ y
$h \Rightarrow c$, de modo que la condición 4 de la Definición 13 falla. En
una corrida preliminar del banco de la teoría plantada sin cubierta, la
condición 4 no se cumplió en ninguna corrida; el banco publicado siempre
aplica la cubierta, con este orden y sin desempate por $\preceq$. Otros
órdenes no se probaron. Como los
teoremas se derivan solo de axiomas, las aristas de derivación van siempre
de la cubierta hacia fuera de ella y no forman ciclos.

**Definición 13 (Factorización).** Sea $\Gamma$ una teoría sobre $M$ y
$\Gamma^*$ una teoría sobre un vocabulario $M^* \supseteq M$, con rasgos
$R^* \supseteq R$. $\Gamma^*$ **factoriza** a $\Gamma$ sii:

1. $\Gamma^* \models \Gamma$: toda implicación de $\Gamma$ se deduce de
   $\Gamma^*$;
2. toda implicación de $\Gamma^*$ es válida en $\mathbb{C}$;
3. $\Gamma^*$ es coherente;
4. $|\Gamma^*_A| < |\Gamma_A|$, contando implicaciones con conclusión
   atómica;
5. $\Gamma^*$ es **estrictamente más fuerte** que $\Gamma$: existe una
   situación admisible $S \subseteq R^*$ con $\Gamma(S) \cap A
   \subsetneq \Gamma^*(S) \cap A$.

Un principio es **más fundamental** cuando aparece en una factorización:
concentra en menos implicaciones de decisión lo que antes estaba repartido,
deja el resto como reconocimiento ("esta situación es de tal clase"), y
decide en alguna situación donde antes no se decidía. La condición 4 sola
no basta: borrar una regla redundante la cumple sin explicar nada, y la
condición 5 lo excluye. La medida es **construcción nuestra**; su razón es
operativa: una decisión que vive en un solo axioma se corrige en un solo
lugar, y se aplica a toda situación futura que se reconozca de esa clase.

Una consecuencia que conviene decir en voz alta: por la condición 5, un
$\Gamma^*$ que factoriza decide en más situaciones, y por eso es **más
refutable**. Más fundamental significa más expuesto a contraejemplos, no
más seguro. La falsación (abajo) no es un adorno del protocolo: es el
precio de la generalidad.

## Ejemplo

Tres reglas ficticias de la cocina de un restaurante, con su forma:

| Regla | Forma |
|---|---|
| `cambiar-un-fondo-revisa-sus-platos` | $f \Rightarrow c$ |
| `un-plato-fallido-revisa-su-familia` | $d \Rightarrow c$ |
| `a-ojo-no-se-repite` | $p \Rightarrow g$ |

con rasgos $f$ = se cambió un fondo base, $d$ = un plato salió mal, $p$ = la
receta indica una cantidad «a ojo»; y decisiones $c$ = revisar todos los
platos de la familia, $g$ = fijar una medida con balanza o termómetro.
Cuatro situaciones observadas:

| | $f$ | $d$ | $p$ | $c$ | $g$ |
|---|---|---|---|---|---|
| $o_1$ | × | | | × | |
| $o_2$ | | × | | × | |
| $o_3$ | | | × | | × |
| $o_4$ | | × | × | × | × |

**La base canónica** de este contexto tiene seis implicaciones (calculadas
por pseudo-intensiones; entre paréntesis, el soporte $|P'|$):

| Implicación | Soporte | Lectura |
|---|---|---|
| $f \Rightarrow c$ | 1 | forma de regla |
| $d \Rightarrow c$ | 2 | forma de regla |
| $p \Rightarrow g$ | 2 | forma de regla |
| $g \Rightarrow p$ | 2 | premisa con decisión: no es forma de regla |
| $\{c, g, p\} \Rightarrow d$ | 1 | premisa con decisión: no es forma de regla |
| $\{c, d, f\} \Rightarrow \{g, p\}$ | 0 | vacua: nunca observada |

Leer la base exige dos filtros, y ninguno preserva la completitud del
teorema. El primero se queda con las premisas en $R$ (las formas de regla);
el segundo exige soporte mínimo $s$. Con $s = 1$ se descarta solo lo vacuo;
con $s = 2$ se descartaría también $f \Rightarrow c$, que es una regla
declarada y observada una sola vez. El umbral es curaduría.

**El concepto sin rasgo.** El retículo de conceptos contiene
$(\{o_1, o_2, o_4\}, \{c\})$: tres situaciones que comparten la decisión $c$
**sin ningún rasgo común en $M$**. Contrasta con $(\{o_3, o_4\}, \{p, g\})$,
cuya decisión sí comparte un rasgo. Un concepto así admite dos lecturas que
el análisis no distingue:

- hay un **principio sin nombre**: un rasgo que el vocabulario no tiene y
  que explica por qué esas situaciones exigen lo mismo; o
- hay **razones independientes**: $f$ y $d$ llevan a $c$ por motivos
  distintos, y lo que se observa es la disyunción $f \vee d \Rightarrow c$,
  que Horn expresa como dos cláusulas sin necesidad de un rasgo nuevo.

Por eso el concepto es una **pregunta**, no un hallazgo, y sube al humano
como pregunta concreta: «¿qué tienen en común estas situaciones?».
Supongamos que la respuesta es la primera y el rasgo es $h$ = "el plato
pertenece a una familia de recetas derivadas". Para que $h$
explique algo, su anotación tiene que ser **independiente de la decisión**:
se decide mirando la situación, antes de conocer o sin ver la decisión
tomada. Sin esa condición, marcar $h$ exactamente donde se decidió $c$
renombra la decisión: sobre $O$, $h$ y $c$ coinciden ($c \Rightarrow h$
también es válida), y la regla $h \Rightarrow c$ sería verdadera por
construcción. La independencia de la anotación es **construcción nuestra**,
y es lo que hace falsable lo que sigue.

Con $h$ anotado en $o_1, o_2, o_4$, son válidas $f \Rightarrow h$,
$d \Rightarrow h$ y $h \Rightarrow c$, y la teoría

$$\Gamma^* = \{f \Rightarrow h,\ d \Rightarrow h,\ h \Rightarrow c,\ p
\Rightarrow g\}$$

factoriza a $\Gamma = \{f \Rightarrow c,\ d \Rightarrow c,\ p \Rightarrow
g\}$: deduce sus tres implicaciones, todas son válidas, es coherente
($\Gamma^*(R^*) = \{f, d, p, h, c, g\}$ no tiene par complementario), baja
de tres a dos implicaciones de decisión, y en la situación $\{h\}$ decide $c$
donde $\Gamma$ callaba. $f \Rightarrow c$ y $d \Rightarrow c$ pasan a ser
teoremas, con derivaciones $\{f \Rightarrow h,\ h \Rightarrow c\}$ y
$\{d \Rightarrow h,\ h \Rightarrow c\}$. La predicción nueva — en una
situación futura reconocida como $h$, sin $f$ ni $d$, se decide $c$ — es lo
que se pone a prueba.

## Tres fuentes de inducción

Las tres comparten la salida (implicaciones candidatas) y difieren en
garantía.

### 1. Lectura de la base canónica

Calcular la base de Guigues–Duquenne de $\mathbb{C}$ y leerla con los dos
filtros del ejemplo. Garantía: correcta y completa **respecto de $O$**, por
teorema, **antes** de filtrar; después de filtrar, solo correcta. Cautelas:

- **Implicaciones vacuas.** Si ninguna situación observada tiene todo $P$
  ($P' = \emptyset$), entonces $P \Rightarrow M$ es válida: "nunca visto"
  se lee como "implica todo". No es conocimiento, es ausencia de datos. Se
  filtra exigiendo **soporte** mínimo $|P'| \geq s$, noción tomada de la
  minería de reglas de asociación (R. Agrawal, T. Imieliński, A. Swami,
  "Mining association rules between sets of items in large databases",
  *Proc. ACM SIGMOD*, 1993). Aplicarla a la base canónica es **construcción
  nuestra**.
- **Tamaño.** La base canónica puede ser exponencial en el tamaño del
  contexto, y contar sus premisas (las pseudo-intensiones) es #P-difícil
  (S. O. Kuznetsov, "On the intractability of computing the
  Duquenne–Guigues base", *Journal of Universal Computer Science* 10(8),
  2004). Con vocabularios de decenas de atributos es practicable; el
  régimen se declara, como en el capítulo 04.

### 2. Exploración de atributos

El protocolo interactivo de B. Ganter (Ganter y Wille 1999, sec. 2.4; con
conocimiento de fondo, B. Ganter, "Attribute exploration with background
knowledge", *Theoretical Computer Science* 217(2), 1999; libro:
B. Ganter, S. Obiedkov, *Conceptual Exploration*, Springer, 2016). En cada
paso, el algoritmo toma la siguiente pseudo-intensión $P$ relativa a las
implicaciones ya aceptadas y pregunta al experto por $P \Rightarrow P''$:
"¿en toda situación con $P$, se da también $P''$?". El experto **acepta**
— la implicación queda en el conjunto de implicaciones aceptadas — o da un
**contraejemplo** — una situación que entra en $O$ y la refuta. **Teorema**
(Ganter): si el experto responde de forma consistente sobre un dominio fijo,
el proceso termina y las implicaciones aceptadas forman la base canónica de
las implicaciones válidas **en el dominio del experto**, no solo en lo
observado. Con conocimiento de fondo, son la base canónica **relativa** a
ese conocimiento.

Es la garantía más fuerte del capítulo, y encaja con la epistemología de
Felix: la IA propone, el humano decide. Tratar cada aceptación como
evidencia de aceptación explícita de la persona, y cada contraejemplo como
situación nueva con origen decisión-humana, es **construcción nuestra**.
Su relación con el aprendizaje exacto de teorías de Horn por consultas (D. Angluin,
M. Frazier, L. Pitt, "Learning conjunctions of Horn clauses", *Machine
Learning* 9, 1992) está estudiada en M. Arias, J. L. Balcázar,
"Construction and learnability of canonical Horn formulas", *Machine
Learning* 85(3), 2011. Coste: el número de preguntas es al menos el tamaño
de la base, que puede ser exponencial; la hipótesis de "dominio fijo"
choca con un criterio que cambia en el tiempo (Límites).

### 3. Generalización de silencios

Cuando $\Gamma$ calla en una situación observada $o$, la candidata trivial
es $S_o \Rightarrow D_o$. **Precondición**: que sea válida en $\mathbb{C}$.
Si dos observaciones tienen los mismos rasgos y decisiones distintas, no lo
es, y lo que falta no es una regla sino un rasgo que las distinga (la
pregunta vuelve al humano). Generalizar es buscar una premisa **minimal por
inclusión** que siga siendo válida en $\mathbb{C}$ y coherente con
$\Gamma$.

La versión exacta del problema es dura por dos lados. Hallar la premisa
**más chica** consistente con los datos es NP-difícil, por reducción desde
cubrimiento de conjuntos (D. Haussler, "Quantifying inductive bias: AI
learning algorithms and Valiant's learning framework", *Artificial
Intelligence* 36(2), 1988). Y la abducción con teorías de Horn — decidir si
existe un conjunto de hipótesis consistente que explique una observación —
es NP-completa (B. Selman, H. Levesque, "Abductive and default reasoning: a
computational core", *Proc. AAAI*, 1990; T. Eiter, G. Gottlob, "The
complexity of logic-based abduction", *Journal of the ACM* 42(1), 1995),
aunque es polinómica para teorías de Horn definidas. Esos resultados
motivan la restricción; no prueban que sea la única salida. $U$ se
restringe a **una sola implicación** y a un procedimiento voraz: quitar
rasgos de la premisa uno a uno, conservando cada eliminación solo si la
implicación sigue válida en $\mathbb{C}$ y $\Gamma$ sigue coherente.

El resultado es **minimal por inclusión**. Las premisas válidas y las
premisas coherentes forman familias cerradas hacia arriba (una premisa más
chica aplica en más situaciones, y por tanto tiene más oportunidades de
contraejemplo y de conflicto), así que si quitar un rasgo falló en algún
paso, también falla desde cualquier premisa menor. **No es mínimo ni
único**: depende del orden en que se prueban los rasgos. El procedimiento y
su restricción son **construcción nuestra**.

### La invención de rasgos no es automática

Ninguna de las tres fuentes crea vocabulario. El ejemplo lo mostró: el
retículo **señala** un concepto cuya intensión no tiene rasgos, pero no dice
si falta un rasgo ni cuál es. La invención de predicados existe como
problema estudiado en programación lógica inductiva (S. Muggleton,
W. Buntine, "Machine invention of first-order predicates by inverting
resolution", *Proc. ICML*, 1988), pero el rasgo inventado por una máquina es
una propuesta de nombre, no una explicación. En $U$, la IA puede
**proponer** el rasgo y su definición; la extensión del vocabulario es una
decisión humana, igual que las extensiones de la instanciación del capítulo
01. Leer esos conceptos como señal de un principio sin nombre es
**construcción nuestra**.

## Ruido: implicaciones parciales

Las tres fuentes anteriores exigen **validez exacta**: una implicación vale
solo si ninguna situación observada la contradice. Un criterio personal
nunca es perfectamente consistente; a veces la persona se aparta de él sin
que eso sea un cambio de criterio. Con validez exacta, una sola observación
discordante elimina el principio, y la probabilidad de encontrarla crece con
los datos: **más evidencia, menos principio**. El banco de la teoría
plantada lo midió (Validación empírica): con ruido en el 5 % de las
situaciones — se agrega o se quita una decisión al azar, cerca de 1,25 %
por decisión —, el principio escondido sobrevive como implicación exacta en
el 85 % de las corridas con 40 situaciones (IC95 Wilson [0,64; 0,95]) y en
el 35 % con 320 ([0,18; 0,57]), con una confianza media de 0,993. En su
lugar aparecen parches específicos.

**Definición 14 (Confianza e implicación parcial).** La **confianza** de
$P \Rightarrow m$ en $\mathbb{C}$, con $P' \neq \emptyset$, es

$$\mathit{conf}(P \Rightarrow m) = \frac{|(P \cup \{m\})'|}{|P'|}.$$

Dados un soporte mínimo $s$ y un umbral $\theta \in (0, 1]$, la implicación
es **parcialmente válida** sii $|P'| \geq s$ y $\mathit{conf}(P \Rightarrow
m) \geq \theta$. Con $\theta = 1$ se recupera la validez exacta de la
Definición 11 restringida a premisas con soporte al menos $s$ (la Definición
11 admite además las implicaciones vacuas, con $P' = \emptyset$).

Con implicaciones parciales, toda mención de validez en las Definiciones 11
a 13 se lee como validez parcial: en particular, la condición 2 de la
Definición 13 pasa a exigir que cada implicación de $\Gamma^*$ sea
parcialmente válida. Las garantías exactas de la base canónica y de la
exploración valen solo con $\theta = 1$.

Las implicaciones parciales y su base tienen teoría propia en el análisis
formal de conceptos (M. Luxenburger, "Implications partielles dans un
contexte", *Mathématiques, Informatique et Sciences Humaines* 113, 1991), y
la confianza es la de las reglas de asociación (Agrawal et al. 1993). $U$
no adopta esa base: enumera premisas acotadas — de a lo más dos atributos —
con soporte y confianza mínimos, y aplica la cubierta de la Definición 12.
La enumeración acotada es **construcción nuestra**.

Tres consecuencias que cambian el resto del capítulo:

- **La deducción deja de ser segura.** Con implicaciones parciales, el
  cierre encadena confianzas menores que 1, y la confianza de una
  conclusión derivada puede ser menor que $\theta$. Un teorema derivado de
  axiomas parciales es una **predicción**, no una consecuencia válida en
  $\mathbb{C}$.
- **La coherencia se vuelve más frágil.** Dos implicaciones parciales con
  decisiones opuestas pueden superar ambas el umbral. Los chequeos de la
  Definición 10 siguen aplicando y detectan ese conflicto.
- **El umbral pide datos.** En el banco, la lectura parcial con
  $\theta = 0{,}9$ y soporte 2 conserva el principio en el 100 % de las
  corridas y supera a la exacta desde unas 160 situaciones (98,5 % de
  acierto en el banco de entrenamiento, IC95 [95,7; 100], frente a 87,4 %,
  [83,4; 91,3], con 320 y $h$ anotado por oráculo). Con 40 a 80 situaciones
  rinde **peor**,
  porque deja pasar coincidencias. $s$ y $\theta$ son curaduría, y el
  banco no los calibró. Este remedio se diseñó después de ver la falla y se
  probó en el mismo banco y con las mismas semillas: es evidencia de que
  funciona en ese régimen, no una validación independiente.

## El lazo de retroalimentación

La subida no es un mecanismo aparte que mute el universo por su cuenta. Se
expresa con las operaciones que el estudio ya fundó, más un chequeo y una
operación propios.

**El chequeo de $\Gamma$ no es parte de $I$.** Las formas viven en una clave
de productor, fuera de la firma que $I$ cuantifica, y el cierre de Horn no
es expresable en FO (abajo). Por eso la transacción del capítulo 05 se
extiende con un **segundo chequeo**: tras cada regla, el candidato se admite
solo si satisface $I$ **y** si la teoría vigente no está en conflicto
(Definición 10) en ninguna situación del banco. Con rasgos excluyentes, ese
segundo chequeo es exacto solo sobre el banco. La extensión es
**construcción nuestra**.

El lazo tiene cinco pasos:

1. **Inducir.** Una de las tres fuentes, en su lectura exacta o en la
   lectura parcial de la Definición 14, produce una implicación candidata.
   La lectura parcial no es una cuarta fuente: es la misma enumeración con
   $\theta < 1$.
2. **Admitir como hipótesis.** La candidata entra como nodo con
   $\mathit{Standing}$ `hypothesis` y origen inferencia-IA — lo más bajo del
   preorden $\preceq$ del capítulo 03 —, con su rationale (capítulo 07): un
   nodo $\mathit{Pregunta}$ que la motivó y una $\mathit{Resolución}$ que
   registra la fuente y el soporte. La entrada es una regla DPO bajo la
   transacción extendida.
3. **Comprimir.** Se recalcula la cubierta de la Definición 12. Cada
   teorema recibe una arista `implica` (capítulo 07) desde cada axioma de su
   derivación — `derived_from` en la serialización OKF —, y la derivación
   se almacena como certificado. El teorema **no pierde nada**: conserva su
   cuerpo, su evidencia y su standing. Comprimir es declarar una derivación,
   no borrar.
4. **Falsar.** El axioma se evalúa contra situaciones **posteriores** a su
   inducción, con rasgos anotados sin ver la decisión. Evaluarlo contra las
   situaciones que lo originaron es circular — es válido en ellas por
   construcción. Cada acierto en una situación nueva con decisión humana es
   evidencia; cada error de la Definición 10 es una **observación
   discordante**, que baja la confianza del axioma (Definición 14) pero no
   lo retira por sí sola.
5. **Promover o retirar.** La promoción sigue los umbrales de la escalera
   de universos de Felix
   ([fase 10](plan/10-criterio-distribuible.md)), exige evidencia humana
   — el agente que indujo el axioma no puede promoverlo — y, para llegar a
   `firm`, una $\mathit{Resolución}$ con arista `justifica` hacia el axioma
   (ID1, [capítulo 07](07-memoria-documental.md)). El axioma entra en
   **retiro por refutación** (abajo) en dos casos: cuando su confianza
   **sobre las situaciones posteriores a su inducción** cae bajo $\theta$
   con soporte al menos $s$ — la misma regla anticircular del paso 4 —, o
   cuando el humano lo **objeta explícitamente** — una objeción sobre el
   principio mismo, no sobre una situación. En el repositorio de criterio,
   una objeción no retira ni degrada sola (fase 10, U12): marca el criterio
   para revisión y abre una propuesta de retiro o de acotación con su
   expediente ([propuesta 16](propuestas/16-mejora-iterativa.md), M7).
   Para un axioma inducido, que vive en `hypothesis`, este capítulo lee la
   aceptación de esa propuesta como retiro; en standings superiores, como
   la degradación de un nivel.

La distinción entre observación discordante y objeción explícita es
**construcción nuestra**, y es la que el ruido exige. Una persona que una
vez decide distinto en una situación concreta no ha dicho que su principio
sea falso; una persona que dice "eso no es así" sí. La primera se acumula
como frecuencia; la segunda es una decisión. Por eso un axioma de origen
inferencia-IA sobrevive a una decisión humana discordante sin contradecir
el preorden del capítulo 03: un axioma parcial afirma una frecuencia, y una
sola observación no la contradice.

**Retiro por refutación.** La revisión de la Definición 4 (capítulo 03) se
dispara por violación de $I$, y refutar una implicación contra
$\mathbb{C}$ no viola $I$; por eso el retiro es una operación propia,
**construcción nuestra**, ejecutada bajo la transacción del capítulo 05:

- **Prioridad.** La objeción explícita y las observaciones discordantes
  tienen origen decisión-humana. Si el axioma es de origen inferencia-IA,
  cede por el preorden del capítulo 03. Si ya acumuló evidencia humana, el
  retiro no se aplica solo: la elección sube al humano, como en los empates
  del capítulo 03 — y si el disparo fue la caída de confianza, la pregunta
  es si el criterio cambió o si las discordancias fueron excepciones. En
  Felix, además, la última palabra es siempre de la persona (propuesta 16,
  P3): el preorden ordena el expediente, no ejecuta el retiro.
- **Acta.** La $\mathit{Resolución}$ que registra la objeción, o la caída de
  confianza con las observaciones que la causaron, actúa
  como nodo desplazante: un $\mathit{RegistroSupersesión}$ fechado la
  conecta con el axioma retirado por el camino `supersede` que exigen ID2 e
  ID3, y el axioma se retipa a $\mathit{Retirado}$ (capítulo 07).
- **Aristas.** ID4 prohíbe que un nodo retirado conserve aristas que no
  sean `supersede`, así que sus aristas `implica` se borran en la misma
  operación. Como su número depende del estado, la regla es un **esquema
  instanciado por estado**, igual que el retiro con cascada del capítulo
  05.
- **Dependientes.** Cada teorema que dependía del axioma se **rechequea
  contra el $\mathbb{C}$ vigente**, con el mismo soporte y umbral. Si sigue
  parcialmente válido, recupera su lugar en la cubierta (Definición 12,
  recalculada). Si las mismas observaciones lo dejan bajo el umbral — las
  situaciones con $f$, $h$ y $\bar c$ cuentan a la vez contra
  $h \Rightarrow c$ y contra $f \Rightarrow c$ —, entra él también en el
  retiro por refutación, con la misma regla de prioridad.

**Auditar derivaciones.** La derivabilidad de Horn incluye la
alcanzabilidad — una cadena de implicaciones con premisa unitaria es un
camino —, y la alcanzabilidad no es definible en FO (L. Libkin, *Elements of
Finite Model Theory*, Springer, 2004, cap. 3). Por eso una arista `implica`
declarada puede chequearse por FO (existe, va de un nodo vigente a otro),
pero que la derivación sea **correcta** se verifica fuera de $I$, como
certificado: la secuencia de implicaciones aplicadas se almacena y un
verificador la recorre en tiempo lineal. La separación es **construcción
nuestra**.

## Contenido y estructura: $\Gamma$ no es $I$

Conviene no confundir los dos niveles. $I$ (capítulos 01 y 02) son
invariantes **sobre el grafo**: cómo debe estar hecho el universo.
$\Gamma$ son implicaciones **sobre situaciones**: cómo se decide. Los
axiomas inducidos en este capítulo son nodos de $U$, no oraciones de $I$;
el check de $I$ evalúa su estructura (standing, aristas, actas) y el
segundo chequeo de la transacción evalúa su contenido. Inducir nuevos
invariantes para $I$ — que también es "subir" — queda fuera de este
capítulo: es curaduría de $I$ y sigue siendo humana
([capítulo 06](06-limites.md)).

## Instanciación en Felix

- **Vocabulario.** $M$, sus pares $a / \bar a$, sus exclusiones y sus
  implicaciones de reconocimiento son un artefacto propio del bundle,
  versionado y curado por el humano. Cada rasgo y cada decisión tiene
  definición en prosa, escrita de modo que el rasgo se pueda anotar sin
  conocer la decisión.
- **Forma de una regla.** La implicación de decisión vive en el frontmatter,
  junto a la prosa, como clave de productor (OKF §4.1). Una regla sin forma
  sigue siendo válida; simplemente no participa de la inducción ni del
  segundo chequeo.
- **Situaciones.** Los casos con decisión de la persona (propuesta 16, M2)
  y las evidencias que ella confirmó son la fuente de $O$: cada uno aporta
  una decisión con origen decisión-humana. Anotar sus rasgos es una
  traducción de la conversación a atributos, y es juicio, no teorema.
- **Materias.** Cada caso registra su materia (cocina, tipografía, código…).
  Un principio que vale en varias materias se expresa en un vocabulario
  abstracto que cada materia instancia con sus propios rasgos; la
  correspondencia entre vocabularios es curaduría, como el vocabulario
  mismo (propuesta 16, M5).
- **Banco de prueba.** Las situaciones de sesiones posteriores a cada
  inducción forman el banco contra el que se falsan los axiomas (paso 4 del
  lazo). Las situaciones adversariales — fabricadas por un agente que ve las
  reglas pero no las decisiones humanas — sirven para buscar conflictos y
  silencios; no pueden detectar errores, porque no traen decisión humana.

## Validación empírica

La maquinaria de este capítulo se probó contra una **teoría plantada**: una
teoría de Horn conocida, con un rasgo intermedio $h$ ($f, d, k, q
\Rightarrow h$ y $h \Rightarrow c$), de la que se generan situaciones y se
borra $h$. La causa $q$ queda fuera del entrenamiento para medir
predicción, y un **control** — la decisión $e$ con dos razones
independientes y ningún rasgo intermedio — pone a prueba la afirmación de
que la señal no distingue un principio sin nombre de una disyunción. El
banco, su método y lo que no afirma están en
[`evaluation/teoria-plantada/`](../evaluation/teoria-plantada/README.md), y
la salida completa, con intervalos, en
[`RESULTADOS.md`](../evaluation/teoria-plantada/RESULTADOS.md). Resultados
con 20 semillas; entre corchetes, el intervalo al 95 % (Wilson para
proporciones de corridas, bootstrap sobre las semillas para medias):

| Qué se pone a prueba | Resultado |
|---|---|
| Base canónica + soporte + cubierta recuperan la teoría visible | Sin ruido, acierto sobre las 1152 situaciones admisibles: 95,0 % [92,7; 97,0] con 80 situaciones de entrenamiento, 98,9 % [97,9; 99,7] con 320 |
| El concepto sin rasgo señala el principio escondido | Sin ruido: 20 de 20 corridas desde 20 situaciones ([0,84; 1,00]), sin señales fuera del control. Con ruido: 18 de 20 con 10 situaciones, y 2,0 señales espurias por corrida [1,9; 2,2] con 320 |
| La señal no distingue principio de disyunción | Confirmado: el control también la produce, en 20 de 20 corridas desde 40 situaciones |
| Factorizar predice casos no cubiertos (anotador oráculo) | Sin ruido, situaciones con $q$: 99,2 % [98,4; 99,8] de acierto con $h$ frente a 87,0 % [86,3; 87,6] sin $h$, con 320 situaciones |
| Las cinco condiciones de la Definición 13 a la vez | Sin ruido: 50 % a 90 % de las corridas; con ruido: 35 % a 70 %. Falla sobre todo la coherencia sobre el banco (condición 3), por implicaciones válidas solo en lo observado; el segundo chequeo de la transacción rechazaría esas $\Gamma^*$ |
| Supuesto implícito: validez exacta (el capítulo no trataba el ruido) | **No resiste**: con ruido, $h \Rightarrow c$ sobrevive como implicación exacta en 7 de 20 corridas con 320 situaciones [0,18; 0,57] |
| Remedio propuesto después, en el mismo banco: lectura parcial | Con $h$ anotado por oráculo y 320 situaciones: conserva $h \Rightarrow c$ en 20 de 20 corridas y acierta 98,5 % [95,7; 100] frente a 87,4 % [83,4; 91,3] de la exacta; peor que la exacta con 40 a 80 |
| Un principio transversal se recupera desde dos materias y predice en la tercera | Tres materias ficticias, inducción con dos (320 situaciones), prueba en la tercera: sin ruido, $h \Rightarrow c$ se recupera en 60 de 60 corridas y acierta en todas las situaciones $h$ de la tercera. Con ruido, la lectura exacta lo recupera en el 12 % de las corridas [6; 22] y la parcial en el 100 % [94; 100] |
| Dos materias distinguen un axioma de una coincidencia | **No**: una regla plantada que vale en dos materias y no en la tercera entra como axioma en 20 de 20 corridas cuando esas dos son las de entrenamiento; solo la prueba en la tercera la detecta |

La medida de la cuarta fila es un proxy de la condición 5 (acierto en las
situaciones de reserva), no la condición tal como está definida. La falla de
la sexta fila originó la sección sobre ruido y la distinción entre
observación discordante y objeción explícita. La última fila es la razón
por la que la entrada a `axiomas` exige, además de casos en dos materias,
la falsación sobre casos posteriores (propuesta 16, M5 y M7). El banco
prueba la maquinaria contra una teoría inventada en un solo régimen; no
valida el criterio de ninguna persona ni prueba que la anotación a ciegas,
o la traducción entre materias, sea practicable con anotadores reales.

## Límites

Se suman a los del capítulo 06, que los consolida.

- **Válido en lo observado no es verdadero.** La base canónica es exacta
  sobre $O$; una sola situación nueva puede refutarla. La exploración de
  atributos extiende la garantía al dominio *del experto*, no al mundo.
- **El dominio no es fijo.** El teorema de la exploración supone un experto
  que responde de forma consistente sobre un dominio fijo. El criterio de
  una persona cambia; una respuesta de hoy puede contradecir una de hace
  meses sin que ninguna sea un error. Esa deriva la absorbe el retiro por
  refutación, no la exploración.
- **La forma puede no decir lo que dice la prosa.** Ningún teorema garantiza
  que la implicación de una regla capture su cuerpo. Inducir sobre formas
  mal traducidas produce axiomas rigurosos sobre algo que nadie dijo.
- **El vocabulario es curaduría.** Con rasgos mal elegidos, o anotados
  mirando la decisión, la inducción encuentra regularidades sin sentido con
  el mismo rigor que las buenas — la versión inductiva de "basura en los
  axiomas, rigor en la basura".
- **Horn es pobre a propósito.** No expresa disyunción en la conclusión
  ("haz $a$ o $b$"), ni grados, ni excepciones no monótonas: en Horn,
  añadir un rasgo nunca quita una conclusión. Las excepciones se modelan
  con rasgos complementarios excluyentes en la premisa, y eso lleva la
  coherencia global al régimen coNP-completo. Ir más allá (lógica por
  defecto, R. Reiter, "A logic for default reasoning", *Artificial
  Intelligence* 13, 1980) sube el razonamiento a $\Sigma_2^p$-completo en
  su modo crédulo y $\Pi_2^p$-completo en el escéptico (G. Gottlob,
  "Complexity results for nonmonotonic logics", *Journal of Logic and
  Computation* 2(3), 1992), y queda fuera del núcleo.
- **Coste.** La base canónica y la exploración pueden ser exponenciales;
  la premisa mínima y la abducción general son duras; la coherencia global
  con exclusiones es coNP-completa. El régimen tratable — vocabulario chico,
  generalización de una implicación, chequeo sobre un banco finito — es una
  condición de diseño, no un resultado.
- **La validez exacta no resiste el ruido; la parcial pide datos.** Con un
  criterio humano inconsistente, las implicaciones exactas se pierden a
  medida que crecen los datos, y las parciales solo rinden con suficientes
  situaciones por premisa. $s$ y $\theta$ son curaduría, y con premisas
  parciales un teorema derivado es una predicción, no una consecuencia
  válida.
- **Las máquinas no nombran principios.** El retículo señala dónde podría
  faltar un rasgo, no si falta ni cuál es.

## Veredicto

**Fundado con condiciones.** La base es teoría publicada: la base canónica
de implicaciones y su minimalidad (Guigues y Duquenne 1986), el análisis
formal de conceptos y la exploración de atributos con su completitud
respecto del experto (Ganter y Wille 1999; Ganter 1999), y el cierre de
Horn en tiempo lineal (Dowling y Gallier 1984). Con ella, conflicto,
silencio, error y derivabilidad pasan a ser propiedades decidibles y
baratas para cada situación dada. El banco de la teoría plantada confirmó
la recuperación, la señal del principio escondido, su indistinción del
control y la ganancia predictiva de factorizar; mostró que la factorización
completa falla a menudo por coherencia; mostró que el supuesto implícito
de validez exacta no resiste un criterio con ruido; y, con tres materias,
que un principio transversal se recupera desde dos y predice en la tercera,
pero que dos materias no bastan para descartar una coincidencia. Las implicaciones
parciales lo remedian en el banco, con datos suficientes y umbrales sin
calibrar.

Son **construcción nuestra**: la capa formal del contenido con
reconocimiento y exclusiones (Definición 9); las tres fallas
(Definición 10) y la reducción que da la coNP-completitud con
exclusiones; la restricción de las observaciones a origen humano
(Definición 11); la partición en axiomas y teoremas por cubierta ordenada
(Definición 12); la medida de factorización (Definición 13); la enumeración acotada de
implicaciones parciales (Definición 14); la distinción entre observación
discordante y objeción explícita; la lectura del
concepto sin rasgo como pregunta y la exigencia de anotación independiente
de la decisión; el filtro por soporte de la base canónica; las aceptaciones
de la exploración como aceptaciones explícitas de la persona; la generalización voraz
de una implicación; el segundo chequeo de la transacción; y el retiro por
refutación.

Las condiciones que el diseño paga de forma permanente son tres:

1. **El contenido que se induce tiene forma, y los rasgos se anotan sin
   ver la decisión.** Sin implicación en el frontmatter, una regla queda
   fuera de la subida; sin anotación independiente, la falsación es
   circular; y la fidelidad entre forma y prosa es juicio humano.
2. **El régimen se mantiene chico.** Vocabulario de decenas de atributos,
   soporte mínimo contra lo vacuo, generalización de una sola implicación,
   y coherencia global chequeada sobre un banco finito cuando hay rasgos
   excluyentes.
3. **Lo inducido entra como hipótesis y lo confirma el humano.** Origen
   inferencia-IA, standing `hypothesis`, falsación contra situaciones
   posteriores, promoción solo con evidencia humana y con resolución que la
   justifique. Una observación discordante baja la confianza; solo la caída
   bajo el umbral o una objeción explícita disparan el retiro.

Dicho en una línea, en el mismo espíritu del capítulo 06: el universo puede
**proponer** principios más fundamentales con garantías exactas sobre lo
observado cuando exige validez exacta, y con frecuencias cuando la relaja, y **probar** que una regla se deduce de otra; no puede saber si
un principio es verdadero. Eso lo deciden la evidencia y la persona.
