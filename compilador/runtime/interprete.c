/* Interprete chico de DragonScript (misma sintaxis) que corre dentro del kernel.
   Lee y ejecuta directamente el texto; para repetir, vuelve a una posicion anterior. */
#include "runtime.h"

int32_t ds_TECLA(void);

#define MAX 1024
enum { NUM, LOGICO, TEXTO };
typedef struct { int tipo; int32_t n; char s[64]; } Valor;
typedef struct { char nombre[16]; Valor v; } Variable;

static char fuente[MAX];
static int pos, largo, hondo, volver, pasos, fallo;
static Variable vars[48];
static int nvars, base, llamadas, globales;
static Valor devuelto;

static void expresion(Valor *v, int vivo);
static void sentencia(int vivo);

static void error(const char *m) {
    if (fallo) return;
    fallo = 1;
    int linea = 1;
    for (int i = 0; i < pos && i < largo; i++) linea += fuente[i] == '\n';
    ds_ESCRIBIR("El Scouter exploto! linea ");
    ds_ESCRIBIR_NUMERO(linea);
    ds_ESCRIBIR(": ");
    ds_scouter_texto(m);
    pos = largo;
}

static int letra(char c) { return (c | 32) >= 'a' && (c | 32) <= 'z' ? 1 : c == '_'; }
static int digito(char c) { return c >= '0' && c <= '9'; }

static void espacios(void) {
    for (;;) {
        while (pos < largo && (fuente[pos] == ' ' || fuente[pos] == '\t' || fuente[pos] == '\r')) pos++;
        if (pos < largo && fuente[pos] == '#') { while (pos < largo && fuente[pos] != '\n') pos++; continue; }
        return;
    }
}
static void lineas(void) {
    for (espacios(); pos < largo && fuente[pos] == '\n'; espacios()) pos++;
}
static int simbolo(const char *s) {
    espacios();
    int i = 0;
    while (s[i] && pos + i < largo && fuente[pos + i] == s[i]) i++;
    if (s[i]) return 0;
    pos += i;
    return 1;
}
static int palabra(const char *s) {
    espacios();
    int i = 0;
    while (s[i] && fuente[pos + i] == s[i]) i++;
    if (s[i] || letra(fuente[pos + i]) || digito(fuente[pos + i])) return 0;
    pos += i;
    return 1;
}
static void exigir(const char *s) { if (!simbolo(s)) error("falta un simbolo ( ) { } [ ] o .."); }
static int nombre(char *n) {
    espacios();
    if (!letra(fuente[pos])) return 0;
    int i = 0;
    while (letra(fuente[pos]) || digito(fuente[pos])) {
        if (i < 15) n[i++] = fuente[pos];
        pos++;
    }
    n[i] = 0;
    return 1;
}
static int igual(const char *a, const char *b) {
    while (*a && *a == *b) a++, b++;
    return *a == *b;
}
static void copiar(char *d, const char *s) { while ((*d++ = *s++)) {} }

static Variable *buscar(const char *n) {
    for (int i = nvars - 1; i >= base; i--) if (igual(vars[i].nombre, n)) return &vars[i];
    for (int i = 0; i < globales; i++) if (igual(vars[i].nombre, n)) return &vars[i];
    return 0;
}
static void declarar(const char *n, const Valor *v) {
    if (nvars == 48) { error("demasiadas variables"); return; }
    copiar(vars[nvars].nombre, n);
    vars[nvars++].v = *v;
}

/* Esc corta un programa que no termina. */
static void vigilar(void) {
    if (++pasos % 256) return;
    for (int c; (c = ds_TECLA());)
        if (c == 1) error("interrumpido con Esc");
}

static void bloque(int vivo) {
    lineas();
    exigir("{");
    lineas();
    while (!fallo && pos < largo && fuente[pos] != '}') {
        sentencia(vivo && !volver);
        lineas();
    }
    exigir("}");
}

/* ROSHI o TECNICA: busca la definicion, carga los parametros y ejecuta. */
static void llamar(const char *n, Valor *args, int cantidad, Valor *r) {
    int vuelta = pos;
    for (pos = 0; pos < largo; pos++) {
        if (pos && (letra(fuente[pos - 1]) || digito(fuente[pos - 1]))) continue;
        int inicio = pos;
        char otro[16], param[16];
        if ((palabra("ROSHI") || palabra("TECNICA")) && nombre(otro) && igual(otro, n)) {
            if (hondo >= 24) { error("demasiadas llamadas"); return; }
            int base_antes = base, vars_antes = nvars, i = 0;
            exigir("(");
            while (!fallo && nombre(param)) {
                if (i >= cantidad) break;
                declarar(param, &args[i++]);
                if (!simbolo(",")) break;
            }
            if (i != cantidad) error("cantidad de argumentos incorrecta");
            exigir(")");
            /* Desde adentro solo se ven sus variables y las globales. */
            if (!llamadas) globales = vars_antes;
            base = vars_antes;
            llamadas++;
            hondo++;
            devuelto.tipo = NUM;
            devuelto.n = 0;
            bloque(1);
            hondo--;
            if (!--llamadas) globales = 0;
            volver = 0;
            *r = devuelto;
            base = base_antes;
            nvars = vars_antes;
            if (!fallo) pos = vuelta;
            return;
        }
        pos = inicio;
    }
    error("no existe esa tecnica");
}

static void primario(Valor *v, int vivo) {
    v->tipo = NUM;
    v->n = 0;
    v->s[0] = 0;
    espacios();
    if (digito(fuente[pos])) {
        while (digito(fuente[pos])) v->n = v->n * 10 + (fuente[pos++] - '0');
    } else if (simbolo("\"")) {
        int i = 0;
        while (pos < largo && fuente[pos] != '"' && fuente[pos] != '\n') {
            if (i < 63) v->s[i++] = fuente[pos];
            pos++;
        }
        v->s[i] = 0;
        v->tipo = TEXTO;
        exigir("\"");
    } else if (simbolo("(")) {
        if (++hondo > 24) error("expresion demasiado larga");
        else expresion(v, vivo);
        hondo--;
        exigir(")");
    } else if (palabra("CANON")) {
        v->tipo = LOGICO;
        v->n = 1;
    } else if (palabra("RELLENO")) {
        v->tipo = LOGICO;
    } else {
        char n[16];
        if (!nombre(n)) { error("expresion inesperada"); return; }
        if (simbolo("(")) {
            Valor args[4];
            int c = 0;
            if (!simbolo(")")) {
                do {
                    if (c == 4) { error("maximo 4 argumentos"); return; }
                    expresion(&args[c++], vivo);
                } while (!fallo && simbolo(","));
                exigir(")");
            }
            if (vivo && !fallo) llamar(n, args, c, v);
        } else if (vivo) {
            Variable *x = buscar(n);
            if (x) *v = x->v;
            else error("variable no definida");
        }
    }
}

static void numero_a_texto(Valor *v) {
    if (v->tipo == TEXTO) return;
    if (v->tipo == LOGICO) { copiar(v->s, v->n ? "CANON" : "RELLENO"); v->tipo = TEXTO; return; }
    char b[12];
    uint32_t u = v->n < 0 ? 0u - (uint32_t)v->n : (uint32_t)v->n;
    int i = 11;
    b[i] = 0;
    do { b[--i] = '0' + u % 10; u /= 10; } while (u);
    if (v->n < 0) b[--i] = '-';
    copiar(v->s, b + i);
    v->tipo = TEXTO;
}

static void operar(Valor *a, int op, Valor *b, int vivo) {
    if (!vivo || fallo) return;
    if (op == '+' && (a->tipo == TEXTO || b->tipo == TEXTO)) {
        numero_a_texto(a);
        numero_a_texto(b);
        int i = 0;
        while (a->s[i]) i++;
        for (int j = 0; b->s[j] && i < 63; j++) a->s[i++] = b->s[j];
        a->s[i] = 0;
        return;
    }
    if (op == 'i' || op == 'd') {
        int iguales = a->tipo == b->tipo && (a->tipo == TEXTO ? igual(a->s, b->s) : a->n == b->n);
        a->tipo = LOGICO;
        a->n = op == 'i' ? iguales : !iguales;
        return;
    }
    if (a->tipo != NUM || b->tipo != NUM) { error("se esperaban numeros"); return; }
    uint32_t x = (uint32_t)a->n, y = (uint32_t)b->n;
    switch (op) {
    case '+': a->n = (int32_t)(x + y); break;
    case '-': a->n = (int32_t)(x - y); break;
    case '*': a->n = (int32_t)(x * y); break;
    case '/': case '%':
        if (!b->n) error("Ni Vegeta divide entre cero");
        else if (b->n == -1) a->n = op == '/' ? (int32_t)(0u - x) : 0;
        else a->n = op == '/' ? a->n / b->n : a->n % b->n;
        break;
    default:
        a->tipo = LOGICO;
        a->n = op == '<' ? a->n < b->n : op == '>' ? a->n > b->n : op == 'm' ? a->n <= b->n : a->n >= b->n;
    }
}

/* Niveles de menor a mayor precedencia. */
static int operador(int nivel) {
    switch (nivel) {
    case 0: return palabra("DESEO") ? 'o' : 0;
    case 1: return palabra("FUSION") ? 'y' : 0;
    case 2: return simbolo("==") ? 'i' : simbolo("!=") ? 'd' : 0;
    case 3: return simbolo("<=") ? 'm' : simbolo(">=") ? 'M' : simbolo("<") ? '<' : simbolo(">") ? '>' : 0;
    case 4: espacios(); if (fuente[pos + 1] == '=') return 0; return simbolo("+") ? '+' : simbolo("-") ? '-' : 0;
    default: espacios(); if (fuente[pos + 1] == '=') return 0;
        return simbolo("*") ? '*' : simbolo("/") ? '/' : simbolo("%") ? '%' : 0;
    }
}

static void unario(Valor *v, int vivo) {
    int menos = 0, no = 0;
    for (;;) {
        if (simbolo("-")) menos ^= 1;
        else if (palabra("INVERTIR")) no ^= 1;
        else break;
    }
    primario(v, vivo);
    if (vivo && menos) v->n = (int32_t)(0u - (uint32_t)v->n);
    if (vivo && no) { v->n = !v->n; v->tipo = LOGICO; }
}

static void nivel(int n, Valor *a, int vivo) {
    if (n == 6) { unario(a, vivo); return; }
    nivel(n + 1, a, vivo);
    for (int op; !fallo && (op = operador(n));) {
        Valor b;
        /* FUSION y DESEO no evaluan de mas. */
        int sigue = vivo && !(op == 'o' && a->n) && !(op == 'y' && !a->n);
        nivel(n + 1, &b, sigue);
        if (op == 'o' || op == 'y') {
            if (sigue) a->n = b.n != 0;
            a->tipo = LOGICO;
        } else operar(a, op, &b, vivo);
    }
}
static void expresion(Valor *v, int vivo) { nivel(0, v, vivo); }

static void condicional(int vivo) {
    int hecho = 0;
    for (;;) {
        Valor c;
        expresion(&c, vivo && !hecho);
        int si = vivo && !hecho && c.n;
        bloque(si);
        hecho |= si;
        lineas();
        if (!palabra("ESQUIVAR")) return;
        if (!palabra("SENSAR")) { bloque(vivo && !hecho); return; }
    }
}

static void sentencia(int vivo) {
    vigilar();
    if (fallo) return;
    Valor v;
    char n[16];
    if (palabra("KI")) {
        v.tipo = NUM; v.n = 0;
        if (!nombre(n)) { error("falta el nombre de la variable"); return; }
        if (simbolo("=")) expresion(&v, vivo);
        if (vivo) {
            Variable *x = 0;
            for (int i = base; i < nvars; i++) if (igual(vars[i].nombre, n)) x = &vars[i];
            if (x) x->v = v;
            else declarar(n, &v);
        }
    } else if (palabra("SCOUTER")) {
        expresion(&v, vivo);
        if (vivo && !fallo) { numero_a_texto(&v); ds_scouter_texto(v.s); }
    } else if (palabra("SENSAR")) {
        condicional(vivo);
    } else if (palabra("ENTRENAR")) {
        int inicio = pos;
        for (;;) {
            pos = inicio;
            expresion(&v, vivo);
            int sigue = vivo && !volver && !fallo && v.n;
            bloque(sigue);
            if (!sigue || fallo) break;
            vigilar();
        }
    } else if (palabra("GRAVEDAD")) {
        expresion(&v, vivo);
        int inicio = pos, veces = vivo ? v.n : 0;
        if (veces <= 0) bloque(0);
        for (int i = 0; i < veces && !fallo; i++) {
            pos = inicio;
            bloque(!volver);
            vigilar();
        }
    } else if (palabra("RASTREAR")) {
        Valor a, b;
        if (!nombre(n) || !palabra("EN")) { error("se esperaba RASTREAR x EN [a..b]"); return; }
        exigir("[");
        expresion(&a, vivo);
        exigir("..");
        expresion(&b, vivo);
        exigir("]");
        int inicio = pos;
        if (!vivo || a.n > b.n) { bloque(0); return; }
        for (int i = a.n; i <= b.n && !fallo; i++) {
            Variable *x = buscar(n);
            Valor actual = { NUM, i, "" };
            if (x) x->v = actual;
            else declarar(n, &actual);
            pos = inicio;
            bloque(!volver);
            vigilar();
        }
    } else if (palabra("ROSHI") || palabra("TECNICA")) {
        while (pos < largo && fuente[pos] != ')') pos++;    /* solo se ejecuta al llamarla */
        exigir(")");
        bloque(0);
    } else if (palabra("TRANSMITIR")) {
        espacios();
        v.tipo = NUM; v.n = 0;
        if (pos < largo && fuente[pos] != '\n' && fuente[pos] != '}') expresion(&v, vivo);
        if (vivo) { devuelto = v; volver = 1; }
    } else if (palabra("CAPSULA") || palabra("IMPORTAR")) {
        error("eso todavia no corre dentro del sistema");
    } else {
        espacios();
        int inicio = pos;
        if (!nombre(n)) { error("instruccion desconocida"); return; }
        int op = simbolo("+=") ? '+' : simbolo("-=") ? '-' : simbolo("*=") ? '*' : simbolo("/=") ? '/' : 0;
        espacios();
        if (op || (fuente[pos] == '=' && fuente[pos + 1] != '=' && simbolo("="))) {
            expresion(&v, vivo);
            if (!vivo || fallo) return;
            Variable *x = buscar(n);
            if (!x) { error("variable no definida"); return; }
            if (op) operar(&x->v, op, &v, 1);
            else x->v = v;
        } else {
            pos = inicio;
            expresion(&v, vivo);
        }
    }
}

void ds_PROGRAMA_PONER(int32_t i, uint8_t c) { fuente[ds_indice(i, MAX - 1)] = c; }

void ds_INTERPRETAR(int32_t n) {
    largo = n < 0 ? 0 : n >= MAX ? MAX - 1 : n;
    fuente[largo] = 0;
    fuente[largo + 1 < MAX ? largo + 1 : largo] = 0;
    pos = hondo = volver = pasos = fallo = nvars = base = llamadas = globales = 0;
    for (lineas(); !fallo && pos < largo; lineas()) sentencia(!volver);
}
