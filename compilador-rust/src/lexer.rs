#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// Palabra reservada, con su nombre canónico en español.
    Kw(&'static str),
    Ident(String),
    Num(u64),
    Str(String),
    Sym(&'static str),
    Nl,
    Eof,
}

const KEYWORDS: &[(&str, &str)] = &[
    ("KI", "KI"), ("SCOUTER", "SCOUTER"), ("ROSHI", "ROSHI"), ("SENSAR", "SENSAR"), ("IF", "SENSAR"),
    ("ESQUIVAR", "ESQUIVAR"), ("ELSE", "ESQUIVAR"), ("ENTRENAR", "ENTRENAR"), ("WHILE", "ENTRENAR"),
    ("RASTREAR", "RASTREAR"), ("EN", "EN"), ("GRAVEDAD", "GRAVEDAD"), ("GRAVITY", "GRAVEDAD"),
    ("TECNICA", "TECNICA"), ("TECHNIQUE", "TECNICA"), ("TRANSMITIR", "TRANSMITIR"),
    ("RETURN", "TRANSMITIR"), ("FUSION", "FUSION"), ("AND", "FUSION"), ("DESEO", "DESEO"),
    ("OR", "DESEO"), ("INVERTIR", "INVERTIR"), ("NOT", "INVERTIR"), ("CANON", "CANON"),
    ("TRUE", "CANON"), ("RELLENO", "RELLENO"), ("FALSE", "RELLENO"), ("VACIO", "VACIO"),
    ("NULL", "VACIO"), ("CAPSULA", "CAPSULA"), ("WARRIOR", "CAPSULA"), ("ACTIVAR", "ACTIVAR"),
    ("CREATE", "ACTIVAR"), ("INVOCAR", "ACTIVAR"), ("EVOLUCIONA", "EVOLUCIONA"),
    ("EVOLVES", "EVOLUCIONA"), ("LEGENDARIO", "LEGENDARIO"), ("STATIC", "LEGENDARIO"),
    ("IMPORTAR", "IMPORTAR"), ("IMPORT", "IMPORTAR"),
];

const SYMBOLS: &[&str] = &[
    "..", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "->", ".", "(", ")", "{", "}", "[", "]",
    ",", ":", "%", "+", "-", "*", "/", "=", "<", ">",
];

pub fn tokenizar(source: &str) -> Result<Vec<(Tok, usize)>, String> {
    let c: Vec<char> = source.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let (mut i, mut line) = (0, 1);
    let mut out: Vec<(Tok, usize)> = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch == ' ' || ch == '\t' || ch == '\r' {
            i += 1;
        } else if ch == '\n' {
            if out.last().map_or(false, |t| t.0 != Tok::Nl) {
                out.push((Tok::Nl, line));
            }
            line += 1;
            i += 1;
        } else if ch == '#' {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '"' {
            i += 1;
            let mut s = String::new();
            while i < c.len() && c[i] != '"' {
                let mut x = c[i];
                if x == '\\' && i + 1 < c.len() {
                    i += 1;
                    x = match c[i] { 'n' => '\n', 't' => '\t', other => other };
                }
                if x == '\n' {
                    line += 1;
                }
                s.push(x);
                i += 1;
            }
            if i >= c.len() {
                return Err(format!("línea {line}: cadena sin cerrar"));
            }
            i += 1;
            out.push((Tok::Str(s), line));
        } else if ch.is_ascii_digit() {
            let hex = ch == '0' && (at(i + 1) == 'x' || at(i + 1) == 'X');
            let (radix, start) = if hex { (16, i + 2) } else { (10, i) };
            i = start;
            while at(i).is_digit(radix) {
                i += 1;
            }
            if !hex && at(i) == '.' && at(i + 1).is_ascii_digit() {
                return Err(format!("línea {line}: el compilador todavía no admite decimales"));
            }
            let text: String = c[start..i].iter().collect();
            let n = u64::from_str_radix(&text, radix)
                .map_err(|_| format!("línea {line}: número no válido"))?;
            out.push((Tok::Num(n), line));
        } else if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while at(i).is_alphanumeric() || at(i) == '_' {
                i += 1;
            }
            let word: String = c[start..i].iter().collect();
            let tok = match KEYWORDS.iter().find(|k| k.0 == word) {
                Some(k) => Tok::Kw(k.1),
                None => Tok::Ident(word),
            };
            out.push((tok, line));
        } else {
            let sym = SYMBOLS
                .iter()
                .find(|s| s.chars().enumerate().all(|(k, x)| at(i + k) == x))
                .ok_or_else(|| format!("línea {line}: carácter desconocido '{ch}'"))?;
            i += sym.len();
            out.push((Tok::Sym(sym), line));
        }
    }
    if out.last().map_or(false, |t| t.0 != Tok::Nl) {
        out.push((Tok::Nl, line));
    }
    out.push((Tok::Eof, line));
    Ok(out)
}
