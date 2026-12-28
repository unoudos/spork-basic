use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Type { Int, Float, Str, Bool, Void, Any, Err, Arr(Box<Type>),
    /// `{string: int}`: diccionario (clave string o int) que conserva el orden de inserción
    Dict(Box<Type>, Box<Type>), Struct(String),
    /// valor JSON (inmutable, de cualquier forma); se usa con `import json`
    Json,
    /// `fn(float) -> float`: solo en parámetros; el enlazador (`hof.rs`) lo elimina especializando la función
    Func(Vec<Type>, Box<Type>) }

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Type::Int => write!(f, "int"),
            Type::Float => write!(f, "float"),
            Type::Str => write!(f, "string"),
            Type::Bool => write!(f, "bool"),
            Type::Void => write!(f, "void"),
            Type::Any | Type::Err => write!(f, "?"),
            Type::Arr(t) => write!(f, "[{}]", t),
            Type::Json => write!(f, "json"),
            Type::Dict(k, v) => write!(f, "{{{}: {}}}", k, v),
            Type::Struct(n) => write!(f, "{}", n),
            Type::Func(ps, r) => {
                write!(f, "fn(")?;
                for (i, p) in ps.iter().enumerate() { if i > 0 { write!(f, ", ")?; } write!(f, "{}", p)?; }
                write!(f, ")")?;
                if **r != Type::Void { write!(f, " -> {}", r)?; }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Expr { pub k: EK, pub line: usize }

#[derive(Debug, Clone)]
pub enum EK {
    Int(i64), Float(f64), Str(String), Bool(bool), Var(String),
    Un(String, Box<Expr>), Bin(String, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>), Field(Box<Expr>, String), Index(Box<Expr>, Box<Expr>),
    Arr(Vec<Expr>), Lit(String, Vec<(String, Expr)>),
    /// `{"a": 1, "b": 2}`
    Dict(Vec<(Expr, Expr)>),
    /// función anónima con capturas: `lambda$N` con sus primeros parámetros fijados a estos valores (copiados al crearla)
    Bind(String, Vec<Expr>),
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let { name: String, ty: Option<Type>, mutable: bool, global: bool, init: Expr, line: usize },
    Assign { target: Expr, op: String, value: Expr, line: usize },
    Expr(Expr),
    If { cond: Expr, then: Vec<Stmt>, els: Vec<Stmt> },
    While { cond: Expr, body: Vec<Stmt> },
    Range { var: String, from: Expr, to: Expr, body: Vec<Stmt> },
    Each { var: String, iter: Expr, body: Vec<Stmt> },
    /// `try { } catch e { }` (la variable es opcional y es un string con el mensaje)
    Try { body: Vec<Stmt>, var: Option<String>, handler: Vec<Stmt> },
    Return(Option<Expr>, usize),
    Break(usize),
    Continue(usize),
}

#[derive(Debug, Clone)]
pub struct StructDef { pub name: String, pub fields: Vec<(String, Type)>, pub line: usize,
    /// valores por defecto de campos (`float vx = 0.0`): se añaden a los literales que no los dan
    pub defaults: Vec<(String, Expr)> }

/// número único para las llamadas a método `x.metodo(...)` (se resuelven al conocer el tipo de `x`)
pub static METHOD_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
pub fn method_name(f: &str) -> String { format!("$m@{}@{}", METHOD_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed), f) }
/// `$m@7@mueve` -> (7, "mueve")
pub fn method_split(n: &str) -> Option<(usize, &str)> {
    let r = n.strip_prefix("$m@")?;
    let (id, f) = r.split_once('@')?;
    Some((id.parse().ok()?, f))
}

#[derive(Debug, Clone)]
pub struct FuncDef {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub ret: Type,
    pub body: Vec<Stmt>,
    pub memo: bool,
    /// nombres de parámetros `ref [T] x`: la función puede modificar el array del que llama
    pub refs: Vec<String>,
    /// `@fast`: el JIT no comprueba límites de arrays ni desbordamiento de int en esta función
    pub fast: bool,
    /// `@native("nombre")`: declaración sin cuerpo que apunta a una función incorporada (solo en módulos)
    pub native: Option<String>,
    /// `@acelera("nombre")`: el JIT cambia el cuerpo por un núcleo nativo; el resto de salidas usa el cuerpo
    pub accel: Option<String>,
    pub line: usize,
}

/// `import a b c`, `import a as x`, `from a import f g as h`
#[derive(Debug, Clone)]
pub struct Import {
    /// nombre de la librería, o el del archivo sin carpeta ni extensión si `file`
    pub module: String,
    /// `import "ruta"`: la ruta tal como se escribió (sin comillas, `import mat` es una librería)
    pub file: Option<String>,
    pub alias: Option<String>,
    /// vacío = `import módulo`; con elementos = `from módulo import nombre [as alias] ...`
    pub names: Vec<(String, Option<String>)>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Program { pub imports: Vec<Import>, pub structs: Vec<StructDef>, pub funcs: Vec<FuncDef>, pub stmts: Vec<Stmt>,
    /// bloque `form ...` (ver forms.rs); se traduce a código antes de comprobar tipos
    pub form: Option<crate::forms::Form> }
