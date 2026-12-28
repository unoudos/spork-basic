//! Funciones genéricas de listas (`map`, `filter`, `reduce`, `each`, `tap`, `sort`, `sort_by`, `uniq`, `join`)
//! y la lambda corta con `_` (`xs | filter(_ > 3) | map(_ * 2)`).
//!
//! spk no tiene genéricos: cada uso se **monomorfiza**. El comprobador de tipos descubre los tipos de cada llamada
//! (`Site`) y aquí se genera una función normal y tipada (`__g_N`) más, si hay lambda corta, otra `__lam_N`.
//! A partir de ahí el intérprete, el JIT y los emisores solo ven funciones corrientes.
//!   · `_` es el elemento; en `reduce` `acc` es el acumulador: `xs | reduce(0, acc + _)`.
//!   · las variables locales que usa la lambda se pasan como parámetros extra (capturas).
use crate::ast::*;
use crate::hof::for_exprs;
use std::collections::{HashMap, HashSet};

pub const GENERIC: [&str; 9] = ["map", "filter", "reduce", "each", "tap", "sort", "sort_by", "uniq", "join"];

/// Matemáticas que admiten int y float sin `import`: se genera una función tipada por llamada.
pub const NUMERIC: [&str; 5] = ["min", "max", "clamp", "sign", "lerp"];

/// posición del argumento función (si lo hay)
pub fn fnpos(base: &str) -> Option<usize> {
    match base { "map" | "filter" | "each" | "tap" | "sort_by" => Some(1), "reduce" => Some(2), _ => None }
}

#[derive(Clone, Debug)]
pub enum Mode { None, Short, Named(String), Value }

#[derive(Clone, Debug)]
pub struct Site {
    pub base: String,
    pub line: usize,
    pub elem: Type,
    /// tipo del valor inicial (`reduce`) o del separador (`join`)
    pub aux: Type,
    pub mode: Mode,
    pub caps: Vec<(String, Type)>,
    pub lam: Option<Expr>,
    pub lam_ret: Type,
    pub fty: Option<Type>,
}

pub fn split(name: &str) -> Option<(&str, usize)> {
    let (b, i) = name.split_once('#')?;
    Some((b, i.parse().ok()?))
}

fn has_placeholder(e: &Expr, reduce: bool) -> bool {
    let mut v = vec![];
    plain_vars(e, &mut v);
    v.iter().any(|n| n == "_" || (reduce && n == "acc"))
}

fn plain_vars(e: &Expr, out: &mut Vec<String>) {
    match &e.k {
        EK::Var(n) => out.push(n.clone()),
        EK::Un(_, a) | EK::Field(a, _) => plain_vars(a, out),
        EK::Bin(_, a, b) | EK::Index(a, b) => { plain_vars(a, out); plain_vars(b, out); }
        EK::Call(_, xs) | EK::Arr(xs) | EK::Bind(_, xs) => for x in xs { plain_vars(x, out); },
        EK::Lit(_, fs) => for (_, x) in fs { plain_vars(x, out); },
        EK::Dict(ps) => for (k, v) in ps { plain_vars(k, out); plain_vars(v, out); },
        _ => {}
    }
}

/// nombres que aparecen en `e` (variables y llamadas), incluidos los de las lambdas cortas de las llamadas genéricas anidadas
pub fn vars_in(e: &Expr, lams: &HashMap<usize, Expr>, out: &mut Vec<String>) {
    match &e.k {
        EK::Var(n) => out.push(n.clone()),
        EK::Un(_, a) | EK::Field(a, _) => vars_in(a, lams, out),
        EK::Bin(_, a, b) | EK::Index(a, b) => { vars_in(a, lams, out); vars_in(b, lams, out); }
        EK::Call(n, xs) => {
            out.push(n.clone());
            if let Some((base, id)) = split(n) {
                if let Some(l) = lams.get(&id) {
                    let mut inner = vec![];
                    vars_in(l, lams, &mut inner);
                    out.extend(inner.into_iter().filter(|v| v != "_" && !(base == "reduce" && v == "acc")));
                }
            }
            for x in xs { vars_in(x, lams, out); }
        }
        EK::Arr(xs) | EK::Bind(_, xs) => for x in xs { vars_in(x, lams, out); },
        EK::Lit(_, fs) => for (_, x) in fs { vars_in(x, lams, out); },
        EK::Dict(ps) => for (k, v) in ps { vars_in(k, lams, out); vars_in(v, lams, out); },
        _ => {}
    }
}

/// Numera las llamadas genéricas (`map` → `map#7`) y aparta las lambdas cortas (argumentos con `_`).
pub fn prepare(p: &mut Program) -> HashMap<usize, Expr> {
    let user: HashSet<String> = p.funcs.iter().map(|f| f.name.clone()).collect();
    let declared = crate::hof::declared(p);
    let mut lams: HashMap<usize, Expr> = HashMap::new();
    let mut next = 0usize;
    let mut f = |e: &mut Expr| {
        if let EK::Call(n, args) = &mut e.k {
            if GENERIC.contains(&n.as_str()) && !user.contains(n.as_str()) {
                next += 1;
                if let Some(i) = fnpos(n) {
                    if i < args.len() && has_placeholder(&args[i], n == "reduce") { let lam = args.remove(i); lams.insert(next, lam); }
                }
                *n = format!("{}#{}", n, next);
            } else if NUMERIC.contains(&n.as_str()) && !declared.contains(n.as_str()) {
                next += 1;
                *n = format!("{}#{}", n, next);
            }
        }
    };
    for_exprs(&mut p.stmts, &mut f);
    for fd in p.funcs.iter_mut() { for_exprs(&mut fd.body, &mut f); }
    lams
}

pub fn set_lines(ss: &mut Vec<Stmt>, line: usize) {
    for s in ss.iter_mut() {
        match s {
            Stmt::Let { line: l, .. } | Stmt::Assign { line: l, .. } => *l = line,
            Stmt::Return(_, l) | Stmt::Break(l) | Stmt::Continue(l) => *l = line,
            Stmt::If { then, els, .. } => { set_lines(then, line); set_lines(els, line); }
            Stmt::While { body, .. } | Stmt::Range { body, .. } | Stmt::Each { body, .. } => set_lines(body, line),
            Stmt::Try { body, handler, .. } => { set_lines(body, line); set_lines(handler, line); }
            Stmt::Expr(_) => {}
        }
    }
    for_exprs(ss, &mut |e: &mut Expr| e.line = line);
}

fn template(id: usize, s: &Site) -> String {
    let t = &s.elem;
    let callee = match &s.mode { Mode::Short => format!("__lam_{}", id), Mode::Named(n) => n.clone(), _ => "f_".into() };
    let mut ex = String::new();
    let mut ca = String::new();
    match &s.mode {
        Mode::Short => for (i, (_, ty)) in s.caps.iter().enumerate() { ex += &format!(", {} g{}", ty, i); ca += &format!(", g{}", i); },
        Mode::Value => if let Some(ft) = &s.fty { ex += &format!(", {} f_", ft); },
        _ => {}
    }
    let acc = if s.base == "reduce" { "acc, " } else { "" };
    let call = |arg: &str| format!("{}({}{}{})", callee, acc, arg, ca);
    let n = format!("__g_{}", id);
    if NUMERIC.contains(&s.base.as_str()) { return numeric_template(&n, s); }
    match s.base.as_str() {
        "map" => format!("func {n}([{t}] xs{ex}) -> [{u}] {{\n var [{u}] r = []\n for x in xs {{ r = push(r, {c}) }}\n return r\n}}\n", u = s.lam_ret, c = call("x")),
        "filter" => format!("func {n}([{t}] xs{ex}) -> [{t}] {{\n var [{t}] r = []\n for x in xs {{\n if {c} {{ r = push(r, x) }}\n }}\n return r\n}}\n", c = call("x")),
        "each" => format!("func {n}([{t}] xs{ex}) {{\n for x in xs {{ {c} }}\n}}\n", c = call("x")),
        "tap" => format!("func {n}([{t}] xs{ex}) -> [{t}] {{\n for x in xs {{ {c} }}\n return xs\n}}\n", c = call("x")),
        "reduce" => format!("func {n}([{t}] xs, {a} init{ex}) -> {a} {{\n var {a} acc = init\n for x in xs {{ acc = {c} }}\n return acc\n}}\n", a = s.aux, c = format!("{}(acc, x{})", callee, ca)),
        "uniq" => format!("func {n}([{t}] xs) -> [{t}] {{\n var [{t}] r = []\n for x in xs {{\n var seen = false\n for y in r {{ if y == x {{ seen = true }} }}\n if !seen {{ r = push(r, x) }}\n }}\n return r\n}}\n"),
        "join" => format!("func {n}([{t}] xs, string sep) -> string {{\n var s = \"\"\n var i = 0\n for x in xs {{\n if i > 0 {{ s = s + sep }}\n s = s + str(x)\n i = i + 1\n }}\n return s\n}}\n"),
        "sort" | "sort_by" => {
            let (kv, cmp) = if s.base == "sort" { ("v".to_string(), "r[j] > v".to_string()) } else { (format!("{}", call("v")), format!("{} > kv", call("r[j]"))) };
            let kvdef = if s.base == "sort" { String::new() } else { format!(" let kv = {}\n", kv) };
            let ex2 = if s.base == "sort" { String::new() } else { ex.clone() };
            format!("func {n}([{t}] xs{ex2}) -> [{t}] {{\n var r = xs\n var i = 1\n while i < len(r) {{\n let v = r[i]\n{kvdef} var j = i - 1\n var go = true\n while go {{\n if j < 0 {{ go = false }} else {{\n if {cmp} {{\n r[j + 1] = r[j]\n j = j - 1\n }} else {{ go = false }}\n }}\n }}\n r[j + 1] = v\n i = i + 1\n }}\n return r\n}}\n")
        }
        _ => String::new(),
    }
}

/// `s.elem` es el tipo del resultado y `s.caps` los de los argumentos.
fn numeric_template(n: &str, s: &Site) -> String {
    let r = &s.elem;
    let params: Vec<String> = s.caps.iter().map(|(a, t)| format!("{} {}", t, a)).collect();
    let v = |i: usize| if *r == Type::Float && s.caps[i].1 == Type::Int { format!("float({})", s.caps[i].0) } else { s.caps[i].0.clone() };
    let (ret, body) = match s.base.as_str() {
        "min" => (r.to_string(), format!(" let x = {}\n let y = {}\n if y < x {{ return y }}\n return x\n", v(0), v(1))),
        "max" => (r.to_string(), format!(" let x = {}\n let y = {}\n if y > x {{ return y }}\n return x\n", v(0), v(1))),
        "clamp" => (r.to_string(), format!(" let x = {}\n let lo = {}\n let hi = {}\n if x < lo {{ return lo }}\n if x > hi {{ return hi }}\n return x\n", v(0), v(1), v(2))),
        "sign" => {
            let z = if s.caps[0].1 == Type::Float { "0.0" } else { "0" };
            ("int".to_string(), format!(" if a0 > {z} {{ return 1 }}\n if a0 < {z} {{ return -1 }}\n return 0\n"))
        }
        _ => ("float".to_string(), format!(" let x = {}\n return x + ({} - x) * {}\n", v(0), v(1), v(2))),
    };
    format!("func {}({}) -> {} {{\n{}}}\n", n, params.join(", "), ret, body)
}

/// Genera las funciones de cada llamada genérica resuelta y reescribe las llamadas (`map#7(xs)` → `__g_7(xs, capturas)`).
pub fn resolve(p: &mut Program, sites: &HashMap<usize, Site>) -> Result<(), String> {
    let mut ids: Vec<usize> = sites.keys().cloned().collect();
    ids.sort();
    let mut new_funcs: Vec<FuncDef> = vec![];
    for id in &ids {
        let s = &sites[id];
        if s.base == "join" && s.elem == Type::Str { continue; }
        let src = template(*id, s);
        let toks = crate::lexer::lex(&src).map_err(|e| format!("genérico {}: {}", s.base, e))?;
        let prog = crate::parser::Parser::new(toks).program().map_err(|e| format!("genérico {}: {}\n{}", s.base, e, src))?;
        for mut f in prog.funcs {
            f.line = s.line;
            set_lines(&mut f.body, s.line);
            new_funcs.push(f);
        }
        if let (Mode::Short, Some(lam)) = (&s.mode, &s.lam) {
            let mut params: Vec<(String, Type)> = vec![];
            if s.base == "reduce" { params.push(("acc".into(), s.aux.clone())); }
            params.push(("it_".into(), s.elem.clone()));
            params.extend(s.caps.iter().cloned());
            let mut tmp = vec![Stmt::Expr(lam.clone())];
            for_exprs(&mut tmp, &mut |e: &mut Expr| { if let EK::Var(n) = &mut e.k { if n == "_" { *n = "it_".into(); } } });
            let lam = match tmp.pop() { Some(Stmt::Expr(x)) => x, _ => lam.clone() };
            let body = if s.lam_ret == Type::Void { vec![Stmt::Expr(lam.clone())] } else { vec![Stmt::Return(Some(lam.clone()), s.line)] };
            new_funcs.push(FuncDef { name: format!("__lam_{}", id), params, ret: s.lam_ret.clone(), body, memo: false, refs: vec![], fast: false, native: None, accel: None, line: s.line });
        }
    }
    p.funcs.extend(new_funcs);
    let mut f = |e: &mut Expr| {
        let line = e.line;
        if let EK::Call(n, args) = &mut e.k {
            if let Some((_, id)) = split(n) {
                if let Some(s) = sites.get(&id) {
                    if s.base == "join" && s.elem == Type::Str { *n = "join".into(); return; }
                    *n = format!("__g_{}", id);
                    match &s.mode {
                        Mode::Named(_) => { if let Some(i) = fnpos(&s.base) { if i < args.len() { args.remove(i); } } }
                        Mode::Value => { if let Some(i) = fnpos(&s.base) { if i < args.len() { let a = args.remove(i); args.push(a); } } }
                        Mode::Short => for (c, _) in &s.caps { args.push(Expr { k: EK::Var(c.clone()), line }); },
                        Mode::None => {}
                    }
                }
            }
        }
    };
    for_exprs(&mut p.stmts, &mut f);
    for fd in p.funcs.iter_mut() { for_exprs(&mut fd.body, &mut f); }
    Ok(())
}
