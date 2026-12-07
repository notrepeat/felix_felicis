"""Teoría plantada: banco de prueba del capítulo 08 (inducción).

Se esconde una teoría de Horn conocida con un rasgo intermedio h
(f, d, k, q => h; h => c), se generan situaciones desde ella, se borra h de
los datos y se mide si la maquinaria del capítulo 08 recupera la teoría
visible, señala el principio escondido y factoriza cuando h se anota a
ciegas. Incluye un control: e tiene dos razones independientes (u, v) sin
rasgo intermedio, que el capítulo dice indistinguible del caso h.

La variante con materias (propuesta 16, M5) planta el mismo principio
h => c en tres materias ficticias con vocabularios propios, induce con dos,
traduce por el vocabulario abstracto y mide si acierta en la tercera.

Uso: python3 -I plantada.py [semillas] > RESULTADOS.md
Solo biblioteca estándar. La salida es determinista para un número de
semillas dado.
"""
import random
import sys
from itertools import combinations

# ---------------------------------------------------------------- vocabulario
RASGOS = ["f", "d", "k", "q", "m", "u", "v", "p", "x", "y", "z", "w"]
OCULTO = "h"
DEC_POS = ["c", "e", "g", "t"]


def comp(a):
    return a[1:] if a.startswith("~") else "~" + a


DECISIONES = DEC_POS + [comp(a) for a in DEC_POS]
EXCLUSIONES = [("m", "f"), ("m", "d"), ("m", "k"), ("m", "q")]
HOLDOUT = "q"  # causa de h que nunca aparece en entrenamiento

VERDAD = [
    ({"f"}, "h"), ({"d"}, "h"), ({"k"}, "h"), ({"q"}, "h"),  # reconocimiento
    ({"h"}, "c"),                                            # principio escondido
    ({"m"}, "~c"),                                           # opuesta, premisa excluyente
    ({"u"}, "e"), ({"v"}, "e"),                              # control: razones independientes
    ({"p"}, "g"),
    ({"x", "y"}, "t"),                                       # conjunción
]


def cierre(X, teoria):
    X = set(X)
    cambio = True
    while cambio:
        cambio = False
        for P, m in teoria:
            if m not in X and P <= X:
                X.add(m)
                cambio = True
    return X


def admisible(S, exclusiones=EXCLUSIONES):
    return not any(a in S and b in S for a, b in exclusiones)


# ------------------------------------------------------------- bitmasks / FCA
class Ctx:
    def __init__(self, atributos, objetos):
        self.M = list(atributos)
        self.idx = {m: i for i, m in enumerate(self.M)}
        self.n = len(self.M)
        self.full = (1 << self.n) - 1
        self.obj = [self.mask(o) for o in objetos]

    def mask(self, S):
        b = 0
        for m in S:
            b |= 1 << self.idx[m]
        return b

    def unmask(self, b):
        return {m for i, m in enumerate(self.M) if b >> i & 1}

    def cl(self, X):  # X''
        r = self.full
        for o in self.obj:
            if o & X == X:
                r &= o
        return r

    def soporte(self, X):
        return sum(1 for o in self.obj if o & X == X)


def next_closure(A, n, L):
    for i in range(n - 1, -1, -1):
        bit = 1 << i
        if A & bit:
            A &= ~bit
        else:
            B = L(A | bit)
            if (B & ~A) & (bit - 1) == 0:
                return B
    return None


def base_canonica(ctx):
    """Base de Guigues–Duquenne por NextClosure (Ganter)."""
    base = []

    def lstar(X):
        cambio = True
        while cambio:
            cambio = False
            for P, Q in base:
                if P & X == P and P != X and Q & ~X:
                    X |= Q
                    cambio = True
        return X

    A = lstar(0)
    while A is not None:
        c = ctx.cl(A)
        if c != A:
            base.append((A, c & ~A))
        A = next_closure(A, ctx.n, lstar)
    return base


def intensiones(ctx):
    res = []
    A = ctx.cl(0)
    while A is not None:
        res.append(A)
        A = next_closure(A, ctx.n, ctx.cl)
    return res


# ------------------------------------------------------------------ datos
def generar(n, p, eps, rng):
    obs = []
    pool = [r for r in RASGOS if r != HOLDOUT]
    while len(obs) < n:
        S = {r for r in pool if rng.random() < p}
        if not admisible(S):
            continue
        full = cierre(S, VERDAD)
        D = {a for a in full if a in DECISIONES}
        if rng.random() < eps:  # ruido: el humano se aparta en una decisión
            D ^= {rng.choice(DEC_POS)}
        obs.append((S, D, OCULTO in full))
    return obs


# ------------------------------------------------------------- aprendizaje
def teoria_aprendida(ctx, base, k, premisas_ok):
    """Lectura de la base (cap. 08): premisa dentro de premisas_ok, soporte >= k,
    conclusiones partidas en implicaciones atómicas."""
    T = []
    for P, Q in base:
        Ps = ctx.unmask(P)
        if not Ps <= premisas_ok or ctx.soporte(P) < k:
            continue
        for m in sorted(ctx.unmask(Q)):
            T.append((frozenset(Ps), m))
    return T


def cubierta(T):
    """Definición 12: cubierta irredundante según sigma. sigma intenta descartar
    primero las implicaciones de decisión y, dentro de ellas, las de premisa más
    grande, para que la decisión quede en el menor número de lugares."""
    orden = sorted(T, key=lambda r: (r[1] not in DECISIONES, -len(r[0])))
    vivas = list(T)
    for r in orden:
        resto = [x for x in vivas if x != r]
        if r[1] in cierre(r[0], resto):
            vivas = resto
    return vivas


def implicaciones_parciales(obs, premisas, k, theta, maxlen=2):
    """Implicaciones de decisión con premisa de a lo más maxlen atributos de
    `premisas`, soporte >= k y confianza >= theta (Definición 14). Con
    theta = 1 es la validez exacta restringida a esas premisas."""
    T = []
    for L in range(1, maxlen + 1):
        for P in combinations(sorted(premisas), L):
            P = frozenset(P)
            sop = [o for o in obs if P <= o]
            if len(sop) < k:
                continue
            for a in DECISIONES:
                if sum(1 for o in sop if a in o) / len(sop) >= theta:
                    T.append((P, a))
    return T


def teoria_parcial(obs, premisas, k, theta, maxlen=2):
    """Remedio contra el ruido (construcción nuestra, no la base de Luxenburger):
    enumeración acotada y luego cubierta."""
    return cubierta(implicaciones_parciales(obs, premisas, k, theta, maxlen))


def decisiones(S, teoria):
    return {a for a in cierre(S, teoria) if a in DECISIONES}


def evaluar(teoria, situaciones, verdad_fn):
    exact = error = conflicto = silencio = espurio = 0
    for S in situaciones:
        Dv = verdad_fn(S)
        Dl = decisiones(S, teoria)
        exact += Dl == Dv
        error += any(comp(a) in Dl for a in Dv)
        conflicto += any(comp(a) in Dl for a in Dl)
        silencio += bool(Dv) and not Dl
        espurio += bool(Dl - Dv)
    N = len(situaciones)
    return dict(exacto=exact / N, error=error / N, conflicto=conflicto / N,
                silencio=silencio / N, espurio=espurio / N)


def banco_exhaustivo(con_holdout):
    base = [r for r in RASGOS if r != HOLDOUT]
    out = []
    for b in range(1 << len(base)):
        S = {r for i, r in enumerate(base) if b >> i & 1}
        if con_holdout:
            S.add(HOLDOUT)
        if admisible(S):
            out.append(S)
    return out


BANCO_IN = banco_exhaustivo(False)
BANCO_HOLD = banco_exhaustivo(True)


def verdad_visible(S):
    return {a for a in cierre(S - {OCULTO}, VERDAD) if a in DECISIONES}


def con_h(S):
    return S | ({OCULTO} if OCULTO in cierre(S, VERDAD) else set())


def senales(ctx):
    """Conceptos con decisiones en la intensión, sin ningún rasgo, extensión >= 2."""
    Rm = ctx.mask([r for r in RASGOS + [OCULTO] if r in ctx.idx])
    out = []
    for I in intensiones(ctx):
        if I and I & Rm == 0 and I != ctx.full and ctx.soporte(I) >= 2:
            out.append(frozenset(ctx.unmask(I)))
    return out


def corrida(n, p, eps, k, seed):
    rng = random.Random(seed)
    obs = generar(n, p, eps, rng)
    ctx = Ctx(RASGOS + DECISIONES, [S | D for S, D, _ in obs])
    base = base_canonica(ctx)
    TL = cubierta(teoria_aprendida(ctx, base, k, set(RASGOS)))
    ev_in = evaluar(TL, BANCO_IN, verdad_visible)
    sig = senales(ctx)

    # factorización: h anotado a ciegas (desde los rasgos, no desde la decisión)
    ctx2 = Ctx(RASGOS + [OCULTO] + DECISIONES,
               [S | D | ({OCULTO} if h else set()) for S, D, h in obs])
    base2 = base_canonica(ctx2)
    TS = cubierta(teoria_aprendida(ctx2, base2, k, set(RASGOS) | {OCULTO}))
    TL_A = [r for r in TL if r[1] in DECISIONES]
    TS_A = [r for r in TS if r[1] in DECISIONES]
    c1 = all(m in cierre(P, TS) for P, m in TL)
    c3 = not any(any(comp(a) in D for a in D)
                 for D in (decisiones(con_h(S), TS) for S in BANCO_IN))
    c4 = len(TS_A) < len(TL_A)
    hold_L = evaluar(TL, BANCO_HOLD, verdad_visible)
    hold_S = evaluar(TS, [con_h(S) for S in BANCO_HOLD], verdad_visible)
    c5 = hold_S["exacto"] > hold_L["exacto"]
    return dict(
        exacto=ev_in["exacto"], error=ev_in["error"], espurio=ev_in["espurio"],
        silencio=ev_in["silencio"], conflicto=ev_in["conflicto"],
        sig_c=any("c" in s for s in sig), sig_e=any("e" in s for s in sig),
        otras=sum(1 for s in sig if not ({"c", "e"} & s)),
        hc=any(P == {OCULTO} and m == "c" for P, m in TS),
        c1=c1, c3=c3, c4=c4, c5=c5, fact=c1 and c3 and c4 and c5,
        hold_L=hold_L["exacto"], hold_S=hold_S["exacto"],
        nbase=len(base), nTL=len(TL_A), nTS=len(TS_A),
    )


def corrida_ruido(n, p, eps, k, theta, seed):
    """Exacta frente a parcial, con h anotado a ciegas."""
    rng = random.Random(seed)
    obs = generar(n, p, eps, rng)
    objs = [S | D | ({OCULTO} if h else set()) for S, D, h in obs]
    ctx = Ctx(RASGOS + [OCULTO] + DECISIONES, objs)
    prem = set(RASGOS) | {OCULTO}
    TE = cubierta(teoria_aprendida(ctx, base_canonica(ctx), k, prem))
    TP = teoria_parcial(objs, prem, k, theta)
    con_h_c = [D for S, D, h in obs if h]
    out = {"conf_hc": sum("c" in D for D in con_h_c) / max(1, len(con_h_c))}
    for nombre, T in (("exacta", TE), ("parcial", TP)):
        out[nombre + "_hc"] = any(P == {OCULTO} and m == "c" for P, m in T)
        out[nombre + "_nA"] = sum(1 for _, m in T if m in DECISIONES)
        out[nombre + "_in"] = evaluar(T, [con_h(S) for S in BANCO_IN], verdad_visible)["exacto"]
        out[nombre + "_hold"] = evaluar(T, [con_h(S) for S in BANCO_HOLD], verdad_visible)["exacto"]
    return out


# ------------------------------------------------- variante con materias (M5)
# Vocabulario abstracto compartido. h es el rasgo intermedio, anotado a ciegas
# en cada materia con su propio nombre; las causas de h son propias de cada
# materia y no tienen correspondencia abstracta.
COMPARTIDOS = ["h", "m", "p", "u", "x", "y", "z", "w"]

# Teoría transversal plantada: vale igual en las tres materias.
TRANSVERSAL = [({"h"}, "c"), ({"m"}, "~c"), ({"x", "y"}, "t")]

MATERIAS = {
    "cocina": {
        "causas": ["fondo_cambiado", "plato_devuelto", "proveedor_nuevo"],
        "rasgos": {"h": "receta_derivada", "m": "pedido_cerrado",
                   "p": "punto_a_ojo", "u": "temporada_alta", "x": "evento",
                   "y": "menu_fijo", "z": "mesa_grande", "w": "turno_noche"},
        "decisiones": {"c": "revisar_recetas_derivadas", "e": "avisar_a_sala",
                       "g": "pesar_y_medir", "t": "preparar_por_adelantado"},
        # p => g vale aquí y en código, no en tipografía: trampa de falso
        # transversal cuando se induce con cocina y código.
        "locales": [({"p"}, "g")],
    },
    "tipografia": {
        "causas": ["fuente_base_cambiada", "errata_hallada", "licencia_nueva"],
        "rasgos": {"h": "estilo_heredado", "m": "prueba_aprobada",
                   "p": "ajuste_optico", "u": "texto_largo", "x": "impresion",
                   "y": "plantilla_fija", "z": "color_directo", "w": "bilingue"},
        "decisiones": {"c": "revisar_estilos_heredados",
                       "e": "pedir_segunda_lectura",
                       "g": "fijar_valor_numerico", "t": "exportar_con_perfil"},
        "locales": [({"p"}, "~g"), ({"u"}, "e")],
    },
    "codigo": {
        "causas": ["modulo_base_cambiado", "defecto_hallado", "dependencia_nueva"],
        "rasgos": {"h": "instancia_de_clase", "m": "rama_congelada",
                   "p": "afirmacion_en_prosa", "u": "servicio_externo",
                   "x": "migracion", "y": "esquema_fijo", "z": "refactor",
                   "w": "lote_nocturno"},
        "decisiones": {"c": "censar_instancias", "e": "pedir_revision",
                       "g": "respaldar_con_prueba", "t": "versionar_esquema"},
        "locales": [({"p"}, "g")],
    },
}


class Materia:
    """Vocabulario concreto de una materia y su traducción al abstracto.

    La traducción es la curaduría que M5 deja a la persona: aquí es fija y
    correcta, de modo que el banco mide la inducción, no la traducción."""

    def __init__(self, nombre, spec):
        self.nombre = nombre
        a2c = dict(spec["rasgos"])
        for a, c in spec["decisiones"].items():
            a2c[a] = c
            a2c[comp(a)] = comp(c)
        for causa in spec["causas"]:
            a2c[nombre + "." + causa] = causa  # rasgo local, sin abstracto
        self.a2c = a2c
        self.c2a = {c: a for a, c in a2c.items()}
        self.h = a2c["h"]
        self.observables = list(spec["causas"]) + [a2c[r] for r in COMPARTIDOS if r != "h"]
        self.dec_pos = [a2c[a] for a in DEC_POS]
        self.dec = set(self.dec_pos) | {comp(a) for a in self.dec_pos}
        self.exclusiones = [(a2c["m"], c) for c in spec["causas"]]
        abstracta = ([({nombre + "." + c}, "h") for c in spec["causas"]]
                     + TRANSVERSAL + spec["locales"])
        self.verdad = [({a2c[x] for x in P}, a2c[m]) for P, m in abstracta]

    def traducir(self, S):
        return {self.c2a[a] for a in S}

    def observar(self, S, eps, rng):
        """Situación concreta -> (situación abstracta con h a ciegas, decisión abstracta)."""
        full = cierre(S, self.verdad)
        D = {a for a in full if a in self.dec}
        if eps and rng.random() < eps:
            D ^= {rng.choice(self.dec_pos)}
        h = {self.h} if self.h in full else set()
        return self.traducir(S | h), self.traducir(D)

    def generar(self, n, p, eps, rng):
        obs = []
        while len(obs) < n:
            S = {r for r in self.observables if rng.random() < p}
            if not admisible(S, self.exclusiones):
                continue
            obs.append(self.observar(S, eps, rng))
        return obs

    def banco(self):
        """Todas las situaciones admisibles, sin ruido, en vocabulario abstracto."""
        out = []
        for b in range(1 << len(self.observables)):
            S = {r for i, r in enumerate(self.observables) if b >> i & 1}
            if admisible(S, self.exclusiones):
                out.append(self.observar(S, 0.0, None))
        return out


MATS = {n: Materia(n, s) for n, s in MATERIAS.items()}
BANCOS = {n: m.banco() for n, m in MATS.items()}
NOMBRE = {"cocina": "cocina", "tipografia": "tipografía", "codigo": "código"}
PLEGADOS = [(("tipografia", "codigo"), "cocina"),
            (("cocina", "codigo"), "tipografia"),
            (("cocina", "tipografia"), "codigo")]


def axiomas_candidatos(entrenamiento, k, theta):
    """Implicaciones con premisa en el vocabulario compartido que valen en
    cada materia de entrenamiento por separado (invarianza por contexto,
    cap. 09 §1), con soporte >= k y confianza >= theta en cada una."""
    comunes = None
    for obs in entrenamiento:
        T = set(implicaciones_parciales([S | D for S, D in obs], COMPARTIDOS, k, theta))
        comunes = T if comunes is None else comunes & T
    return cubierta(sorted(comunes, key=lambda r: (sorted(r[0]), r[1])))


def corrida_materias(entrenar, probar, n_por_materia, p, eps, k, theta, seed):
    # Semilla por plegado: sin ella, las tres materias (de igual estructura)
    # recibirían los mismos sorteos en cada plegado.
    rng = random.Random(f"{seed}-{probar}")
    entrenamiento = [MATS[m].generar(n_por_materia, p, eps, rng) for m in entrenar]
    prueba_obs = MATS[probar].generar(n_por_materia, p, eps, rng)
    A = axiomas_candidatos(entrenamiento, k, theta)
    recuperado = (frozenset({"h"}), "c") in A
    banco = BANCOS[probar]

    def acierta_c(S, D):
        # Solo cuenta si el axioma plantado está entre los inducidos: decidir
        # c por parches específicos no es recuperar el principio.
        Dl = decisiones(S, A)
        return recuperado and "c" in Dl and "~c" not in Dl and "c" in D and "~c" not in D

    con_h_b = [(S, D) for S, D in banco if "h" in S]
    con_h_o = [(S, D) for S, D in prueba_obs if "h" in S]
    falsos = [r for r in A
              if any(r[0] <= S and r[1] not in D for S, D in banco)]
    teoria_ok = sum(1 for S, D in banco
                    if decisiones(S, A) <= D
                    and not any(comp(a) in decisiones(S, A) for a in decisiones(S, A)))
    return dict(
        recuperado=recuperado,
        acierto_banco=sum(acierta_c(S, D) for S, D in con_h_b) / len(con_h_b),
        acierto_obs=sum(acierta_c(S, D) for S, D in con_h_o) / max(1, len(con_h_o)),
        con_falsos=bool(falsos),
        n_falsos=len(falsos),
        teoria_banco=teoria_ok / len(banco),
        n_axiomas=len(A),
    )


# ----------------------------------------------------------------- intervalos
Z95 = 1.959963984540054
SEMILLA_BOOTSTRAP = 20261206
B_BOOTSTRAP = 2000


def wilson(k, n, z=Z95):
    """Intervalo de Wilson al 95 % para una proporción k/n."""
    if n == 0:
        return 0.0, 1.0
    p = k / n
    den = 1 + z * z / n
    centro = (p + z * z / (2 * n)) / den
    radio = z * (p * (1 - p) / n + z * z / (4 * n * n)) ** 0.5 / den
    return max(0.0, centro - radio), min(1.0, centro + radio)


def bootstrap_media(valores, B=B_BOOTSTRAP, semilla=SEMILLA_BOOTSTRAP):
    """Intervalo percentil al 95 % de la media, remuestreando corridas, con
    semilla fija."""
    rng = random.Random(semilla)
    n = len(valores)
    medias = sorted(sum(rng.choice(valores) for _ in range(n)) / n for _ in range(B))
    return medias[int(0.025 * B)], medias[int(0.975 * B) - 1]


def resumen(rs, clave, tipo):
    vals = [float(r[clave]) for r in rs]
    est = sum(vals) / len(vals)
    if tipo == "bin":
        lo, hi = wilson(sum(vals), len(vals))
    else:
        lo, hi = bootstrap_media(vals)
    return est, lo, hi


def num(x, dec=3):
    return f"{x:.{dec}f}".replace(".", ",")


def celda(rs, clave, tipo, dec=3):
    est, lo, hi = resumen(rs, clave, tipo)
    return f"{num(est, dec)} [{num(lo, dec)}; {num(hi, dec)}]"


def tabla(cabeza, filas):
    out = ["| " + " | ".join(cabeza) + " |", "|" + "---|" * len(cabeza)]
    out += ["| " + " | ".join(f) + " |" for f in filas]
    return "\n".join(out)


# ----------------------------------------------------------------------- main
P, K, THETA = 0.25, 2, 0.9
NS = (10, 20, 40, 80, 160, 320)
NS_RUIDO = (40, 80, 160, 320)
N_POR_MATERIA = 160  # dos materias de entrenamiento: 320 situaciones


def main():
    seeds = int(sys.argv[1]) if len(sys.argv) > 1 else 20
    w = print
    w("# Teoría plantada — resultados\n")
    w("Generado por `python3 -I plantada.py " + str(seeds) + "`. No editar a mano: "
      "se regenera con ese comando y la salida es determinista.\n")
    w(f"Parámetros: {seeds} semillas (0 a {seeds - 1}), probabilidad de cada rasgo "
      f"{num(P, 2)}, soporte mínimo k = {K}, umbral parcial θ = {num(THETA, 1)}, "
      f"premisa parcial de a lo más 2 atributos. Banco de entrenamiento: "
      f"{len(BANCO_IN)} situaciones admisibles sin `q`; banco de reserva: "
      f"{len(BANCO_HOLD)} con `q`.\n")
    w("Intervalos al 95 %: **Wilson** para las proporciones de corridas (una corrida "
      "por semilla) y **bootstrap percentil** de la media para las medidas "
      f"continuas, remuestreando corridas ({B_BOOTSTRAP} réplicas, semilla "
      f"{SEMILLA_BOOTSTRAP}). La unidad de réplica es la semilla, no la situación. "
      "Un intervalo de ancho cero indica que todas las corridas dieron lo mismo, "
      "no certeza.\n")

    corr = {}
    for eps in (0.0, 0.05):
        for n in NS:
            corr[eps, n] = [corrida(n, P, eps, K, s) for s in range(seeds)]

    w("## 1. Recuperación de la teoría visible (lectura exacta de la base)\n")
    w("Acierto y fallas de la Definición 10 sobre las situaciones admisibles sin `q`; "
      "media de las corridas.\n")
    filas = []
    for (eps, n), rs in corr.items():
        filas.append([f"{int(eps * 100)} %", str(n)]
                     + [celda(rs, c, "media") for c in
                        ("exacto", "error", "espurio", "silencio", "conflicto")])
    w(tabla(["ruido", "n", "exacto", "error", "espurio", "silencio", "conflicto"], filas))

    w("\n## 2. Señal del principio escondido y del control\n")
    w("`señal_c`: proporción de corridas con un concepto sin rasgos que contiene `c` "
      "(el principio plantado). `señal_e`: lo mismo para `e` (el control de dos "
      "razones independientes). `otras`: señales sin `c` ni `e` por corrida (falsas "
      "alarmas).\n")
    filas = []
    for (eps, n), rs in corr.items():
        filas.append([f"{int(eps * 100)} %", str(n), celda(rs, "sig_c", "bin", 2),
                      celda(rs, "sig_e", "bin", 2), celda(rs, "otras", "media", 1)])
    w(tabla(["ruido", "n", "señal_c", "señal_e", "otras"], filas))

    w("\n## 3. Factorización con `h` anotado a ciegas\n")
    w("Proporción de corridas que cumplen cada condición de la Definición 13 (`c2` "
      "vale por construcción); `c5` es un proxy: acierto en la reserva mayor con `h` "
      "que sin `h`. `hold Γ` y `hold Γ*`: acierto en las situaciones con `q`, sin y "
      "con `h`.\n")
    filas = []
    for (eps, n), rs in corr.items():
        filas.append([f"{int(eps * 100)} %", str(n)]
                     + [celda(rs, c, "bin", 2) for c in ("hc", "c1", "c3", "c4", "c5", "fact")]
                     + [celda(rs, "hold_L", "media"), celda(rs, "hold_S", "media")])
    w(tabla(["ruido", "n", "h⇒c", "c1", "c3", "c4", "c5", "fact", "hold Γ", "hold Γ*"], filas))
    w("\nTamaños medios, descriptivos y sin intervalo:\n")
    w(tabla(["ruido", "n", "|base|", "|Γ_A|", "|Γ*_A|"],
            [[f"{int(e * 100)} %", str(n)] + [num(sum(r[c] for r in rs) / len(rs), 1)
                                             for c in ("nbase", "nTL", "nTS")]
             for (e, n), rs in corr.items()]))

    w(f"\n## 4. Ruido 5 %: lectura exacta frente a parcial (θ = {num(THETA, 1)}, "
      "premisa ≤ 2, `h` anotado a ciegas)\n")
    ruido = {n: [corrida_ruido(n, P, 0.05, K, THETA, s) for s in range(seeds)]
             for n in NS_RUIDO}
    filas = []
    for n, rs in ruido.items():
        filas.append([str(n), celda(rs, "conf_hc", "media"),
                      celda(rs, "exacta_hc", "bin", 2), celda(rs, "exacta_in", "media"),
                      celda(rs, "exacta_hold", "media"),
                      celda(rs, "parcial_hc", "bin", 2), celda(rs, "parcial_in", "media"),
                      celda(rs, "parcial_hold", "media")])
    w(tabla(["n", "conf(h⇒c)", "exacta: h⇒c", "exacta: acierto", "exacta: reserva",
             "parcial: h⇒c", "parcial: acierto", "parcial: reserva"], filas))

    w("\n## 5. Variante con materias (M5)\n")
    w(f"Tres materias ficticias (cocina, tipografía, código) con vocabularios propios. "
      f"Cada plegado induce con dos materias ({N_POR_MATERIA} situaciones cada una, "
      f"{2 * N_POR_MATERIA} en total), traduce al vocabulario abstracto y prueba en la "
      f"tercera. Un candidato a axioma debe valer en cada materia de entrenamiento por "
      f"separado (premisa ≤ 2 en el vocabulario compartido, soporte ≥ {K}). "
      "Lectura exacta: θ = 1; parcial: θ = 0,9.\n")
    w("- `recuperado`: proporción de corridas cuyo conjunto de axiomas contiene `h ⇒ c`.\n"
      "- `acierto (banco)`: en las situaciones admisibles de la tercera materia "
      f"reconocidas como `h` ({sum('h' in S for S, _ in BANCOS['cocina'])} de "
      f"{len(BANCOS['cocina'])} por materia), proporción en que los axiomas "
      "inducidos deciden `c` sin conflicto y la verdad es `c`. Una corrida que no "
      "recupera el axioma cuenta 0.\n"
      f"- `acierto (observado)`: lo mismo sobre {N_POR_MATERIA} situaciones "
      "observadas de la tercera materia, con el mismo ruido que el entrenamiento.\n"
      "- `falso transversal`: proporción de corridas con algún axioma inducido que "
      "falla en la tercera materia (la trampa plantada es `p ⇒ g`, que vale en "
      "cocina y código y no en tipografía).\n"
      "- `teoría (banco)`: proporción de situaciones de la tercera materia en que "
      "ningún axioma inducido decide algo falso ni hay conflicto.\n")
    w("Con `h` anotado por oráculo y sin ruido, el acierto de una corrida que recupera "
      "el axioma es 1 por construcción; lo que se mide es si se recupera desde dos "
      "materias y si los demás axiomas inducidos lo contradicen. Con ruido, el acierto "
      "observado mide además cuánto se aparta la persona del principio.\n")
    mat = {}
    for eps in (0.0, 0.05):
        for nombre, theta in (("exacta", 1.0), ("parcial", THETA)):
            for entrenar, probar in PLEGADOS:
                mat[eps, nombre, probar] = [
                    corrida_materias(entrenar, probar, N_POR_MATERIA, P, eps, K, theta, s)
                    for s in range(seeds)]
    filas = []
    for eps in (0.0, 0.05):
        for nombre in ("exacta", "parcial"):
            grupos = [(probar, mat[eps, nombre, probar]) for _, probar in PLEGADOS]
            grupos.append(("las tres", [r for _, rs in grupos for r in rs]))
            for probar, rs in grupos:
                filas.append([f"{int(eps * 100)} %", nombre, NOMBRE.get(probar, probar),
                              str(len(rs)),
                              celda(rs, "recuperado", "bin", 2),
                              celda(rs, "acierto_banco", "media"),
                              celda(rs, "acierto_obs", "media"),
                              celda(rs, "con_falsos", "bin", 2),
                              celda(rs, "teoria_banco", "media")])
    w(tabla(["ruido", "lectura", "tercera materia", "corridas", "recuperado",
             "acierto (banco)", "acierto (observado)", "falso transversal",
             "teoría (banco)"], filas))

    # ------------------------------------------------------------ aceptación
    w("\n## 6. Criterios de aceptación de la propuesta 16\n")
    w("Umbrales copiados de la propuesta, sin ajustar. «Cumple» compara la "
      "estimación puntual con el umbral, que es como están escritos los criterios; "
      "la última columna dice además si el límite inferior del intervalo al 95 % "
      "supera el umbral.\n")
    filas = []

    def criterio(nombre, rs, clave, tipo, umbral):
        est, lo, hi = resumen(rs, clave, tipo)
        filas.append([nombre, f"≥ {num(umbral, 2)}",
                      f"{num(est)} [{num(lo)}; {num(hi)}]",
                      "**Cumple**" if est >= umbral else "**No cumple**",
                      "sí" if lo >= umbral else "no"])

    n_max = max(NS)
    criterio("M6.1 Sin ruido, acierto de la teoría visible (n = 320)",
             corr[0.0, n_max], "exacto", "media", 0.95)
    criterio("M6.2 Ruido 5 %, la lectura parcial conserva `h ⇒ c` (n = 320)",
             ruido[n_max], "parcial_hc", "bin", 0.90)
    criterio("M6.3 Señal del principio escondido, sin ruido (n = 320)",
             corr[0.0, n_max], "sig_c", "bin", 0.90)
    criterio("M6.3 Señal del principio escondido, ruido 5 % (n = 320)",
             corr[0.05, n_max], "sig_c", "bin", 0.90)
    criterio("M6.3 (se informa) Señal en el control, sin ruido (n = 320)",
             corr[0.0, n_max], "sig_e", "bin", 0.90)
    criterio("M6.3 (se informa) Señal en el control, ruido 5 % (n = 320)",
             corr[0.05, n_max], "sig_e", "bin", 0.90)
    todas = lambda eps, lec: [r for _, p_ in PLEGADOS for r in mat[eps, lec, p_]]
    criterio("M5 Sin ruido, exacta: acierto en la tercera materia (3 plegados)",
             todas(0.0, "exacta"), "acierto_banco", "media", 0.95)
    for _, probar in PLEGADOS:
        criterio(f"M5 Sin ruido, exacta: acierto con {NOMBRE[probar]} como tercera",
                 mat[0.0, "exacta", probar], "acierto_banco", "media", 0.95)
    criterio("M5 (se informa) Ruido 5 %, parcial: acierto en la tercera (3 plegados)",
             todas(0.05, "parcial"), "acierto_banco", "media", 0.95)
    criterio("M5 (se informa) Ruido 5 %, exacta: acierto en la tercera (3 plegados)",
             todas(0.05, "exacta"), "acierto_banco", "media", 0.95)
    w(tabla(["criterio", "umbral", "estimación [IC95]", "veredicto",
             "límite inferior ≥ umbral"], filas))


if __name__ == "__main__":
    main()
