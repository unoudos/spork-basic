//! Capturas de las funciones anónimas.
//!
//! El analizador eleva cada `fn(...) => ...` a una función `lambda$N`. Aquí se averigua qué variables de la función
//! que la rodea usa (sus *capturas*): pasan a ser los primeros parámetros de `lambda$N` y la expresión que la crea se
//! convierte en `Bind(lambda$N, [variables...])`, que copia esos valores en el momento de crearla (captura por valor).
use crate::ast::*;
use std::collections::{HashMap, HashSet};

fn locals(b: &[Stmt], out: &mut HashSet<String>) {
    for s in b {
        match s {
            Stmt::Let { name, global: false, .. } => { out.insert(name.clone()); }
            Stmt::If { then, els, .. } => { locals(then, out); locals(els, out); }
            Stmt::While { body, .. } => locals(body, out),
            Stmt::Range { var, body, .. } | Stmt::Each { var, body, .. } => { out.insert(var.clone()); locals(body, out); }
            Stmt::Try { body, var, handler } => { if let Some(v) = var { out.insert(v.clone()); } locals(body, out); locals(handler, out); }
            _ => {}
        }
    }
}

fn used(body: &[Stmt]) -> Vec<String> {
    let mut b = body.to_vec();
    let mut out: Vec<String> = vec![];
    crate::hof::for_exprs(&mut b, &mut |e: &mut Expr| match &e.k {
        EK::Var(n) | EK::Call(n, _) => { if !out.contains(n) { out.push(n.clone()); } }
        _ => {}
    });
    out
}

pub fn lift(p: &mut Program) {
    let is_lam = |n: &str| n.starts_with("lambda$");
    let lam: HashSet<String> = p.funcs.iter().filter(|f| is_lam(&f.name)).map(|f| f.name.clone()).collect();
    if lam.is_empty() { return; }

    // variables libres de cada lambda (incluyendo las de las lambdas que contiene)
    let defs: HashMap<String, FuncDef> = p.funcs.iter().filter(|f| lam.contains(&f.name)).map(|f| (f.name.clone(), f.clone())).collect();
    fn free(n: &str, defs: &HashMap<String, FuncDef>, memo: &mut HashMap<String, Vec<String>>, stack: &mut Vec<String>) -> Vec<String> {
        if let Some(v) = memo.get(n) { return v.clone(); }
        if stack.iter().any(|s| s == n) { return vec![]; }
        stack.push(n.to_string());
        let f = &defs[n];
        let mut declared: HashSet<String> = f.params.iter().map(|(p, _)| p.clone()).collect();
        locals(&f.body, &mut declared);
        let mut out: Vec<String> = vec![];
        for u in used(&f.body) {
            let names = if defs.contains_key(&u) { free(&u, defs, memo, stack) } else { vec![u] };
            for x in names { if !declared.contains(&x) && !out.contains(&x) { out.push(x); } }
        }
        stack.pop();
        memo.insert(n.to_string(), out.clone());
        out
    }
    let mut memo = HashMap::new();
    let mut fv: HashMap<String, Vec<String>> = HashMap::new();
    for n in &lam { let v = free(n, &defs, &mut memo, &mut vec![]); fv.insert(n.clone(), v); }

    // contextos, de fuera hacia dentro: programa principal, funciones normales y lambdas (de la última a la primera)
    let mut caps_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut order: Vec<Option<usize>> = vec![None];
    for (i, f) in p.funcs.iter().enumerate() { if !is_lam(&f.name) { order.push(Some(i)); } }
    for (i, f) in p.funcs.iter().enumerate().rev() { if is_lam(&f.name) { order.push(Some(i)); } }

    for ctx in order {
        let (mut ctxl, body): (HashSet<String>, &mut Vec<Stmt>) = match ctx {
            None => (HashSet::new(), &mut p.stmts),
            Some(i) => {
                let f = &mut p.funcs[i];
                let mut s: HashSet<String> = f.params.iter().map(|(n, _)| n.clone()).collect();
                if is_lam(&f.name) {
                    if let Some(c) = caps_of.get(&f.name) {
                        // las capturas pasan a ser los primeros parámetros (aún sin tipo conocido)
                        let have: HashSet<String> = f.params.iter().map(|(n, _)| n.clone()).collect();
                        let mut pre: Vec<(String, Type)> = c.iter().filter(|n| !have.contains(*n)).map(|n| (n.clone(), Type::Any)).collect();
                        pre.extend(std::mem::take(&mut f.params));
                        f.params = pre;
                        for (n, _) in &f.params { s.insert(n.clone()); }
                    }
                }
                (s, &mut f.body)
            }
        };
        locals(body, &mut ctxl);
        crate::hof::for_exprs(body, &mut |e: &mut Expr| {
            let EK::Var(n) = &e.k else { return };
            if !lam.contains(n.as_str()) { return; }
            let caps: Vec<String> = fv[n.as_str()].iter().filter(|c| ctxl.contains(*c)).cloned().collect();
            if caps.is_empty() { return; }
            let line = e.line;
            let args = caps.iter().map(|c| Expr { k: EK::Var(c.clone()), line }).collect();
            caps_of.insert(n.clone(), caps);
            e.k = EK::Bind(n.clone(), args);
        });
    }
    // las lambdas con capturas reciben sus parámetros extra (las de contexto ya procesado quedaron arriba)
    for f in p.funcs.iter_mut() {
        if let Some(c) = caps_of.get(&f.name) {
            let have: HashSet<String> = f.params.iter().take(c.len()).map(|(n, _)| n.clone()).collect();
            if !c.iter().all(|n| have.contains(n)) {
                let mut pre: Vec<(String, Type)> = c.iter().map(|n| (n.clone(), Type::Any)).collect();
                pre.extend(std::mem::take(&mut f.params));
                f.params = pre;
            }
        }
    }
}
