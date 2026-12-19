//! `#@int53`: qué comprobaciones sobran en un `for`.
//! Dos casos: `v[i]` con la variable del bucle, y `v[k]` con un índice circular:
//! ```text
//! k += 1
//! if k == L { ...  k = 0 }
//! ```
//! El emisor escribe dos copias del bucle: si antes de empezar se cumple que los índices caben, la rápida
//! (sin comprobaciones); si no, la normal, que da los mismos errores de siempre.
use crate::ast::*;
use std::collections::{BTreeMap, HashMap, HashSet};

pub struct Access { pub arr: Expr, pub name: String, pub idx: String, pub ring: Option<String> }
/// `rings`: índice circular -> su límite, en el orden en que aparecen
pub struct Info { pub rings: Vec<(String, Expr)>, pub access: Vec<Access> }

fn walk(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    match &e.k {
        EK::Un(_, a) | EK::Field(a, _) => walk(a, f),
        EK::Bin(_, a, b) | EK::Index(a, b) => { walk(a, f); walk(b, f); }
        EK::Call(_, a) | EK::Arr(a) | EK::Bind(_, a) => for x in a { walk(x, f) },
        EK::Lit(_, fs) => for (_, x) in fs { walk(x, f) },
        EK::Dict(ps) => for (k, v) in ps { walk(k, f); walk(v, f); },
        _ => {}
    }
}
fn stmt_exprs(s: &Stmt) -> Vec<&Expr> {
    match s {
        Stmt::Let { init, .. } => vec![init],
        Stmt::Assign { target, value, .. } => vec![target, value],
        Stmt::Expr(e) => vec![e],
        Stmt::If { cond, .. } => vec![cond],
        Stmt::Return(Some(e), _) => vec![e],
        _ => vec![],
    }
}
/// recorre las sentencias y los bloques de los `if`
fn each<'a>(ss: &'a [Stmt], f: &mut dyn FnMut(&'a Stmt)) {
    for s in ss {
        f(s);
        if let Stmt::If { then, els, .. } = s { each(then, f); each(els, f); }
    }
}

fn is_var(e: &Expr, n: &str) -> bool { matches!(&e.k, EK::Var(x) if x == n) }
fn is_int(e: &Expr, v: i64) -> bool { matches!(e.k, EK::Int(x) if x == v) }
/// `k += 1` o `k = k + 1`: devuelve el nombre de k
fn incr(s: &Stmt) -> Option<&str> {
    let Stmt::Assign { target, op, value, .. } = s else { return None };
    let EK::Var(n) = &target.k else { return None };
    if op == "+=" && is_int(value, 1) { return Some(n); }
    if op == "=" { if let EK::Bin(o, l, r) = &value.k { if o == "+" && is_var(l, n) && is_int(r, 1) { return Some(n); } } }
    None
}
fn is_zero(s: &Stmt, k: &str) -> bool { matches!(s, Stmt::Assign { target, op, value, .. } if op == "=" && is_var(target, k) && is_int(value, 0)) }
/// `if k == L { ... k = 0 }` justo después de sumar: devuelve L
fn reset<'a>(s: &'a Stmt, k: &str) -> Option<&'a Expr> {
    let Stmt::If { cond, then, els } = s else { return None };
    if !els.is_empty() { return None; }
    let EK::Bin(o, l, r) = &cond.k else { return None };
    if o != "==" { return None; }
    let lim: &Expr = if is_var(l, k) { r } else if is_var(r, k) { l } else { return None };
    match &lim.k { EK::Var(n) if n != k => {} EK::Int(v) if *v > 0 && *v <= 9007199254740991 => {} _ => return None }
    if then.iter().filter(|x| is_zero(x, k)).count() != 1 { return None; }
    // dentro del bloque, `k` vale L: no se puede usar ni salir antes de ponerlo a cero
    let mut bad = false;
    each(then, &mut |x| {
        if matches!(x, Stmt::Break(_) | Stmt::Continue(_) | Stmt::Return(..)) { bad = true; }
        if is_zero(x, k) && then.iter().any(|t| std::ptr::eq(t, x)) { return; }
        for e in stmt_exprs(x) { walk(e, &mut |y| if is_var(y, k) { bad = true; }); }
    });
    if bad { None } else { Some(lim) }
}
fn same(a: &Expr, b: &Expr) -> bool {
    match (&a.k, &b.k) { (EK::Var(x), EK::Var(y)) => x == y, (EK::Int(x), EK::Int(y)) => x == y, _ => false }
}
type Pairs = Vec<(String, usize, Expr, bool)>;
fn find_pairs(ss: &[Stmt], pairs: &mut Pairs) {
    for (j, s) in ss.iter().enumerate() {
        if let Some(k) = incr(s) {
            if let Some(lim) = ss.get(j + 1).and_then(|n| reset(n, k)) {
                match pairs.iter_mut().find(|p| p.0 == k) {
                    Some(p) => { p.1 += 1; p.3 = p.3 && same(lim, &p.2); }
                    None => pairs.push((k.to_string(), 1, lim.clone(), true)),
                }
            }
        }
        if let Stmt::If { then, els, .. } = s { find_pairs(then, pairs); find_pairs(els, pairs); }
    }
}

/// None si no hay nada que quitar. `outer(n)`: ¿hay una variable `n` fuera del bucle?; `user(n)`: ¿es `n` del programa?
pub fn analyze(var: &str, body: &[Stmt], outer: &dyn Fn(&str) -> bool, user: &dyn Fn(&str) -> bool) -> Option<Info> {
    let mut assigned: HashMap<&str, usize> = HashMap::new();
    let mut declared: HashMap<&str, usize> = HashMap::new();
    let mut lets: Vec<(&str, bool, &Expr)> = vec![];
    let mut bad = false;
    each(body, &mut |s| {
        match s {
            Stmt::Range { .. } | Stmt::While { .. } | Stmt::Each { .. } | Stmt::Try { .. } => bad = true,
            Stmt::Let { name, global, mutable, init, .. } => { if *global { bad = true; } *declared.entry(name).or_insert(0) += 1; lets.push((name, *mutable, init)); }
            Stmt::Assign { target, .. } => if let EK::Var(n) = &target.k { *assigned.entry(n).or_insert(0) += 1; },
            _ => {}
        }
        // solo llamadas que no pueden cambiar el tamaño de un array
        for e in stmt_exprs(s) {
            walk(e, &mut |x| match &x.k {
                EK::Bind(..) => bad = true,
                EK::Call(n, _) if user(n) || !(n.starts_with("math.") || matches!(n.as_str(), "sqrt" | "float" | "int" | "abs" | "len")) => bad = true,
                _ => {}
            });
        }
    });
    let fixed = |n: &str| !assigned.contains_key(n) && !declared.contains_key(n);
    if bad || !fixed(var) { return None; }

    // índices circulares: todas las asignaciones de k son parejas «sumar 1, volver a 0»
    let mut pairs: Pairs = vec![];
    find_pairs(body, &mut pairs);
    let mut rings: Vec<(String, Expr)> = vec![];
    for (k, n, lim, equal) in pairs {
        if !equal || declared.contains_key(k.as_str()) || k == var || assigned.get(k.as_str()) != Some(&(2 * n)) { continue; }
        if let EK::Var(l) = &lim.k { if !fixed(l) { continue; } }
        rings.push((k, lim));
    }
    let ring_names: HashSet<&str> = rings.iter().map(|r| r.0.as_str()).collect();
    // `let j = k`: j tiene el mismo rango que k
    let mut alias: BTreeMap<&str, &str> = BTreeMap::new();
    for (name, mutable, init) in &lets {
        if let EK::Var(k) = &init.k {
            if !mutable && ring_names.contains(k.as_str()) && declared.get(name) == Some(&1) && !assigned.contains_key(name) && !outer(name) { alias.insert(name, k); }
        }
    }

    let mut access: Vec<Access> = vec![];
    each(body, &mut |s| {
        for e in stmt_exprs(s) {
            walk(e, &mut |x| {
                let EK::Index(a, i) = &x.k else { return };
                let (EK::Var(an), EK::Var(idx)) = (&a.k, &i.k) else { return };
                if !fixed(an) { return; }
                let ring = if ring_names.contains(idx.as_str()) { Some(idx.clone()) } else { alias.get(idx.as_str()).map(|k| k.to_string()) };
                if idx != var && ring.is_none() { return; }
                if access.iter().any(|y| y.name == *an && y.idx == *idx) { return; }
                access.push(Access { arr: (**a).clone(), name: an.clone(), idx: idx.clone(), ring: if idx == var { None } else { ring } });
            });
        }
    });
    if access.is_empty() { None } else { Some(Info { rings, access }) }
}
