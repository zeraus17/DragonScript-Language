#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Name(String),
    Array(String, u64),
}

#[derive(Debug)]
pub struct Expr {
    pub line: usize,
    pub node: E,
}

#[derive(Debug)]
pub enum E {
    Num(u64),
    Bool(bool),
    Str(String),
    Null,
    Ident(String),
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Binary(Box<Expr>, &'static str, Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Member(Box<Expr>, String),
    New(String, Vec<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Range(Box<Expr>, Box<Expr>),
}

#[derive(Debug)]
pub struct Stmt {
    pub line: usize,
    pub node: S,
}

#[derive(Debug)]
pub enum S {
    Ki(String, Option<Kind>, Option<Expr>),
    Assign(Expr, Expr),
    Compound(Expr, &'static str, Expr),
    Scouter(Expr),
    If(Vec<(Expr, Vec<Stmt>)>, Option<Vec<Stmt>>),
    While(Expr, Vec<Stmt>),
    Gravity(Expr, Vec<Stmt>),
    ForEach(String, Expr, Vec<Stmt>),
    Unsafe(Vec<Stmt>),
    Clone(Expr),
    Sphere(Box<Stmt>, String),
    Own(String, Vec<Stmt>),
    Return(Option<Expr>),
    Expr(Expr),
    Function(Function),
    Capsule(Capsule),
}

#[derive(Debug)]
pub struct Function {
    pub line: usize,
    pub name: String,
    pub params: Vec<(String, Kind)>,
    pub returns: Option<Kind>,
    pub body: Vec<Stmt>,
}

#[derive(Debug)]
pub struct Capsule {
    pub line: usize,
    pub name: String,
    pub fields: Vec<(String, Kind)>,
    pub methods: Vec<Function>,
}
