/* Cabecera multiboot y punto de entrada. */
.section .multiboot, "a"
.align 4
.long 0x1BADB002
.long 0
.long -(0x1BADB002)
.section .bss
.align 16
pila: .skip 16384
pila_fin:
.section .text
.global _start
_start:
    mov $pila_fin, %esp
    cld
    call kmain
1:  cli
    hlt
    jmp 1b
.section .note.GNU-stack, "", @progbits
