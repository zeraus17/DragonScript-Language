/* Cabecera multiboot y punto de entrada. */
.section .multiboot, "a"
.align 4
.long 0x1BADB002
.long 0
.long -(0x1BADB002)
.section .bss
.align 16
pila: .skip 131072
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
/* Reloj: guarda todos los registros, cambia de pila y retoma otra tarea. */
.global irq_reloj
irq_reloj:
    pusha
    cld
    push %esp
    call ds_cambiar_tarea
    mov %eax, %esp
    popa
    iret
.section .note.GNU-stack, "", @progbits
