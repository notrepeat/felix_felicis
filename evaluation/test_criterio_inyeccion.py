"""Tests del brazo de inyección (propuesta 16, M8), sin LLM."""
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import run_criterio_inyeccion as iny  # noqa: E402
import run_criterio_uso as uso  # noqa: E402

BINARIO = uso.REPO / "target/debug" / ("universo.exe" if os.name == "nt" else "universo")


class InyeccionTest(unittest.TestCase):
    def setUp(self):
        self.criterios, self.tareas, self.oraculo = uso.cargar()
        self.caso = next(t for t in self.tareas["cases"] if t["id"] == "t01")
        titulo = next(c["titulo"] for c in self.criterios["vigentes"] if c["id"] == "v01")
        self.inyectado = {"t01": f"Felix: criterio del dueño.\n- [vigente] {titulo} (criterios/x)\n"}

    def test_d_es_a_mas_el_contexto_y_los_demas_no_cambian(self):
        a = uso.prompt(self.caso, "A_sin_criterio", self.criterios)
        d = iny.prompt(self.caso, iny.BRAZO_D, self.criterios, self.inyectado["t01"])
        self.assertIn(iny.NOTA, d)
        self.assertIn("UUIDv7, no enteros", d)
        self.assertTrue(d.endswith(a[a.index("\n\nTarea: "):]))
        # Un silencio deja el prompt de A.
        self.assertEqual(iny.prompt(self.caso, iny.BRAZO_D, self.criterios, ""), a)
        for brazo in uso.BRAZOS:
            self.assertEqual(iny.prompt(self.caso, brazo, self.criterios, "x"),
                             uso.prompt(self.caso, brazo, self.criterios))

    def test_la_recuperacion_cuenta_aciertos_silencios_y_control(self):
        r = iny.recuperacion(self.inyectado, self.criterios, self.oraculo)
        self.assertEqual((r["con_criterio"], r["acierta"], r["silencios"]), (12, 1, 11))
        self.assertEqual((r["control"], r["control_con_inyeccion"]), (4, 0))
        r = iny.recuperacion({"k01": "Felix: algo"}, self.criterios, self.oraculo)
        self.assertEqual(r["control_con_inyeccion"], 1)

    def test_el_plan_tiene_192_filas_con_los_cuatro_brazos_y_la_inyeccion_dentro(self):
        plan = iny.construir_plan("m", self.inyectado, self.criterios, self.oraculo)
        self.assertEqual(plan["runs"], 192)
        pares = {}
        for f in plan["schedule"]:
            pares.setdefault((f["case"], f["repetition"]), []).append(f["arm"])
        self.assertTrue(all(sorted(b) == sorted(iny.BRAZOS) for b in pares.values()))
        self.assertEqual(plan["injections"], self.inyectado)
        for fuente in iny.FUENTES:
            self.assertIn(fuente, plan["source_sha256"])
        self.assertEqual(plan, iny.construir_plan("m", self.inyectado, self.criterios, self.oraculo))

    def test_el_agente_recibe_la_inyeccion_solo_en_d_y_se_puntua(self):
        def politica(caso, brazo):
            esperado = self.oraculo["cases"][caso["id"]]
            opcion = esperado["opcion"] if brazo == iny.BRAZO_D and esperado["opcion"] else "a"
            return {"opcion": opcion, "justificacion": "j", "criterio_aplicado": None}

        plan = iny.construir_plan("guion", self.inyectado, self.criterios, self.oraculo)
        base = uso.AgenteGuionizado(politica)
        agente = iny.AgenteConInyeccion(base, self.inyectado, self.criterios)
        with tempfile.TemporaryDirectory() as tmp:
            salida = Path(tmp) / "r.jsonl"
            self.assertIsNone(uso.correr(plan, agente, salida, universo=None))
            filas = uso.leer_filas(salida)
        self.assertEqual(len(filas), 192)
        d = [f for f in filas if f["arm"] == iny.BRAZO_D]
        self.assertTrue(all("injected" in f for f in d))
        self.assertFalse(any("injected" in f for f in filas if f["arm"] != iny.BRAZO_D))
        con = [c for c in base.llamadas if c["arm"] == iny.BRAZO_D and c["case"] == "t01"]
        self.assertTrue(con and all(iny.NOTA in c["prompt"] for c in con))
        resumen = iny.informe(filas, self.oraculo, semilla=1, muestras=200)
        self.assertEqual(resumen["brazos"][iny.BRAZO_D]["adherencia"], 1.0)
        self.assertEqual(resumen["D_menos_A"]["tareas"], 12)
        self.assertTrue(resumen["decision"]["inyeccion_ayuda"])
        self.assertTrue(resumen["decision"]["inyeccion_basta"])

    @unittest.skipUnless(BINARIO.is_file(), "requiere target/debug/universo")
    def test_la_escucha_calcula_una_inyeccion_por_tarea(self):
        inyectado = iny.inyecciones(self.criterios, self.tareas, BINARIO)
        self.assertEqual(sorted(inyectado), sorted(t["id"] for t in self.tareas["cases"]))
        self.assertTrue(all(t == "" or t.startswith("Felix:") for t in inyectado.values()))


if __name__ == "__main__":
    unittest.main()
