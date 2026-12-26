/* Runtime sin sistema operativo: pantalla VGA, puerto serie y memoria. */
#include "runtime.h"

static volatile uint16_t *VGA = (volatile uint16_t *)0xB8000;
static uint16_t celdas[80 * 25];
static volatile int cambios = 1;
static int fila, columna;
static _Alignas(8) uint8_t monton[1 << 20];
static size_t usado;

static void serie(char c) {
    for (int i = 0; i < 100000 && !(ds_LEER_PUERTO(0x3FD) & 0x20); i++) {}   /* puede no haber puerto serie */
    ds_ESCRIBIR_PUERTO(0x3F8, (uint8_t)c);
}

static void nueva_linea(void) {
    columna = 0;
    if (++fila < 25) return;
    for (int i = 0; i < 80 * 24; i++) VGA[i] = VGA[i + 80];
    for (int i = 80 * 24; i < 80 * 25; i++) VGA[i] = 0x0720;
    fila = 24;
}

/* Evita que otra tarea interrumpa a la mitad de una escritura. */
static uint32_t cerrar(void) {
    uint32_t f;
    __asm__ volatile("pushfl; popl %0; cli" : "=r"(f));
    return f;
}
static void abrir(uint32_t f) {
    if (f & 0x200) __asm__ volatile("sti");
}

/* En modo grafico la consola se guarda en memoria y la dibuja DragonScript. */
void ds_consola_a_memoria(void) {
    for (int i = 0; i < 80 * 25; i++) celdas[i] = VGA[i];
    VGA = celdas;
}
int ds_HAY_CAMBIOS(void) { int c = cambios; cambios = 0; return c; }
uint8_t ds_CELDA(int32_t i) { return celdas[ds_indice(i, 80 * 25)] & 0xFF; }
int32_t ds_POSICION_CURSOR(void) { return fila * 80 + (columna < 80 ? columna : 79); }

static void cursor(void) {
    cambios = 1;
    uint16_t p = (uint16_t)(fila * 80 + (columna < 80 ? columna : 79));
    ds_ESCRIBIR_PUERTO(0x3D4, 0x0F);
    ds_ESCRIBIR_PUERTO(0x3D5, (uint8_t)p);
    ds_ESCRIBIR_PUERTO(0x3D4, 0x0E);
    ds_ESCRIBIR_PUERTO(0x3D5, (uint8_t)(p >> 8));
}

/* La pantalla VGA no entiende UTF-8: los acentos se ven solo en el puerto serie. */
void ds_ESCRIBIR_LETRA(uint8_t c) {
    uint32_t f = cerrar();
    serie((char)c);
    if (c == '\n') {
        nueva_linea();
    } else if (!(c & 0x80)) {
        if (columna == 80) nueva_linea();
        VGA[fila * 80 + columna++] = (uint16_t)(0x0A00 | c);
    }
    cursor();
    abrir(f);
}

void ds_ESCRIBIR(const char *t) {
    uint32_t f = cerrar();
    for (; *t; t++) ds_ESCRIBIR_LETRA((uint8_t)*t);
    abrir(f);
}

void ds_BORRAR_LETRA(void) {
    if (!columna) return;
    VGA[fila * 80 + --columna] = 0x0720;
    serie('\b');
    serie(' ');
    serie('\b');
    cursor();
}

void ds_LIMPIAR_PANTALLA(void) {
    for (int i = 0; i < 80 * 25; i++) VGA[i] = 0x0720;
    fila = columna = 0;
    cursor();
}

static void numero(uint32_t v, int negativo) {
    char b[12];
    int i = 11;
    b[i] = 0;
    do { b[--i] = '0' + v % 10; v /= 10; } while (v);
    if (negativo) b[--i] = '-';
    ds_ESCRIBIR(b + i);
}

void ds_ESCRIBIR_NUMERO(int32_t n) { numero(n < 0 ? 0u - (uint32_t)n : (uint32_t)n, n < 0); }
void ds_scouter_texto(const char *t) { ds_ESCRIBIR(t); ds_ESCRIBIR_LETRA('\n'); }
void ds_scouter_natural(uint32_t n) { numero(n, 0); ds_ESCRIBIR_LETRA('\n'); }
void ds_scouter_entero(int32_t n) { ds_ESCRIBIR_NUMERO(n); ds_ESCRIBIR_LETRA('\n'); }

_Noreturn void ds_panico(const char *m) {
    ds_scouter_texto("PANICO:");
    ds_scouter_texto(m);
    ds_panico_grafico(m);
    ds_DETENER_CPU();
    __builtin_unreachable();
}

/* Asignador simple: todavia no libera memoria. */
void *ds_reservar(size_t n) {
    n = (n + 7) & ~(size_t)7;
    if (n > sizeof monton - usado) ds_panico("sin memoria");
    void *p = monton + usado;
    usado += n;
    return p;
}

void *memset(void *d, int v, size_t n) {
    for (uint8_t *p = d; n; n--) *p++ = (uint8_t)v;
    return d;
}
void *memcpy(void *d, const void *s, size_t n) {
    uint8_t *p = d;
    for (const uint8_t *q = s; n; n--) *p++ = *q++;
    return d;
}

void kmain(uint32_t magia, const uint8_t *info) {
    if (ds_leer_pantalla_de_grub(magia, info)) ds_consola_a_memoria();
    for (int i = 0; i < 80 * 25; i++) VGA[i] = 0x0720;
    ds_iniciar_interrupciones();
    ds_principal();
}
