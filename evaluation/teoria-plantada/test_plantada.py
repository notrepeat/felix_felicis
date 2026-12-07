"""Pruebas rápidas del banco de la teoría plantada.

python3 -I -m unittest discover -s evaluation/teoria-plantada -v
"""
import unittest

import plantada as pl


class EjemploDelCapitulo08(unittest.TestCase):
    """El contexto de cuatro situaciones del ejemplo del capítulo 08."""

    def setUp(self):
        self.ctx = pl.Ctx(["f", "d", "p", "c", "g"], [
            {"f", "c"}, {"d", "c"}, {"p", "g"}, {"d", "p", "c", "g"}])

    def test_la_base_canonica_tiene_las_seis_implicaciones_del_texto(self):
        base = {(frozenset(self.ctx.unmask(P)), frozenset(self.ctx.unmask(Q)),
                 self.ctx.soporte(P))
                for P, Q in pl.base_canonica(self.ctx)}
        esperada = {
            (frozenset("f"), frozenset("c"), 1),
            (frozenset("d"), frozenset("c"), 2),
            (frozenset("p"), frozenset("g"), 2),
            (frozenset("g"), frozenset("p"), 2),
            (frozenset("cgp"), frozenset("d"), 1),
            (frozenset("cdf"), frozenset("gp"), 0),
        }
        self.assertEqual(base, esperada)

    def test_el_concepto_sin_rasgo_senala_c(self):
        intensiones = {frozenset(self.ctx.unmask(I)) for I in pl.intensiones(self.ctx)}
        self.assertIn(frozenset({"c"}), intensiones)


class Cubierta(unittest.TestCase):
    def test_con_h_la_regla_especifica_pasa_a_teorema(self):
        T = [(frozenset("f"), "h"), (frozenset("f"), "c"), (frozenset("h"), "c")]
        self.assertEqual(sorted(pl.cubierta(T)),
                         sorted([(frozenset("f"), "h"), (frozenset("h"), "c")]))


class Intervalos(unittest.TestCase):
    def test_wilson_en_los_extremos(self):
        lo, hi = pl.wilson(20, 20)
        self.assertAlmostEqual(lo, 0.8389, places=3)
        self.assertEqual(hi, 1.0)
        lo, hi = pl.wilson(0, 20)
        self.assertEqual(lo, 0.0)
        self.assertAlmostEqual(hi, 0.1611, places=3)

    def test_bootstrap_es_determinista_y_contiene_la_media(self):
        vals = [0.9, 1.0, 0.95, 0.97, 0.99, 0.92]
        a = pl.bootstrap_media(vals)
        self.assertEqual(a, pl.bootstrap_media(vals))
        self.assertLessEqual(a[0], sum(vals) / len(vals))
        self.assertGreaterEqual(a[1], sum(vals) / len(vals))
        self.assertEqual(pl.bootstrap_media([1.0] * 5), (1.0, 1.0))


class Materias(unittest.TestCase):
    def test_la_traduccion_es_biyectiva_y_el_banco_tiene_el_tamano_esperado(self):
        for nombre, m in pl.MATS.items():
            self.assertEqual(len(m.c2a), len(m.a2c), nombre)
            banco = pl.BANCOS[nombre]
            self.assertEqual(len(banco), 576)
            self.assertEqual(sum("h" in S for S, _ in banco), 448)
            # la verdad transversal vale en el vocabulario abstracto
            for S, D in banco:
                if "h" in S:
                    self.assertIn("c", D)
                if "m" in S:
                    self.assertIn("~c", D)

    def test_dos_materias_recuperan_el_axioma_y_la_trampa_aparece(self):
        r = pl.corrida_materias(("cocina", "codigo"), "tipografia",
                                pl.N_POR_MATERIA, pl.P, 0.0, pl.K, 1.0, 0)
        self.assertTrue(r["recuperado"])
        self.assertEqual(r["acierto_banco"], 1.0)
        self.assertTrue(r["con_falsos"])  # p => g no vale en tipografía
        r = pl.corrida_materias(("cocina", "tipografia"), "codigo",
                                pl.N_POR_MATERIA, pl.P, 0.0, pl.K, 1.0, 0)
        self.assertTrue(r["recuperado"])
        self.assertFalse(r["con_falsos"])


class Corrida(unittest.TestCase):
    def test_una_corrida_sin_ruido_recupera_la_teoria_visible(self):
        r = pl.corrida(80, pl.P, 0.0, pl.K, 0)
        self.assertTrue(r["hc"])
        self.assertTrue(r["sig_c"])
        self.assertGreater(r["exacto"], 0.85)
        self.assertEqual(r, pl.corrida(80, pl.P, 0.0, pl.K, 0))


if __name__ == "__main__":
    unittest.main()
