import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from compilador.__main__ import compilar
from compilador.generador import ErrorCompilacion, generar_c


def ejecutar(codigo):
    with tempfile.TemporaryDirectory() as tmp:
        fuente, salida = Path(tmp) / "p.ds", Path(tmp) / "p"
        fuente.write_text(codigo, encoding="utf-8")
        compilar(fuente, salida)
        return subprocess.run([str(salida)], capture_output=True, text=True, timeout=10)


@unittest.skipUnless(shutil.which("gcc"), "requiere gcc")
class TestCompilador(unittest.TestCase):
    def test_tecnicas_y_bucles(self):
        r = ejecutar("""
TECNICA doble(n: entero): entero {
    TRANSMITIR n * 2
}
KI total = 0
RASTREAR i EN [1..4] {
    total += doble(i)
}
SCOUTER total
""")
        self.assertEqual(r.stdout, "20\n")

    def test_listas_y_capsulas(self):
        r = ejecutar("""
CAPSULA Caja {
    valor: byte
}
KI c = ACTIVAR Caja()
c.valor = 255
c.valor += 1
KI lista: entero[3]
lista[2] = 7
SCOUTER c.valor
SCOUTER lista[2]
""")
        self.assertEqual(r.stdout, "0\n7\n")

    def test_fuera_de_la_lista(self):
        r = ejecutar("KI a: entero[2]\nKI i = 2\nSCOUTER a[i]\n")
        self.assertEqual(r.returncode, 1)
        self.assertIn("fuera de la lista", r.stderr)

    def test_division_por_cero(self):
        r = ejecutar("KI z = 0\nSCOUTER 1 / z\n")
        self.assertIn("Vegeta", r.stderr)

    def test_esfera_con_duenio(self):
        r = ejecutar("ESFERA x: entero = 1\nPOSEER x {\n x += 1\n SCOUTER x\n}\n")
        self.assertEqual(r.stdout, "2\n")
        for codigo in ("ESFERA x: entero = 1\nSCOUTER x\n",
                       "ESFERA x: entero\nESFERA y: entero\nPOSEER x {\n POSEER y {\n }\n}\n"):
            with self.subTest(codigo=codigo), self.assertRaises(ErrorCompilacion):
                generar_c(codigo)

    def test_errores_antes_de_ejecutar(self):
        for codigo in ('KI a = 1\na = "hola"\n',
                       "KI b: byte = 300\n",
                       "SCOUTER x\n",
                       "ESCRIBIR_BYTE(0, 1)\n",
                       "TECNICA f(): entero {\n SCOUTER 1\n}\n"):
            with self.subTest(codigo=codigo), self.assertRaises(ErrorCompilacion):
                generar_c(codigo, "kernel")


if __name__ == "__main__":
    unittest.main()
