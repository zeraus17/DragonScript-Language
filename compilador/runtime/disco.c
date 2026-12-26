/* Disco ATA (PIO). Solo escribe en un disco que tenga la firma DRAGONDISCO
   en su primer sector, para no tocar nunca un disco ajeno. */
#include "runtime.h"

static uint8_t datos[8192];    /* sectores 1 a 16 */

static uint16_t leer16(void) {
    uint16_t v;
    __asm__ volatile("inw %1, %0" : "=a"(v) : "Nd"((uint16_t)0x1F0));
    return v;
}
static void escribir16(uint16_t v) {
    __asm__ volatile("outw %0, %1" : : "a"(v), "Nd"((uint16_t)0x1F0));
}

/* Espera a que el disco se libere (y, si se pide, a que tenga datos). */
static int esperar_disco(int con_datos) {
    for (int i = 0; i < 10000000; i++) {
        uint8_t e = ds_LEER_PUERTO(0x1F7);
        if (e == 0 || e == 0xFF) return 0;          /* no hay disco */
        if (e & 0x80) continue;                     /* ocupado */
        if (e & 0x21) return 0;                     /* error */
        if (!con_datos || (e & 0x08)) return 1;
    }
    return 0;
}

static int orden(uint32_t sector, uint8_t comando) {
    ds_ESCRIBIR_PUERTO(0x3F6, 0x02);                /* sin interrupciones del disco */
    ds_ESCRIBIR_PUERTO(0x1F6, 0xE0);                /* disco principal */
    if (!esperar_disco(0)) return 0;
    ds_ESCRIBIR_PUERTO(0x1F2, 1);
    ds_ESCRIBIR_PUERTO(0x1F3, sector & 0xFF);
    ds_ESCRIBIR_PUERTO(0x1F4, (sector >> 8) & 0xFF);
    ds_ESCRIBIR_PUERTO(0x1F5, (sector >> 16) & 0xFF);
    ds_ESCRIBIR_PUERTO(0x1F7, comando);
    return esperar_disco(1);
}

static int leer_sector(uint32_t sector, uint8_t *b) {
    if (!orden(sector, 0x20)) return 0;
    for (int i = 0; i < 512; i += 2) {
        uint16_t v = leer16();
        b[i] = v & 0xFF;
        b[i + 1] = v >> 8;
    }
    return 1;
}

static int es_dragon(void) {
    static uint8_t cabecera[512];
    if (!leer_sector(0, cabecera)) return 0;
    for (int i = 0; i < 11; i++)
        if (cabecera[i] != (uint8_t)"DRAGONDISCO"[i]) return 0;
    return 1;
}

int ds_DISCO_LEER(void) {
    if (!es_dragon()) return 0;
    for (int s = 0; s < 16; s++)
        if (!leer_sector(1 + s, datos + s * 512)) return 0;
    return 1;
}

static int escribir_sector(uint32_t sector, const uint8_t *b) {
    if (!orden(sector, 0x30)) return 0;
    for (int i = 0; i < 512; i += 2) escribir16(b[i] | (b[i + 1] << 8));
    if (!esperar_disco(0)) return 0;
    ds_ESCRIBIR_PUERTO(0x1F7, 0xE7);                /* volcar la cache */
    return esperar_disco(0);
}

int ds_DISCO_GUARDAR(void) {
    if (!es_dragon()) return 0;
    for (int s = 0; s < 16; s++)
        if (!escribir_sector(1 + s, datos + s * 512)) return 0;
    return 1;
}

uint8_t ds_DISCO_BYTE(int32_t i) { return datos[ds_indice(i, 8192)]; }
void ds_DISCO_PONER(int32_t i, uint8_t v) { datos[ds_indice(i, 8192)] = v; }
