# Compilador de DragonScript

Traduce una variante tipada de DragonScript a C y genera código nativo.
El intérprete educativo (`main.py`) no cambia.

```
python -m compilador programa.ds                    # ejecutable para Linux
python -m compilador kernel/kernel.ds --destino kernel -o kernel.elf
qemu-system-i386 -kernel kernel.elf -serial stdio
```

Requiere Linux (o WSL) con `gcc`, y `qemu-system-x86` para el kernel.

## Diferencias con el intérprete
- Tipos fijos: `entero`, `natural`, `corto`, `byte`, `logico`, `texto`.
- Parámetros y retornos llevan tipo: `TECNICA f(n: entero): entero`.
- Listas de tamaño fijo: `KI a: byte[64]`.
- `/` es división entera y `%` sigue las reglas de C.
- `CAPSULA` declara campos como `nombre: tipo`.
- Conversión explícita: `byte(x)`, `entero(x)`.

## Hardware (solo kernel, dentro de `PROHIBIDO { }`)
`LEER_BYTE`, `ESCRIBIR_BYTE`, `LEER_CORTO`, `ESCRIBIR_CORTO`,
`LEER_PUERTO`, `ESCRIBIR_PUERTO`, `DETENER_CPU`.

## Todavía no
Herencia, listas dinámicas, concatenar textos, decimales, IMPORTAR, tablero,
liberar memoria, interrupciones y multitarea.
El runtime (arranque, pantalla y memoria) está en C y ensamblador.

## Consola
`ESCRIBIR`, `ESCRIBIR_NUMERO`, `ESCRIBIR_LETRA`, `BORRAR_LETRA`, `LIMPIAR_PANTALLA`, `LARGO`, `LETRA`.
El kernel ya lee el teclado (ver `kernel/kernel.ds`).

Para arrancar con disco (las cápsulas se conservan): `sh jugar.sh`.

Dentro del sistema, `bulma nombre` abre el editor y `kaioken nombre` ejecuta DragonScript (un subconjunto, en `compilador/runtime/interprete.c`).
