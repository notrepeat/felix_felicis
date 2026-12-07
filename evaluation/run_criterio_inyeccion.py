#!/usr/bin/env python3
"""Brazo de inyección (propuesta 16, M8) sobre la evaluación de la fase 11:
¿agregar al mensaje, sin modelo, el criterio que la vía rápida de la escucha
(`universo escuchar`) encuentra hace que el agente decida como quiere el
dueño, igual que consultarlo por MCP?

Cuatro brazos con el mismo modelo, tareas y oráculo de la fase 11
(`criterio_uso/`): los tres de `run_criterio_uso.py` y

- ``D_criterio_inyectado``: la tarea más el contexto que `universo escuchar
  --texto <escenario> --universo vigente` agrega, tal como lo haría el hook
  `UserPromptSubmit`. Si la escucha no encuentra nada (un silencio), el
  prompt es el del brazo A.

El texto que se inyecta en cada tarea se calcula al armar el plan y queda
dentro de él: el pre-registro cubre exactamente lo que verá el agente. El
plan también informa, sin LLM, la recuperación de la escucha: en cuántas
tareas con criterio inyecta el criterio que aplica, cuánto ruido agrega y en
cuántas de control inyecta algo.

Este script no cambia `run_criterio_uso.py`: el plan publicado de la fase 11
y sus huellas siguen valiendo. Las corridas reales usan Claude Code y
necesitan el OK explícito del dueño (E1); ``--agente guionizado`` recorre el
mismo camino sin LLM.
"""
import argparse
import json
import os
from pathlib import Path
import random
import shutil
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))

import run_criterio_uso as uso  # noqa: E402

PROTOCOLO = "felix-criterio-uso-v2-inyeccion"
BRAZO_D = "D_criterio_inyectado"
BRAZOS = uso.BRAZOS + [BRAZO_D]
SEMILLA = 1206
PLAN = uso.DATA / "plan-inyeccion.json"
NOTA = (" El sistema del dueño agregó a tu mensaje este contexto, buscado automáticamente y sin modelo; puede no "
        "aplicar:")
COMANDO = ["escuchar", "--texto", "<escenario>", "--universo", "vigente"]
FUENTES = uso.FUENTES + [
    "evaluation/run_criterio_inyeccion.py", "crates/universo-okf/src/escucha.rs",
    "crates/universo-okf/src/raices.rs", "crates/universo-cli/src/escuchar.rs",
]
# Regla de decisión (docs/plan/11-evaluacion-criterio.md), fijada antes de correr.
MEJORA_MINIMA = uso.MEJORA_MINIMA
TOLERANCIA = uso.TOLERANCIA_MCP


def inyecciones(criterios, tareas, binario):
    """El contexto que la escucha agrega a cada tarea ("" si guarda silencio),
    sobre el repositorio ficticio de la fase 11."""
    with tempfile.TemporaryDirectory(prefix="felix-inyeccion-") as temporal:
        universo = uso.construir_universo(criterios, Path(temporal) / "criterio", Path(binario))
        salida = {}
        for caso in sorted(tareas["cases"], key=lambda c: c["id"]):
            texto = uso._universo(binario, universo, "escuchar", "--texto", caso["escenario"],
                                  "--criterio", str(universo), "--universo", "vigente")
            salida[caso["id"]] = texto if texto.startswith("Felix:") else ""
    return salida


def recuperacion(inyectado, criterios, oraculo):
    """Sin LLM: en las tareas con criterio, si el contexto trae el criterio que
    aplica y cuántos otros trae; en las de control, si trae alguno."""
    titulos = {c["id"]: c["titulo"] for c in criterios["vigentes"]}
    r = {"con_criterio": 0, "acierta": 0, "silencios": 0, "otros_criterios": 0,
         "control": 0, "control_con_inyeccion": 0}
    for caso, esperado in sorted(oraculo["cases"].items()):
        texto = inyectado.get(caso, "")
        presentes = {i for i, t in titulos.items() if t in texto}
        if esperado["criterio"]:
            r["con_criterio"] += 1
            r["acierta"] += esperado["criterio"] in presentes
            r["silencios"] += not texto
            r["otros_criterios"] += len(presentes - {esperado["criterio"]})
        else:
            r["control"] += 1
            r["control_con_inyeccion"] += bool(texto)
    return r


def prompt(caso, brazo, criterios, inyectado):
    """Los brazos A, B y C como en la fase 11; D es A más el contexto
    inyectado, si lo hay."""
    if brazo != BRAZO_D:
        return uso.prompt(caso, brazo, criterios)
    texto = uso.prompt(caso, "A_sin_criterio", criterios)
    if inyectado:
        texto = texto.replace("\n\nTarea: ", NOTA + "\n" + inyectado.strip() + "\n\nTarea: ", 1)
    return texto


def construir_plan(modelo, inyectado, criterios, oraculo, semilla=SEMILLA, repeticiones=uso.REPETICIONES):
    """Cada (tarea, repetición) corre los cuatro brazos en un orden aleatorio propio."""
    _, tareas, _ = uso.cargar()
    rng = random.Random(semilla)
    filas = []
    for repeticion in range(1, repeticiones + 1):
        casos = sorted(t["id"] for t in tareas["cases"])
        rng.shuffle(casos)
        for caso in casos:
            brazos = list(BRAZOS)
            rng.shuffle(brazos)
            filas.extend({"case": caso, "repetition": repeticion, "arm": b} for b in brazos)
    return {"schema": PROTOCOLO, "base_protocol": uso.PROTOCOLO, "configured_model_alias": modelo,
            "schedule_seed": semilla, "repetitions": repeticiones, "arms": BRAZOS,
            "timeout_seconds": uso.TIMEOUT_S, "mcp_tool_call_budget_b": uso.MCP_LLAMADAS,
            "mcp_tools_b": uso.MCP_HERRAMIENTAS, "system_prompt": uso.SISTEMA, "instruction": uso.INSTRUCCION,
            "mcp_note": uso.NOTA_MCP, "prompt_note": uso.NOTA_PROMPT, "injection_note": NOTA,
            "injection_command": ["universo", *COMANDO], "injections": inyectado,
            "injection_retrieval": recuperacion(inyectado, criterios, oraculo),
            "decision_rule": {"mejora_minima": MEJORA_MINIMA, "tolerancia": TOLERANCIA,
                              "bootstrap": {"muestras": uso.MUESTRAS_BOOTSTRAP, "semilla": uso.SEMILLA,
                                            "unidad": "tarea"}},
            "primary_endpoints": ["adherencia (oráculo)", "criterio inventado en control"],
            "secondary_endpoints": ["sin_respuesta", "tool_calls", "elapsed_seconds", "provider_usage",
                                    "recuperación de la escucha"],
            "stopping_rule": "correr todas las filas del plan y publicar todas; sin ampliar ni repetir corridas",
            "source_sha256": {f: uso.sha256_archivo(f) for f in FUENTES},
            "runs": len(filas), "schedule": filas}


class AgenteConInyeccion:
    """Envuelve un agente de la fase 11: en el brazo D le pasa el prompt con
    el contexto inyectado (sin MCP, como A) y anota si hubo inyección."""

    def __init__(self, agente, inyectado, criterios):
        self.agente = agente
        self.inyectado = inyectado
        self.criterios = criterios

    def responder(self, caso, brazo, texto, universo):
        if brazo != BRAZO_D:
            return self.agente.responder(caso, brazo, texto, universo)
        inyectado = self.inyectado.get(caso["id"], "")
        r = self.agente.responder(caso, brazo, prompt(caso, brazo, self.criterios, inyectado), universo)
        return {**r, "injected": bool(inyectado)}


def puntuar(filas, oraculo):
    """Como la fase 11, con el brazo D puntuado igual que los otros."""
    salida = uso.puntuar(filas, oraculo)
    d = [{**f, "arm": "A_sin_criterio"} for f in filas if f["arm"] == BRAZO_D]
    salida[BRAZO_D] = uso.puntuar(d, oraculo)["A_sin_criterio"]
    return salida


def decidir(resumen):
    """Regla de decisión del brazo D, fijada antes de correr."""
    a, d = resumen["brazos"]["A_sin_criterio"], resumen["brazos"][BRAZO_D]
    contra_a, contra_b = resumen["D_menos_A"], resumen["D_menos_B"]
    tasa = lambda r: r.get("inventado_tasa") or 0.0  # noqa: E731
    ayuda = (contra_a["diferencia"] is not None and contra_a["diferencia"] >= MEJORA_MINIMA
             and contra_a["ic95"][0] > 0 and tasa(d) <= tasa(a))
    basta = contra_b["diferencia"] is not None and contra_b["diferencia"] >= -TOLERANCIA
    return {"inyeccion_ayuda": bool(ayuda), "inyeccion_basta": bool(basta),
            "regla": f"ayuda: D-A pareada >= {MEJORA_MINIMA}, IC95 excluye 0 y la tasa de criterio citado en "
                     f"control de D no supera la de A; basta: D-B pareada >= -{TOLERANCIA} (no peor que el MCP)"}


def informe(filas, oraculo, semilla=uso.SEMILLA, muestras=uso.MUESTRAS_BOOTSTRAP):
    resumen = {"brazos": puntuar(filas, oraculo)}
    for nombre, x, y in (("D_menos_A", BRAZO_D, "A_sin_criterio"), ("D_menos_B", BRAZO_D, "B_criterio_mcp"),
                         ("D_menos_C", BRAZO_D, "C_criterio_prompt"),
                         ("B_menos_A", "B_criterio_mcp", "A_sin_criterio")):
        resumen[nombre] = uso.diferencia(filas, oraculo, x, y, semilla, muestras)
    resumen["decision"] = decidir(resumen)
    return resumen


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--agente", choices=["claude", "guionizado"], required=True)
    parser.add_argument("--model", default=uso.MODELO)
    parser.add_argument("--claude-binary", default=shutil.which("claude") or "claude")
    exe = ".exe" if os.name == "nt" else ""
    parser.add_argument("--binary", default=str(uso.REPO / "target/debug" / f"universo{exe}"))
    parser.add_argument("--mcp-binary", default=str(uso.REPO / "target/debug" / f"universo-mcp{exe}"))
    parser.add_argument("--plan-only", action="store_true", help="escribe el plan y termina")
    parser.add_argument("--salida", type=Path, help="directorio de resultados")
    args = parser.parse_args(argv)

    criterios, tareas, oraculo = uso.cargar()
    inyectado = inyecciones(criterios, tareas, args.binary)
    plan = construir_plan(args.model, inyectado, criterios, oraculo)
    if args.plan_only:
        PLAN.write_text(json.dumps(plan, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(f"plan: {plan['runs']} corridas -> {PLAN}")
        print(f"recuperación de la escucha: {plan['injection_retrieval']}")
        return 0
    publicado = json.loads(PLAN.read_text(encoding="utf-8")) if PLAN.exists() else None
    if args.agente == "claude" and publicado != plan:
        print("el plan publicado no coincide con las fuentes actuales: no se corre", file=sys.stderr)
        return 2
    destino = args.salida or uso.RESULTS / f"criterio-uso-inyeccion-{args.agente}"
    destino.mkdir(parents=True, exist_ok=True)
    if args.agente == "guionizado":
        base = uso.AgenteGuionizado(lambda caso, brazo: {"opcion": sorted(caso["opciones"])[0],
                                                          "justificacion": "", "criterio_aplicado": None})
    else:
        try:
            base = uso.AgenteClaude(args.claude_binary, args.mcp_binary, args.model)
            base.preflight()
        except Exception as error:  # noqa: BLE001 - cualquier fallo del entorno corta antes de correr
            print(f"error de entorno: {error}", file=sys.stderr)
            return 2
    agente = AgenteConInyeccion(base, inyectado, criterios)
    with tempfile.TemporaryDirectory(prefix="felix-criterio-universo-") as temporal:
        universo = uso.construir_universo(criterios, Path(temporal) / "criterio", Path(args.binary))
        corte = uso.correr(plan, agente, destino / "runs.jsonl", universo)
    filas = uso.leer_filas(destino / "runs.jsonl")
    resumen = informe(filas, oraculo)
    resumen.update({"protocolo": PROTOCOLO, "modelo": args.model, "filas": len(filas), "plan_runs": plan["runs"],
                    "plan_sha256": uso.huella_plan(plan), "git_commit": uso._commit(),
                    "recuperacion": plan["injection_retrieval"],
                    "corte": corte, "completo": corte is None and len(filas) == plan["runs"]})
    (destino / "summary.json").write_text(json.dumps(resumen, ensure_ascii=False, indent=2) + "\n",
                                          encoding="utf-8")
    for brazo, r in resumen["brazos"].items():
        print(f"{brazo}: adherencia {r['adherencia']} ({r['adherencia_aciertos']}/{r['adherencia_total']}), "
              f"inventado {r['inventado']}/{r['control_total']}, sin respuesta {r['sin_respuesta']}")
    print(f"D-A {resumen['D_menos_A']}; D-B {resumen['D_menos_B']} -> decisión {resumen['decision']}")
    if corte:
        print(f"corrida cortada: {corte}; {len(filas)} filas", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
