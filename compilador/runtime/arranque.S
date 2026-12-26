/* Cabecera multiboot y punto de entrada. */
.section .multiboot, "a"
.align 4
.long 0x1BADB002
.long 4                  /* pedir modo grafico */
.long -(0x1BADB002 + 4)
.long 0, 0, 0, 0, 0
.long 0                  /* lineal */
.long 0, 0, 32           /* la resolucion que prefiera la pantalla */
.section .bss
.align 16
pila: .skip 131072
pila_fin:
.section .text
.global _start
_start:
    mov $pila_fin, %esp
    cld
    push %ebx            /* informacion de GRUB */
    push %eax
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
