# Teoría plantada — banco de prueba del capítulo 08

Valida la maquinaria de inducción de
[`docs/08-induccion.md`](../../docs/08-induccion.md) contra una teoría cuya
respuesta se conoce de antemano: se esconde un principio, se generan
situaciones desde él, se borra del dato y se mide si el sistema lo
encuentra. Es la unidad M9 de la
[propuesta 16](../../docs/propuestas/16-mejora-iterativa.md) y el banco al
que se refieren las aceptaciones de M5 y M6.

Sin dependencias fuera de la biblioteca estándar de Python 3. Datos
ficticios: ninguna situación sale del uso real.

## Cómo se corre

Desde la raíz del repositorio:

```sh
# pruebas rápidas (menos de un segundo)
python3 -I -m unittest discover -s evaluation/teoria-plantada -v

# banco completo: 20 semillas, alrededor de un minuto
cd evaluation/teoria-plantada
python3 -I plantada.py 20 > RESULTADOS.md
```

La salida es determinista: con el mismo número de semillas, el archivo
regenerado es idéntico byte a byte. [`RESULTADOS.md`](RESULTADOS.md) es esa
salida, con intervalos y con la tabla de aceptación de la propuesta 16. La
carpeta lleva guion, así que el `unittest discover` de la CI sobre
`evaluation/` no la recorre; las pruebas se corren con el comando de arriba.

## Qué se planta

- **Principio escondido.** Cuatro causas reconocen un rasgo intermedio,
  `f, d, k, q ⇒ h`, y `h ⇒ c`. El rasgo `h` se borra de los datos.
- **Causa de reserva.** `q` nunca aparece en el entrenamiento. Sirve para
  medir si el principio predice casos que ninguna regla específica cubría.
- **Control.** `e` tiene dos razones independientes (`u ⇒ e`, `v ⇒ e`) y
  ningún rasgo intermedio. El capítulo predice que su señal es
  indistinguible de la de `h`; el control lo pone a prueba.
- **Decisión opuesta con premisa excluyente.** `m ⇒ ~c`, con `m` excluido
  de las causas de `h`.
- **Conjunción** (`x, y ⇒ t`), **regla simple** (`p ⇒ g`) y dos rasgos sin
  reglas (`z`, `w`).

Las situaciones se generan con cada rasgo presente con probabilidad 0,25,
respetando las exclusiones. El ruido actúa en el 5 % de las situaciones:
agrega o quita una decisión positiva al azar (cerca de 1,25 % por decisión).
Modela a una persona que a veces se aparta de su propio criterio. Nunca
produce una decisión opuesta (`~c`) y puede dejar `c` y `~c` juntas.

### Variante con materias (M5)

Tres materias ficticias — cocina, tipografía y código — con vocabularios
propios. En cada una, tres causas locales (en cocina, `fondo_cambiado`,
`plato_devuelto`, `proveedor_nuevo`) reconocen el mismo rasgo abstracto `h`
(«el caso pertenece a una familia»), que cada materia nombra a su modo:
`receta_derivada`, `estilo_heredado`, `instancia_de_clase`. La teoría
transversal es la misma en las tres: `h ⇒ c` (revisar toda la familia),
`m ⇒ ~c` y `x, y ⇒ t`.

Hay además reglas locales, y una es una trampa: `p ⇒ g` vale en cocina y en
código, y en tipografía vale lo contrario, `p ⇒ ~g`. Inducir con cocina y
código la hace parecer transversal.

Cada plegado induce con dos materias (160 situaciones cada una), traduce al
vocabulario abstracto con una correspondencia fija y prueba en la tercera.
Un candidato a axioma tiene que valer por separado en cada materia de
entrenamiento, con premisa de a lo más dos rasgos compartidos (invarianza
por contexto, capítulo 09). La traducción es curaduría que la persona
confirma; aquí es correcta por construcción, así que el banco mide la
inducción, no la traducción.

## Qué se mide

| Medida | Qué responde |
|---|---|
| `exacto`, `error`, `espurio`, `silencio`, `conflicto` | Fallas de la Definición 10 sobre las 1152 situaciones admisibles sin `q` |
| `señal_c`, `señal_e`, `otras` | Si aparece el concepto sin rasgo común para `c` (el plantado), para `e` (el control) y para otras decisiones (falsas alarmas) |
| `h⇒c`, `c1`…`c5`, `fact` | Con `h` anotado a ciegas: si se aprende `h ⇒ c` y si se cumplen las condiciones de factorización de la Definición 13 |
| `hold Γ`, `hold Γ*` | Acierto en las 1024 situaciones con `q`, sin `h` y con `h` |
| exacta frente a parcial | Con ruido: lectura exacta de la base frente a implicaciones parciales con confianza ≥ 0,9 |
| `recuperado`, `acierto`, `falso transversal` | Variante con materias: si `h ⇒ c` se recupera desde dos materias, si acierta en la tercera y si algún axioma inducido falla allí |

**Intervalos al 95 %.** Wilson para las proporciones de corridas; bootstrap
percentil de la media para las medidas continuas, remuestreando corridas
con semilla fija. La unidad de réplica es la semilla. Con 20 corridas, un
20 de 20 tiene límite inferior 0,84: el banco no tiene potencia para
afirmar con el intervalo que algo pasa en más del 90 % de las corridas.

## Resultados

Los números están en [`RESULTADOS.md`](RESULTADOS.md). En resumen:

- **Sin ruido la teoría visible se recupera:** 95 % de acierto con 80
  situaciones y 99 % con 320.
- **La señal de `h` aparece siempre desde las 20 situaciones.** La del
  control también, desde las 40: el análisis no distingue un principio sin
  nombre de dos razones independientes, como afirma el capítulo.
- **Factorizar predice.** Con `h` anotado a ciegas, el acierto en los casos
  de `q` sube de 87 % a 99 % (320 situaciones).
- **Con 5 % de ruido la lectura exacta pierde el principio a medida que
  crecen los datos.** `h ⇒ c` sobrevive en el 85 % de las corridas con 40
  situaciones y en el 35 % con 320, aunque su confianza media es 0,993.
- **Las implicaciones parciales conservan el principio** (100 % de las
  corridas) y superan a la lectura exacta desde unas 160 situaciones. Con
  40 a 80 situaciones rinden peor. Este remedio se diseñó después de ver la
  falla y se probó con las mismas semillas.
- **Materias.** Sin ruido, `h ⇒ c` se recupera desde dos materias en las 60
  corridas y acierta en todas las situaciones `h` de la tercera. Con ruido,
  la lectura exacta lo recupera en el 12 % de las corridas y la parcial en
  el 100 %. La trampa funciona: cuando la tercera materia es tipografía, la
  regla `p ⇒ g` entra como axioma en el 100 % de las corridas y falla allí.
  **Dos materias no bastan para distinguir un axioma de una coincidencia
  entre dos materias**; la prueba en la tercera sí lo detecta.

## Qué no afirma

- **No valida el criterio de nadie.** La teoría es inventada; el banco
  prueba la maquinaria, no que el criterio de una persona tenga esta forma.
- **No prueba que la anotación a ciegas sea posible.** Aquí el anotador es
  un oráculo que deriva `h` de los rasgos. Con personas o agentes reales,
  anotar sin mirar la decisión es una disciplina que este banco supone.
- **No prueba que la traducción entre materias sea posible.** La
  correspondencia entre vocabularios es fija y correcta; en uso real es
  curaduría y puede fallar.
- **No es la base de Luxenburger.** El remedio parcial enumera premisas de
  hasta dos atributos con soporte y confianza mínimos: es una construcción
  propia, acotada, y sus umbrales (`k = 2`, `θ = 0,9`) no se calibraron.
- **No cubre lo que Horn no expresa:** disyunción en la conclusión, grados,
  excepciones no monótonas, cuantificadores.
- **Un solo régimen.** Vocabulario de 12 rasgos, probabilidad 0,25, un
  principio escondido. Otros tamaños, densidades o principios anidados
  pueden comportarse distinto.
- **La coherencia exhaustiva sobre el banco (`c3`) falla en parte de las
  corridas** por implicaciones válidas solo en lo observado. No es un error
  del banco: es el límite «válido en lo observado no es verdadero».
