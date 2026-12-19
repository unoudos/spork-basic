//! Comodidades del lenguaje que se resuelven sobre el árbol, así que valen igual en el intérprete, el JIT y los emisores.
//!
//! - Las variables del nivel superior que usa alguna función pasan a ser globales sin escribir `global`.
//! - Donde se espera un `float` y llega un `int`, se añade la conversión (`float(x)`).
use crate::ast::*;
use std::collections::HashSet;

/// Nombres que `body` usa sin haberlos declarado.
fn free(body: &[Stmt], scope: &mut Vec<HashSet<String>>, out: &mut HashSet<String>) {
    fn ex(e: &Expr, scope: &[HashSet<String>], out: &mut HashSet<String>) {
        let mut name = |n: &str| if !scope.iter().any(|s| s.contains(n)) { out.insert(n.to_string()); };
        match &e.k {
            EK::Var(n) => name(n),
            EK::Un(_, a) | EK::Field(a, _) => ex(a, scope, out),
            EK::Bin(_, a, b) | EK::Index(a, b) => { ex(a, scope, out); ex(b, scope, out); }
            EK::Call(n, xs) => {
                // una variable de tipo función se llama como una función
                name(n);
                for x in xs { ex(x, scope, out); }
            }
            EK::Arr(xs) | EK::Bind(_, xs) => for x in xs { ex(x, scope, out); },
            EK::Lit(_, fs) => for (_, x) in fs { ex(x, scope, out); },
            EK::Dict(ps) => for (k, v) in ps { ex(k, scope, out); ex(v, scope, out); },
            _ => {}
        }
    }
    fn inner(b: &[Stmt], extra: Option<&str>, scope: &mut Vec<HashSet<String>>, out: &mut HashSet<String>) {
        scope.push(extra.map(|v| v.to_string()).into_iter().collect());
        free(b, scope, out);
        scope.pop();
    }
    for s in body {
        match s {
            Stmt::Let { name, init, .. } => { ex(init, scope, out); if let Some(s) = scope.last_mut() { s.insert(name.clone()); } }
            Stmt::Assign { target, value, .. } => { ex(target, scope, out); ex(value, scope, out); }
            Stmt::Expr(e) => ex(e, scope, out),
            Stmt::If { cond, then, els } => { ex(cond, scope, out); inner(then, None, scope, out); inner(els, None, scope, out); }
            Stmt::While { cond, body } => { ex(cond, scope, out); inner(body, None, scope, out); }
            Stmt::Range { var, from, to, body } => { ex(from, scope, out); ex(to, scope, out); inner(body, Some(var), scope, out); }
            Stmt::Each { var, iter, body } => { ex(iter, scope, out); inner(body, Some(var), scope, out); }
            Stmt::Try { body, var, handler } => { inner(body, None, scope, out); inner(handler, var.as_deref(), scope, out); }
            Stmt::Return(e, _) => if let Some(e) = e { ex(e, scope, out); },
            Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }
}

/// Marca como `global` los `let`/`var` del nivel superior que usan las funciones (o el valor de otra global).
pub fn auto_globals(p: &mut Program) {
    let mut used = HashSet::new();
    for f in &p.funcs {
        let mut scope = vec![f.params.iter().map(|x| x.0.clone()).collect()];
        free(&f.body, &mut scope, &mut used);
    }
    // de abajo arriba: si `b` es global y vale `a + 1`, `a` también tiene que serlo
    for s in p.stmts.iter_mut().rev() {
        if let Stmt::Let { name, global, init, .. } = s {
            if *global || used.contains(name.as_str()) {
                *global = true;
                let probe = [Stmt::Expr(init.clone())];
                free(&probe, &mut vec![HashSet::new()], &mut used);
            }
        }
    }
}

/// Envuelve en `float(...)` las expresiones que el comprobador de tipos ha anotado (por su dirección).
pub fn to_float(p: &mut Program, marks: &HashSet<usize>) {
    if marks.is_empty() { return; }
    let mut f = |e: &mut Expr| {
        if marks.contains(&(e as *const Expr as usize)) {
            let line = e.line;
            let old = std::mem::replace(&mut e.k, EK::Bool(false));
            e.k = EK::Call("float".to_string(), vec![Expr { k: old, line }]);
        }
    };
    crate::hof::for_exprs(&mut p.stmts, &mut f);
    for fd in p.funcs.iter_mut() { crate::hof::for_exprs(&mut fd.body, &mut f); }
}

