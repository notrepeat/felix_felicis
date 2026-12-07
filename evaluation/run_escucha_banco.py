"""Banco de desarrollo de la vía rápida de la escucha (propuesta 16, M1 y M8).

Mide, sin llamar a un modelo, si ``universo escuchar`` encuentra el criterio
que aplica a un mensaje y si guarda silencio cuando ninguno aplica. Los datos
(``escucha/banco.json``) son ficticios y se escribieron sin ver el algoritmo
ni las tareas del plan 11, que quedan como prueba final: la recuperación se
ajusta mirando sólo este banco.

Uso::

    cargo build -p universo-cli
    python3 -I evaluation/run_escucha_banco.py [--binario target/debug/universo]
        [--repo DIR] [--indexar] [--registrar "qué cambió"] [--detalle]

``--repo`` guarda el repositorio ficticio construido y lo reutiliza (construirlo
toma un rato; la recuperación no cambia sus datos). ``--registrar`` agrega la
medición a ``escucha/progreso.jsonl``. ``--indexar`` corre antes
``universo escuchar --indexar``, que pide al modelo (``FELIX_ANALIZADOR``) el
vocabulario de los criterios que aún no lo tienen: es la única parte que llama
a un modelo, una vez por criterio, y queda guardada en el repositorio.
"""
import argparse
import datetime
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
BANCO = HERE / "escucha" / "banco.json"
PROGRESO = HERE / "escucha" / "progreso.jsonl"
FECHA = "2026-11-01"


def universo(binario, cwd, *args, timeout=120):
    p = subprocess.run([str(Path(binario).resolve()), *args], cwd=cwd, capture_output=True, text=True,
                       encoding="utf-8", timeout=timeout)
    if p.returncode != 0:
        raise RuntimeError(f"universo {args[0]} falló: {p.stdout}{p.stderr}")
    return p.stdout


def nota_de(salida):
    for linea in salida.splitlines():
        if linea.startswith("note: "):
            return linea.split(": ", 1)[1].split()[0]
    raise RuntimeError(f"sin nota en: {salida}")


def huella(ruta):
    return hashlib.sha256(Path(ruta).read_bytes()).hexdigest()


def construir(banco, destino, binario):
    """Cada criterio capturado en un proyecto, reforzado en otro, con sus casos
    (a ciegas, ilustrándolo) y promovido a vigente."""
    destino = Path(destino)
    universo(binario, destino.parent, "init", str(destino), "--git")
    comun = ["--autor", "banco-escucha", "--fecha", FECHA]
    notas = {}
    for c in banco["criterios"]:
        primero, segundo = c["proyectos"][:2]
        nota = nota_de(universo(binario, destino, "capturar", c["titulo"], "--proyecto", primero,
                                "--validacion", "explicita", *comun))
        universo(binario, destino, "reforzar", nota, "--proyecto", segundo, "--contexto",
                 "se sostuvo en este proyecto", *comun)
        for caso in c.get("casos", []):
            args = ["caso", caso["situacion"], "--decision", caso["decision"], "--proyecto", primero,
                    "--materia", caso["materia"], "--porque", caso["porque"], "--ilustra", nota,
                    "--a-ciegas", "--fecha", FECHA]
            for r in caso.get("rasgos", []):
                args += ["--rasgo", r]
            universo(binario, destino, *args)
        universo(binario, destino, "promover", nota, "--a", "vigente", *comun)
        notas[c["id"]] = nota
    (destino / "banco-notas.json").write_text(json.dumps({"banco": huella(BANCO), "notas": notas}),
                                              encoding="utf-8")
    return notas


def preparar(banco, binario, repo):
    """El repositorio ficticio y el mapa id → nota, reutilizando ``repo`` si
    corresponde a este mismo banco."""
    if repo:
        repo = Path(repo).resolve()
        mapa = repo / "banco-notas.json"
        if mapa.exists():
            datos = json.loads(mapa.read_text(encoding="utf-8"))
            if datos["banco"] == huella(BANCO):
                return repo, datos["notas"]
        if repo.exists():
            shutil.rmtree(repo)
        repo.parent.mkdir(parents=True, exist_ok=True)
        return repo, construir(banco, repo, binario)
    temporal = Path(tempfile.mkdtemp(prefix="felix-banco-escucha-")) / "criterio"
    return temporal, construir(banco, temporal, binario)


def medir(banco, repo, notas, binario):
    filas = []
    for m in banco["mensajes"]:
        salida = json.loads(universo(binario, repo, "escuchar", "--texto", m["texto"], "--universo", "vigente",
                                     "--format", "json"))
        rutas = [x["note"] for x in salida["matches"]]
        esperado = notas.get(m["criterio"]) if m["criterio"] else None
        filas.append({"id": m["id"], "dificultad": m["dificultad"], "esperado": esperado, "rutas": rutas,
                      "acierta": esperado in rutas if esperado else None,
                      "rango": rutas.index(esperado) + 1 if esperado in rutas else None,
                      "ajenos": len([r for r in rutas if r != esperado]), "ms": salida["ms"]})
    return filas


def resumir(filas):
    aplica = [f for f in filas if f["esperado"]]
    control = [f for f in filas if not f["esperado"]]
    por = {}
    for f in aplica:
        d = por.setdefault(f["dificultad"], [0, 0])
        d[0] += f["acierta"]
        d[1] += 1
    r = lambda x: round(x, 3)
    return {
        "recall": r(sum(f["acierta"] for f in aplica) / len(aplica)),
        "recall_primero": r(sum(f["rango"] == 1 for f in aplica) / len(aplica)),
        "recall_por_dificultad": {k: f"{a}/{n}" for k, (a, n) in sorted(por.items())},
        "silencios": sum(not f["rutas"] for f in aplica),
        "ajenos_por_mensaje": r(sum(f["ajenos"] for f in aplica) / len(aplica)),
        "controles_con_inyeccion": r(sum(bool(f["rutas"]) for f in control) / len(control)),
        "controles": len(control),
        "aplicables": len(aplica),
        "ms_medio": r(sum(f["ms"] for f in filas) / len(filas)),
    }


def git(*args):
    p = subprocess.run(["git", *args], cwd=REPO, capture_output=True, text=True)
    return p.stdout.strip()


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--binario", default=str(REPO / "target" / "debug" / "universo"))
    ap.add_argument("--repo")
    ap.add_argument("--registrar")
    ap.add_argument("--detalle", action="store_true")
    ap.add_argument("--indexar", action="store_true")
    a = ap.parse_args(argv)
    banco = json.loads(BANCO.read_text(encoding="utf-8"))
    repo, notas = preparar(banco, a.binario, a.repo)
    if a.indexar:
        print(universo(a.binario, repo, "escuchar", "--indexar", "--universo", "vigente", timeout=3600).strip(), file=sys.stderr)
    vocabulario = Path(repo) / ".felix" / "vocabulario.json"
    indexados = len(json.loads(vocabulario.read_text(encoding="utf-8"))["criterios"]) if vocabulario.exists() else 0
    filas = medir(banco, repo, notas, a.binario)
    resumen = {**resumir(filas), "criterios_con_vocabulario": indexados}
    if a.detalle:
        for f in filas:
            if f["esperado"] and not f["acierta"] or not f["esperado"] and f["rutas"]:
                print(json.dumps(f, ensure_ascii=False))
    print(json.dumps(resumen, ensure_ascii=False))
    if a.registrar:
        linea = {"fecha": datetime.datetime.now().isoformat(timespec="seconds"), "commit": git("rev-parse",
                 "--short", "HEAD"), "diff": git("diff", "--shortstat"), "cambio": a.registrar, **resumen}
        with PROGRESO.open("a", encoding="utf-8") as f:
            f.write(json.dumps(linea, ensure_ascii=False) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
