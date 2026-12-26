/* Interrupciones: el hardware avisa al kernel en vez de que el kernel pregunte. */
#include "runtime.h"

struct puerta { uint16_t bajo, selector; uint8_t cero, tipo; uint16_t alto; } __attribute__((packed));
struct puntero { uint16_t limite; uint32_t base; } __attribute__((packed));
struct marco;

/* Nulo, codigo y datos: toda la memoria, anillo 0. */
static uint64_t gdt[] = { 0, 0x00CF9A000000FFFFULL, 0x00CF92000000FFFFULL };
static struct puerta idt[256];

static volatile uint32_t ticks;
static volatile uint8_t cola[64];
static volatile uint32_t entra, sale;

__attribute__((interrupt)) static void reloj(struct marco *m) {
    (void)m;
    ticks++;
    ds_ESCRIBIR_PUERTO(0x20, 0x20);
}

__attribute__((interrupt)) static void teclado(struct marco *m) {
    (void)m;
    uint8_t codigo = ds_LEER_PUERTO(0x60);
    if (entra - sale < sizeof cola) cola[entra++ % sizeof cola] = codigo;
    ds_ESCRIBIR_PUERTO(0x20, 0x20);
}

__attribute__((interrupt)) static void espuria(struct marco *m) { (void)m; }

/* Nunca vuelve, asi que no importa como quedo la pila. */
static void excepcion(void) { ds_panico("excepcion del procesador"); }

static void poner(int n, uintptr_t f) {
    idt[n] = (struct puerta){ f & 0xFFFF, 0x08, 0, 0x8E, f >> 16 };
}

void ds_iniciar_interrupciones(void) {
    struct puntero g = { sizeof gdt - 1, (uintptr_t)gdt };
    __asm__ volatile(
        "lgdt %0\n"
        "ljmp $0x08, $1f\n"
        "1: mov $0x10, %%ax\n"
        "mov %%ax, %%ds\n mov %%ax, %%es\n mov %%ax, %%fs\n mov %%ax, %%gs\n mov %%ax, %%ss\n"
        : : "m"(g) : "eax", "memory");

    for (int i = 0; i < 32; i++) poner(i, (uintptr_t)excepcion);
    poner(32, (uintptr_t)reloj);
    poner(33, (uintptr_t)teclado);
    poner(39, (uintptr_t)espuria);
    struct puntero p = { sizeof idt - 1, (uintptr_t)idt };
    __asm__ volatile("lidt %0" : : "m"(p));

    /* Controlador de interrupciones: IRQ 0-15 pasan a los vectores 32-47. */
    static const uint8_t pasos[][2] = {
        {0x20, 0x11}, {0xA0, 0x11}, {0x21, 32}, {0xA1, 40}, {0x21, 4}, {0xA1, 2},
        {0x21, 1}, {0xA1, 1}, {0x21, 0xFC}, {0xA1, 0xFF},
    };
    for (unsigned i = 0; i < sizeof pasos / 2; i++) ds_ESCRIBIR_PUERTO(pasos[i][0], pasos[i][1]);

    /* Reloj a 100 interrupciones por segundo. */
    uint16_t divisor = 1193182 / 100;
    ds_ESCRIBIR_PUERTO(0x43, 0x36);
    ds_ESCRIBIR_PUERTO(0x40, divisor & 0xFF);
    ds_ESCRIBIR_PUERTO(0x40, divisor >> 8);

    while (ds_LEER_PUERTO(0x64) & 1) ds_LEER_PUERTO(0x60);
    __asm__ volatile("sti");
}

int32_t ds_TECLA(void) { return sale == entra ? 0 : cola[sale++ % sizeof cola]; }
int32_t ds_TICKS(void) { return (int32_t)ticks; }
void ds_ESPERAR(void) { __asm__ volatile("sti; hlt"); }
