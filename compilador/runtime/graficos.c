/* Modo grafico 800x600 (adaptador Bochs/QEMU) y mouse PS/2. */
#include "runtime.h"

#define ANCHO 800
#define ALTO 600

static uint32_t lienzo[ANCHO * ALTO];
static volatile uint32_t *pantalla;
static uint8_t fuente[256][16];
static volatile int mx = ANCHO / 2, my = ALTO / 2, movido, clic;
static int clic_x, clic_y, boton_antes;

static void fuera16(uint16_t p, uint16_t v) {
    __asm__ volatile("outw %0, %1" : : "a"(v), "Nd"(p));
}
static uint16_t dentro16(uint16_t p) {
    uint16_t v; __asm__ volatile("inw %1, %0" : "=a"(v) : "Nd"(p)); return v;
}
static uint32_t pci(int disp, int reg) {
    uint32_t v, dir = 0x80000000u | ((uint32_t)disp << 11) | reg;
    __asm__ volatile("outl %0, %1" : : "a"(dir), "Nd"((uint16_t)0xCF8));
    __asm__ volatile("inl %1, %0" : "=a"(v) : "Nd"((uint16_t)0xCFC));
    return v;
}
static void bga(uint16_t indice, uint16_t v) { fuera16(0x1CE, indice); fuera16(0x1CF, v); }

/* Copia la letra de la placa de video mientras sigue en modo texto. */
static void copiar_fuente(void) {
    static const uint16_t abrir[] = { 0x0402, 0x0704 }, leer[] = { 0x0204, 0x0005, 0x0006 };
    for (int i = 0; i < 2; i++) fuera16(0x3C4, abrir[i]);
    for (int i = 0; i < 3; i++) fuera16(0x3CE, leer[i]);
    const volatile uint8_t *v = (volatile uint8_t *)0xA0000;
    for (int c = 0; c < 256; c++)
        for (int f = 0; f < 16; f++) fuente[c][f] = v[c * 32 + f];
    fuera16(0x3C4, 0x0302); fuera16(0x3C4, 0x0304);
    fuera16(0x3CE, 0x0004); fuera16(0x3CE, 0x1005); fuera16(0x3CE, 0x0E06);
}

static void esperar_envio(void) { for (int i = 0; i < 100000 && (ds_LEER_PUERTO(0x64) & 2); i++) {} }
static void esperar_dato(void) { for (int i = 0; i < 100000 && !(ds_LEER_PUERTO(0x64) & 1); i++) {} }
static void orden(uint16_t puerto, uint8_t v) { esperar_envio(); ds_ESCRIBIR_PUERTO(puerto, v); }

/* Mouse absoluto (protocolo VMware, que QEMU y VirtualBox conocen):
   da la posicion del puntero de tu compu, sin tener que capturarlo. */
struct regs { uint32_t a, b, c, d; };
static int absoluto;

static struct regs vm(uint32_t comando, uint32_t dato) {
    struct regs r;
    __asm__ volatile("inl %%dx, %%eax" : "=a"(r.a), "=b"(r.b), "=c"(r.c), "=d"(r.d)
                     : "a"(0x564D5868u), "b"(dato), "c"(comando), "d"(0x5658u));
    return r;
}

static void iniciar_absoluto(void) {
    struct regs v = vm(10, ~0x564D5868u);
    if (v.b != 0x564D5868u || v.a == 0xFFFFFFFFu) return;
    vm(41, 0x45414552);                          /* activar */
    if (!(vm(40, 0).a & 0xFFFF)) return;
    if (vm(39, 1).a != 0x3442554A) return;
    vm(41, 0x53424152);                          /* pedir posiciones absolutas */
    absoluto = 1;
}

static void mover(int x, int y, int boton) {
    mx = x < 0 ? 0 : x >= ANCHO ? ANCHO - 1 : x;
    my = y < 0 ? 0 : y >= ALTO ? ALTO - 1 : y;
    if (boton && !boton_antes) { clic = 1; clic_x = mx; clic_y = my; }
    boton_antes = boton;
    movido = 1;
}

static void iniciar_mouse(void) {
    orden(0x64, 0xA8);
    orden(0x64, 0x20);
    esperar_dato();
    uint8_t config = (ds_LEER_PUERTO(0x60) | 2) & ~0x20;
    orden(0x64, 0x60);
    orden(0x60, config);
    orden(0x64, 0xD4);
    orden(0x60, 0xF4);          /* que empiece a informar */
    esperar_dato();
    ds_LEER_PUERTO(0x60);
}

/* La llama la interrupcion del mouse con cada byte. */
void ds_byte_mouse(uint8_t b) {
    static uint8_t paquete[3];
    static int n;
    if (absoluto) {                              /* el byte solo avisa */
        for (int i = 0; i < 16; i++) {
            uint32_t estado = vm(40, 0).a;
            if ((estado & 0xFFFF0000u) == 0xFFFF0000u || (estado & 0xFFFF) < 4) return;
            struct regs r = vm(39, 4);
            mover((r.b & 0xFFFF) * ANCHO >> 16, (r.c & 0xFFFF) * ALTO >> 16, !!(r.a & 0x20));
        }
        return;
    }
    if (n == 0 && !(b & 0x08)) return;          /* desincronizado */
    paquete[n++] = b;
    if (n < 3) return;
    n = 0;
    mover(mx + paquete[1] - ((paquete[0] & 0x10) ? 256 : 0),
          my - (paquete[2] - ((paquete[0] & 0x20) ? 256 : 0)), paquete[0] & 1);
}

int ds_MODO_GRAFICO(void) {
    fuera16(0x1CE, 0);
    if ((dentro16(0x1CF) & 0xFFF0) != 0xB0C0) return 0;
    uint32_t dir = 0;
    for (int d = 0; d < 32 && !dir; d++)
        if (pci(d, 0) != 0xFFFFFFFFu && (pci(d, 8) >> 24) == 0x03) dir = pci(d, 0x10) & ~0xFu;
    if (!dir) return 0;
    __asm__ volatile("cli");
    copiar_fuente();
    ds_consola_a_memoria();
    bga(4, 0); bga(1, ANCHO); bga(2, ALTO); bga(3, 32); bga(4, 0x41);
    pantalla = (volatile uint32_t *)dir;
    iniciar_mouse();
    iniciar_absoluto();
    __asm__ volatile("sti");
    return 1;
}

void ds_RECTANGULO(int32_t x, int32_t y, int32_t ancho, int32_t alto, uint32_t color) {
    for (int j = y < 0 ? 0 : y; j < y + alto && j < ALTO; j++)
        for (int i = x < 0 ? 0 : x; i < x + ancho && i < ANCHO; i++) lienzo[j * ANCHO + i] = color;
}

void ds_LETRA_EN(int32_t x, int32_t y, uint8_t letra, uint32_t color) {
    if (x < 0 || y < 0 || x > ANCHO - 8 || y > ALTO - 16) return;
    for (int f = 0; f < 16; f++)
        for (int i = 0; i < 8; i++)
            if (fuente[letra][f] & (0x80 >> i)) lienzo[(y + f) * ANCHO + x + i] = color;
}

void ds_TEXTO_EN(int32_t x, int32_t y, const char *t, uint32_t color) {
    for (; *t; t++, x += 8) ds_LETRA_EN(x, y, (uint8_t)*t, color);
}

void ds_NUMERO_EN(int32_t x, int32_t y, int32_t n, uint32_t color) {
    char b[12];
    uint32_t v = n < 0 ? 0u - (uint32_t)n : (uint32_t)n;
    int i = 11;
    b[i] = 0;
    do { b[--i] = '0' + v % 10; v /= 10; } while (v);
    if (n < 0) b[--i] = '-';
    ds_TEXTO_EN(x, y, b + i, color);
}

/* Copia el lienzo a la pantalla y dibuja el puntero encima. */
void ds_MOSTRAR(void) {
    if (!pantalla) return;
    int x = mx, y = my;
    for (int j = 0; j < ALTO; j++)
        for (int i = 0; i < ANCHO; i++) {
            int dx = i - x, dy = j - y;
            uint32_t c = lienzo[j * ANCHO + i];
            if (dy >= 0 && dy < 16 && dx >= 0 && dx <= dy * 3 / 4)
                c = (dx == 0 || dx == dy * 3 / 4 || dy == 15) ? 0x000000 : 0xFFFFFF;
            pantalla[j * ANCHO + i] = c;
        }
}

int ds_MOUSE_MOVIDO(void) { int m = movido; movido = 0; return m; }
int32_t ds_MOUSE_X(void) { return mx; }
int32_t ds_MOUSE_Y(void) { return my; }
int ds_BOTON_MOUSE(void) { return boton_antes; }
int ds_HUBO_CLIC(void) { int c = clic; clic = 0; return c; }
int32_t ds_CLIC_X(void) { return clic_x; }
int32_t ds_CLIC_Y(void) { return clic_y; }

/* En modo grafico el texto de la pantalla comun no se ve. */
void ds_panico_grafico(const char *m) {
    if (!pantalla) return;
    ds_RECTANGULO(0, 0, ANCHO, 48, 0xA00000);
    ds_TEXTO_EN(16, 16, "PANICO:", 0xFFFFFF);
    ds_TEXTO_EN(80, 16, m, 0xFFFFFF);
    ds_MOSTRAR();
}
