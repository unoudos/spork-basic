//! `[float]` como vector: `a + b`, `a - b`, `-a`, `a * k`, `k * a`, `a / k` y sus `+=`, `-=`, `*=`, `/=`.
//!
//! El comprobador de tipos anota cada operación por la dirección de su expresión; aquí se cambia por una llamada a
//! una función escrita en spk, que el intérprete, el JIT y los emisores tratan como cualquier otra.
use crate::ast::*;
use std::collections::{HashMap, HashSet};

pub type Marks = HashMap<usize, &'static str>;

const FUNCS: &[(&str, &str)] = &[
    ("__vadd", "func __vadd([float] a, [float] b) -> [float] {\n if len(a) != len(b) { __fail(\"vectores de distinto tamaño: \" + str(len(a)) + \" y \" + str(len(b))) }\n var r = a\n for i in 0..len(a) { r[i] = a[i] + b[i] }\n return r\n}\n"),
    ("__vsub", "func __vsub([float] a, [float] b) -> [float] {\n if len(a) != len(b) { __fail(\"vectores de distinto tamaño: \" + str(len(a)) + \" y \" + str(len(b))) }\n var r = a\n for i in 0..len(a) { r[i] = a[i] - b[i] }\n return r\n}\n"),
    ("__vscale", "func __vscale([float] a, float k) -> [float] {\n var r = a\n for i in 0..len(a) { r[i] = a[i] * k }\n return r\n}\n"),
    ("__vlscale", "func __vlscale(float k, [float] a) -> [float] {\n var r = a\n for i in 0..len(a) { r[i] = k * a[i] }\n return r\n}\n"),
    ("__vdiv", "func __vdiv([float] a, float k) -> [float] {\n var r = a\n for i in 0..len(a) { r[i] = a[i] / k }\n return r\n}\n"),
    ("__vneg", "func __vneg([float] a) -> [float] {\n var r = a\n for i in 0..len(a) { r[i] = 0.0 - a[i] }\n return r\n}\n"),
];

fn take(e: &mut Expr) -> Expr { Expr { k: std::mem::replace(&mut e.k, EK::Bool(false)), line: e.line } }

/// `v += w` -> `v = __vadd(v, w)`
fn assigns(ss: &mut [Stmt], marks: &Marks, used: &mut HashSet<&'static str>) {
    for s in ss {
        match s {
            Stmt::Assign { target, op, value, .. } => {
                if let Some(f) = marks.get(&(value as *const Expr as usize)).copied() {
                    let v = take(value);
                    value.k = EK::Call(f.to_string(), vec![target.clone(), v]);
                    *op = "=".to_string();
                    used.insert(f);
                }
            }
            Stmt::If { then, els, .. } => { assigns(then, marks, used); assigns(els, marks, used); }
            Stmt::While { body, .. } | Stmt::Range { body, .. } | Stmt::Each { body, .. } => assigns(body, marks, used),
            Stmt::Try { body, handler, .. } => { assigns(body, marks, used); assigns(handler, marks, used); }
            _ => {}
        }
    }
}

/// Aplica lo anotado. Devuelve `true` si ha cambiado algo (hay que volver a comprobar los tipos).
pub fn rewrite(p: &mut Program, ops: &Marks, compound: &Marks) -> Result<bool, String> {
    if ops.is_empty() && compound.is_empty() { return Ok(false); }
    let mut used: HashSet<&'static str> = HashSet::new();
    let mut line = 0;
    {
        let mut f = |e: &mut Expr| {
            let Some(name) = ops.get(&(e as *const Expr as usize)).copied() else { return };
            let args = match &mut e.k {
                EK::Bin(_, a, b) => vec![take(a), take(b)],
                EK::Un(_, a) => vec![take(a)],
                _ => return,
            };
            e.k = EK::Call(name.to_string(), args);
            line = e.line;
            used.insert(name);
        };
        crate::hof::for_exprs(&mut p.stmts, &mut f);
        for fd in p.funcs.iter_mut() { crate::hof::for_exprs(&mut fd.body, &mut f); }
    }
    assigns(&mut p.stmts, compound, &mut used);
    for fd in p.funcs.iter_mut() { assigns(&mut fd.body, compound, &mut used); }
    for (name, src) in FUNCS {
        if !used.contains(name) || p.funcs.iter().any(|f| f.name == *name) { continue; }
        let toks = crate::lexer::lex(src)?;
        let mut prog = crate::parser::Parser::new(toks).program()?;
        for mut fd in prog.funcs.drain(..) {
            fd.line = line;
            crate::generics::set_lines(&mut fd.body, line);
            crate::hof::for_exprs(&mut fd.body, &mut |e: &mut Expr| if let EK::Call(n, _) = &mut e.k { if n == "__fail" { *n = "err.fail".to_string(); } });
            p.funcs.push(fd);
        }
    }
    Ok(!used.is_empty())
}
