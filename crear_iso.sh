#!/bin/sh
# Genera dragonscript.iso, que arranca en una maquina virtual (BIOS).
# Requiere: sudo apt install -y grub-pc-bin grub-common xorriso mtools
set -e
cd "$(dirname "$0")"
cargo build -q --manifest-path compilador-rust/Cargo.toml
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/boot/grub"
compilador-rust/target/debug/dragonc kernel/kernel.ds --destino kernel -o "$tmp/boot/kernel.elf"
cat > "$tmp/boot/grub/grub.cfg" <<'CFG'
set timeout=2
set default=0
menuentry "DragonScript OS" {
    set gfxpayload=text
    multiboot /boot/kernel.elf
    boot
}
CFG
grub-mkrescue -o dragonscript.iso "$tmp"
echo "Listo: dragonscript.iso"
