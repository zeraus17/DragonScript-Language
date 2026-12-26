#pragma once
#include <stdint.h>
#include <stddef.h>

void ds_principal(void);
_Noreturn void ds_panico(const char *mensaje);
void ds_poseer(int *candado);
void ds_soltar(int *candado);
void *ds_reservar(size_t bytes);
void ds_scouter_texto(const char *t);
void ds_scouter_entero(int32_t n);
void ds_scouter_natural(uint32_t n);
static inline void ds_scouter_logico(int v) { ds_scouter_texto(v ? "CANON" : "RELLENO"); }

static inline int64_t ds_indice_(int64_t i, int64_t n) {
    if (i < 0 || i >= n) ds_panico("indice fuera de la lista");
    return i;
}
#define ds_indice(i, n) ds_indice_((i), (n))
#define ds_divisor(d) ({ __typeof__(d) v_ = (d); if (!v_) ds_panico("Ni Vegeta divide entre cero"); v_; })

void ds_ESCRIBIR(const char *t);
void ds_ESCRIBIR_NUMERO(int32_t n);
void ds_ESCRIBIR_LETRA(uint8_t c);
void ds_BORRAR_LETRA(void);
void ds_LIMPIAR_PANTALLA(void);
static inline int32_t ds_LARGO(const char *t) {
    int32_t n = 0;
    while (t[n]) n++;
    return n;
}
static inline uint8_t ds_LETRA(const char *t, int32_t i) {
    return (uint8_t)t[ds_indice(i, ds_LARGO(t))];
}

static inline uint32_t ds_Y_BITS(uint32_t a, uint32_t b) { return a & b; }
static inline uint32_t ds_O_BITS(uint32_t a, uint32_t b) { return a | b; }
static inline uint32_t ds_XOR_BITS(uint32_t a, uint32_t b) { return a ^ b; }
static inline uint32_t ds_CORRER_IZQ(uint32_t a, uint32_t b) { return b < 32 ? a << b : 0; }
static inline uint32_t ds_CORRER_DER(uint32_t a, uint32_t b) { return b < 32 ? a >> b : 0; }

#ifdef __i386__
void ds_iniciar_interrupciones(void);
int ds_leer_pantalla_de_grub(uint32_t magia, const uint8_t *info);
int ds_hay_reloj(void);
void ds_PROGRAMA_PONER(int32_t i, uint8_t c);
void ds_INTERPRETAR(int32_t n);
void ds_byte_mouse(uint8_t b);
void ds_consola_a_memoria(void);
void ds_panico_grafico(const char *m);
int ds_MODO_GRAFICO(void);
void ds_RECTANGULO(int32_t x, int32_t y, int32_t ancho, int32_t alto, uint32_t color);
void ds_LETRA_EN(int32_t x, int32_t y, uint8_t letra, uint32_t color);
void ds_TEXTO_EN(int32_t x, int32_t y, const char *t, uint32_t color);
void ds_NUMERO_EN(int32_t x, int32_t y, int32_t n, uint32_t color);
void ds_MOSTRAR(void);
int ds_MOUSE_MOVIDO(void);
int ds_HUBO_CLIC(void);
int32_t ds_MOUSE_X(void);
int32_t ds_MOUSE_Y(void);
int ds_BOTON_MOUSE(void);
int32_t ds_CLIC_X(void);
int32_t ds_CLIC_Y(void);
int ds_HAY_CAMBIOS(void);
uint8_t ds_CELDA(int32_t i);
int32_t ds_POSICION_CURSOR(void);
int ds_DISCO_LEER(void);
int ds_DISCO_GUARDAR(void);
uint8_t ds_DISCO_BYTE(int32_t i);
void ds_DISCO_PONER(int32_t i, uint8_t v);
void ds_clonar(void (*tecnica)(void));
int32_t ds_TECLA(void);
int32_t ds_TICKS(void);
void ds_ESPERAR(void);
static inline uint8_t ds_LEER_BYTE(uint32_t d) { return *(volatile uint8_t *)d; }
static inline void ds_ESCRIBIR_BYTE(uint32_t d, uint8_t v) { *(volatile uint8_t *)d = v; }
static inline uint16_t ds_LEER_CORTO(uint32_t d) { return *(volatile uint16_t *)d; }
static inline void ds_ESCRIBIR_CORTO(uint32_t d, uint16_t v) { *(volatile uint16_t *)d = v; }
static inline uint8_t ds_LEER_PUERTO(uint16_t p) {
    uint8_t v; __asm__ volatile("inb %1, %0" : "=a"(v) : "Nd"(p)); return v;
}
static inline void ds_ESCRIBIR_PUERTO(uint16_t p, uint8_t v) {
    __asm__ volatile("outb %0, %1" : : "a"(v), "Nd"(p));
}
static inline void ds_DETENER_CPU(void) { for (;;) __asm__ volatile("cli; hlt"); }
#endif
