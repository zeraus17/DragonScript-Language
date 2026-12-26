"""Revisa tipos y genera C a partir del AST."""
from dragonscript import ast_nodes as ast

from .frontend import Clon, Poseer, Prohibido, analizar


class ErrorCompilacion(Exception):
    def __init__(self, message, line=0):
        super().__init__(f"línea {line}: {message}" if line else message)


INTS = {"entero": (-2**31, 2**31 - 1, "int32_t"), "natural": (0, 2**32 - 1, "uint32_t"),
        "corto": (0, 65535, "uint16_t"), "byte": (0, 255, "uint8_t")}
OTHERS = {"logico": "int", "texto": "const char *", "nada": "void"}

# nombre: (tipos de argumentos, retorno, solo dentro de PROHIBIDO, solo kernel)
N = "natural"
BUILTINS = {
    "LEER_BYTE": ([N], "byte", True, True),
    "ESCRIBIR_BYTE": ([N, "byte"], "nada", True, True),
    "LEER_CORTO": ([N], "corto", True, True),
    "ESCRIBIR_CORTO": ([N, "corto"], "nada", True, True),
    "LEER_PUERTO": (["corto"], "byte", True, True),
    "ESCRIBIR_PUERTO": (["corto", "byte"], "nada", True, True),
    "DETENER_CPU": ([], "nada", True, True),
    "ESCRIBIR": (["texto"], "nada", False, False),
    "ESCRIBIR_NUMERO": (["entero"], "nada", False, False),
    "ESCRIBIR_LETRA": (["byte"], "nada", False, False),
    "BORRAR_LETRA": ([], "nada", False, False),
    "LIMPIAR_PANTALLA": ([], "nada", False, False),
    "LARGO": (["texto"], "entero", False, False),
    "LETRA": (["texto", "entero"], "byte", False, False),
    "DISCO_LEER": ([], "logico", False, True),
    "DISCO_GUARDAR": ([], "logico", False, True),
    "DISCO_BYTE": (["entero"], "byte", False, True),
    "DISCO_PONER": (["entero", "byte"], "nada", False, True),
    "MODO_GRAFICO": ([], "logico", False, True),
    "RECTANGULO": (["entero", "entero", "entero", "entero", "natural"], "nada", False, True),
    "LETRA_EN": (["entero", "entero", "byte", "natural"], "nada", False, True),
    "TEXTO_EN": (["entero", "entero", "texto", "natural"], "nada", False, True),
    "NUMERO_EN": (["entero", "entero", "entero", "natural"], "nada", False, True),
    "MOSTRAR": ([], "nada", False, True),
    "MOUSE_MOVIDO": ([], "logico", False, True),
    "HUBO_CLIC": ([], "logico", False, True),
    "CLIC_X": ([], "entero", False, True),
    "CLIC_Y": ([], "entero", False, True),
    "HAY_CAMBIOS": ([], "logico", False, True),
    "CELDA": (["entero"], "byte", False, True),
    "POSICION_CURSOR": ([], "entero", False, True),
    "MOUSE_X": ([], "entero", False, True),
    "MOUSE_Y": ([], "entero", False, True),
    "BOTON_MOUSE": ([], "logico", False, True),
    "PROGRAMA_PONER": (["entero", "byte"], "nada", False, True),
    "INTERPRETAR": (["entero"], "nada", False, True),
    "TECLA": ([], "entero", False, True),
    "TICKS": ([], "entero", False, True),
    "ESPERAR": ([], "nada", False, True),
    "Y_BITS": ([N, N], N, False, False),
    "O_BITS": ([N, N], N, False, False),
    "XOR_BITS": ([N, N], N, False, False),
    "CORRER_IZQ": ([N, N], N, False, False),
    "CORRER_DER": ([N, N], N, False, False),
}


class Generador:
    def __init__(self, target):
        self.target = target
        self.functions, self.classes, self.scopes = {}, {}, [{}]
        self.unsafe = 0
        self.current = None
        self.temp = 0
        self.shared, self.held = set(), None

    def fail(self, message, node=None):
        raise ErrorCompilacion(message, getattr(node, "line", 0))

    def ctype(self, kind, node=None):
        if isinstance(kind, str):
            if kind in INTS:
                return INTS[kind][2]
            if kind in OTHERS:
                return OTHERS[kind]
            if kind in self.classes:
                return f"struct ds_{kind} *"
        self.fail(f"tipo no válido: {kind}", node)

    def check_name(self, name, node):
        reserved = {"principal", "panico", "reservar", "indice", "indice_", "divisor", "clonar", "poseer", "soltar"}
        if name in reserved or name in BUILTINS or name.startswith(("scouter_", "nuevo_", "candado_")):
            self.fail(f"'{name}' es un nombre reservado del compilador", node)

    def declare(self, name, kind, node):
        self.check_name(name, node)
        if name in self.scopes[-1]:
            self.fail(f"'{name}' ya está declarada", node)
        self.scopes[-1][name] = kind
        if isinstance(kind, tuple):
            return f"{self.ctype(kind[0], node)} ds_{name}[{kind[1]}]"
        return f"{self.ctype(kind, node)} ds_{name}"

    def lookup(self, name, node):
        for scope in reversed(self.scopes):
            if name in scope:
                if scope is self.scopes[0] and name in self.shared and self.held != name:
                    self.fail(f"'{name}' es una ESFERA: usala dentro de POSEER {name} {{ }}", node)
                return scope[name]
        self.fail(f"variable no definida: '{name}'", node)

    # ---------------------------------------------------------- expresiones
    def expr(self, n, want=None):
        """Devuelve (código C, tipo). 'want' adapta los números literales."""
        code, kind = self._expr(n, want)
        if want and kind != want:
            widen = {("byte", "corto"), ("byte", "entero"), ("byte", "natural"),
                     ("corto", "entero"), ("corto", "natural")}
            if (kind, want) not in widen:
                self.fail(f"se esperaba {want} y llegó {kind} (podés convertir con {want}(x))", n)
        return code, want or kind

    def _expr(self, n, want):
        if isinstance(n, ast.NumberLiteral):
            if not isinstance(n.value, int):
                self.fail("el compilador todavía no admite decimales", n)
            kind = want if want in INTS else "entero"
            low, high, _ = INTS[kind]
            if not low <= n.value <= high:
                self.fail(f"{n.value} no entra en {kind}", n)
            return (f"{n.value}u" if kind == "natural" else str(n.value)), kind
        if isinstance(n, ast.BooleanLiteral):
            return str(int(n.value)), "logico"
        if isinstance(n, ast.StringLiteral):
            escaped = "".join(f"\\{b:03o}" for b in n.value.encode())
            return f'"{escaped}"', "texto"
        if isinstance(n, ast.Identifier):
            return f"ds_{n.name}", self.lookup(n.name, n)
        if isinstance(n, ast.UnaryOp):
            if n.operator == "NOT":
                return f"(!{self.expr(n.operand, 'logico')[0]})", "logico"
            code, kind = self.expr(n.operand, want if want in INTS else None)
            if kind not in INTS:
                self.fail("'-' necesita un número", n)
            return f"(-{code})", kind
        if isinstance(n, ast.BinaryOp):
            return self.binary(n, want)
        if isinstance(n, ast.IndexAccess):
            base, kind = self.expr(n.obj)
            if not isinstance(kind, tuple):
                self.fail("solo se pueden indexar listas de tamaño fijo", n)
            index, ik = self.expr(n.index)
            if ik not in INTS:
                self.fail("el índice debe ser un número", n)
            return f"{base}[ds_indice({index}, {kind[1]})]", kind[0]
        if isinstance(n, ast.MemberAccess):
            obj, kind = self.expr(n.obj)
            fields = self.classes.get(kind, {}).get("fields", {}) if isinstance(kind, str) else {}
            if n.member not in fields:
                self.fail(f"{kind} no tiene el campo '{n.member}'", n)
            return f"{obj}->ds_{n.member}", fields[n.member]
        if isinstance(n, ast.CreateExpression):
            if self.held:
                self.fail("dentro de POSEER no se puede ACTIVAR", n)
            if n.class_name not in self.classes:
                self.fail(f"no existe la CAPSULA '{n.class_name}'", n)
            args = self.args(n.arguments, self.classes[n.class_name]["init"], n)
            return f"ds_nuevo_{n.class_name}({args})", n.class_name
        if isinstance(n, ast.TechniqueCall):
            return self.call(n)
        self.fail(f"el compilador todavía no admite {type(n).__name__}", n)

    def binary(self, n, want):
        op = n.operator
        if op in ("AND", "OR"):
            a, b = self.expr(n.left, "logico")[0], self.expr(n.right, "logico")[0]
            return f"({a} {'&&' if op == 'AND' else '||'} {b})", "logico"
        hint = want if want in INTS and op in "+-*/%" else None
        if isinstance(n.left, ast.NumberLiteral) and not isinstance(n.right, ast.NumberLiteral):
            b, kind = self.expr(n.right, hint)
            a = self.expr(n.left, kind)[0]
        else:
            a, kind = self.expr(n.left, hint)
            b = self.expr(n.right, kind)[0]
        if op in ("==", "!="):
            if kind == "texto" or isinstance(kind, tuple):
                self.fail(f"no se puede comparar {kind} con {op}", n)
            return f"({a} {op} {b})", "logico"
        if kind not in INTS:
            self.fail(f"'{op}' necesita números, no {kind}", n)
        if op in ("<", ">", "<=", ">="):
            return f"({a} {op} {b})", "logico"
        if op in ("/", "%"):
            b = f"ds_divisor({b})"
        return f"(({INTS[kind][2]})({a} {op} {b}))", kind

    def args(self, nodes, kinds, node):
        if len(nodes) != len(kinds):
            self.fail(f"se esperaban {len(kinds)} argumentos y llegaron {len(nodes)}", node)
        return ", ".join(self.expr(a, k)[0] for a, k in zip(nodes, kinds))

    def call(self, n):
        callee = n.callee
        name_ = getattr(callee, "name", None)
        if self.held and name_ not in BUILTINS and name_ not in INTS:
            self.fail("dentro de POSEER no se puede llamar a otras técnicas", n)
        if isinstance(callee, ast.MemberAccess):
            obj, kind = self.expr(callee.obj)
            method = self.classes.get(kind, {}).get("methods", {}).get(callee.member)
            if not method:
                self.fail(f"{kind} no tiene la técnica '{callee.member}'", n)
            args = self.args(n.arguments, method[0], n)
            return f"ds_{kind}_{callee.member}({', '.join(filter(None, [obj, args]))})", method[1]
        if not isinstance(callee, ast.Identifier):
            self.fail("llamada no válida", n)
        name = callee.name
        if name in INTS:
            if len(n.arguments) != 1:
                self.fail(f"{name}() recibe un número", n)
            code, kind = self.expr(n.arguments[0])
            if kind not in INTS:
                self.fail(f"{name}() recibe un número", n)
            return f"(({INTS[name][2]}){code})", name
        if name in BUILTINS:
            kinds, returns, unsafe, kernel = BUILTINS[name]
            if unsafe and not self.unsafe:
                self.fail(f"{name} solo se puede usar dentro de PROHIBIDO {{ }}", n)
            if kernel and self.target != "kernel":
                self.fail(f"{name} solo existe con --destino kernel", n)
            return f"ds_{name}({self.args(n.arguments, kinds, n)})", returns
        if name in self.functions:
            kinds, returns = self.functions[name]
            return f"ds_{name}({self.args(n.arguments, kinds, n)})", returns
        self.fail(f"técnica no definida: '{name}'", n)

    # ----------------------------------------------------------- sentencias
    def block(self, block):
        self.scopes.append({})
        code = "{\n" + "".join(self.stmt(s) for s in block.statements) + "}\n"
        self.scopes.pop()
        return code

    def loop_body(self, block):
        code = self.block(block)
        if self.target == "kernel":
            # Otra tarea puede cambiar las variables globales: releerlas en cada vuelta.
            code = '{\n__asm__ volatile("" : : : "memory");\n' + code[2:]
        return code

    def stmt(self, s, top=False):
        if isinstance(s, ast.KIDeclaration) and getattr(s, "shared", False):
            if not top or (s.kind not in INTS and s.kind != "logico"):
                self.fail("ESFERA va fuera de los bloques y con tipo numérico o logico", s)
            s.shared = False
            code = self.stmt(s, top=True)
            s.shared = True
            self.shared.add(s.name)
            self.globals.append(f"static int ds_candado_{s.name};\n")
            return code
        if isinstance(s, ast.KIDeclaration):
            value, kind = None, s.kind
            if s.value is not None:
                value, found = self.expr(s.value, kind if isinstance(kind, str) else None)
                if isinstance(kind, tuple) or isinstance(found, tuple):
                    self.fail("las listas se declaran sin valor inicial", s)
                kind = kind or found
            if kind is None:
                self.fail(f"indicá el tipo de '{s.name}'", s)
            decl = self.declare(s.name, kind, s)
            if top:
                self.globals.append(f"static {decl};\n")
                return f"ds_{s.name} = {value};\n" if value else ""
            zero = " = {0}" if isinstance(kind, tuple) else " = 0"
            return f"{decl}{' = ' + value if value else zero};\n"
        if isinstance(s, (ast.Assignment, ast.CompoundAssignment)):
            target, kind = self.expr(s.target)
            if isinstance(kind, tuple):
                self.fail("no se puede reasignar una lista entera", s)
            if isinstance(s, ast.Assignment):
                return f"{target} = {self.expr(s.value, kind)[0]};\n"
            if kind not in INTS:
                self.fail(f"'{s.operator}' necesita números", s)
            value = self.expr(s.value, kind)[0]
            if s.operator == "/=":
                value = f"ds_divisor({value})"
            return f"{target} {s.operator} {value};\n"
        if isinstance(s, ast.Scouter):
            code, kind = self.expr(s.expression)
            if isinstance(kind, str) and (kind in INTS or kind in ("texto", "logico")):
                fn = "natural" if kind == "natural" else "entero" if kind in INTS else kind
                return f"ds_scouter_{fn}({code});\n"
            self.fail(f"SCOUTER no puede mostrar {kind}", s)
        if isinstance(s, ast.IfStatement):
            out = f"if ({self.expr(s.condition, 'logico')[0]}) {self.block(s.then_branch)}"
            for cond, body in s.elif_branches:
                out += f"else if ({self.expr(cond, 'logico')[0]}) {self.block(body)}"
            return out + (f"else {self.block(s.else_branch)}" if s.else_branch else "")
        if isinstance(s, ast.WhileStatement):
            return f"while ({self.expr(s.condition, 'logico')[0]}) {self.loop_body(s.body)}"
        if isinstance(s, ast.GravityStatement):
            count = self.expr(s.count, "entero")[0]
            self.temp += 1
            i, m = f"i{self.temp}", f"m{self.temp}"
            return f"for (int32_t {i} = 0, {m} = {count}; {i} < {m}; {i}++) {self.loop_body(s.body)}"
        if isinstance(s, ast.ForEachStatement):
            if not isinstance(s.iterable, ast.RangeLiteral):
                self.fail("RASTREAR compilado admite solo rangos [a..b]", s)
            a = self.expr(s.iterable.start, "entero")[0]
            b = self.expr(s.iterable.end, "entero")[0]
            self.scopes.append({s.var_name: "entero"})
            body = self.loop_body(s.body)
            self.scopes.pop()
            self.temp += 1
            i, m = f"i{self.temp}", f"m{self.temp}"
            return (f"for (int64_t {i} = {a}, {m} = {b}; {i} <= {m}; {i}++) "
                    f"{{ int32_t ds_{s.var_name} = {i};\n{body}}}\n")
        if isinstance(s, Poseer):
            if s.name not in self.shared:
                self.fail(f"'{s.name}' no es una ESFERA", s)
            if self.held:
                self.fail("no se puede POSEER dos ESFERA a la vez", s)
            self.held = s.name
            body = self.block(s.body)
            self.held = None
            barrier = '__asm__ volatile("" : : : "memory");\n'
            return (f"ds_poseer(&ds_candado_{s.name});\n{barrier}{body}"
                    f"{barrier}ds_soltar(&ds_candado_{s.name});\n")
        if isinstance(s, Clon):
            if self.held:
                self.fail("dentro de POSEER no se puede usar CLON", s)
            call = s.call
            name = (call.callee.name if isinstance(call, ast.TechniqueCall)
                    and isinstance(call.callee, ast.Identifier) else None)
            if self.functions.get(name) != ([], "nada") or call.arguments:
                self.fail("CLON necesita una técnica sin parámetros ni retorno", s)
            if self.target != "kernel":
                self.fail("CLON solo existe con --destino kernel", s)
            return f"ds_clonar(ds_{name});\n"
        if isinstance(s, Prohibido):
            self.unsafe += 1
            code = self.block(s.body)
            self.unsafe -= 1
            return code
        if isinstance(s, ast.ReturnStatement):
            if self.held:
                self.fail("no se puede TRANSMITIR dentro de POSEER", s)
            if self.current is None:
                self.fail("TRANSMITIR solo va dentro de una técnica", s)
            if self.current == "nada":
                if s.value is not None:
                    self.fail("esta técnica no declara tipo de retorno", s)
                return "return;\n"
            if s.value is None:
                self.fail(f"falta devolver un {self.current}", s)
            return f"return {self.expr(s.value, self.current)[0]};\n"
        if isinstance(s, ast.ExpressionStatement):
            return self.expr(s.expression)[0] + ";\n"
        self.fail(f"el compilador todavía no admite {type(s).__name__}", s)

    # -------------------------------------------------------------- programa
    def returns_always(self, block):
        for s in block.statements:
            if isinstance(s, ast.ReturnStatement):
                return True
            if isinstance(s, Prohibido) and self.returns_always(s.body):
                return True
            if isinstance(s, ast.IfStatement) and s.else_branch:
                branches = [s.then_branch, s.else_branch] + [b for _, b in s.elif_branches]
                if all(self.returns_always(b) for b in branches):
                    return True
        return False

    def function(self, node, cname, owner=None):
        returns = node.returns or "nada"
        self.current = returns
        outer, self.scopes = self.scopes, [self.scopes[0], {}]
        params = []
        if owner:
            params.append(self.declare("YO", owner, node))
        params += [self.declare(n, k, node) for n, k in node.params]
        if returns != "nada" and not self.returns_always(node.body):
            self.fail(f"'{node.name}' no transmite un valor en todos los caminos", node)
        head = f"static {self.ctype(returns, node)} {cname}({', '.join(params) or 'void'})"
        body = self.block(node.body)
        self.scopes, self.current = outer, None
        return head, body

    def generate(self, program):
        nodes = program.statements
        classes = [s for s in nodes if isinstance(s, ast.WarriorDeclaration)]
        funcs = [s for s in nodes if isinstance(s, ast.TechniqueDeclaration)]
        for c in classes:
            self.classes[c.name] = {"fields": dict(c.class_attributes), "methods": {}, "init": []}
        for c in classes:
            info = self.classes[c.name]
            for m in c.methods:
                info["methods"][m.name] = ([k for _, k in m.params], m.returns or "nada")
                if m.name == "__init__":
                    info["init"] = [k for _, k in m.params]
        for f in funcs:
            self.check_name(f.name, f)
            if f.name in self.functions or f.name in BUILTINS or f.name in INTS:
                self.fail(f"nombre repetido o reservado: '{f.name}'", f)
            self.functions[f.name] = ([k for _, k in f.params], f.returns or "nada")

        self.globals, main, protos, bodies, types = [], [], [], [], []
        # El código principal se revisa primero para conocer las variables globales.
        for s in nodes:
            if not isinstance(s, (ast.WarriorDeclaration, ast.TechniqueDeclaration)):
                main.append(self.stmt(s, top=True))
        for c in classes:
            fields = "".join(f"{self.ctype(k, c)} ds_{n};\n" for n, k in c.class_attributes)
            types.append(f"struct ds_{c.name} {{\n{fields or 'char vacio;'}}};\n")
            for m in c.methods:
                head, body = self.function(m, f"ds_{c.name}_{m.name}", c.name)
                protos.append(head + ";\n")
                bodies.append(f"{head} {body}")
            init = next((m for m in c.methods if m.name == "__init__"), None)
            params = init.params if init else []
            sig = ", ".join(f"{self.ctype(k)} a_{n}" for n, k in params) or "void"
            call = (f"ds_{c.name}___init__(o{''.join(', a_' + n for n, _ in params)});\n"
                    if init else "")
            head = f"static struct ds_{c.name} *ds_nuevo_{c.name}({sig})"
            protos.append(head + ";\n")
            bodies.append(f"{head} {{\nstruct ds_{c.name} *o = ds_reservar(sizeof *o);\n"
                          f"{call}return o;\n}}\n")
        for f in funcs:
            head, body = self.function(f, f"ds_{f.name}")
            protos.append(head + ";\n")
            bodies.append(f"{head} {body}")
        forward = "".join(f"struct ds_{c.name};\n" for c in classes)
        return ('#include "runtime.h"\n' + forward + "".join(types) + "".join(self.globals)
                + "".join(protos) + "".join(bodies)
                + "void ds_principal(void) {\n" + "".join(main) + "}\n")


def generar_c(source, target="linux"):
    return Generador(target).generate(analizar(source))
