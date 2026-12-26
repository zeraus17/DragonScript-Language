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

/* Multitarea: la tarea 0 es la consola; las demas son clones. */
#define TAREAS 8
static struct { uint32_t esp; int viva; void (*tecnica)(void); } tareas[TAREAS] = { { 0, 1, 0 } };
static _Alignas(16) uint8_t pilas[TAREAS][8192];
static int actual;

void irq_reloj(void);

/* La llama irq_reloj: guarda la pila de la tarea actual y devuelve la de la siguiente. */
uint32_t ds_cambiar_tarea(uint32_t esp) {
    ticks++;
    ds_ESCRIBIR_PUERTO(0x20, 0x20);
    tareas[actual].esp = esp;
    do actual = (actual + 1) % TAREAS; while (!tareas[actual].viva);
    return tareas[actual].esp;
}

static void arranque_tarea(void) {
    tareas[actual].tecnica();
    tareas[actual].viva = 0;
    for (;;) __asm__ volatile("sti; hlt");
}

void ds_clonar(void (*tecnica)(void)) {
    __asm__ volatile("cli");
    int i = 1;
    while (i < TAREAS && tareas[i].viva) i++;
    if (i < TAREAS) {
        uint32_t *p = (uint32_t *)(pilas[i] + sizeof pilas[i]);
        *--p = 0x202;                    /* eflags con interrupciones */
        *--p = 0x08;                     /* segmento de codigo */
        *--p = (uint32_t)arranque_tarea; /* donde empieza */
        for (int r = 0; r < 8; r++) *--p = 0; /* registros */
        tareas[i].esp = (uint32_t)p;
        tareas[i].tecnica = tecnica;
        tareas[i].viva = 1;
    }
    __asm__ volatile("sti");
    if (i == TAREAS) ds_scouter_texto("No entran mas clones.");
}

__attribute__((interrupt)) static void teclado(struct marco *m) {
    (void)m;
    uint8_t codigo = ds_LEER_PUERTO(0x60);
    if (entra - sale < sizeof cola) cola[entra++ % sizeof cola] = codigo;
    ds_ESCRIBIR_PUERTO(0x20, 0x20);
}

__attribute__((interrupt)) static void mouse(struct marco *m) {
    (void)m;
    /* Solo si de verdad hay un byte del mouse esperando. */
    if ((ds_LEER_PUERTO(0x64) & 0x21) == 0x21) ds_byte_mouse(ds_LEER_PUERTO(0x60));
    ds_ESCRIBIR_PUERTO(0xA0, 0x20);
    ds_ESCRIBIR_PUERTO(0x20, 0x20);
}

__attribute__((interrupt)) static void espuria(struct marco *m) { (void)m; }

/* Nunca vuelve, asi que no importa como quedo la pila. */
static void excepcion(void) { ds_panico("excepcion del procesador"); }

static void poner(int n, uintptr_t f) {
    idt[n] = (struct puerta){ f & 0xFFFF, 0x08, 0, 0x8E, f >> 16 };
}

/* Las compus modernas traen un controlador mas nuevo (APIC) que puede tapar
   al clasico (PIC), que es el que usamos: se apaga. */
static void apagar_apic(void) {
    uint32_t a = 1, b, c, d;
    __asm__ volatile("cpuid" : "+a"(a), "=b"(b), "=c"(c), "=d"(d));
    if (!(d & (1u << 9))) return;
    __asm__ volatile("rdmsr" : "=a"(a), "=d"(d) : "c"(0x1B));
    __asm__ volatile("wrmsr" : : "c"(0x1B), "a"(a & ~0xC00u), "d"(d));
}

static int reloj_ok;
int ds_hay_reloj(void) { return reloj_ok; }
static uint64_t ciclos(void) {
    uint32_t a, d;
    __asm__ volatile("rdtsc" : "=a"(a), "=d"(d));
    return (uint64_t)d << 32 | a;
}

void ds_iniciar_interrupciones(void) {
    apagar_apic();
    struct puntero g = { sizeof gdt - 1, (uintptr_t)gdt };
    __asm__ volatile(
        "lgdt %0\n"
        "ljmp $0x08, $1f\n"
        "1: mov $0x10, %%ax\n"
        "mov %%ax, %%ds\n mov %%ax, %%es\n mov %%ax, %%fs\n mov %%ax, %%gs\n mov %%ax, %%ss\n"
        : : "m"(g) : "eax", "memory");

    for (int i = 0; i < 32; i++) poner(i, (uintptr_t)excepcion);
    for (int i = 32; i < 256; i++) poner(i, (uintptr_t)espuria);
    poner(32, (uintptr_t)irq_reloj);
    poner(33, (uintptr_t)teclado);
    poner(39, (uintptr_t)espuria);
    poner(44, (uintptr_t)mouse);
    struct puntero p = { sizeof idt - 1, (uintptr_t)idt };
    __asm__ volatile("lidt %0" : : "m"(p));

    /* Controlador de interrupciones: IRQ 0-15 pasan a los vectores 32-47. */
    static const uint8_t pasos[][2] = {
        {0x20, 0x11}, {0xA0, 0x11}, {0x21, 32}, {0xA1, 40}, {0x21, 4}, {0xA1, 2},
        {0x21, 1}, {0xA1, 1}, {0x21, 0xF8}, {0xA1, 0xEF},
    };
    for (unsigned i = 0; i < sizeof pasos / 2; i++) ds_ESCRIBIR_PUERTO(pasos[i][0], pasos[i][1]);

    /* Reloj a 100 interrupciones por segundo. */
    uint16_t divisor = 1193182 / 100;
    ds_ESCRIBIR_PUERTO(0x43, 0x36);
    ds_ESCRIBIR_PUERTO(0x40, divisor & 0xFF);
    ds_ESCRIBIR_PUERTO(0x40, divisor >> 8);

    for (int i = 0; i < 32 && (ds_LEER_PUERTO(0x64) & 1); i++) ds_LEER_PUERTO(0x60);
    __asm__ volatile("sti");
    /* Comprobar que el reloj de verdad interrumpe. */
    for (uint64_t fin = ciclos() + 1000000000ULL; !ticks && ciclos() < fin;) {}
    reloj_ok = ticks != 0;
}

/* Un solo dueño por vez: si esta ocupado, espera su turno. */
void ds_poseer(int *candado) {
    for (;;) {
        __asm__ volatile("cli");
        if (!*candado) break;
        __asm__ volatile("sti; hlt");
    }
    *candado = 1;
    __asm__ volatile("sti");
}
void ds_soltar(int *candado) { *(volatile int *)candado = 0; }

int32_t ds_TECLA(void) { return sale == entra ? 0 : cola[sale++ % sizeof cola]; }
int32_t ds_TICKS(void) { return (int32_t)ticks; }
void ds_ESPERAR(void) {
    if (reloj_ok) __asm__ volatile("sti; hlt");
    else __asm__ volatile("pause");
}
