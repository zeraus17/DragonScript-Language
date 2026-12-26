use crate::ast::*;
use crate::lexer::Tok;

type R<T> = Result<T, String>;

pub struct Parser {
    tokens: Vec<(Tok, usize)>,
    pos: usize,
}

/// Niveles de precedencia, de menor a mayor.
const LEVELS: &[&[&str]] = &[
    &["DESEO"], &["FUSION"], &["==", "!="], &["<", ">", "<=", ">="], &["+", "-"], &["*", "/", "%"],
];

impl Parser {
    pub fn new(tokens: Vec<(Tok, usize)>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn tok(&self) -> &Tok {
        &self.tokens[self.pos].0
    }

    fn line(&self) -> usize {
        self.tokens[self.pos].1
    }

    fn advance(&mut self) -> Tok {
        let t = self.tok().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn is(&self, s: &str) -> bool {
        matches!(self.tok(), Tok::Sym(x) | Tok::Kw(x) if *x == s)
    }

    fn eat(&mut self, s: &str) -> bool {
        let found = self.is(s);
        if found {
            self.advance();
        }
        found
    }

    fn error<T>(&self, message: &str) -> R<T> {
        Err(format!("línea {}: {message}", self.line()))
    }

    fn expect(&mut self, s: &str) -> R<()> {
        if self.eat(s) { Ok(()) } else { self.error(&format!("se esperaba '{s}'")) }
    }

    fn ident(&mut self) -> R<String> {
        match self.advance() {
            Tok::Ident(name) => Ok(name),
            _ => self.error("se esperaba un nombre"),
        }
    }

    fn skip_newlines(&mut self) {
        while *self.tok() == Tok::Nl {
            self.advance();
        }
    }

    fn end(&mut self) -> R<()> {
        if *self.tok() == Tok::Nl {
            self.advance();
        } else if *self.tok() != Tok::Eof && !self.is("}") {
            return self.error("se esperaba un salto de línea");
        }
        Ok(())
    }

    pub fn program(&mut self) -> R<Vec<Stmt>> {
        let mut out = Vec::new();
        self.skip_newlines();
        while *self.tok() != Tok::Eof {
            out.push(self.statement()?);
            self.skip_newlines();
        }
        Ok(out)
    }

    fn block(&mut self) -> R<Vec<Stmt>> {
        self.skip_newlines();
        self.expect("{")?;
        self.skip_newlines();
        let mut out = Vec::new();
        while !self.is("}") && *self.tok() != Tok::Eof {
            out.push(self.statement()?);
            self.skip_newlines();
        }
        self.expect("}")?;
        self.skip_newlines();
        Ok(out)
    }

    fn kind(&mut self) -> R<Kind> {
        let name = self.ident()?;
        if !self.eat("[") {
            return Ok(Kind::Name(name));
        }
        let size = match self.advance() {
            Tok::Num(n) => n,
            _ => return self.error("se esperaba el tamaño de la lista"),
        };
        self.expect("]")?;
        Ok(Kind::Array(name, size))
    }

    fn function(&mut self) -> R<Function> {
        let line = self.line();
        let procedure = self.is("ROSHI");
        self.advance();
        let name = self.ident()?;
        self.expect("(")?;
        let mut params = Vec::new();
        while !self.is(")") {
            let p = self.ident()?;
            self.expect(":")?;
            params.push((p, self.kind()?));
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")")?;
        let returns = if !procedure && self.eat(":") { Some(self.kind()?) } else { None };
        Ok(Function { line, name, params, returns, body: self.block()? })
    }

    fn capsule(&mut self) -> R<Capsule> {
        let line = self.line();
        self.advance();
        let name = self.ident()?;
        if self.is("EVOLUCIONA") {
            return self.error("el compilador todavía no admite EVOLUCIONA");
        }
        self.skip_newlines();
        self.expect("{")?;
        self.skip_newlines();
        let (mut fields, mut methods) = (Vec::new(), Vec::new());
        while !self.is("}") && *self.tok() != Tok::Eof {
            if self.is("TECNICA") {
                methods.push(self.function()?);
            } else {
                let field = self.ident()?;
                self.expect(":")?;
                fields.push((field, self.kind()?));
            }
            self.skip_newlines();
        }
        self.expect("}")?;
        Ok(Capsule { line, name, fields, methods })
    }

    fn statement(&mut self) -> R<Stmt> {
        let line = self.line();
        let word = match self.tok() {
            Tok::Kw(k) => *k,
            Tok::Ident(s) if s == "PROHIBIDO" => "PROHIBIDO",
            Tok::Ident(s) if s == "CLON" && matches!(self.tokens[self.pos + 1].0, Tok::Ident(_)) => "CLON",
            _ => "",
        };
        let word = match (self.tok(), self.tokens.get(self.pos + 1)) {
            (Tok::Ident(s), Some((Tok::Ident(_), _))) if s == "ESFERA" => "ESFERA",
            (Tok::Ident(s), Some((Tok::Ident(_), _))) if s == "POSEER" => "POSEER",
            _ => word,
        };
        let node = match word {
            "TECNICA" | "ROSHI" => S::Function(self.function()?),
            "CAPSULA" => S::Capsule(self.capsule()?),
            "IMPORTAR" => return self.error("el compilador todavía no admite IMPORTAR"),
            "PROHIBIDO" => {
                self.advance();
                S::Unsafe(self.block()?)
            }
            "ESFERA" => {
                self.advance();
                let name = self.ident()?;
                let kind = if self.eat(":") { Some(self.kind()?) } else { None };
                let value = if self.eat("=") { Some(self.expr()?) } else { None };
                self.end()?;
                let ki = Stmt { line, node: S::Ki(name.clone(), kind, value) };
                S::Sphere(Box::new(ki), name)
            }
            "POSEER" => {
                self.advance();
                let name = self.ident()?;
                S::Own(name, self.block()?)
            }
            "CLON" => {
                self.advance();
                let call = self.expr()?;
                self.end()?;
                S::Clone(call)
            }
            "KI" => {
                self.advance();
                let name = self.ident()?;
                let kind = if self.eat(":") { Some(self.kind()?) } else { None };
                let value = if self.eat("=") { Some(self.expr()?) } else { None };
                self.end()?;
                S::Ki(name, kind, value)
            }
            "SCOUTER" => {
                self.advance();
                let e = self.expr()?;
                self.end()?;
                S::Scouter(e)
            }
            "SENSAR" => {
                self.advance();
                let mut branches = vec![(self.expr()?, self.block()?)];
                let mut other = None;
                while self.eat("ESQUIVAR") {
                    if self.eat("SENSAR") {
                        branches.push((self.expr()?, self.block()?));
                    } else {
                        other = Some(self.block()?);
                        break;
                    }
                }
                S::If(branches, other)
            }
            "ENTRENAR" => {
                self.advance();
                S::While(self.expr()?, self.block()?)
            }
            "GRAVEDAD" => {
                self.advance();
                S::Gravity(self.expr()?, self.block()?)
            }
            "RASTREAR" => {
                self.advance();
                let name = self.ident()?;
                self.expect("EN")?;
                S::ForEach(name, self.expr()?, self.block()?)
            }
            "TRANSMITIR" => {
                self.advance();
                let empty = *self.tok() == Tok::Nl || *self.tok() == Tok::Eof || self.is("}");
                let value = if empty { None } else { Some(self.expr()?) };
                self.end()?;
                S::Return(value)
            }
            _ => {
                let target = self.expr()?;
                let op = ["=", "+=", "-=", "*=", "/="].into_iter().find(|o| self.is(o));
                let node = match op {
                    Some(op) => {
                        if !matches!(target.node, E::Ident(_) | E::Member(..) | E::Index(..)) {
                            return self.error("objetivo de asignación inválido");
                        }
                        self.advance();
                        let value = self.expr()?;
                        if op == "=" { S::Assign(target, value) } else { S::Compound(target, op, value) }
                    }
                    None => S::Expr(target),
                };
                self.end()?;
                node
            }
        };
        Ok(Stmt { line, node })
    }

    fn expr(&mut self) -> R<Expr> {
        self.binary(0)
    }

    /// Como el intérprete: un operador puede venir en la línea siguiente.
    fn operator(&mut self, ops: &[&'static str]) -> Option<(&'static str, usize)> {
        let mut k = self.pos;
        while self.tokens[k].0 == Tok::Nl {
            k += 1;
        }
        let found = match &self.tokens[k].0 {
            Tok::Sym(x) | Tok::Kw(x) => ops.iter().copied().find(|o| o == x),
            _ => None,
        }?;
        let line = self.tokens[k].1;
        self.pos = k;
        self.advance();
        self.skip_newlines();
        Some((found, line))
    }

    fn binary(&mut self, level: usize) -> R<Expr> {
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut left = self.binary(level + 1)?;
        while let Some((op, line)) = self.operator(LEVELS[level]) {
            let right = self.binary(level + 1)?;
            left = Expr { line, node: E::Binary(Box::new(left), op, Box::new(right)) };
        }
        Ok(left)
    }

    fn unary(&mut self) -> R<Expr> {
        let line = self.line();
        if self.eat("-") {
            return Ok(Expr { line, node: E::Neg(Box::new(self.unary()?)) });
        }
        if self.eat("INVERTIR") {
            return Ok(Expr { line, node: E::Not(Box::new(self.unary()?)) });
        }
        self.postfix()
    }

    fn list(&mut self) -> R<Vec<Expr>> {
        let mut out = Vec::new();
        if !self.is(")") {
            out.push(self.expr()?);
            while self.eat(",") {
                out.push(self.expr()?);
            }
        }
        self.expect(")")?;
        Ok(out)
    }

    fn postfix(&mut self) -> R<Expr> {
        let mut e = self.primary()?;
        loop {
            let line = self.line();
            let node = if self.eat("(") {
                E::Call(Box::new(e), self.list()?)
            } else if self.eat(".") {
                let member = match self.advance() {
                    Tok::Ident(s) => s,
                    Tok::Kw(s) => s.to_string(),
                    _ => return self.error("se esperaba un nombre tras '.'"),
                };
                E::Member(Box::new(e), member)
            } else if self.eat("[") {
                let index = self.expr()?;
                self.expect("]")?;
                E::Index(Box::new(e), Box::new(index))
            } else {
                return Ok(e);
            };
            e = Expr { line, node };
        }
    }

    fn primary(&mut self) -> R<Expr> {
        let line = self.line();
        let node = match self.advance() {
            Tok::Num(n) => E::Num(n),
            Tok::Str(s) => E::Str(s),
            Tok::Ident(s) => E::Ident(s),
            Tok::Kw("CANON") => E::Bool(true),
            Tok::Kw("RELLENO") => E::Bool(false),
            Tok::Kw("VACIO") => E::Null,
            Tok::Kw("ACTIVAR") => {
                let name = self.ident()?;
                self.expect("(")?;
                E::New(name, self.list()?)
            }
            Tok::Sym("(") => {
                self.skip_newlines();
                let e = self.expr()?;
                self.skip_newlines();
                self.expect(")")?;
                return Ok(e);
            }
            Tok::Sym("[") => {
                self.skip_newlines();
                let a = self.expr()?;
                if !self.eat("..") {
                    return self.error("las listas literales todavía no se compilan");
                }
                let b = self.expr()?;
                self.skip_newlines();
                self.expect("]")?;
                E::Range(Box::new(a), Box::new(b))
            }
            _ => return Err(format!("línea {line}: expresión inesperada")),
        };
        Ok(Expr { line, node })
    }
}
