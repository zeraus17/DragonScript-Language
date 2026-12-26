#!/bin/sh
# Genera dragonscript.iso, que arranca en una maquina virtual (BIOS).
# Arranca en BIOS y en UEFI.
# Requiere: sudo apt install -y grub-pc-bin grub-efi-amd64-bin grub-common xorriso mtools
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
insmod all_video
set gfxmode=auto
menuentry "DragonScript OS" {
    multiboot /boot/kernel.elf
    boot
}
CFG
if [ ! -d /usr/lib/grub/x86_64-efi ]; then
    echo "Falta grub-efi-amd64-bin: la ISO no arrancaria en una compu UEFI" >&2
    exit 1
fi
grub-mkrescue -o dragonscript.iso "$tmp"
echo "Listo: dragonscript.iso"
