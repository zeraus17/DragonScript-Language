#include <stdio.h>
#include <stdlib.h>
#include "runtime.h"

_Noreturn void ds_panico(const char *m) { fprintf(stderr, "¡Error! %s\n", m); exit(1); }
void *ds_reservar(size_t n) {
    void *p = calloc(1, n);
    if (!p) ds_panico("sin memoria");
    return p;
}
void ds_scouter_texto(const char *t) { puts(t); }
void ds_scouter_entero(int32_t n) { printf("%d\n", n); }
void ds_scouter_natural(uint32_t n) { printf("%u\n", n); }
void ds_ESCRIBIR(const char *t) { fputs(t, stdout); }
void ds_ESCRIBIR_NUMERO(int32_t n) { printf("%d", n); }
void ds_ESCRIBIR_LETRA(uint8_t c) { putchar(c); }
void ds_BORRAR_LETRA(void) { fputs("\b \b", stdout); }
void ds_LIMPIAR_PANTALLA(void) { fputs("\033[2J\033[H", stdout); }
/* En Linux hay una sola tarea: alcanza con marcar el candado. */
void ds_poseer(int *c) { *c = 1; }
void ds_soltar(int *c) { *c = 0; }
int main(void) { ds_principal(); return 0; }
