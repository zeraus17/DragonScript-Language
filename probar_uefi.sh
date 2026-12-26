#!/bin/sh
# Prueba la ISO como en una compu moderna (UEFI). Requiere: sudo apt install -y ovmf
set -e
cd "$(dirname "$0")"
sh crear_iso.sh
vars=$(mktemp)
cp /usr/share/OVMF/OVMF_VARS_4M.fd "$vars"
qemu-system-x86_64 -m 512 \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
    -drive if=pflash,format=raw,file="$vars" \
    -cdrom dragonscript.iso "$@"
