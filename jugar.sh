#!/bin/sh
# Compila, arma la ISO y arranca DragonScript OS con su disco.
set -e
cd "$(dirname "$0")"
sh crear_iso.sh
# El disco se crea una sola vez: nunca se pisa lo guardado.
if [ ! -f disco.img ]; then
    printf 'DRAGONDISCO' > disco.img
    truncate -s 1M disco.img
    echo "Disco nuevo: disco.img"
fi
exec qemu-system-i386 -boot d -cdrom dragonscript.iso \
    -drive file=disco.img,format=raw,index=0,media=disk "$@"
