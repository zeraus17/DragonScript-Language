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
int main(void) { ds_principal(); return 0; }
