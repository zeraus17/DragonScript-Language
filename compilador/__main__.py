"""Uso: python -m compilador archivo.ds [--destino linux|kernel] [-o salida]"""
import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

from dragonscript.errors import DragonScriptError

from .generador import ErrorCompilacion, generar_c

RUNTIME = Path(__file__).parent / "runtime"


def compilar(source, output, target="linux"):
    code = generar_c(Path(source).read_text(encoding="utf-8"), target)
    with tempfile.TemporaryDirectory() as tmp:
        c_file = Path(tmp) / "programa.c"
        c_file.write_text(code, encoding="utf-8")
        cmd = ["gcc", "-O2", "-fwrapv", "-I", str(RUNTIME), str(c_file)]
        if target == "kernel":
            cmd += ["-m32", "-ffreestanding", "-fno-pie", "-no-pie", "-fno-stack-protector",
                    "-fno-tree-loop-distribute-patterns", "-mgeneral-regs-only", "-nostdlib",
                    "-Wl,--build-id=none", "-T", str(RUNTIME / "enlazado.ld"),
                    str(RUNTIME / "arranque.S"), str(RUNTIME / "kernel.c"), str(RUNTIME / "interrupciones.c"), str(RUNTIME / "disco.c"), str(RUNTIME / "graficos.c"), str(RUNTIME / "interprete.c")]
        else:
            cmd += [str(RUNTIME / "linux.c")]
        subprocess.run(cmd + ["-o", str(output)], check=True)


def main():
    p = argparse.ArgumentParser(prog="compilador")
    p.add_argument("fuente")
    p.add_argument("--destino", choices=["linux", "kernel"], default="linux")
    p.add_argument("-o", "--salida")
    a = p.parse_args()
    output = a.salida or str(Path(a.fuente).with_suffix(".elf" if a.destino == "kernel" else ""))
    try:
        compilar(a.fuente, output, a.destino)
    except (ErrorCompilacion, DragonScriptError, OSError) as e:
        sys.exit(f"¡El Scouter explotó! {e}")
    except subprocess.CalledProcessError:
        sys.exit("gcc no pudo generar el ejecutable")
    print(f"Listo: {output}")


if __name__ == "__main__":
    main()
