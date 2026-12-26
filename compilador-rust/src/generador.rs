//! Revisa tipos y genera C. Produce el mismo C que compilador/generador.py.
use std::collections::HashMap;

use crate::ast::{Capsule, Expr, Function, Kind, Stmt, E, S};

type R<T> = Result<T, String>;

const INTS: &[(&str, u64, &str)] = &[
    ("entero", i32::MAX as u64, "int32_t"),
    ("natural", u32::MAX as u64, "uint32_t"),
    ("corto", u16::MAX as u64, "uint16_t"),
    ("byte", u8::MAX as u64, "uint8_t"),
];

/// nombre, argumentos, retorno, es de hardware (PROHIBIDO y solo kernel)
const BUILTINS: &[(&str, &[&str], &str, bool)] = &[
    ("LEER_BYTE", &["natural"], "byte", true),
    ("ESCRIBIR_BYTE", &["natural", "byte"], "nada", true),
    ("LEER_CORTO", &["natural"], "corto", true),
    ("ESCRIBIR_CORTO", &["natural", "corto"], "nada", true),
    ("LEER_PUERTO", &["corto"], "byte", true),
    ("ESCRIBIR_PUERTO", &["corto", "byte"], "nada", true),
    ("DETENER_CPU", &[], "nada", true),
    ("ESCRIBIR", &["texto"], "nada", false),
    ("ESCRIBIR_NUMERO", &["entero"], "nada", false),
    ("ESCRIBIR_LETRA", &["byte"], "nada", false),
    ("BORRAR_LETRA", &[], "nada", false),
    ("LIMPIAR_PANTALLA", &[], "nada", false),
    ("LARGO", &["texto"], "entero", false),
    ("LETRA", &["texto", "entero"], "byte", false),
    ("DISCO_LEER", &[], "logico", false),
    ("DISCO_GUARDAR", &[], "logico", false),
    ("DISCO_BYTE", &["entero"], "byte", false),
    ("DISCO_PONER", &["entero", "byte"], "nada", false),
    ("MODO_GRAFICO", &[], "logico", false),
    ("RECTANGULO", &["entero", "entero", "entero", "entero", "natural"], "nada", false),
    ("LETRA_EN", &["entero", "entero", "byte", "natural"], "nada", false),
    ("TEXTO_EN", &["entero", "entero", "texto", "natural"], "nada", false),
    ("NUMERO_EN", &["entero", "entero", "entero", "natural"], "nada", false),
    ("MOSTRAR", &[], "nada", false),
    ("MOUSE_MOVIDO", &[], "logico", false),
    ("HUBO_CLIC", &[], "logico", false),
    ("CLIC_X", &[], "entero", false),
    ("CLIC_Y", &[], "entero", false),
    ("HAY_CAMBIOS", &[], "logico", false),
    ("CELDA", &["entero"], "byte", false),
    ("POSICION_CURSOR", &[], "entero", false),
    ("MOUSE_X", &[], "entero", false),
    ("MOUSE_Y", &[], "entero", false),
    ("BOTON_MOUSE", &[], "logico", false),
    ("PROGRAMA_PONER", &["entero", "byte"], "nada", false),
    ("INTERPRETAR", &["entero"], "nada", false),
    ("TECLA", &[], "entero", false),
    ("TICKS", &[], "entero", false),
    ("ESPERAR", &[], "nada", false),
    ("Y_BITS", &["natural", "natural"], "natural", false),
    ("O_BITS", &["natural", "natural"], "natural", false),
    ("XOR_BITS", &["natural", "natural"], "natural", false),
    ("CORRER_IZQ", &["natural", "natural"], "natural", false),
    ("CORRER_DER", &["natural", "natural"], "natural", false),
];

const SOLO_KERNEL: &[&str] = &[
    "TECLA", "TICKS", "ESPERAR", "DISCO_LEER", "DISCO_GUARDAR", "DISCO_BYTE", "DISCO_PONER",
    "MODO_GRAFICO", "RECTANGULO", "LETRA_EN", "TEXTO_EN", "NUMERO_EN", "MOSTRAR", "MOUSE_MOVIDO", "HUBO_CLIC", "CLIC_X", "CLIC_Y", "HAY_CAMBIOS", "CELDA", "POSICION_CURSOR",
    "MOUSE_X", "MOUSE_Y", "BOTON_MOUSE",
    "PROGRAMA_PONER", "INTERPRETAR",
];

fn name(s: &str) -> Kind {
    Kind::Name(s.to_string())
}

fn int(k: &Kind) -> Option<&'static (&'static str, u64, &'static str)> {
    match k {
        Kind::Name(n) => INTS.iter().find(|i| i.0 == n),
        Kind::Array(..) => None,
    }
}

fn show(k: &Kind) -> String {
    match k {
        Kind::Name(n) => n.clone(),
        Kind::Array(n, size) => format!("{n}[{size}]"),
    }
}

fn fail<T>(line: usize, message: impl AsRef<str>) -> R<T> {
    Err(format!("línea {line}: {}", message.as_ref()))
}

type Signature = (Vec<Kind>, Kind);

#[derive(Default)]
struct Class {
    fields: HashMap<String, Kind>,
    methods: HashMap<String, Signature>,
    init: Vec<Kind>,
}

pub struct Generador {
    kernel: bool,
    functions: HashMap<String, Signature>,
    classes: HashMap<String, Class>,
    scopes: Vec<HashMap<String, Kind>>,
    globals: Vec<String>,
    unsafe_depth: usize,
    current: Option<Kind>,
    temp: usize,
    shared: Vec<String>,
    held: Option<String>,
}

impl Generador {
    pub fn new(kernel: bool) -> Self {
        Generador {
            kernel,
            functions: HashMap::new(),
            classes: HashMap::new(),
            scopes: vec![HashMap::new()],
            globals: Vec::new(),
            unsafe_depth: 0,
            current: None,
            temp: 0,
            shared: Vec::new(),
            held: None,
        }
    }

    fn ctype(&self, k: &Kind, line: usize) -> R<String> {
        if let Some(i) = int(k) {
            return Ok(i.2.to_string());
        }
        match k {
            Kind::Name(n) if n == "logico" => Ok("int".into()),
            Kind::Name(n) if n == "texto" => Ok("const char *".into()),
            Kind::Name(n) if n == "nada" => Ok("void".into()),
            Kind::Name(n) if self.classes.contains_key(n) => Ok(format!("struct ds_{n} *")),
            _ => fail(line, format!("tipo no válido: {}", show(k))),
        }
    }

    fn check_name(&self, n: &str, line: usize) -> R<()> {
        let reserved = ["principal", "panico", "reservar", "indice", "indice_", "divisor", "clonar", "poseer", "soltar"];
        if reserved.contains(&n)
            || BUILTINS.iter().any(|b| b.0 == n)
            || n.starts_with("scouter_")
            || n.starts_with("nuevo_")
            || n.starts_with("candado_")
        {
            return fail(line, format!("'{n}' es un nombre reservado del compilador"));
        }
        Ok(())
    }

    fn declare(&mut self, n: &str, k: &Kind, line: usize) -> R<String> {
        self.check_name(n, line)?;
        let scope = self.scopes.last_mut().unwrap();
        if scope.insert(n.to_string(), k.clone()).is_some() {
            return fail(line, format!("'{n}' ya está declarada"));
        }
        Ok(match k {
            Kind::Array(base, size) => format!("{} ds_{n}[{size}]", self.ctype(&name(base), line)?),
            _ => format!("{} ds_{n}", self.ctype(k, line)?),
        })
    }

    // ------------------------------------------------------------ expresiones
    /// Devuelve (código C, tipo). `want` adapta los números literales.
    fn expr(&mut self, e: &Expr, want: Option<&Kind>) -> R<(String, Kind)> {
        let (code, kind) = self.raw(e, want)?;
        if let Some(w) = want {
            if kind != *w {
                let widen = matches!(
                    (show(&kind).as_str(), show(w).as_str()),
                    ("byte", "corto") | ("byte", "entero") | ("byte", "natural")
                        | ("corto", "entero") | ("corto", "natural")
                );
                if !widen {
                    let (a, b) = (show(w), show(&kind));
                    return fail(e.line, format!("se esperaba {a} y llegó {b} (podés convertir con {a}(x))"));
                }
                return Ok((code, w.clone()));
            }
        }
        Ok((code, kind))
    }

    fn code(&mut self, e: &Expr, want: &str) -> R<String> {
        Ok(self.expr(e, Some(&name(want)))?.0)
    }

    fn raw(&mut self, e: &Expr, want: Option<&Kind>) -> R<(String, Kind)> {
        let line = e.line;
        let hint = want.filter(|w| int(w).is_some());
        Ok(match &e.node {
            E::Num(v) => {
                let t = hint.and_then(|w| int(w)).unwrap_or(&INTS[0]);
                if *v > t.1 {
                    return fail(line, format!("{v} no entra en {}", t.0));
                }
                let suffix = if t.0 == "natural" { "u" } else { "" };
                (format!("{v}{suffix}"), name(t.0))
            }
            E::Bool(b) => ((*b as u8).to_string(), name("logico")),
            E::Str(s) => {
                let escaped: String = s.bytes().map(|b| format!("\\{b:03o}")).collect();
                (format!("\"{escaped}\""), name("texto"))
            }
            E::Ident(n) => match self.scopes.iter().enumerate().rev().find_map(|(i, s)| s.get(n).map(|k| (i, k))) {
                Some((i, k)) => {
                    if i == 0 && self.shared.contains(n) && self.held.as_ref() != Some(n) {
                        return fail(line, format!("'{n}' es una ESFERA: usala dentro de POSEER {n} {{ }}"));
                    }
                    (format!("ds_{n}"), k.clone())
                }
                None => return fail(line, format!("variable no definida: '{n}'")),
            },
            E::Not(x) => (format!("(!{})", self.code(x, "logico")?), name("logico")),
            E::Neg(x) => {
                let (c, k) = self.expr(x, hint)?;
                if int(&k).is_none() {
                    return fail(line, "'-' necesita un número");
                }
                (format!("(-{c})"), k)
            }
            E::Binary(a, op, b) => self.binary(a, op, b, want, line)?,
            E::Index(base, index) => {
                let (b, k) = self.expr(base, None)?;
                let Kind::Array(elem, size) = k else {
                    return fail(line, "solo se pueden indexar listas de tamaño fijo");
                };
                let (i, ik) = self.expr(index, None)?;
                if int(&ik).is_none() {
                    return fail(line, "el índice debe ser un número");
                }
                (format!("{b}[ds_indice({i}, {size})]"), name(&elem))
            }
            E::Member(obj, member) => {
                let (o, k) = self.expr(obj, None)?;
                let field = match &k {
                    Kind::Name(n) => self.classes.get(n).and_then(|c| c.fields.get(member)),
                    _ => None,
                };
                match field {
                    Some(f) => (format!("{o}->ds_{member}"), f.clone()),
                    None => return fail(line, format!("{} no tiene el campo '{member}'", show(&k))),
                }
            }
            E::New(class, nodes) => {
                if self.held.is_some() {
                    return fail(line, "dentro de POSEER no se puede ACTIVAR");
                }
                let Some(init) = self.classes.get(class).map(|c| c.init.clone()) else {
                    return fail(line, format!("no existe la CAPSULA '{class}'"));
                };
                let args = self.args(nodes, &init, line)?;
                (format!("ds_nuevo_{class}({args})"), name(class))
            }
            E::Call(callee, nodes) => self.call(callee, nodes, line)?,
            E::Null => return fail(line, "el compilador todavía no admite VACIO"),
            E::Range(..) => return fail(line, "los rangos solo se usan en RASTREAR"),
        })
    }

    fn binary(&mut self, a: &Expr, op: &str, b: &Expr, want: Option<&Kind>, line: usize) -> R<(String, Kind)> {
        if op == "FUSION" || op == "DESEO" {
            let (x, y) = (self.code(a, "logico")?, self.code(b, "logico")?);
            let c = if op == "FUSION" { "&&" } else { "||" };
            return Ok((format!("({x} {c} {y})"), name("logico")));
        }
        let arithmetic = ["+", "-", "*", "/", "%"].contains(&op);
        let hint = want.filter(|w| arithmetic && int(w).is_some());
        let (x, mut y, kind) = if matches!(a.node, E::Num(_)) && !matches!(b.node, E::Num(_)) {
            let (y, k) = self.expr(b, hint)?;
            (self.expr(a, Some(&k))?.0, y, k)
        } else {
            let (x, k) = self.expr(a, hint)?;
            let y = self.expr(b, Some(&k))?.0;
            (x, y, k)
        };
        if op == "==" || op == "!=" {
            if kind == name("texto") || matches!(kind, Kind::Array(..)) {
                return fail(line, format!("no se puede comparar {} con {op}", show(&kind)));
            }
            return Ok((format!("({x} {op} {y})"), name("logico")));
        }
        let Some(t) = int(&kind) else {
            return fail(line, format!("'{op}' necesita números, no {}", show(&kind)));
        };
        if !arithmetic {
            return Ok((format!("({x} {op} {y})"), name("logico")));
        }
        if op == "/" || op == "%" {
            y = format!("ds_divisor({y})");
        }
        Ok((format!("(({})({x} {op} {y}))", t.2), kind))
    }

    fn args(&mut self, nodes: &[Expr], kinds: &[Kind], line: usize) -> R<String> {
        if nodes.len() != kinds.len() {
            return fail(line, format!("se esperaban {} argumentos y llegaron {}", kinds.len(), nodes.len()));
        }
        let mut out = Vec::new();
        for (n, k) in nodes.iter().zip(kinds) {
            out.push(self.expr(n, Some(k))?.0);
        }
        Ok(out.join(", "))
    }

    fn call(&mut self, callee: &Expr, nodes: &[Expr], line: usize) -> R<(String, Kind)> {
        let simple = matches!(&callee.node, E::Ident(f)
            if BUILTINS.iter().any(|b| b.0 == f) || INTS.iter().any(|i| i.0 == f));
        if self.held.is_some() && !simple {
            return fail(line, "dentro de POSEER no se puede llamar a otras técnicas");
        }
        if let E::Member(obj, method) = &callee.node {
            let (o, k) = self.expr(obj, None)?;
            let class = show(&k);
            let Some((params, ret)) = self.classes.get(&class).and_then(|c| c.methods.get(method)).cloned()
            else {
                return fail(line, format!("{class} no tiene la técnica '{method}'"));
            };
            let args = self.args(nodes, &params, line)?;
            let sep = if args.is_empty() { "" } else { ", " };
            return Ok((format!("ds_{class}_{method}({o}{sep}{args})"), ret));
        }
        let E::Ident(f) = &callee.node else {
            return fail(line, "llamada no válida");
        };
        if let Some(t) = INTS.iter().find(|i| i.0 == f) {
            if nodes.len() != 1 {
                return fail(line, format!("{f}() recibe un número"));
            }
            let (c, k) = self.expr(&nodes[0], None)?;
            if int(&k).is_none() {
                return fail(line, format!("{f}() recibe un número"));
            }
            return Ok((format!("(({}){c})", t.2), name(f)));
        }
        if let Some((_, params, ret, hardware)) = BUILTINS.iter().find(|b| b.0 == f) {
            if *hardware && self.unsafe_depth == 0 {
                return fail(line, format!("{f} solo se puede usar dentro de PROHIBIDO {{ }}"));
            }
            if (*hardware || SOLO_KERNEL.contains(&f.as_str())) && !self.kernel {
                return fail(line, format!("{f} solo existe con --destino kernel"));
            }
            let kinds: Vec<Kind> = params.iter().map(|p| name(p)).collect();
            let args = self.args(nodes, &kinds, line)?;
            return Ok((format!("ds_{f}({args})"), name(ret)));
        }
        let Some((params, ret)) = self.functions.get(f).cloned() else {
            return fail(line, format!("técnica no definida: '{f}'"));
        };
        let args = self.args(nodes, &params, line)?;
        Ok((format!("ds_{f}({args})"), ret))
    }

    // ------------------------------------------------------------- sentencias
    fn block(&mut self, body: &[Stmt]) -> R<String> {
        self.scopes.push(HashMap::new());
        let mut out = String::from("{\n");
        for s in body {
            out += &self.stmt(s, false)?;
        }
        self.scopes.pop();
        Ok(out + "}\n")
    }

    fn loop_body(&mut self, body: &[Stmt]) -> R<String> {
        let code = self.block(body)?;
        if !self.kernel {
            return Ok(code);
        }
        // Otra tarea puede cambiar las variables globales: releerlas en cada vuelta.
        Ok(format!("{{\n__asm__ volatile(\"\" : : : \"memory\");\n{}", &code[2..]))
    }

    fn stmt(&mut self, s: &Stmt, top: bool) -> R<String> {
        let line = s.line;
        Ok(match &s.node {
            S::Ki(n, declared, init) => {
                let (mut value, mut kind) = (None, declared.clone());
                if let Some(e) = init {
                    let want = declared.as_ref().filter(|k| matches!(k, Kind::Name(_)));
                    let (c, found) = self.expr(e, want)?;
                    if matches!(declared, Some(Kind::Array(..))) || matches!(found, Kind::Array(..)) {
                        return fail(line, "las listas se declaran sin valor inicial");
                    }
                    value = Some(c);
                    kind = kind.or(Some(found));
                }
                let Some(kind) = kind else {
                    return fail(line, format!("indicá el tipo de '{n}'"));
                };
                let decl = self.declare(n, &kind, line)?;
                if top {
                    self.globals.push(format!("static {decl};\n"));
                    value.map_or(String::new(), |v| format!("ds_{n} = {v};\n"))
                } else {
                    let zero = if matches!(kind, Kind::Array(..)) { "{0}" } else { "0" };
                    format!("{decl} = {};\n", value.as_deref().unwrap_or(zero))
                }
            }
            S::Assign(target, value) => {
                let (t, k) = self.expr(target, None)?;
                if matches!(k, Kind::Array(..)) {
                    return fail(line, "no se puede reasignar una lista entera");
                }
                format!("{t} = {};\n", self.expr(value, Some(&k))?.0)
            }
            S::Compound(target, op, value) => {
                let (t, k) = self.expr(target, None)?;
                if int(&k).is_none() {
                    return fail(line, format!("'{op}' necesita números"));
                }
                let mut v = self.expr(value, Some(&k))?.0;
                if *op == "/=" {
                    v = format!("ds_divisor({v})");
                }
                format!("{t} {op} {v};\n")
            }
            S::Scouter(e) => {
                let (c, k) = self.expr(e, None)?;
                let suffix = match show(&k).as_str() {
                    "natural" => "natural",
                    "entero" | "corto" | "byte" => "entero",
                    "texto" => "texto",
                    "logico" => "logico",
                    other => return fail(line, format!("SCOUTER no puede mostrar {other}")),
                };
                format!("ds_scouter_{suffix}({c});\n")
            }
            S::If(branches, other) => {
                let mut out = String::new();
                for (i, (cond, body)) in branches.iter().enumerate() {
                    let c = self.code(cond, "logico")?;
                    let prefix = if i == 0 { "" } else { "else " };
                    out += &format!("{prefix}if ({c}) {}", self.block(body)?);
                }
                if let Some(body) = other {
                    out += &format!("else {}", self.block(body)?);
                }
                out
            }
            S::While(cond, body) => {
                let c = self.code(cond, "logico")?;
                format!("while ({c}) {}", self.loop_body(body)?)
            }
            S::Gravity(count, body) => {
                let c = self.code(count, "entero")?;
                self.temp += 1;
                let (i, m) = (format!("i{}", self.temp), format!("m{}", self.temp));
                format!("for (int32_t {i} = 0, {m} = {c}; {i} < {m}; {i}++) {}", self.loop_body(body)?)
            }
            S::ForEach(var, range, body) => {
                let E::Range(start, end) = &range.node else {
                    return fail(line, "RASTREAR compilado admite solo rangos [a..b]");
                };
                let a = self.code(start, "entero")?;
                let b = self.code(end, "entero")?;
                self.scopes.push(HashMap::from([(var.clone(), name("entero"))]));
                let body = self.loop_body(body)?;
                self.scopes.pop();
                self.temp += 1;
                let (i, m) = (format!("i{}", self.temp), format!("m{}", self.temp));
                format!("for (int64_t {i} = {a}, {m} = {b}; {i} <= {m}; {i}++) {{ int32_t ds_{var} = {i};\n{body}}}\n")
            }
            S::Sphere(ki, n) => {
                let valid = matches!(&ki.node, S::Ki(_, Some(k), _) if int(k).is_some() || *k == name("logico"));
                if !top || !valid {
                    return fail(line, "ESFERA va fuera de los bloques y con tipo numérico o logico");
                }
                let code = self.stmt(ki, true)?;
                self.shared.push(n.clone());
                self.globals.push(format!("static int ds_candado_{n};\n"));
                code
            }
            S::Own(n, body) => {
                if !self.shared.contains(n) {
                    return fail(line, format!("'{n}' no es una ESFERA"));
                }
                if self.held.is_some() {
                    return fail(line, "no se puede POSEER dos ESFERA a la vez");
                }
                self.held = Some(n.clone());
                let body = self.block(body)?;
                self.held = None;
                let barrier = "__asm__ volatile(\"\" : : : \"memory\");\n";
                format!("ds_poseer(&ds_candado_{n});\n{barrier}{body}{barrier}ds_soltar(&ds_candado_{n});\n")
            }
            S::Clone(call) => {
                if self.held.is_some() {
                    return fail(line, "dentro de POSEER no se puede usar CLON");
                }
                let target = match &call.node {
                    E::Call(callee, args) if args.is_empty() => match &callee.node {
                        E::Ident(f) => Some(f),
                        _ => None,
                    },
                    _ => None,
                };
                let valid = target.filter(|f| {
                    self.functions.get(*f).map_or(false, |(p, r)| p.is_empty() && *r == name("nada"))
                });
                let Some(f) = valid else {
                    return fail(line, "CLON necesita una técnica sin parámetros ni retorno");
                };
                if !self.kernel {
                    return fail(line, "CLON solo existe con --destino kernel");
                }
                format!("ds_clonar(ds_{f});\n")
            }
            S::Unsafe(body) => {
                self.unsafe_depth += 1;
                let out = self.block(body)?;
                self.unsafe_depth -= 1;
                out
            }
            S::Return(value) => {
                if self.held.is_some() {
                    return fail(line, "no se puede TRANSMITIR dentro de POSEER");
                }
                let Some(current) = self.current.clone() else {
                    return fail(line, "TRANSMITIR solo va dentro de una técnica");
                };
                if current == name("nada") {
                    if value.is_some() {
                        return fail(line, "esta técnica no declara tipo de retorno");
                    }
                    "return;\n".to_string()
                } else {
                    let Some(e) = value else {
                        return fail(line, format!("falta devolver un {}", show(&current)));
                    };
                    format!("return {};\n", self.expr(e, Some(&current))?.0)
                }
            }
            S::Expr(e) => self.expr(e, None)?.0 + ";\n",
            S::Function(_) | S::Capsule(_) => {
                return fail(line, "TECNICA y CAPSULA solo se declaran fuera de los bloques")
            }
        })
    }

    // --------------------------------------------------------------- programa
    fn returns_always(body: &[Stmt]) -> bool {
        body.iter().any(|s| match &s.node {
            S::Return(_) => true,
            S::Unsafe(b) => Self::returns_always(b),
            S::If(branches, Some(other)) => {
                branches.iter().all(|b| Self::returns_always(&b.1)) && Self::returns_always(other)
            }
            _ => false,
        })
    }

    fn function(&mut self, f: &Function, cname: &str, owner: Option<&str>) -> R<(String, String)> {
        let returns = f.returns.clone().unwrap_or_else(|| name("nada"));
        self.current = Some(returns.clone());
        let outer = self.scopes.split_off(1);
        self.scopes.push(HashMap::new());
        let mut params = Vec::new();
        if let Some(owner) = owner {
            params.push(self.declare("YO", &name(owner), f.line)?);
        }
        for (n, k) in &f.params {
            params.push(self.declare(n, k, f.line)?);
        }
        if returns != name("nada") && !Self::returns_always(&f.body) {
            return fail(f.line, format!("'{}' no transmite un valor en todos los caminos", f.name));
        }
        let list = if params.is_empty() { "void".to_string() } else { params.join(", ") };
        let head = format!("static {} {cname}({list})", self.ctype(&returns, f.line)?);
        let body = self.block(&f.body)?;
        self.scopes.truncate(1);
        self.scopes.extend(outer);
        self.current = None;
        Ok((head, body))
    }

    pub fn generar(&mut self, program: &[Stmt]) -> R<String> {
        let classes: Vec<&Capsule> = program
            .iter()
            .filter_map(|s| match &s.node { S::Capsule(c) => Some(c), _ => None })
            .collect();
        let functions: Vec<&Function> = program
            .iter()
            .filter_map(|s| match &s.node { S::Function(f) => Some(f), _ => None })
            .collect();
        let signature = |f: &Function| -> Signature {
            let params = f.params.iter().map(|p| p.1.clone()).collect();
            (params, f.returns.clone().unwrap_or_else(|| name("nada")))
        };
        for c in &classes {
            let mut info = Class { fields: c.fields.iter().cloned().collect(), ..Default::default() };
            for m in &c.methods {
                if m.name == "__init__" {
                    info.init = signature(m).0;
                }
                info.methods.insert(m.name.clone(), signature(m));
            }
            self.classes.insert(c.name.clone(), info);
        }
        for f in &functions {
            self.check_name(&f.name, f.line)?;
            if self.functions.contains_key(&f.name) || INTS.iter().any(|i| i.0 == f.name) {
                return fail(f.line, format!("nombre repetido o reservado: '{}'", f.name));
            }
            self.functions.insert(f.name.clone(), signature(f));
        }

        let (mut main, mut protos, mut bodies, mut types) =
            (String::new(), String::new(), String::new(), String::new());
        // El código principal se revisa primero para conocer las variables globales.
        for s in program {
            if !matches!(s.node, S::Function(_) | S::Capsule(_)) {
                main += &self.stmt(s, true)?;
            }
        }
        for c in &classes {
            let n = &c.name;
            let mut fields = String::new();
            for (field, k) in &c.fields {
                fields += &format!("{} ds_{field};\n", self.ctype(k, c.line)?);
            }
            if fields.is_empty() {
                fields = "char vacio;".into();
            }
            types += &format!("struct ds_{n} {{\n{fields}}};\n");
            for m in &c.methods {
                let (head, body) = self.function(m, &format!("ds_{n}_{}", m.name), Some(n))?;
                protos += &format!("{head};\n");
                bodies += &format!("{head} {body}");
            }
            let (mut sig, mut call) = (Vec::new(), String::new());
            if let Some(init) = c.methods.iter().find(|m| m.name == "__init__") {
                let mut passed = String::from("o");
                for (p, k) in &init.params {
                    sig.push(format!("{} a_{p}", self.ctype(k, init.line)?));
                    passed += &format!(", a_{p}");
                }
                call = format!("ds_{n}___init__({passed});\n");
            }
            let sig = if sig.is_empty() { "void".to_string() } else { sig.join(", ") };
            let head = format!("static struct ds_{n} *ds_nuevo_{n}({sig})");
            protos += &format!("{head};\n");
            bodies += &format!("{head} {{\nstruct ds_{n} *o = ds_reservar(sizeof *o);\n{call}return o;\n}}\n");
        }
        for f in &functions {
            let (head, body) = self.function(f, &format!("ds_{}", f.name), None)?;
            protos += &format!("{head};\n");
            bodies += &format!("{head} {body}");
        }
        let forward: String = classes.iter().map(|c| format!("struct ds_{};\n", c.name)).collect();
        let globals = self.globals.concat();
        Ok(format!(
            "#include \"runtime.h\"\n{forward}{types}{globals}{protos}{bodies}void ds_principal(void) {{\n{main}}}\n"
        ))
    }
}
