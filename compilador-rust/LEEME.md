# dragonc: compilador de DragonScript en Rust

Desde la raíz del repo:

```
cargo build --manifest-path compilador-rust/Cargo.toml
compilador-rust/target/debug/dragonc kernel/kernel.ds --destino kernel -o kernel.elf
qemu-system-i386 -kernel kernel.elf
```

Pruebas: `cargo test --manifest-path compilador-rust/Cargo.toml` y
`python3 compilador-rust/comparar.py` (compara el C de ambas versiones).

Usa el runtime de `compilador/runtime` (C y ensamblador) y necesita `gcc`.
Admite lo mismo que la versión en Python.
