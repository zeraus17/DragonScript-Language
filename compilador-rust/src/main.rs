mod ast;
mod generador;
mod lexer;
mod parser;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, process};

const USO: &str = "Uso: dragonc archivo.ds [--destino linux|kernel] [--emitir-c] [-o salida]";

/// El runtime queda dentro del ejecutable.
const RUNTIME: &[(&str, &str)] = &[
    ("runtime.h", include_str!("../../compilador/runtime/runtime.h")),
    ("linux.c", include_str!("../../compilador/runtime/linux.c")),
    ("kernel.c", include_str!("../../compilador/runtime/kernel.c")),
    ("interrupciones.c", include_str!("../../compilador/runtime/interrupciones.c")),
    ("disco.c", include_str!("../../compilador/runtime/disco.c")),
    ("graficos.c", include_str!("../../compilador/runtime/graficos.c")),
    ("interprete.c", include_str!("../../compilador/runtime/interprete.c")),
    ("fuente.h", include_str!("../../compilador/runtime/fuente.h")),
    ("arranque.S", include_str!("../../compilador/runtime/arranque.S")),
    ("enlazado.ld", include_str!("../../compilador/runtime/enlazado.ld")),
];

fn generar_c(source: &str, kernel: bool) -> Result<String, String> {
    let program = parser::Parser::new(lexer::tokenizar(source)?).program()?;
    generador::Generador::new(kernel).generar(&program)
}

fn gcc(code: &str, output: &str, kernel: bool) -> Result<(), String> {
    let dir: PathBuf = env::temp_dir().join(format!("dragonc-{}", process::id()));
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let result = (|| {
        for (file, text) in RUNTIME.iter().copied().chain([("programa.c", code)]) {
            fs::write(dir.join(file), text).map_err(|e| e.to_string())?;
        }
        let mut cmd = Command::new("gcc");
        cmd.args(["-O2", "-fwrapv", "-I"]).arg(&dir).arg(dir.join("programa.c"));
        if kernel {
            cmd.args(["-m32", "-ffreestanding", "-fno-pie", "-no-pie", "-fno-stack-protector",
                "-fno-tree-loop-distribute-patterns", "-mgeneral-regs-only", "-nostdlib",
                "-Wl,--build-id=none", "-T"])
                .arg(dir.join("enlazado.ld"))
                .arg(dir.join("arranque.S"))
                .arg(dir.join("kernel.c"))
                .arg(dir.join("interrupciones.c"))
                .arg(dir.join("disco.c"))
                .arg(dir.join("graficos.c"))
                .arg(dir.join("interprete.c"));
        } else {
            cmd.arg(dir.join("linux.c"));
        }
        let status = cmd.arg("-o").arg(output).status().map_err(|e| e.to_string())?;
        if status.success() { Ok(()) } else { Err("gcc no pudo generar el ejecutable".into()) }
    })();
    let _ = fs::remove_dir_all(&dir);
    result
}

fn run() -> Result<(), String> {
    let (mut source, mut output, mut kernel, mut emit) = (None, None, false, false);
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--destino" => kernel = match args.next().as_deref() {
                Some("kernel") => true,
                Some("linux") => false,
                _ => return Err(USO.into()),
            },
            "-o" => output = Some(args.next().ok_or(USO)?),
            "--emitir-c" => emit = true,
            _ => source = Some(a),
        }
    }
    let source = source.ok_or(USO)?;
    let text = fs::read_to_string(&source).map_err(|e| format!("{source}: {e}"))?;
    let code = generar_c(&text, kernel)?;
    if emit {
        print!("{code}");
        return Ok(());
    }
    let extension = if kernel { "elf" } else { "" };
    let output = output
        .unwrap_or_else(|| Path::new(&source).with_extension(extension).display().to_string());
    if output == source {
        return Err("la salida pisaría el archivo fuente; usá -o".into());
    }
    gcc(&code, &output, kernel)?;
    println!("Listo: {output}");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("¡El Scouter explotó! {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::generar_c;

    #[test]
    fn compila_el_kernel() {
        let c = generar_c(include_str!("../../kernel/kernel.ds"), true).unwrap();
        assert!(c.contains("void ds_principal(void)"));
    }

    #[test]
    fn rechaza_errores() {
        for code in ["KI a = 1\na = \"hola\"\n", "KI b: byte = 300\n", "SCOUTER x\n",
                     "ESCRIBIR_BYTE(0, 1)\n", "ESFERA x: entero\nSCOUTER x\n", "TECNICA f(): entero {\n SCOUTER 1\n}\n"] {
            assert!(generar_c(code, true).is_err(), "{code}");
        }
    }
}
