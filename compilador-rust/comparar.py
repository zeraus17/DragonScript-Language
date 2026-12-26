"""Verifica que Rust y Python generen exactamente el mismo C. Ejecutar tras `cargo build`."""
import subprocess
import sys
import tempfile
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(RAIZ))
from compilador.generador import generar_c  # noqa: E402

VARIOS = """
CAPSULA Caja {
    valor: byte
}
TECNICA suma(a: entero, b: byte): entero {
    SENSAR a > 0 FUSION INVERTIR RELLENO {
        TRANSMITIR a + b
    } ESQUIVAR SENSAR a == 0 {
        TRANSMITIR b
    } ESQUIVAR {
        TRANSMITIR -a
    }
}
ROSHI saludar() {
    SCOUTER "¡Hola!"
}
KI c = ACTIVAR Caja()
KI lista: natural[4]
KI n = 0
ENTRENAR n < 4 {
    lista[n] = natural(n) * 2
    n += 1
}
GRAVEDAD 3 {
    c.valor += 1
    saludar()
}
RASTREAR i EN [1..3] {
    KI local = suma(i, c.valor) / 2
    local /= 1
    SCOUTER local % 3
}
SCOUTER lista[3]
SCOUTER Y_BITS(0xFF, 15)
"""

fuentes = [(RAIZ / "kernel/kernel.ds", "kernel")]
with tempfile.TemporaryDirectory() as tmp:
    varios = Path(tmp) / "varios.ds"
    varios.write_text(VARIOS, encoding="utf-8")
    fuentes.append((varios, "linux"))
    for fuente, destino in fuentes:
        rust = subprocess.run(
            [str(RAIZ / "compilador-rust/target/debug/dragonc"), str(fuente),
             "--destino", destino, "--emitir-c"], capture_output=True, check=True).stdout.decode()
        if rust != generar_c(fuente.read_text(encoding="utf-8"), destino):
            sys.exit(f"DIFERENTE: {fuente.name}")
        print(f"Idéntico: {fuente.name}")
    subprocess.run([str(RAIZ / "compilador-rust/target/debug/dragonc"), str(varios),
                    "-o", str(Path(tmp) / "varios")], check=True)
    subprocess.run([str(Path(tmp) / "varios")], check=True)
