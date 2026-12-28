//! Funciones como valores: especialización de las llamadas con funciones conocidas, envoltorios de funciones
//! incorporadas y eliminación de funciones que nadie usa.
//!
//! Una función puede declarar parámetros de tipo función (`fn integrate(fn(float) -> float f, ...)`) y las
//! funciones son valores normales (variables, arrays, campos de struct, resultados). Cuando una llamada pasa
//! directamente el *nombre* de una función (`integrate(sq, ...)`, `integrate(math.sin, ...)`, o una función
//! anónima, que ya viene elevada a una función con nombre), este paso crea una copia especializada
//! (`integrate$sq`) donde `f(x)` pasa a ser `sq(x)`: la llamada es directa y el JIT la compila a código
//! nativo sin indirección. Si el argumento no es un nombre (una variable, un elemento de array...), la llamada
//! se queda como está y usa la versión genérica, que recibe la función en tiempo de ejecución.
use crate::ast::*;
use std::collections::{HashMap, HashSet, VecDeque};

pub type Sig = (Vec<Type>, Type);

/// A qué se resuelve un parámetro de tipo función en una copia especializada: la función y los nombres de los
/// parámetros extra que llevan sus capturas (vacío si no captura nada).
#[derive(Clone)]
struct Target { name: String, caps: Vec<String> }

struct Sp {
    hofs: HashMap<String, FuncDef>,
    sigs: HashMap<String, Sig>,
    made: HashSet<String>,
    queue: VecDeque<(FuncDef, HashMap<String, Target>)>,
    err: Option<String>,
}

type Bind = HashMap<String, Target>;

fn var(n: &str, line: usize) -> Expr { Expr { k: EK::Var(n.to_string()), line } }

impl Sp {
    fn fail(&mut self, line: usize, msg: String) {
        if self.err.is_none() { self.err = Some(format!("Error de funciones: {}: {}", crate::modules::at(line), msg)); }
    }

    fn expr(&mut self, e: &mut Expr, bind: &Bind) {
        let line = e.line;
        match &mut e.k {
            EK::Int(_) | EK::Float(_) | EK::Str(_) | EK::Bool(_) => {}
            EK::Var(n) => {
                if let Some(t) = bind.get(n.as_str()).cloned() {
                    e.k = if t.caps.is_empty() { EK::Var(t.name) } else { EK::Bind(t.name, t.caps.iter().map(|c| var(c, line)).collect()) };
                }
            }
            EK::Un(_, a) | EK::Field(a, _) => self.expr(a, bind),
            EK::Bin(_, a, b) | EK::Index(a, b) => { self.expr(a, bind); self.expr(b, bind); }
            EK::Arr(xs) | EK::Bind(_, xs) => for x in xs.iter_mut() { self.expr(x, bind); },
            EK::Lit(_, fs) => for (_, x) in fs.iter_mut() { self.expr(x, bind); },
            EK::Dict(ps) => for (k, v) in ps.iter_mut() { self.expr(k, bind); self.expr(v, bind); },
            EK::Call(name, args) => {
                for a in args.iter_mut() { self.expr(a, bind); }
                if let Some(t) = bind.get(name.as_str()).cloned() {
                    *name = t.name;
                    let mut full: Vec<Expr> = t.caps.iter().map(|c| var(c, line)).collect();
                    full.append(args);
                    *args = full;
                    return;
                }
                let Some(params) = self.hofs.get(name.as_str()).map(|d| d.params.clone()) else { return };
                let callee = name.clone();
                if args.len() != params.len() {
                    self.fail(line, format!("'{}' espera {} argumento(s), recibió {}", callee, params.len(), args.len()));
                    return;
                }
                // ¿todos los argumentos de tipo función son nombres de función (con o sin capturas) conocidos?
                let mut keys: Vec<String> = vec![];
                let mut pb: Bind = HashMap::new();
                let mut extra_params: Vec<(String, Type)> = vec![];
                let mut extra_args: Vec<Expr> = vec![];
                for (k, (a, (pn, pt))) in args.iter().zip(params.iter()).enumerate() {
                    let Type::Func(ps, r) = pt else { continue };
                    let (g, caps): (String, Vec<Expr>) = match &a.k {
                        EK::Var(g) => (g.clone(), vec![]),
                        EK::Bind(g, caps) => (g.clone(), caps.clone()),
                        _ => return,
                    };
                    let Some((gp, gr)) = self.sigs.get(&g).cloned() else { return };
                    if gp.len() < caps.len() { return; }
                    let gp = gp[caps.len()..].to_vec();
                    if gp != *ps || gr != **r {
                        let have = Type::Func(gp, Box::new(gr));
                        self.fail(a.line, format!("el argumento {} de '{}': '{}' es {} y se esperaba {}", k + 1, callee, g, have, pt));
                        return;
                    }
                    let mut names = vec![];
                    for (i, c) in caps.into_iter().enumerate() {
                        let cn = format!("{}${}", pn, i);
                        extra_params.push((cn.clone(), Type::Any));
                        extra_args.push(c);
                        names.push(cn);
                    }
                    pb.insert(pn.clone(), Target { name: g.clone(), caps: names });
                    keys.push(g);
                }
                let key = format!("{}${}", callee, keys.join(","));
                if self.made.insert(key.clone()) {
                    let mut d = self.hofs[&callee].clone();
                    d.name = key.clone();
                    d.params.retain(|(_, t)| !matches!(t, Type::Func(..)));
                    d.params.extend(extra_params);
                    self.queue.push_back((d, pb));
                }
                *name = key;
                let mut k = 0;
                args.retain(|_| { let keep = !matches!(params[k].1, Type::Func(..)); k += 1; keep });
                args.extend(extra_args);
            }
        }
    }

    fn stmts(&mut self, b: &mut [Stmt], bind: &Bind) {
        for s in b {
            match s {
                Stmt::Let { init, .. } => self.expr(init, bind),
                Stmt::Assign { target, value, .. } => { self.expr(target, bind); self.expr(value, bind); }
                Stmt::Expr(e) => self.expr(e, bind),
                Stmt::If { cond, then, els } => { self.expr(cond, bind); self.stmts(then, bind); self.stmts(els, bind); }
                Stmt::While { cond, body } => { self.expr(cond, bind); self.stmts(body, bind); }
                Stmt::Range { from, to, body, .. } => { self.expr(from, bind); self.expr(to, bind); self.stmts(body, bind); }
                Stmt::Each { iter, body, .. } => { self.expr(iter, bind); self.stmts(body, bind); }
                Stmt::Try { body, handler, .. } => { self.stmts(body, bind); self.stmts(handler, bind); }
                Stmt::Return(e, _) => { if let Some(e) = e { self.expr(e, bind); } }
                Stmt::Break(_) | Stmt::Continue(_) => {}
            }
        }
    }
}

pub fn for_exprs(ss: &mut [Stmt], f: &mut dyn FnMut(&mut Expr)) {
    fn ex(e: &mut Expr, f: &mut dyn FnMut(&mut Expr)) {
        match &mut e.k {
            EK::Un(_, a) | EK::Field(a, _) => ex(a, f),
            EK::Bin(_, a, b) | EK::Index(a, b) => { ex(a, f); ex(b, f); }
            EK::Call(_, xs) | EK::Arr(xs) | EK::Bind(_, xs) => for x in xs.iter_mut() { ex(x, f); },
            EK::Lit(_, fs) => for (_, x) in fs.iter_mut() { ex(x, f); },
            EK::Dict(ps) => for (k, v) in ps.iter_mut() { ex(k, f); ex(v, f); },
            _ => {}
        }
        f(e);
    }
    for s in ss {
        match s {
            Stmt::Let { init, .. } => ex(init, f),
            Stmt::Assign { target, value, .. } => { ex(target, f); ex(value, f); }
            Stmt::Expr(e) => ex(e, f),
            Stmt::If { cond, then, els } => { ex(cond, f); for_exprs(then, f); for_exprs(els, f); }
            Stmt::While { cond, body } => { ex(cond, f); for_exprs(body, f); }
            Stmt::Range { from, to, body, .. } => { ex(from, f); ex(to, f); for_exprs(body, f); }
            Stmt::Each { iter, body, .. } => { ex(iter, f); for_exprs(body, f); }
            Stmt::Try { body, handler, .. } => { for_exprs(body, f); for_exprs(handler, f); }
            Stmt::Return(e, _) => { if let Some(e) = e { ex(e, f); } }
            Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }
}

/// `natives`: firma de cada función incorporada que un módulo declara con `@native` (por nombre completo).
pub fn specialize(p: &mut Program, natives: &HashMap<String, Sig>) -> Result<(), String> {
    let mut hofs = HashMap::new();
    for f in &p.funcs {
        if !f.name.starts_with("spk3d.") && f.params.iter().any(|(_, t)| matches!(t, Type::Func(..))) { hofs.insert(f.name.clone(), f.clone()); }
    }
    let mut sigs = natives.clone();
    for f in &p.funcs {
        if !hofs.contains_key(&f.name) { sigs.insert(f.name.clone(), (f.params.iter().map(|(_, t)| t.clone()).collect(), f.ret.clone())); }
    }
    let mut sp = Sp { hofs, sigs, made: HashSet::new(), queue: VecDeque::new(), err: None };

    let none: Bind = HashMap::new();
    for f in p.funcs.iter_mut() { sp.stmts(&mut f.body, &none); }
    sp.stmts(&mut p.stmts, &none);
    while let Some((mut d, bind)) = sp.queue.pop_front() {
        sp.stmts(&mut d.body, &bind);
        p.funcs.push(d);
    }
    if let Some(e) = sp.err { return Err(e); }

    // una función incorporada usada como valor (`let g = math.sin`) se envuelve en una función normal
    let mut wrappers: Vec<FuncDef> = vec![];
    let mut seen: HashSet<String> = HashSet::new();
    let mut wrap = |e: &mut Expr| {
        if let EK::Var(v) = &e.k {
            if let Some((ps, r)) = natives.get(v) {
                let name = format!("wrap${}", v);
                if seen.insert(name.clone()) {
                    let params: Vec<(String, Type)> = ps.iter().enumerate().map(|(i, t)| (format!("a{}", i), t.clone())).collect();
                    let call = Expr { k: EK::Call(v.clone(), params.iter().map(|(n, _)| Expr { k: EK::Var(n.clone()), line: 0 }).collect()), line: 0 };
                    let body = if *r == Type::Void { vec![Stmt::Expr(call)] } else { vec![Stmt::Return(Some(call), 0)] };
                    wrappers.push(FuncDef { name: name.clone(), params, ret: r.clone(), body, memo: false, refs: vec![], fast: false, native: None, accel: None, line: 0 });
                }
                e.k = EK::Var(name);
            }
        }
    };
    for f in p.funcs.iter_mut() { for_exprs(&mut f.body, &mut wrap); }
    for_exprs(&mut p.stmts, &mut wrap);
    p.funcs.extend(wrappers);
    Ok(())
}

/// Nombres que el programa declara (funciones, parámetros y variables): los automáticos no los pisan.
pub fn declared(p: &Program) -> HashSet<String> {
    fn walk(ss: &[Stmt], out: &mut HashSet<String>) {
        for s in ss {
            match s {
                Stmt::Let { name, .. } => { out.insert(name.clone()); }
                Stmt::If { then, els, .. } => { walk(then, out); walk(els, out); }
                Stmt::While { body, .. } => walk(body, out),
                Stmt::Range { var, body, .. } | Stmt::Each { var, body, .. } => { out.insert(var.clone()); walk(body, out); }
                Stmt::Try { body, var, handler } => { if let Some(v) = var { out.insert(v.clone()); } walk(body, out); walk(handler, out); }
                _ => {}
            }
        }
    }
    let mut out = HashSet::new();
    walk(&p.stmts, &mut out);
    for f in &p.funcs {
        out.insert(f.name.clone());
        out.extend(f.params.iter().map(|(n, _)| n.clone()));
        walk(&f.body, &mut out);
    }
    out
}

fn names(ss: &mut [Stmt], out: &mut HashSet<String>) {
    for_exprs(ss, &mut |e: &mut Expr| match &e.k {
        EK::Var(n) | EK::Call(n, _) | EK::Bind(n, _) => { out.insert(n.clone()); }
        _ => {}
    });
}

/// Quita las funciones a las que no se llega desde el programa principal (las bibliotecas traen muchas),
/// con lo que el JIT no compila de más ni se ve afectado por las que no puede compilar.
pub fn prune(p: &mut Program) {
    let mut keep: HashSet<String> = HashSet::new();
    let mut work: Vec<String> = vec![];
    let mut seen = HashSet::new();
    names(&mut p.stmts, &mut seen);
    seen.insert("main".to_string()); // el punto de entrada se llama solo
    work.extend(seen.drain());
    let idx: HashMap<String, usize> = p.funcs.iter().enumerate().map(|(i, f)| (f.name.clone(), i)).collect();
    while let Some(n) = work.pop() {
        if !keep.insert(n.clone()) { continue; }
        if let Some(&i) = idx.get(&n) {
            let mut s = HashSet::new();
            let mut body = p.funcs[i].body.clone();
            names(&mut body, &mut s);
            work.extend(s);
        }
    }
    p.funcs.retain(|f| keep.contains(&f.name));
}
