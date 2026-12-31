//! Emisor de Rust (experimental, `spk rs` / `#@rs`). Los tipos ya vienen comprobados por `checker.rs`.
//! Semántica de valores: lo que se guarda o se devuelve desde un lugar se clona; los parámetros `ref` son `&mut`
//! y el resto de arrays, strings, diccionarios y structs se pasan como `&`. Las globales van en `thread_local!`.
//! Los errores son `panic!` (con `try/catch` por `catch_unwind`). El runtime está en `rs/runtime.rs` y solo se
//! copian las partes que el programa usa. Los bloques `rs{}` se copian tal cual, cada grupo en su `mod`.
//! Sin dependencias, la salida es un `.rs` que compila `rustc`; Rattle lo lee como su dialecto Rust (salvo
//! `try/catch`). Con dependencias (`re`, hora local, `#@crate`) se genera un proyecto de cargo.
use crate::ast::*;
use std::collections::{BTreeSet, HashMap, HashSet};

const RUNTIME: &str = include_str!("../rs/runtime.rs");
const JSON_SRC: &str = include_str!("json.rs");
const XML_SRC: &str = include_str!("xml.rs");

/// funciones de ventana: (nombre, parámetros, retorno), como en `jit_gui.rs`
const UI: &[(&str, &str, char)] = &[
    ("window", "sii", 'v'),
    ("draw_clear", "s", 'v'),
    ("draw_text", "iiss", 'v'),
    ("draw_circle", "iiis", 'v'),
    ("draw_rect", "iiiis", 'v'),
    ("draw_line", "iiiis", 'v'),
    ("draw_shape", "iiiiissi", 'v'),
    ("draw_text_size", "iisis", 'v'),
    ("draw_text_center", "isis", 'v'),
    ("ui_font", "s", 'v'),
    ("draw_stack", "i", 'v'),
    ("draw_stack_text", "sis", 'v'),
    ("draw_stack_image", "sii", 'v'),
    ("draw_stack_space", "i", 'v'),
    ("draw_stack_ui", "i", 'v'),
    ("draw_stack_end", "", 'v'),
    ("draw_image", "sii", 'v'),
    ("draw_image_size", "siiii", 'v'),
    ("draw_sprite", "siiiiiiii", 'v'),
    ("draw_sprite_ex", "siiiiiiiiii", 'v'),
    ("play_tone", "ii", 'v'),
    ("ui_button", "iiiis", 'i'),
    ("ui_textbox", "iiii", 'i'),
    ("ui_textarea", "iiii", 'i'),
    ("ui_label", "iiiis", 'i'),
    ("ui_box", "iii", 'i'),
    ("ui_end", "", 'v'),
    ("ui_web", "ssii", 'v'),
    ("ui_js", "s", 'v'),
    ("ui_media", "siiii", 'v'),
    ("ui_web_next", "", 's'),
    ("ui_checkbox", "iiiis", 'i'),
    ("ui_select", "iiiis", 'i'),
    ("ui_slider", "iiiiiii", 'i'),
    ("ui_set_text", "is", 'v'),
    ("ui_get_text", "i", 's'),
    ("ui_set", "iss", 'v'),
    ("ui_theme", "s", 'v'),
    ("ui_clicked", "i", 'b'),
    ("ui_checked", "i", 'b'),
    ("ui_value", "i", 'i'),
    ("play_sound", "s", 'v'),
    ("play_sound_loop", "s", 'v'),
    ("play_sound_loop_volume", "si", 'v'),
    ("stop_sound", "", 'v'),
    ("key_down", "s", 'b'),
    ("mouse_x", "", 'i'),
    ("mouse_y", "", 'i'),
    ("wait", "i", 'v'),
];

pub struct Output {
    pub code: String,
    /// líneas de `[dependencies]`; si no hay, basta con `rustc`
    pub deps: Vec<String>,
    /// depende de `rs/ui` (ventana, `mix` o micrófono); con ventana su `main` lleva `__SB_SOURCE__` (la ruta del .sb)
    pub ui: bool,
}

fn section(name: &str) -> &'static str {
    let tag = format!("//== {}\n", name);
    let rt: &'static str = RUNTIME;
    let Some(a) = rt.find(&tag) else { return ""; };
    let rest = &rt[a + tag.len()..];
    &rest[..rest.find("//== ").unwrap_or(rest.len())]
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "gen",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct",
    "super", "trait", "true", "type", "union", "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "try", "typeof", "unsized", "virtual", "yield", "ghost", "requires", "ensures",
];
const RESERVED_TYPES: &[&str] = &["String", "Vec", "Option", "Result", "Box", "Some", "None", "Ok", "Err", "Default", "Clone", "Copy", "SbShow", "SbDict", "SbJ", "JV", "SbFlow"];

fn id(n: &str) -> String {
    let s: String = n.replace('.', "__").chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
    if n == "main" { "sb_main".into() } else if KEYWORDS.contains(&s.as_str()) || s == "_" { format!("{}_", s) } else { s }
}
fn type_id(n: &str) -> String { let s = id(n); if RESERVED_TYPES.contains(&s.as_str()) { format!("{}_", s) } else { s } }
fn gname(n: &str) -> String { format!("G_{}", id(n)) }

/// texto para un literal Rust (sin las comillas); `fmt` duplica las llaves para usarlo en `format!`
fn esc(s: &str, fmt: bool) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"), '"' => o.push_str("\\\""), '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            '{' | '}' if fmt => { o.push(c); o.push(c); }
            c if c.is_control() => o.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

fn copy(t: &Type) -> bool { matches!(t, Type::Int | Type::Float | Type::Bool) }

fn root(e: &Expr) -> Option<&str> {
    match &e.k { EK::Var(n) => Some(n), EK::Field(b, _) | EK::Index(b, _) => root(b), _ => None }
}

/// ¿aparece la variable `n` en la expresión?
fn mentions(e: &Expr, n: &str) -> bool {
    match &e.k {
        EK::Var(v) => v == n,
        EK::Un(_, a) | EK::Field(a, _) => mentions(a, n),
        EK::Bin(_, a, b) | EK::Index(a, b) => mentions(a, n) || mentions(b, n),
        EK::Call(f, a) => f == n || a.iter().any(|x| mentions(x, n)),
        EK::Arr(a) | EK::Bind(_, a) => a.iter().any(|x| mentions(x, n)),
        EK::Lit(_, f) => f.iter().any(|(_, x)| mentions(x, n)),
        EK::Dict(p) => p.iter().any(|(k, v)| mentions(k, n) || mentions(v, n)),
        _ => false,
    }
}

/// ¿algún índice del lugar lee la variable `n`?
fn index_mentions(e: &Expr, n: &str) -> bool {
    match &e.k { EK::Field(b, _) => index_mentions(b, n), EK::Index(b, i) => mentions(i, n) || index_mentions(b, n), _ => false }
}

/// ¿dos lugares de la misma variable se separan en campos distintos?
fn disjoint(a: &Expr, b: &Expr) -> bool {
    fn steps(e: &Expr, v: &mut Vec<Option<String>>) {
        match &e.k { EK::Field(b, f) => { steps(b, v); v.push(Some(f.clone())); } EK::Index(b, _) => { steps(b, v); v.push(None); } _ => {} }
    }
    let (mut x, mut y) = (vec![], vec![]);
    steps(a, &mut x);
    steps(b, &mut y);
    for (p, q) in x.iter().zip(&y) {
        match (p, q) { (Some(f), Some(g)) if f != g => return true, (Some(_), Some(_)) => {}, _ => return false }
    }
    false
}

/// ¿el bloque `rs{}` tiene solo declaraciones (`use`, `fn`, `struct`, `impl`…)? Entonces va fuera de `main`;
/// si tiene sentencias, se copia donde está escrito.
fn items_only(code: &str) -> bool {
    let c: Vec<char> = code.chars().collect();
    let (mut i, mut depth, mut start) = (0, 0i32, true);
    // primera palabra de la declaración abierta
    let mut head = String::new();
    while i < c.len() {
        let x = c[i];
        if x == '/' && c.get(i + 1) == Some(&'/') { while i < c.len() && c[i] != '\n' { i += 1; } continue; }
        if x == '/' && c.get(i + 1) == Some(&'*') { i += 2; while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') { i += 1; } i += 2; continue; }
        if x.is_whitespace() { i += 1; continue; }
        if start && depth == 0 {
            if x == ';' { i += 1; continue; }
            // atributos `#[...]`
            if x == '#' {
                let mut d = 0;
                while i < c.len() { if c[i] == '[' { d += 1 } else if c[i] == ']' { d -= 1; if d == 0 { break; } } i += 1; }
                i += 1;
                continue;
            }
            let mut j = i;
            let word = |j: &mut usize| { while *j < c.len() && c[*j].is_whitespace() { *j += 1; } let a = *j; while *j < c.len() && (c[*j].is_alphanumeric() || c[*j] == '_') { *j += 1; } c[a..*j].iter().collect::<String>() };
            head = word(&mut j);
            let ok = match head.as_str() {
                "use" | "pub" | "fn" | "struct" | "enum" | "impl" | "trait" | "mod" | "const" | "static" | "type" | "extern" | "macro_rules" => true,
                "unsafe" | "async" => matches!(word(&mut j).as_str(), "fn" | "impl" | "trait" | "extern"),
                _ => false,
            };
            if !ok { return false; }
            start = false;
        }
        match x {
            '"' => { i += 1; while i < c.len() && c[i] != '"' { if c[i] == '\\' { i += 1; } i += 1; } }
            '\'' if c.get(i + 1) == Some(&'\\') => { i += 2; while i < c.len() && c[i] != '\'' { i += 1; } }
            '\'' if c.get(i + 2) == Some(&'\'') => i += 2,
            '{' | '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            '}' => { depth -= 1; if depth == 0 && !matches!(head.as_str(), "use" | "const" | "static") { start = true; } }
            ';' if depth == 0 => start = true,
            _ => {}
        }
        i += 1;
    }
    true
}

/// quita la sangría común del bloque
fn dedent(code: &str) -> String {
    let n = code.lines().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    code.lines().map(|l| l.get(n..).unwrap_or_else(|| l.trim_start())).collect::<Vec<_>>().join("\n")
}

struct Em<'a> {
    structs: HashMap<&'a str, &'a StructDef>,
    funcs: HashMap<&'a str, &'a FuncDef>,
    globals: HashMap<String, Type>,
    /// globales que toca cada función, directa o indirectamente
    touches: HashMap<String, HashSet<String>>,
    out: String,
    ind: usize,
    errs: Vec<String>,
    scopes: Vec<HashMap<String, Type>>,
    /// parámetros `&T` y `&mut T` de la función actual
    borrowed: HashSet<String>,
    mutref: HashSet<String>,
    movable: HashSet<String>,
    loop_var: Option<String>,
    helpers: BTreeSet<&'static str>,
    line_no: usize,
    uid: usize,
    /// bucles abiertos y, por cada `try` abierto, cuántos había al entrar
    loops: usize,
    tries: Vec<usize>,
    ret: Type,
    rs_groups: Vec<(String, Vec<String>, Vec<String>, bool)>,
}

pub fn emit(p: &Program) -> Result<Output, String> {
    let mut em = Em {
        structs: p.structs.iter().map(|s| (s.name.as_str(), s)).collect(),
        funcs: p.funcs.iter().map(|f| (f.name.as_str(), f)).collect(),
        globals: HashMap::new(), touches: HashMap::new(), out: String::new(), ind: 0, errs: vec![], scopes: vec![],
        borrowed: HashSet::new(), mutref: HashSet::new(), movable: HashSet::new(), loop_var: None, helpers: BTreeSet::new(), line_no: 0, uid: 0, loops: 0, tries: vec![], ret: Type::Void,
        rs_groups: crate::rs::sources(),
    };
    for s in &p.stmts {
        if let Stmt::Let { name, ty, global: true, line, .. } = s {
            match ty {
                Some(t) => { em.globals.insert(name.clone(), t.clone()); }
                None => em.errs.push(format!("{}: no se puede deducir el tipo de la global '{}'", crate::modules::at(*line), name)),
            }
        }
    }
    em.find_touches(p);
    for s in &p.structs { em.strukt(s); }
    if !em.globals.is_empty() {
        em.line("thread_local! {");
        let mut gs: Vec<(String, Type)> = em.globals.iter().map(|(a, b)| (a.clone(), b.clone())).collect();
        gs.sort_by(|a, b| a.0.cmp(&b.0));
        for (n, t) in gs {
            let k = em.ty(&t);
            em.line(&format!("    static {}: std::cell::RefCell<{}> = std::cell::RefCell::new(Default::default());", gname(&n), k));
        }
        em.line("}");
        em.line("");
    }
    for f in &p.funcs { em.func(f); }
    if em.helpers.contains("json") { for s in &p.structs { em.struct_json(s); } }
    // con err/try, el programa va dentro de `catch_unwind` para dar el mensaje de error como spk
    em.line("fn /*sb*/() {");
    em.ind += 1;
    em.scopes.push(HashMap::new());
    em.stmts(&p.stmts);
    if em.funcs.contains_key("main") { em.line("sb_main();"); }
    em.scopes.pop();
    em.ind -= 1;
    em.line("}");
    let body_is_guarded = em.helpers.contains("err");
    em.out = em.out.replacen("fn /*sb*/()", if body_is_guarded { "fn sb_run()" } else { "fn main()" }, 1);
    if !em.errs.is_empty() {
        // los "sin tipo conocido" suelen venir de otra cosa no admitida: si hay algo más concreto, sobran
        if em.errs.iter().any(|e| !e.contains("sin tipo conocido")) { em.errs.retain(|e| !e.contains("sin tipo conocido")); }
        em.errs.dedup();
        return Err(em.errs.join("\n"));
    }

    Ok(em.assemble(p, body_is_guarded))
}

impl<'a> Em<'a> {
    fn need(&mut self, h: &'static str) {
        self.helpers.insert(h);
        match h {
            "show" => { self.need("float"); }
            "dict" => self.need("show"),
            "json" => self.need("show"),
            "xml" => self.need("json"),
            _ => {}
        }
    }

    fn assemble(&mut self, p: &Program, guarded: bool) -> Output {
        let mut head = String::from("// Generado por `spk rs`. No lo edites a mano.\n#![allow(warnings, arithmetic_overflow, unconditional_panic)]\n\n");
        let mut deps: Vec<String> = vec![];
        if !p.structs.is_empty() { self.need("show"); }
        let h = self.helpers.clone();
        if h.contains("float") { head.push_str(section("float")); }
        if h.contains("show") { head.push_str(section("show")); }
        if h.contains("dict") { head.push_str(section("dict")); }
        if h.contains("catint") { head.push_str(section("catint")); }
        if h.contains("json") {
            // el árbol JSON, el lector y el escritor son los mismos de spk
            let a = JSON_SRC.find("#[derive").unwrap_or(0);
            let b = JSON_SRC.find("// ---------- valores del lenguaje").unwrap_or(JSON_SRC.len());
            head.push_str(&format!("mod sbj {{\n    use std::rc::Rc;\n{}}}\nuse sbj::{{parse, text, JV}};\n\n", JSON_SRC[a..b].replace("\r\n", "\n")));
            head.push_str(section("jsonfn"));
        }
        if h.contains("xml") {
            let a = XML_SRC.find("struct P").unwrap_or(0);
            let src = XML_SRC[a..].replace("\r\n", "\n").replace("crate::json::", "super::sbj::");
            head.push_str(&format!("mod sbx {{\n    use super::sbj::JV;\n    use std::rc::Rc;\n{}}}\n\n", src));
            head.push_str(section("xmlfn"));
        }
        for s in ["err", "conv", "input", "random", "text", "re", "fs", "os", "time", "chrono"] {
            if h.contains(s) { head.push_str(section(s)); }
        }
        if h.contains("re") { deps.push("regex = \"1\"".into()); }
        if h.contains("chrono") { deps.push("chrono = \"0.4\"".into()); }
        let groups = self.rs_groups.clone();
        // `#@mimalloc`, salvo que un `rs{}` ya declare su propio gestor
        if crate::rs::mimalloc() && !groups.iter().any(|g| g.1.iter().any(|b| b.contains("global_allocator"))) {
            deps.push("mimalloc = \"0.1\"".into());
            head.push_str("#[global_allocator]\nstatic SB_MEMORIA: mimalloc::MiMalloc = mimalloc::MiMalloc;\n\n");
        }
        for (name, blocks, crates, _) in &groups {
            let items: Vec<String> = blocks.iter().filter(|b| items_only(b)).map(|b| dedent(b)).collect();
            if !items.is_empty() {
                if name == "rs" {
                    // el programa principal: directo en la raíz; un mismo `use` en dos bloques se escribe una vez
                    let mut uses = HashSet::new();
                    for l in items.join("\n").lines() {
                        let t = l.trim();
                        if l.starts_with("use ") && t.ends_with(';') && !uses.insert(t.to_string()) { continue; }
                        head.push_str(l);
                        head.push('\n');
                    }
                    head.push('\n');
                } else {
                    head.push_str(&format!("mod sb_rs_{} {{\n{}\n}}\n\n", id(name), items.join("\n")));
                }
            }
            for c in crates {
                let krate = |d: &str| d.split('=').next().unwrap_or("").trim().to_string();
                if !deps.iter().any(|d| krate(d) == krate(c)) { deps.push(c.clone()); }
            }
        }
        let mut code = head + &self.out;
        if guarded {
            code.push_str("\nfn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n    if let Err(e) = std::panic::catch_unwind(sb_run) {\n        eprintln!(\"Error de ejecución: {}\", sb_msg(e));\n        std::process::exit(1);\n    }\n}\n");
        }
        let ui = h.contains("ui");
        if ui {
            // la ventana necesita el hilo principal: el programa se entrega a `spk_ui::run`
            code = code.replacen("\nfn main() {", "\nfn sb_start() {", 1);
            code.push_str("\nfn main() {\n    spk_ui::run(__SB_SOURCE__, sb_start);\n}\n");
        }
        // la biblioteca hace falta con ventana y también para el sonido y el micrófono sin ella
        let lib = ui || h.contains("lib");
        if lib {
            let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/rs/ui").replace('\\', "/");
            deps.push(format!("spk_ui = {{ path = '{}' }}", dir));
        }
        Output { code, deps, ui: lib }
    }

    fn line(&mut self, s: &str) {
        if !s.is_empty() { for _ in 0..self.ind { self.out.push_str("    "); } }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn err(&mut self, what: &str) -> String {
        let m = format!("{}: {} todavía no está en el emisor de Rust", crate::modules::at(self.line_no), what);
        if !self.errs.contains(&m) { self.errs.push(m); }
        "todo!()".into()
    }

    fn find_touches(&mut self, p: &Program) {
        let mut calls: HashMap<String, HashSet<String>> = HashMap::new();
        for f in &p.funcs {
            let (mut used, mut called) = (HashSet::new(), HashSet::new());
            let mut body = f.body.clone();
            let globals = &self.globals;
            crate::hof::for_exprs(&mut body, &mut |e| match &e.k {
                EK::Var(n) if globals.contains_key(n) => { used.insert(n.clone()); }
                EK::Call(n, _) => { called.insert(n.clone()); }
                _ => {}
            });
            self.touches.insert(f.name.clone(), used);
            calls.insert(f.name.clone(), called);
        }
        loop {
            let mut changed = false;
            for (f, cs) in &calls {
                let extra: Vec<String> = cs.iter().filter_map(|c| self.touches.get(c)).flatten().cloned().collect();
                let mine = self.touches.get_mut(f).unwrap();
                for g in extra { changed |= mine.insert(g); }
            }
            if !changed { break; }
        }
    }

    fn ty(&mut self, t: &Type) -> String {
        match t {
            Type::Int => "i64".into(), Type::Float => "f64".into(), Type::Str => "String".into(), Type::Bool => "bool".into(),
            Type::Void => "()".into(),
            Type::Arr(e) => format!("Vec<{}>", self.ty(e)),
            Type::Struct(n) => type_id(n),
            Type::Dict(k, v) => { self.need("dict"); format!("SbDict<{}, {}>", self.ty(k), self.ty(v)) }
            Type::Json => { self.need("json"); "SbJ".into() }
            Type::Func(ps, r) => {
                let a: Vec<String> = ps.iter().map(|p| { let k = self.ty(p); if copy(p) { k } else { format!("&{}", k) } }).collect();
                let r = if **r == Type::Void { String::new() } else { format!(" -> {}", self.ty(r)) };
                format!("std::rc::Rc<dyn Fn({}){}>", a.join(", "), r)
            }
            Type::Any | Type::Err => self.err("un valor sin tipo conocido"),
        }
    }

    fn lookup(&self, n: &str) -> Option<&Type> { self.scopes.iter().rev().find_map(|s| s.get(n)) }
    fn is_global(&self, n: &str) -> bool { self.lookup(n).is_none() && self.globals.contains_key(n) }
    fn declare(&mut self, n: &str, t: Type) { if let Some(s) = self.scopes.last_mut() { s.insert(n.to_string(), t); } }

    fn infer(&self, e: &Expr) -> Type {
        match &e.k {
            EK::Int(_) => Type::Int, EK::Float(_) => Type::Float, EK::Str(_) => Type::Str, EK::Bool(_) => Type::Bool,
            EK::Var(n) => self.lookup(n).or_else(|| self.globals.get(n)).cloned().unwrap_or_else(|| match self.funcs.get(n.as_str()) {
                Some(f) => Type::Func(f.params.iter().map(|p| p.1.clone()).collect(), Box::new(f.ret.clone())),
                None => Type::Any,
            }),
            EK::Arr(xs) => Type::Arr(Box::new(xs.first().map(|x| self.infer(x)).unwrap_or(Type::Any))),
            EK::Un(op, a) => if op == "!" { Type::Bool } else { self.infer(a) },
            EK::Bin(op, a, b) => match op.as_str() {
                "<" | ">" | "<=" | ">=" | "==" | "!=" | "&&" | "||" => Type::Bool,
                _ => { let t = self.infer(a); if t == Type::Int && self.infer(b) == Type::Float { Type::Float } else { t } }
            },
            EK::Field(b, f) => match self.infer(b) {
                Type::Struct(s) => self.structs.get(s.as_str()).and_then(|d| d.fields.iter().find(|x| x.0 == *f)).map(|x| x.1.clone()).unwrap_or(Type::Any),
                _ => Type::Any,
            },
            EK::Index(b, _) => match self.infer(b) { Type::Arr(t) => *t, Type::Dict(_, v) => *v, Type::Str => Type::Str, Type::Json => Type::Json, _ => Type::Any },
            EK::Lit(n, _) => Type::Struct(n.clone()),
            EK::Call(n, a) => {
                if let Some(Type::Func(_, r)) = self.lookup(n) { return (**r).clone(); }
                if let Some(f) = self.funcs.get(n.as_str()) { return f.ret.clone(); }
                let first = || a.first().map(|x| self.infer(x)).unwrap_or(Type::Any);
                match n.as_str() {
                    "len" | "int" | "find" | "ord" | "random" => Type::Int,
                    "str" | "substr" | "upper" | "lower" | "trim" | "replace" | "join" | "repeat" | "chr" | "input" => Type::Str,
                    "split" => Type::Arr(Box::new(Type::Str)),
                    "contains" | "starts_with" | "ends_with" | "has" => Type::Bool,
                    "keys" => match first() { Type::Dict(k, _) => Type::Arr(k), _ => Type::Any },
                    "values" => match first() { Type::Dict(_, v) => Type::Arr(v), _ => Type::Any },
                    "get" => match first() { Type::Dict(_, v) => *v, _ => Type::Any },
                    "abs" | "push" | "remove" => first(),
                    "float" | "sqrt" => Type::Float,
                    "json.items" => Type::Arr(Box::new(Type::Json)),
                    "json.keys" => Type::Arr(Box::new(Type::Str)),
                    "json.parse" | "json.of" | "json.get" | "json.set" | "json.push" | "json.read" | "xml.parse" | "xml.read" => Type::Json,
                    "fs.read_bytes" | "time.utc" | "time.local" => Type::Arr(Box::new(Type::Int)),
                    n if UI.iter().any(|u| u.0 == n) => match UI.iter().find(|u| u.0 == n).unwrap().2 { 'i' => Type::Int, 's' => Type::Str, 'b' => Type::Bool, _ => Type::Void },
                    n => match crate::native::index(n) {
                        Some(k) => match crate::native::sig(k).1 {
                            's' => Type::Str, 'i' => Type::Int, 'f' => Type::Float, 'b' => Type::Bool, 'v' => Type::Void,
                            'a' => Type::Arr(Box::new(Type::Str)), 'l' => Type::Arr(Box::new(Type::Int)), 'j' => Type::Json,
                            _ => Type::Any,
                        },
                        None => Type::Any,
                    },
                }
            }
            EK::Dict(ps) => match ps.first() { Some((k, v)) => Type::Dict(Box::new(self.infer(k)), Box::new(self.infer(v))), None => Type::Any },
            EK::Bind(n, caps) => match self.funcs.get(n.as_str()) {
                Some(f) => Type::Func(f.params.iter().skip(caps.len()).map(|p| p.1.clone()).collect(), Box::new(f.ret.clone())),
                None => Type::Any,
            },
        }
    }

    // ---- lugares y valores ----

    /// índice como `usize` (un negativo da la vuelta y falla en la comprobación de límites)
    fn index(&mut self, i: &Expr) -> String {
        match i.k { EK::Int(n) if n >= 0 => n.to_string(), _ => format!("({}) as usize", self.ex(i)) }
    }

    /// `.campo[i]...` desde la raíz de un lugar; con `pre`, los índices se calculan antes en temporales.
    /// `mutable` decide entre `at_mut` y `at` al pasar por un diccionario.
    fn path(&mut self, e: &Expr, pre: &mut Option<String>, mutable: bool) -> String {
        match &e.k {
            EK::Field(b, f) => { let b = self.path(b, pre, mutable); format!("{}.{}", b, id(f)) }
            EK::Index(b, i) => {
                let bt = self.infer(b);
                if bt == Type::Str { return self.err("indexar un string dentro de otro lugar"); }
                if bt == Type::Json { return self.err("modificar un json por índice"); }
                let dict = matches!(bt, Type::Dict(..));
                let b = self.path(b, pre, mutable);
                let mut ix = if dict { self.ex(i) } else { self.index(i) };
                if let Some(p) = pre {
                    if !matches!(i.k, EK::Int(n) if n >= 0) {
                        self.uid += 1;
                        let t = format!("sb_i{}", self.uid);
                        p.push_str(&format!("let {} = {}; ", t, ix));
                        ix = t;
                    }
                }
                // una variable local como clave se presta: no hace falta copiarla
                let key = match &i.k {
                    EK::Var(n) if dict && pre.is_none() && !self.is_global(n) => self.borrow(i),
                    _ => format!("&{}", ix),
                };
                if dict { format!("{}.{}({})", b, if mutable { "at_mut" } else { "at" }, key) } else { format!("{}[{}]", b, ix) }
            }
            _ => String::new(),
        }
    }

    /// expresión que sirve de base para un método o un `&`, sin clonar (salvo que no sea un lugar)
    fn place(&mut self, e: &Expr) -> String { self.place_as(e, false) }

    fn place_as(&mut self, e: &Expr, mutable: bool) -> String {
        match root(e) {
            Some(r) if !self.is_global(r) && self.lookup(r).is_some() && !self.through_str(e) => {
                let base = id(r);
                let base = if self.mutref.contains(r) && matches!(e.k, EK::Var(_)) { format!("(*{})", base) } else { base };
                format!("{}{}", base, self.path(e, &mut None, mutable))
            }
            _ => self.ex(e),
        }
    }

    /// el lugar pasa por un índice que no se puede prestar (string o json)
    fn through_str(&self, e: &Expr) -> bool {
        match &e.k { EK::Index(b, _) => matches!(self.infer(b), Type::Str | Type::Json) || self.through_str(b), EK::Field(b, _) => self.through_str(b), _ => false }
    }

    /// `&T` del valor
    fn borrow(&mut self, e: &Expr) -> String {
        if let EK::Var(n) = &e.k {
            if self.lookup(n).is_some() {
                if self.borrowed.contains(n) { return id(n); }
                if self.mutref.contains(n) { return format!("&*{}", id(n)); }
            }
        }
        // `d[k]` de un diccionario local ya es una referencia (`at` devuelve `&V`): otro `&` daría `&&V`
        if let EK::Index(b, _) = &e.k {
            if matches!(self.infer(b), Type::Dict(..)) && root(e).is_some_and(|r| !self.is_global(r) && self.lookup(r).is_some()) && !self.through_str(e) {
                return self.place(e);
            }
        }
        format!("&{}", self.place(e))
    }

    /// valor propio (lo que se guarda, se devuelve o se opera)
    fn ex(&mut self, e: &Expr) -> String {
        match &e.k {
            EK::Int(i) => if *i == i64::MIN { "i64::MIN".into() } else { format!("{}i64", i) },
            EK::Float(f) => if f.is_finite() { format!("{:?}f64", f) } else if f.is_nan() { "f64::NAN".into() } else if *f > 0.0 { "f64::INFINITY".into() } else { "f64::NEG_INFINITY".into() },
            EK::Bool(b) => b.to_string(),
            EK::Str(s) => format!("String::from(\"{}\")", esc(s, false)),
            EK::Var(n) => {
                if self.lookup(n).is_none() {
                    return match self.globals.get(n) {
                        Some(t) if copy(t) => format!("{}.with(|g| *g.borrow())", gname(n)),
                        Some(_) => format!("{}.with(|g| g.borrow().clone())", gname(n)),
                        None => match self.funcs.get(n.as_str()).copied() {
                            Some(f) => { let t = self.ty(&self.infer(e)); format!("{{ let sb_f: {} = std::rc::Rc::new({}); sb_f }}", t, id(&f.name)) }
                            None => self.err(&format!("la variable '{}'", n)),
                        },
                    };
                }
                let t = self.lookup(n).cloned().unwrap_or(Type::Any);
                if self.mutref.contains(n) { format!("(*{}).clone()", id(n)) } else if copy(&t) || (self.movable.contains(n) && !self.borrowed.contains(n)) { id(n) } else { format!("{}.clone()", id(n)) }
            }
            EK::Field(..) | EK::Index(..) => {
                if let EK::Index(b, i) = &e.k {
                    if self.infer(b) == Type::Json {
                        let (ti, j) = (self.infer(i), self.borrow(b));
                        return if ti == Type::Str { let k = self.borrow(i); format!("sb_jkey({}, {})", j, k) } else { let k = self.ex(i); format!("sb_jidx({}, {})", j, k) };
                    }
                    if self.infer(b) == Type::Str {
                        self.need("conv");
                        let (s, i) = (self.borrow(b), self.ex(i));
                        return format!("sb_char_at({}, {})", s, i);
                    }
                }
                // `d.at(k)` devuelve una referencia: hay que clonar aunque el valor sea int
                let from_dict = matches!(&e.k, EK::Index(b, _) if matches!(self.infer(b), Type::Dict(..)));
                let clone = if copy(&self.infer(e)) && !from_dict { "" } else { ".clone()" };
                match root(e) {
                    Some(r) if self.is_global(r) => {
                        let mut pre = Some(String::new());
                        let path = self.path(e, &mut pre, false);
                        let (pre, g) = (pre.unwrap(), gname(r));
                        let read = format!("{}.with(|g| g.borrow(){}{})", g, path, clone);
                        if pre.is_empty() { read } else { format!("{{ {}{} }}", pre, read) }
                    }
                    Some(_) if !self.through_str(e) => format!("{}{}", self.place(e), clone),
                    Some(_) => match &e.k {
                        EK::Field(b, f) => { let b = self.ex(b); format!("{}.{}", b, id(f)) }
                        _ => self.err("este acceso"),
                    },
                    None => match &e.k {
                        EK::Field(b, f) => { let b = self.ex(b); format!("{}.{}", b, id(f)) }
                        EK::Index(b, i) => { let (b, i) = (self.ex(b), self.index(i)); format!("{}[{}]{}", b, i, clone) }
                        _ => unreachable!(),
                    },
                }
            }
            EK::Un(op, a) => { let a = self.ex(a); format!("{}({})", if op == "!" { "!" } else { "-" }, a) }
            EK::Bin(op, a, b) => self.bin(e, op, a, b),
            EK::Call(n, a) => self.call(n, a),
            EK::Arr(xs) => { let v: Vec<String> = xs.iter().map(|x| self.ex(x)).collect(); format!("vec![{}]", v.join(", ")) }
            EK::Lit(n, fs) => {
                let v: Vec<String> = fs.iter().map(|(f, x)| { let x = self.ex(x); format!("{}: {}", id(f), x) }).collect();
                format!("{} {{ {} }}", type_id(n), v.join(", "))
            }
            EK::Dict(ps) => {
                self.need("dict");
                let v: Vec<String> = ps.iter().map(|(k, x)| { let k = self.ex(k); let x = self.ex(x); format!("({}, {})", k, x) }).collect();
                format!("SbDict::from(vec![{}])", v.join(", "))
            }
            EK::Bind(n, caps) => {
                let Some(f) = self.funcs.get(n.as_str()).copied() else { return self.err("esta función anónima"); };
                let ty = self.ty(&self.infer(e));
                let mut pre = String::new();
                let mut args = vec![];
                for (i, c) in caps.iter().enumerate() {
                    self.uid += 1;
                    let v = self.ex(c);
                    pre.push_str(&format!("let sb_c{} = {}; ", self.uid, v));
                    args.push(if copy(&f.params[i].1) { format!("sb_c{}", self.uid) } else { format!("&sb_c{}", self.uid) });
                }
                let mut decl = vec![];
                for (i, (_, t)) in f.params.iter().enumerate().skip(caps.len()) {
                    let k = self.ty(t);
                    decl.push(format!("sb_p{}: {}{}", i, if copy(t) { "" } else { "&" }, k));
                    args.push(format!("sb_p{}", i));
                }
                format!("{{ {}let sb_f: {} = std::rc::Rc::new(move |{}| {}({})); sb_f }}", pre, ty, decl.join(", "), id(&f.name), args.join(", "))
            }
        }
    }

    /// trozos de una concatenación de strings como formato y argumentos de `format!`
    fn pieces(&mut self, e: &Expr, fmt: &mut String, args: &mut Vec<String>) {
        match &e.k {
            EK::Bin(op, a, b) if op == "+" && self.infer(e) == Type::Str => { self.pieces(a, fmt, args); self.pieces(b, fmt, args); }
            EK::Str(s) => fmt.push_str(&esc(s, true)),
            EK::Call(n, a) if n == "str" && a.len() == 1 && !self.funcs.contains_key("str") => { let v = self.shown(&a[0]); fmt.push_str("{}"); args.push(v); }
            _ => { let v = self.shown(e); fmt.push_str("{}"); args.push(v); }
        }
    }

    /// expresión `Display` que se escribe igual que en el intérprete
    fn shown(&mut self, e: &Expr) -> String {
        match self.infer(e) {
            Type::Int | Type::Bool => self.ex(e),
            Type::Str => match &e.k { EK::Str(s) => format!("\"{}\"", esc(s, false)), _ => self.place(e) },
            Type::Float => { self.need("float"); let v = self.ex(e); format!("sb_float({})", v) }
            Type::Arr(_) | Type::Struct(_) | Type::Dict(..) | Type::Json => { self.need("show"); let v = self.place(e); format!("{}.show()", v) }
            Type::Func(..) => "\"<fn>\"".into(),
            t => { self.ex(e); self.ty(&t) }
        }
    }

    fn bin(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> String {
        let (ta, tb) = (self.infer(a), self.infer(b));
        // texto + str(int): sin pasar por `format!`
        if op == "+" && self.infer(e) == Type::Str && ta == Type::Str && !matches!(a.k, EK::Bin(..)) {
            if let EK::Call(n, args) = &b.k {
                if n == "str" && args.len() == 1 && !self.funcs.contains_key("str") && self.infer(&args[0]) == Type::Int {
                    self.need("catint");
                    let x = match &a.k { EK::Str(s) => format!("\"{}\"", esc(s, false)), _ => self.borrow(a) };
                    return format!("sb_cat_int({}, {})", x, self.ex(&args[0]));
                }
            }
        }
        if op == "+" && self.infer(e) == Type::Str {
            let (mut fmt, mut args) = (String::new(), vec![]);
            self.pieces(e, &mut fmt, &mut args);
            return format!("format!(\"{}\"{})", fmt, args.iter().map(|a| format!(", {}", a)).collect::<String>());
        }
        let cmp = matches!(op, "<" | ">" | "<=" | ">=" | "==" | "!=");
        if cmp && !(copy(&ta) && copy(&tb)) {
            let (x, y) = (self.borrow(a), self.borrow(b));
            return format!("({} {} {})", x, op, y);
        }
        if matches!(ta, Type::Arr(_)) || matches!(tb, Type::Arr(_)) { return self.err("la operación entre arrays"); }
        let (mut x, mut y) = (self.ex(a), self.ex(b));
        if ta == Type::Int && tb == Type::Float { x = format!("({} as f64)", x); }
        if tb == Type::Int && ta == Type::Float { y = format!("({} as f64)", y); }
        format!("({} {} {})", x, op, y)
    }

    fn call(&mut self, n: &str, a: &[Expr]) -> String {
        if let Some(Type::Func(ps, _)) = self.lookup(n).cloned() {
            let args: Vec<String> = a.iter().zip(&ps).map(|(x, t)| if copy(t) { self.ex(x) } else { self.borrow(x) }).collect();
            return format!("{}({})", id(n), args.join(", "));
        }
        if self.globals.contains_key(n) { return self.err("llamar a una función guardada en una global"); }
        if let Some(f) = self.funcs.get(n).copied() { return self.user_call(f, a); }
        let t0 = a.first().map(|x| self.infer(x)).unwrap_or(Type::Void);
        match (n, a.len()) {
            ("__native", _) => self.err("un bloque `js{}`, `kt{}` o `html{}`"),
            ("has", 2) => { let (d, k) = (self.place(&a[0]), self.borrow(&a[1])); format!("{}.has({})", d, k) }
            ("get", 3) => { let (d, k, x) = (self.place(&a[0]), self.borrow(&a[1]), self.ex(&a[2])); format!("{}.get({}, {})", d, k, x) }
            ("keys" | "values", 1) => { let d = self.place(&a[0]); format!("{}.{}()", d, n) }
            ("remove", 2) => { let (d, k) = (self.ex(&a[0]), self.ex(&a[1])); format!("{{ let mut sb_d = {}; sb_d.remove(&{}); sb_d }}", d, k) }
            ("random", 1) => { self.need("random"); let v = self.ex(&a[0]); format!("sb_random({})", v) }
            ("input", 0 | 1) => { self.need("input"); let v = match a.first() { Some(x) => self.borrow(x), None => "\"\"".into() }; format!("sb_input({})", v) }
            ("print", _) => {
                let (mut fmt, mut args) = (vec![], String::new());
                for x in a {
                    if let EK::Str(s) = &x.k { fmt.push(esc(s, true)); continue; }
                    fmt.push("{}".to_string());
                    let v = self.shown(x);
                    args.push_str(&format!(", {}", v));
                }
                format!("println!(\"{}\"{})", fmt.join(" "), args)
            }
            ("len", 1) => match (&t0, root(&a[0])) {
                (Type::Json, _) => { self.need("json"); let j = self.borrow(&a[0]); format!("sb_json_len({})", j) }
                (Type::Str, _) => { let s = self.place(&a[0]); format!("({}.chars().count() as i64)", s) }
                (Type::Arr(_) | Type::Dict(..), Some(r)) if self.is_global(r) => {
                    let mut pre = Some(String::new());
                    let path = self.path(&a[0], &mut pre, false);
                    format!("{{ {}{}.with(|g| g.borrow(){}.len() as i64) }}", pre.unwrap(), gname(r), path)
                }
                (Type::Arr(_) | Type::Dict(..), _) => { let s = self.place(&a[0]); format!("({}.len() as i64)", s) }
                _ => self.err("len de este tipo"),
            },
            ("push", 2) => { let (v, x) = (self.ex(&a[0]), self.ex(&a[1])); format!("{{ let mut sb_v = {}; sb_v.push({}); sb_v }}", v, x) }
            ("str", 1) => { let v = self.shown(&a[0]); if t0 == Type::Str { self.ex(&a[0]) } else { format!("{}.to_string()", v) } }
            ("int", 1) | ("float", 1) => {
                let k = if n == "int" { "i64" } else { "f64" };
                if t0 == Type::Str { self.need("conv"); let s = self.borrow(&a[0]); format!("{}({})", if n == "int" { "sb_int" } else { "sb_to_float" }, s) }
                else { let v = self.ex(&a[0]); if t0 == Type::Bool && n == "float" { format!("(({}) as i64 as f64)", v) } else { format!("(({}) as {})", v, k) } }
            }
            ("sqrt", 1) | ("abs", 1) => { let v = self.ex(&a[0]); format!("({}).{}()", v, n) }
            ("upper", 1) => { let s = self.place(&a[0]); format!("{}.to_uppercase()", s) }
            ("lower", 1) => { let s = self.place(&a[0]); format!("{}.to_lowercase()", s) }
            ("trim", 1) => { let s = self.place(&a[0]); format!("{}.trim().to_string()", s) }
            ("contains", 2) | ("starts_with", 2) | ("ends_with", 2) if t0 == Type::Str => {
                let (s, x) = (self.place(&a[0]), self.borrow(&a[1]));
                format!("{}.{}(({}).as_str())", s, n, x)
            }
            ("replace", 3) => { let (s, x, y) = (self.place(&a[0]), self.borrow(&a[1]), self.borrow(&a[2])); format!("{}.replace(({}).as_str(), ({}).as_str())", s, x, y) }
            ("repeat", 2) => { let (s, k) = (self.place(&a[0]), self.ex(&a[1])); format!("{}.repeat(({}).max(0) as usize)", s, k) }
            ("substr", 3) => {
                let (s, i, k) = (self.place(&a[0]), self.ex(&a[1]), self.ex(&a[2]));
                format!("{}.chars().skip(({}).max(0) as usize).take(({}).max(0) as usize).collect::<String>()", s, i, k)
            }
            ("find", 2) if t0 == Type::Str => {
                let (s, x) = (self.place(&a[0]), self.borrow(&a[1]));
                format!("{{ let sb_s = &{}; sb_s.find(({}).as_str()).map(|p| sb_s[..p].chars().count() as i64).unwrap_or(-1) }}", s, x)
            }
            ("split", 2) => {
                let (s, x) = (self.place(&a[0]), self.borrow(&a[1]));
                format!("{{ let sb_sep: &str = {}; if sb_sep.is_empty() {{ {}.chars().map(|c| c.to_string()).collect::<Vec<String>>() }} else {{ {}.split(sb_sep).map(|p| p.to_string()).collect() }} }}", x, s, s)
            }
            ("join", 2) if t0 == Type::Arr(Box::new(Type::Str)) => { let (s, x) = (self.place(&a[0]), self.borrow(&a[1])); format!("{}.join(({}).as_str())", s, x) }
            ("chr", 1) => { self.need("conv"); let v = self.ex(&a[0]); format!("sb_chr({})", v) }
            ("ord", 1) => { self.need("conv"); let s = self.borrow(&a[0]); format!("sb_ord({})", s) }
            ("math.sqrt" | "math.sin" | "math.cos" | "math.tan" | "math.asin" | "math.acos" | "math.atan" | "math.exp" | "math.floor" | "math.ceil" | "math.round" | "math.trunc" | "math.cbrt" | "math.log2" | "math.log10" | "math.log" | "math.abs", 1) => {
                let v = self.ex(&a[0]);
                let v = if t0 == Type::Int { format!("({} as f64)", v) } else { v };
                let m = if n == "math.log" { "ln" } else { &n[5..] };
                format!("({}).{}()", v, m)
            }
            ("math.pow" | "math.atan2" | "math.min" | "math.max" | "math.hypot", 2) => {
                let (mut x, mut y) = (self.ex(&a[0]), self.ex(&a[1]));
                let t1 = self.infer(&a[1]);
                if t0 == Type::Int { x = format!("({} as f64)", x); }
                if t1 == Type::Int { y = format!("({} as f64)", y); }
                let m = if n == "math.pow" { "powf" } else { &n[5..] };
                format!("({}).{}({})", x, m, y)
            }
            _ if n.starts_with("rs.") => self.rs_call(&n[3..], a),
            _ if UI.iter().any(|u| u.0 == n) => self.ui_call(n, a),
            _ => self.native(n, a),
        }
    }

    /// ventana y dibujo: lo hace la biblioteca `spk_ui` (el mismo código que `spk run`)
    fn ui_call(&mut self, n: &str, a: &[Expr]) -> String {
        let Some(&(_, params, ret)) = UI.iter().find(|u| u.0 == n) else { return self.err(&format!("la función '{}'", n)); };
        self.need("ui");
        let args: Vec<String> = a.iter().zip(params.chars()).map(|(x, k)| match k {
            's' => format!("spk_ui::A::S(&{})", self.borrow(x)),
            'b' => format!("spk_ui::A::B({})", self.ex(x)),
            _ => format!("spk_ui::A::I({})", self.ex(x)),
        }).collect();
        format!("spk_ui::{}(\"{}\", &[{}])", ret, n, args.join(", "))
    }

    /// `mix`, micrófono, `ui.pixels`, `net`, `sql`, `storage` y `fs.write_png`: también en `spk_ui`, con la firma de `native.rs`
    fn lib_call(&mut self, n: &str, a: &[Expr]) -> String {
        let Some(k) = crate::native::index(n) else { return self.err(&format!("la función '{}'", n)); };
        self.need("lib");
        let (params, ret) = crate::native::sig(k);
        let args: Vec<String> = a.iter().zip(params.chars()).map(|(x, p)| match p {
            's' => format!("spk_ui::A::S(&{})", self.borrow(x)),
            'l' => format!("spk_ui::A::L(&{})", self.borrow(x)),
            'a' => format!("spk_ui::A::T(&{})", self.borrow(x)),
            'b' => format!("spk_ui::A::B({})", self.ex(x)),
            'f' | 'n' => format!("spk_ui::A::F(({}) as f64)", self.ex(x)),
            _ => format!("spk_ui::A::I({})", self.ex(x)),
        }).collect();
        let f = match ret { 'i' => "ni", 'f' => "nf", 'b' => "nb", 's' => "ns", 'l' => "nl", 'a' => "nt", _ => "nv" };
        format!("spk_ui::{}(\"{}\", &[{}])", f, n, args.join(", "))
    }

    /// función de `rs{}`: `grupo.nombre`
    fn rs_call(&mut self, full: &str, a: &[Expr]) -> String {
        let Some((group, f)) = full.rsplit_once('.') else { return self.err("esta función de rs{}"); };
        let Some((_, blocks, _, _)) = self.rs_groups.iter().find(|g| g.0 == group) else { return self.err("esta función de rs{}"); };
        // qué parámetros son `&str`: se mira la firma escrita en el bloque
        let src = blocks.join("\n");
        let params: Vec<bool> = src.split_once(&format!("fn {}(", f)).and_then(|(_, r)| r.split_once(')')).map(|(p, _)| p.split(',').map(|x| x.contains("&str")).collect()).unwrap_or_default();
        self.need("rs");
        let args: Vec<String> = a.iter().enumerate().map(|(i, x)| if params.get(i) == Some(&true) { self.borrow(x) } else { self.ex(x) }).collect();
        let path = if group == "rs" { "crate".to_string() } else { format!("sb_rs_{}", id(group)) };
        format!("{}::{}({})", path, f, args.join(", "))
    }

    /// funciones de los módulos: las que tienen versión `sb_<módulo>_<nombre>` en `rs/runtime.rs`
    fn native(&mut self, n: &str, a: &[Expr]) -> String {
        if n == "err.fail" && a.len() == 1 { self.need("err"); let m = self.borrow(&a[0]); return format!("sb_err_fail({})", m); }
        const LIB: [&str; 6] = ["mix.", "audio.", "net.", "sql.", "local_storage.", "session_storage."];
        if n == "ui.pixels" || n == "fs.write_png" || LIB.iter().any(|m| n.starts_with(m)) { return self.lib_call(n, a); }
        let name = format!("sb_{}", n.replace('.', "_"));
        let found = ["jsonfn", "xmlfn", "text", "re", "fs", "os", "time", "chrono"].iter().find(|s| {
            let src = section(s);
            src.contains(&format!("fn {}(", name)) || src.contains(&format!("fn {}<", name))
        }).copied();
        let (Some(sec), Some(k)) = (found, crate::native::index(n)) else { return self.err(&format!("la función '{}'", n)); };
        match sec {
            "jsonfn" => self.need("json"),
            "xmlfn" => self.need("xml"),
            "chrono" => { self.need("chrono"); }
            "re" => self.need("re"),
            "text" => self.need("text"),
            "fs" => self.need("fs"),
            "os" => self.need("os"),
            _ => self.need("time"),
        }
        let kinds: Vec<char> = crate::native::sig(k).0.chars().collect();
        let args: Vec<String> = a.iter().enumerate().map(|(i, x)| {
            let t = self.infer(x);
            if copy(&t) {
                let v = self.ex(x);
                let v = if t == Type::Int && matches!(kinds.get(i), Some('n' | 'f')) { format!("({} as f64)", v) } else { v };
                // json.encode(x) y compañía reciben cualquier valor por referencia
                if sec == "jsonfn" && (n == "json.encode" || n == "json.pretty" || n == "json.of" || n == "json.write") { format!("&{}", v) } else { v }
            } else { self.borrow(x) }
        }).collect();
        format!("{}({})", name, args.join(", "))
    }

    fn user_call(&mut self, f: &'a FuncDef, a: &[Expr]) -> String {
        let is_ref: Vec<bool> = f.params.iter().map(|(n, _)| f.refs.contains(n)).collect();
        let any_ref = is_ref.iter().any(|x| *x);
        let (mut pre, mut post, mut args) = (String::new(), String::new(), vec![]);
        // primero los argumentos normales: si hay `ref`, se calculan antes de tomar el `&mut`
        let ref_roots: Vec<Option<&str>> = a.iter().zip(&is_ref).map(|(x, r)| if *r { root(x) } else { None }).collect();
        for (i, x) in a.iter().enumerate() {
            let t = &f.params[i].1;
            if is_ref[i] { args.push(String::new()); continue; }
            let shares = ref_roots.iter().flatten().any(|r| mentions(x, r));
            let v = if copy(t) || shares { self.ex(x) } else { self.borrow(x) };
            if any_ref {
                self.uid += 1;
                let tmp = format!("sb_a{}", self.uid);
                pre.push_str(&format!("let {} = {}; ", tmp, v));
                args.push(if !copy(t) && shares { format!("&{}", tmp) } else { tmp });
            } else {
                args.push(v);
            }
        }
        let mut seen: Vec<&Expr> = vec![];
        for (i, x) in a.iter().enumerate() {
            if !is_ref[i] { continue; }
            let Some(r) = root(x) else { args[i] = { let v = self.ex(x); format!("&mut {}", v) }; continue; };
            // dos campos distintos de la misma variable se pueden prestar a la vez
            if seen.iter().any(|y| !disjoint(x, y)) { return self.err("pasar dos partes de la misma variable a parámetros ref"); }
            seen.push(x);
            if self.is_global(r) {
                if self.touches.get(&f.name).is_some_and(|g| g.contains(r)) {
                    return self.err(&format!("pasar la global '{}' como ref a una función que también la usa", r));
                }
                // copia, llamada y vuelta a guardar
                self.uid += 1;
                let tmp = format!("sb_g{}", self.uid);
                let mut ix = Some(String::new());
                let path = self.path(x, &mut ix, false);
                let path_mut = self.path(x, &mut None, true);
                let ix = ix.unwrap();
                let ix_used = !ix.is_empty();
                pre.push_str(&ix);
                pre.push_str(&format!("let mut {} = {}.with(|g| g.borrow(){}.clone()); ", tmp, gname(r), path));
                let dst = if path.is_empty() { "*g.borrow_mut()".to_string() } else { format!("g.borrow_mut(){}", if ix_used { path.clone() } else { path_mut }) };
                post.push_str(&format!("{}.with(|g| {} = {}); ", gname(r), dst, tmp));
                args[i] = format!("&mut {}", tmp);
            } else {
                let whole_ref = matches!(&x.k, EK::Var(n) if self.mutref.contains(n));
                args[i] = if whole_ref { format!("&mut *{}", id(r)) } else { let p = self.place_as(x, true); format!("&mut {}", p) };
            }
        }
        let call = format!("{}({})", id(&f.name), args.join(", "));
        if pre.is_empty() && post.is_empty() { call }
        else if post.is_empty() { format!("{{ {}{} }}", pre, call) }
        else { format!("{{ {}let sb_r = {}; {}sb_r }}", pre, call, post) }
    }

    // ---- sentencias ----

    fn strukt(&mut self, s: &StructDef) {
        let n = type_id(&s.name);
        let has_fn = s.fields.iter().any(|(_, t)| format!("{}", t).contains("fn("));
        self.line(if has_fn { "#[derive(Clone)]" } else { "#[derive(Clone, Default, PartialEq)]" });
        self.line(&format!("struct {} {{", n));
        for (f, t) in &s.fields { let k = self.ty(t); self.line(&format!("    {}: {},", id(f), k)); }
        self.line("}");
        let fmt: Vec<String> = s.fields.iter().map(|(f, _)| format!("{}: {{}}", f)).collect();
        let args: String = s.fields.iter().map(|(f, t)| if matches!(t, Type::Func(..)) { ", \"<fn>\"".to_string() } else { format!(", self.{}.show()", id(f)) }).collect();
        self.line(&format!("impl SbShow for {} {{", n));
        self.line(&format!("    fn show(&self) -> String {{ format!(\"{} {{{{ {} }}}}\"{}) }}", s.name, fmt.join(", "), args));
        self.line("}");
        self.line("");
    }

    fn struct_json(&mut self, s: &StructDef) {
        if s.fields.iter().any(|(_, t)| format!("{}", t).contains("fn(")) { return; }
        let f: Vec<String> = s.fields.iter().map(|(f, _)| format!("(\"{}\".to_string(), SbJ::new(self.{}.to_j()))", f, id(f))).collect();
        self.line(&format!("impl SbToJson for {} {{ fn to_j(&self) -> JV {{ JV::Obj(vec![{}]) }} }}", type_id(&s.name), f.join(", ")));
    }

    fn func(&mut self, f: &FuncDef) {
        self.line_no = f.line;
        self.ret = f.ret.clone();
        self.borrowed.clear();
        self.mutref.clear();
        let mut sc = HashMap::new();
        let mut ps = vec![];
        for (n, t) in &f.params {
            sc.insert(n.clone(), t.clone());
            let k = self.ty(t);
            let k = if f.refs.contains(n) { self.mutref.insert(n.clone()); format!("&mut {}", k) }
                else if !copy(t) { self.borrowed.insert(n.clone()); format!("&{}", k) }
                else { k };
            ps.push(format!("{}: {}", id(n), k));
        }
        let ret = if f.ret == Type::Void { String::new() } else { format!(" -> {}", self.ty(&f.ret)) };
        let mut name = id(&f.name);
        if f.memo {
            // envoltorio con caché; el cuerpo queda en `<nombre>_sin_memo`
            let args: Vec<String> = f.params.iter().map(|(n, _)| id(n)).collect();
            let key = format!("({},)", args.join(", "));
            let kt = format!("({})", "i64,".repeat(args.len()));
            self.line(&format!("fn {}({}){} {{", name, ps.join(", "), ret));
            self.line(&format!("    thread_local! {{ static M: std::cell::RefCell<std::collections::HashMap<{}, i64>> = std::cell::RefCell::new(Default::default()); }}", kt));
            self.line(&format!("    if let Some(v) = M.with(|m| m.borrow().get(&{}).copied()) {{ return v; }}", key));
            self.line(&format!("    let r = {}_sin_memo({});", name, args.join(", ")));
            self.line(&format!("    M.with(|m| m.borrow_mut().insert({}, r));", key));
            self.line("    r");
            self.line("}");
            name = format!("{}_sin_memo", name);
        }
        self.line(&format!("fn {}({}){} {{", name, ps.join(", "), ret));
        self.ind += 1;
        self.scopes.push(sc);
        self.stmts(&f.body);
        if f.ret != Type::Void && !matches!(f.body.last(), Some(Stmt::Return(..))) { self.line("panic!(\"la función no devuelve ningún valor\")"); }
        self.scopes.pop();
        self.ind -= 1;
        self.line("}");
        self.line("");
        self.borrowed.clear();
        self.mutref.clear();
        self.ret = Type::Void;
    }

    fn block(&mut self, b: &[Stmt]) { self.block_with(b, None) }

    /// `var_bucle`: la variable de un `for`, que es nueva en cada vuelta
    fn block_with(&mut self, b: &[Stmt], var_bucle: Option<&str>) {
        self.ind += 1;
        self.scopes.push(HashMap::new());
        self.loop_var = var_bucle.map(String::from);
        self.stmts(b);
        self.scopes.pop();
        self.ind -= 1;
    }

    /// Traduce un bloque. Una variable declarada en él se mueve (sin clonar) en su último uso:
    /// una sentencia sencilla que la nombra una sola vez y detrás de la cual no vuelve a aparecer.
    fn stmts(&mut self, b: &[Stmt]) {
        let mut locales: Vec<String> = self.loop_var.take().into_iter().collect();
        // los bloques `rs{}` ven las variables por su nombre: ahí no se mueve nada
        let txt: Vec<String> = b.iter().map(|s| format!("{:?}", s)).collect();
        let nativo = txt.iter().any(|t| t.contains("__native"));
        for (i, s) in b.iter().enumerate() {
            let sencilla = matches!(s, Stmt::Let { .. } | Stmt::Assign { .. } | Stmt::Expr(_)) && !txt[i].contains("Bind(");
            self.movable = if nativo || !sencilla { Default::default() } else {
                locales.iter().filter(|n| {
                    let n_q = format!("\"{}\"", n);
                    txt[i].matches(&n_q).count() == 1 && !txt[i + 1..].iter().any(|t| t.contains(&n_q))
                }).cloned().collect()
            };
            self.stmt(s);
            self.movable.clear();
            if let Stmt::Let { name, global: false, .. } = s { locales.push(name.clone()); }
        }
    }

    /// guarda `val` (una expresión ya traducida) en el lugar `target`; `op` es `=`, `+=`...
    fn assign(&mut self, target: &Expr, op: &str, val: String, needs_tmp: bool) {
        let Some(r) = root(target) else { self.err("asignar a esa expresión"); return; };
        let r = r.to_string();
        // `d[k] = v` inserta la clave si no existe
        if let EK::Index(b, i) = &target.k {
            if op == "=" && matches!(self.infer(b), Type::Dict(..)) {
                let k = self.ex(i);
                if self.is_global(&r) {
                    let mut ix = Some(String::new());
                    let path = self.path(b, &mut ix, true);
                    self.line(&format!("{{ let sb_v = {}; let sb_k = {}; {}{}.with(|g| g.borrow_mut(){}.set(sb_k, sb_v)); }}", val, k, ix.unwrap(), gname(&r), path));
                } else {
                    let p = self.place_as(b, true);
                    self.line(&format!("{{ let sb_v = {}; let sb_k = {}; {}.set(sb_k, sb_v); }}", val, k, p));
                }
                return;
            }
        }
        // `d[k] += v`: `at_mut` devuelve `&mut V`
        let deref = matches!(&target.k, EK::Index(b, _) if matches!(self.infer(b), Type::Dict(..)));
        if self.is_global(&r) {
            let mut ix = Some(String::new());
            let path = self.path(target, &mut ix, true);
            let dst = if path.is_empty() { "*g.borrow_mut()".to_string() } else { format!("{}g.borrow_mut(){}", if deref { "*" } else { "" }, path) };
            self.line(&format!("{{ let sb_v = {}; {}{}.with(|g| {} {} sb_v); }}", val, ix.unwrap(), gname(&r), dst, op));
            return;
        }
        let mut ix = if needs_tmp { Some(String::new()) } else { None };
        let path = self.path(target, &mut ix, true);
        let base = if self.mutref.contains(&r) && path.is_empty() { format!("*{}", id(&r)) } else if deref { format!("*{}", id(&r)) } else { id(&r) };
        if needs_tmp { self.line(&format!("{{ let sb_v = {}; {}{}{} {} sb_v; }}", val, ix.unwrap(), base, path, op)); }
        else { self.line(&format!("{}{} {} {};", base, path, op, val)); }
    }

    /// `if has(d, k) { d[k] += v }` con d local int/float: una sola búsqueda (como en el JIT).
    fn has_add(&mut self, cond: &Expr, then: &[Stmt], els: &[Stmt]) -> bool {
        let EK::Call(f, args) = &cond.k else { return false };
        if f != "has" || args.len() != 2 || self.funcs.contains_key("has") { return false; }
        let [Stmt::Assign { target, op, value, line }] = then else { return false };
        let EK::Index(base, key) = &target.k else { return false };
        let (EK::Var(d), EK::Var(b)) = (&args[0].k, &base.k) else { return false };
        let same_key = match (&args[1].k, &key.k) { (EK::Var(x), EK::Var(y)) => x == y, (EK::Int(x), EK::Int(y)) => x == y, _ => false };
        if d != b || !same_key || op == "=" || self.is_global(d) || !matches!(value.k, EK::Var(_) | EK::Int(_) | EK::Float(_)) { return false; }
        let Type::Dict(_, vt) = self.infer(&args[0]) else { return false };
        if !matches!(*vt, Type::Int | Type::Float) { return false; }
        let dict = self.place_as(&args[0], true);
        let k = self.borrow(&args[1]);
        self.line(&format!("if let Some(sb_s) = {}.find_mut({}) {{", dict, k));
        self.line_no = *line;
        let mut v = self.ex(value);
        if *vt == Type::Float && self.infer(value) == Type::Int { v = format!("({} as f64)", v); }
        self.line(&format!("    *sb_s {} {};", op, v));
        if !els.is_empty() { self.line("} else {"); self.block(els); }
        self.line("}");
        true
    }

    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Let { line, .. } | Stmt::Assign { line, .. } | Stmt::Return(_, line) | Stmt::Break(line) | Stmt::Continue(line) => self.line_no = *line,
            Stmt::Expr(e) => self.line_no = e.line,
            Stmt::If { cond, .. } | Stmt::While { cond, .. } => self.line_no = cond.line,
            _ => {}
        }
        match s {
            // `rs{}` con sentencias: se copia aquí, y ve las variables de fuera
            Stmt::Expr(Expr { k: EK::Call(n, a), .. }) if n == "__native" && matches!(a.first(), Some(Expr { k: EK::Str(l), .. }) if l == "rs") => {
                if let Some(Expr { k: EK::Str(code), .. }) = a.get(1) {
                    if !items_only(code) {
                        for l in code.lines() { self.line(l.trim_end()); }
                        if !code.trim_end().ends_with(';') { self.line(";"); }
                    }
                }
            }
            Stmt::Let { name, ty, mutable, global, init, .. } => {
                let v = self.ex(init);
                if *global {
                    self.line(&format!("{{ let sb_v = {}; {}.with(|g| *g.borrow_mut() = sb_v); }}", v, gname(name)));
                    return;
                }
                let t = match ty { Some(t) => t.clone(), None => self.infer(init) };
                let k = self.ty(&t);
                self.line(&format!("let {}{}: {} = {};", if *mutable { "mut " } else { "" }, id(name), k, v));
                self.declare(name, t);
            }
            Stmt::Assign { target, op, value, .. } => {
                // a = push(a, x)  ->  a.push(x);  d = remove(d, k)  ->  d.remove(&k)  (también con campos: s.lista = push(s.lista, x))
                if let EK::Call(f, args) = &value.k {
                    if op == "=" && (f == "push" || f == "remove") && args.len() == 2 && !self.funcs.contains_key(f.as_str())
                        && format!("{:?}", target) == format!("{:?}", args[0]) && !self.through_str(target) {
                        let x = self.ex(&args[1]);
                        let call = |v: &str| if f == "push" { format!("push({})", v) } else { format!("remove(&{})", v) };
                        let r = root(target).unwrap_or("").to_string();
                        if self.is_global(&r) {
                            let mut ix = Some(String::new());
                            let path = self.path(target, &mut ix, true);
                            self.line(&format!("{{ let sb_v = {}; {}{}.with(|g| g.borrow_mut(){}.{}); }}", x, ix.unwrap(), gname(&r), path, call("sb_v")));
                        } else if mentions(&args[1], &r) || !matches!(target.k, EK::Var(_)) {
                            let mut ix = Some(String::new());
                            let path = self.path(target, &mut ix, true);
                            self.line(&format!("{{ let sb_v = {}; {}{}{}.{}; }}", x, ix.unwrap(), id(&r), path, call("sb_v")));
                        } else {
                            self.line(&format!("{}.{};", id(&r), call(&x)));
                        }
                        return;
                    }
                }
                let t = self.infer(target);
                let mut v = self.ex(value);
                if t == Type::Float && self.infer(value) == Type::Int { v = format!("({} as f64)", v); }
                let mut op = op.as_str();
                if op != "=" && t == Type::Str {
                    let cur = self.place(target);
                    v = format!("format!(\"{{}}{{}}\", {}, {})", cur, v);
                    op = "=";
                }
                let r = root(target).unwrap_or("").to_string();
                // si el valor o un índice leen la variable que se modifica, se calculan antes
                let needs = !matches!(target.k, EK::Var(_)) && (mentions(value, &r) || index_mentions(target, &r));
                self.assign(target, op, v, needs);
            }
            Stmt::Expr(e) => { let v = self.ex(e); self.line(&format!("{};", v)); }
            Stmt::If { cond, then, els } => {
                if self.has_add(cond, then, els) { return; }
                let c = self.ex(cond);
                self.line(&format!("if {} {{", c));
                self.block(then);
                if !els.is_empty() { self.line("} else {"); self.block(els); }
                self.line("}");
            }
            Stmt::While { cond, body } => {
                let c = self.ex(cond);
                self.line(&format!("while {} {{", c));
                self.loops += 1;
                self.block(body);
                self.loops -= 1;
                self.line("}");
            }
            Stmt::Range { var, from, to, body } => {
                let (a, b) = (self.ex(from), self.ex(to));
                self.line(&format!("for {} in ({})..({}) {{", id(var), a, b));
                self.scopes.push(HashMap::from([(var.clone(), Type::Int)]));
                self.loops += 1;
                self.block(body);
                self.loops -= 1;
                self.scopes.pop();
                self.line("}");
            }
            Stmt::Each { var, iter, body } => {
                let (et, it) = match self.infer(iter) {
                    // si el cuerpo no nombra el array, se recorre sin copiarlo entero
                    Type::Arr(t) if matches!(&iter.k, EK::Var(n) if !self.is_global(n) && !format!("{:?}", body).contains(&format!("\"{}\"", n))) => {
                        let a = self.place(iter);
                        (*t, format!("{}.iter().cloned()", a))
                    }
                    Type::Arr(t) => (*t, self.ex(iter)),
                    Type::Dict(k, _) => { let d = self.place(iter); (*k, format!("{}.keys()", d)) }
                    Type::Str => { let s = self.place(iter); (Type::Str, format!("{}.chars().map(|c| c.to_string()).collect::<Vec<String>>()", s)) }
                    _ => (Type::Any, self.err("for sobre este tipo")),
                };
                self.line(&format!("for {} in {} {{", id(var), it));
                self.scopes.push(HashMap::from([(var.clone(), et)]));
                self.loops += 1;
                self.block_with(body, Some(var));
                self.loops -= 1;
                self.scopes.pop();
                self.line("}");
            }
            Stmt::Try { body, var, handler } => self.try_stmt(body, var.as_deref(), handler),
            Stmt::Return(e, _) => match e {
                Some(e) => {
                    // una variable local que se devuelve se mueve, no hace falta clonarla
                    let v = match &e.k {
                        EK::Var(n) if self.tries.is_empty() && self.lookup(n).is_some() && !self.borrowed.contains(n) && !self.mutref.contains(n) => id(n),
                        _ => self.ex(e),
                    };
                    self.line(&if self.tries.is_empty() { format!("return {};", v) } else { format!("return SbFlow::Ret({});", v) });
                }
                None => self.line(if self.tries.is_empty() { "return;" } else { "return SbFlow::Ret(());" }),
            },
            // dentro de un try (que es un cierre), salir de un bucle de fuera se comunica con SbFlow
            Stmt::Break(_) => self.line(if self.tries.last() == Some(&self.loops) { "return SbFlow::Break;" } else { "break;" }),
            Stmt::Continue(_) => self.line(if self.tries.last() == Some(&self.loops) { "return SbFlow::Cont;" } else { "continue;" }),
        }
    }

    fn try_stmt(&mut self, body: &[Stmt], var: Option<&str>, handler: &[Stmt]) {
        self.need("err");
        let ret = self.ret.clone();
        let rt = self.ty(&ret);
        self.line(&format!("match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> SbFlow<{}> {{", rt));
        self.tries.push(self.loops);
        let mark = self.out.len();
        self.block(body);
        let inner = self.out[mark..].to_string();
        self.tries.pop();
        self.line("    SbFlow::Next");
        self.line("})) {");
        self.ind += 1;
        self.line("Ok(SbFlow::Next) => {}");
        let outer = !self.tries.is_empty();
        self.line(if outer { "Ok(SbFlow::Ret(v)) => return SbFlow::Ret(v)," } else { "Ok(SbFlow::Ret(v)) => return v," });
        let here = self.tries.last() == Some(&self.loops);
        if self.loops > 0 && inner.contains("SbFlow::Break") { self.line(if here { "Ok(SbFlow::Break) => return SbFlow::Break," } else { "Ok(SbFlow::Break) => break," }); }
        else { self.line("Ok(SbFlow::Break) => {}"); }
        if self.loops > 0 && inner.contains("SbFlow::Cont") { self.line(if here { "Ok(SbFlow::Cont) => return SbFlow::Cont," } else { "Ok(SbFlow::Cont) => continue," }); }
        else { self.line("Ok(SbFlow::Cont) => {}"); }
        self.line("Err(sb_e) => {");
        self.ind += 1;
        self.scopes.push(HashMap::new());
        if let Some(v) = var {
            self.line(&format!("let {}: String = sb_msg(sb_e);", id(v)));
            self.declare(v, Type::Str);
        }
        self.stmts(handler);
        self.scopes.pop();
        self.ind -= 1;
        self.line("}");
        self.ind -= 1;
        self.line("}");
    }
}
