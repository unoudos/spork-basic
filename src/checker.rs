use crate::ast::*;
use std::collections::{HashMap, HashSet};

pub const STR_FUNCS: [&str; 14] = [
    "substr", "upper", "lower", "trim", "find", "contains", "starts_with", "ends_with",
    "replace", "split", "join", "repeat", "chr", "ord",
];

/// funciones de diccionario: valen salvo que el programa defina otra con el mismo nombre
pub const DICT_FUNCS: [&str; 5] = ["has", "keys", "values", "remove", "get"];

pub const BUILTINS: [&str; 61] = [
    "print", "len", "int", "float", "str", "sqrt", "abs", "push", "input", "random",
    "window", "draw_clear", "draw_text", "draw_circle", "draw_rect", "draw_line",
    "key_down", "mouse_x", "mouse_y", "wait",
    "ui_button", "ui_textbox", "ui_textarea", "ui_label",
    "ui_set_text", "ui_get_text", "ui_set", "ui_clicked", "ui_checkbox", "ui_select", "ui_slider",     "ui_checked", "ui_value", "ui_theme",
    "draw_image", "draw_image_size", "draw_sprite", "draw_sprite_ex", "play_tone", "play_sound", "play_sound_loop", "play_sound_loop_volume", "stop_sound", "draw_text_size", "draw_text_center", "draw_stack", "draw_stack_text", "draw_stack_image", "draw_stack_space", "draw_stack_ui", "draw_stack_end", "ui_font",
    "ui_box", "ui_end", "ui_web", "ui_js", "ui_web_next", "ui_web_serve", "draw_shape", "ui_media", "__native",
];

fn compat(exp: &Type, act: &Type) -> bool {
    match (exp, act) {
        (Type::Err, _) | (_, Type::Err) | (Type::Any, _) | (_, Type::Any) => true,
        (Type::Arr(a), Type::Arr(b)) => compat(a, b),
        (Type::Dict(k1, v1), Type::Dict(k2, v2)) => compat(k1, k2) && compat(v1, v2),
        _ => exp == act,
    }
}

pub fn always_returns(b: &[Stmt]) -> bool {
    match b.last() {
        Some(Stmt::Return(..)) => true,
        Some(Stmt::If { then, els, .. }) => !els.is_empty() && always_returns(then) && always_returns(els),
        Some(Stmt::Try { body, handler, .. }) => always_returns(body) && always_returns(handler),
        _ => false,
    }
}

fn root_var(e: &Expr) -> Option<&str> {
    match &e.k {
        EK::Var(n) => Some(n),
        EK::Field(b, _) | EK::Index(b, _) => root_var(b),
        _ => None,
    }
}

struct Checker {
    structs: HashMap<String, Vec<(String, Type)>>,
    funcs: HashMap<String, (Vec<Type>, Type)>,
    /// posiciones de los parámetros `ref` de cada función
    refs: HashMap<String, Vec<usize>>,
    scopes: Vec<HashMap<String, (Type, bool)>>,
    ret: Option<Type>,
    loops: usize,
    globals: HashMap<String, (Type, bool)>,
    errs: Vec<String>,
    in_lambda: bool,
    /// tipos de las capturas de cada lambda, vistos en el punto donde se crea
    patches: HashMap<String, Vec<Type>>,
    lams: HashMap<usize, Expr>,
    sites: HashMap<usize, crate::generics::Site>,
    /// llamadas a método resueltas: número de la llamada -> función (`Struct__metodo`)
    msites: HashMap<usize, String>,
    /// expresiones int que hay que convertir a float (por dirección; ver `sugar::to_float`)
    floats: HashSet<usize>,
    /// operaciones entre vectores (`vector::rewrite`): en expresiones y en `+=` y compañía
    vops: crate::vector::Marks,
    vassigns: crate::vector::Marks,
}

/// Comprueba tipos. Las capturas de las funciones anónimas no declaran tipo: se deducen del sitio donde se crean y se
/// escriben en el programa; hace falta repetir la comprobación (como mucho unas pocas veces, por las anidadas).
pub fn check(p: &mut Program) -> Vec<String> {
    let mut errs = vec![];
    let mut floats = HashSet::new();
    crate::sugar::auto_globals(p);
    let lams = crate::generics::prepare(p);
    let mut converged = false;
    for _ in 0..10 {
        let (e, patches, gl, sites, fl, vops, vassigns, msites) = check_once(p, &lams);
        floats = fl;
        errs = e;
        { let mut seen = HashSet::new(); errs.retain(|m| seen.insert(m.clone())); }
        if errs.is_empty() {
            match crate::vector::rewrite(p, &vops, &vassigns) { Ok(true) => continue, Ok(false) => {} Err(m) => return vec![m] }
        }
        if errs.is_empty() && !msites.is_empty() {
            // las llamadas a método pasan a ser llamadas a la función `Struct__metodo`
            let mut f = |e: &mut Expr| { if let EK::Call(n, _) = &mut e.k { if let Some((id, _)) = method_split(n) { if let Some(full) = msites.get(&id) { *n = full.clone(); } } } };
            crate::hof::for_exprs(&mut p.stmts, &mut f);
            for fd in p.funcs.iter_mut() { crate::hof::for_exprs(&mut fd.body, &mut f); }
            continue;
        }
        if errs.is_empty() && !sites.is_empty() {
            if let Err(m) = crate::generics::resolve(p, &sites) { return vec![m]; }
            continue;
        }
        // los tipos deducidos de las `global` se escriben en el programa (los usa el emisor de Kotlin)
        for st in p.stmts.iter_mut() {
            if let Stmt::Let { name, ty, global: true, .. } = st {
                if ty.is_none() { if let Some((t, _)) = gl.get(name.as_str()) { if !matches!(t, Type::Any | Type::Err) { *ty = Some(t.clone()); } } }
            }
        }
        let mut changed = false;
        for f in p.funcs.iter_mut() {
            if let Some(tys) = patches.get(&f.name) {
                for (i, t) in tys.iter().enumerate() {
                    if i < f.params.len() && f.params[i].1 == Type::Any && !matches!(t, Type::Any | Type::Err) {
                        f.params[i].1 = t.clone();
                        changed = true;
                    }
                }
            }
        }
        if !changed { converged = true; break; }
    }
    if errs.is_empty() && converged { crate::sugar::to_float(p, &floats); }
    if errs.is_empty() && !converged { errs.push("no se pudieron deducir todos los tipos (demasiadas pasadas): escribe los tipos explícitos".into()); }
    if errs.is_empty() {
        let mut left = None;
        let mut f = |e: &mut Expr| { if let EK::Call(n, _) = &e.k { if let Some((b, _)) = crate::generics::split(n) { left.get_or_insert((b.to_string(), e.line)); } } };
        crate::hof::for_exprs(&mut p.stmts, &mut f);
        for fd in p.funcs.iter_mut() { crate::hof::for_exprs(&mut fd.body, &mut f); }
        if let Some((b, l)) = left { errs.push(format!("{}: no se puede inferir el tipo de los elementos en '{}'", crate::modules::at(l), b)); }
    }
    errs
}

fn is_vector(t: &Type) -> bool { matches!(t, Type::Arr(x) if **x == Type::Float) }

fn check_once(p: &Program, lams: &HashMap<usize, Expr>) -> (Vec<String>, HashMap<String, Vec<Type>>, HashMap<String, (Type, bool)>, HashMap<usize, crate::generics::Site>, HashSet<usize>, crate::vector::Marks, crate::vector::Marks, HashMap<usize, String>) {
    let mut c = Checker { structs: HashMap::new(), funcs: HashMap::new(), refs: HashMap::new(), scopes: vec![], ret: None, loops: 0, errs: vec![], globals: HashMap::new(), in_lambda: false, patches: HashMap::new(), lams: lams.clone(), sites: HashMap::new(), msites: HashMap::new(), floats: HashSet::new(), vops: Default::default(), vassigns: Default::default() };
    c.run(p);
    (c.errs, c.patches, c.globals, c.sites, c.floats, c.vops, c.vassigns, c.msites)
}

impl Checker {
    /// Anota los tipos con que se usa una función cuyos parámetros aún no tienen tipo (capturas): se escribirán en el programa.
    fn note_types(&mut self, name: &str, nparams: usize, tys: &[Type]) {
        let e = self.patches.entry(name.to_string()).or_insert_with(|| vec![Type::Any; nparams]);
        for (i, t) in tys.iter().enumerate() {
            if i < e.len() && e[i] == Type::Any && !matches!(t, Type::Any | Type::Err) { e[i] = t.clone(); }
        }
    }

    /// `e` (de tipo `act`) va donde se espera `exp`: si basta con convertir int a float, se anota y devuelve el tipo final.
    fn coerce(&mut self, exp: &Type, e: &Expr, act: Type) -> Type {
        match (exp, &act) {
            (Type::Float, Type::Int) => { self.floats.insert(e as *const Expr as usize); Type::Float }
            // literales: `let [float] a = [1, 2]`
            (Type::Arr(t), Type::Arr(a)) if **t == Type::Float && **a == Type::Int => {
                if let EK::Arr(xs) = &e.k { for x in xs { self.floats.insert(x as *const Expr as usize); } exp.clone() } else { act }
            }
            (Type::Dict(_, t), Type::Dict(k, a)) if **t == Type::Float && **a == Type::Int => {
                if let EK::Dict(ps) = &e.k { for (_, x) in ps { self.floats.insert(x as *const Expr as usize); } Type::Dict(k.clone(), Box::new(Type::Float)) } else { act }
            }
            _ => act,
        }
    }

    /// `[float]` con `[float]` (+ -) o con un número (* /)
    fn vector_op(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr, ta: Type, tb: Type) -> Type {
        let vec = Type::Arr(Box::new(Type::Float));
        let num = |t: &Type| *t == Type::Int || *t == Type::Float;
        let f = match op {
            "+" | "-" => {
                // `v + [1, 0]`: un literal de enteros vale como vector
                let (x, y) = (self.coerce(&vec, a, ta.clone()), self.coerce(&vec, b, tb.clone()));
                (x == vec && y == vec).then_some(if op == "+" { "__vadd" } else { "__vsub" })
            }
            _ if is_vector(&ta) && num(&tb) => { self.coerce(&Type::Float, b, tb.clone()); Some(if op == "*" { "__vscale" } else { "__vdiv" }) }
            "*" if num(&ta) && is_vector(&tb) => { self.coerce(&Type::Float, a, ta.clone()); Some("__vlscale") }
            _ => None,
        };
        match f {
            Some(f) => { self.vops.insert(e as *const Expr as usize, f); vec }
            None => {
                let hint = if is_vector(&ta) && is_vector(&tb) { " (entre vectores: + y -, o dot(a, b))" } else { "" };
                self.e(e.line, format!("'{}' no vale entre {} y {}{}", op, ta, tb, hint));
                Type::Err
            }
        }
    }

    fn e(&mut self, line: usize, m: String) { self.errs.push(format!("{}: {}", crate::modules::at(line), m)); }

    fn validate(&mut self, t: &Type, line: usize) {
        match t {
            Type::Struct(n) => if !self.structs.contains_key(n) { self.e(line, format!("tipo desconocido '{}'", n)); },
            Type::Arr(i) => self.validate(i, line),
            _ => {}
        }
    }

    fn run(&mut self, p: &Program) {
        for s in &p.structs {
            if self.structs.contains_key(&s.name) { self.e(s.line, format!("struct '{}' duplicado", s.name)); }
            self.structs.insert(s.name.clone(), s.fields.clone());
        }
        for s in &p.structs {
            for (_, t) in &s.fields { self.validate(t, s.line); }
        }
        for f in &p.funcs {
            if f.memo && (f.ret != Type::Int || f.params.is_empty() || f.params.iter().any(|x| x.1 != Type::Int)) {
                self.e(f.line, format!("@memo solo vale para funciones con parámetros int que devuelven int ('{}')", f.name));
            }
            if self.funcs.contains_key(&f.name) || BUILTINS.contains(&f.name.as_str()) || STR_FUNCS.contains(&f.name.as_str()) {
                self.e(f.line, format!("función '{}' duplicada o reservada", f.name));
            }
            self.funcs.insert(f.name.clone(), (f.params.iter().map(|x| x.1.clone()).collect(), f.ret.clone()));
            if !f.refs.is_empty() {
                let idx: Vec<usize> = f.params.iter().enumerate().filter(|(_, (n, _))| f.refs.contains(n)).map(|(i, _)| i).collect();
                for i in &idx {
                    if !matches!(f.params[*i].1, Type::Arr(_) | Type::Dict(..) | Type::Struct(_)) { self.e(f.line, format!("ref solo vale para arrays, diccionarios y structs ('{}')", f.params[*i].0)); }
                }
                self.refs.insert(f.name.clone(), idx);
            }
        }
        for s in &p.stmts {
            if let Stmt::Let { name, ty, mutable, global: true, init, line } = s {
                let t = self.expr(init);
                let decl = match ty {
                    Some(d) => {
                        self.validate(d, *line);
                        let t = self.coerce(d, init, t.clone());
                        if !compat(d, &t) { self.e(*line, format!("'{}' es {} pero el valor es {}", name, d, t)); }
                        d.clone()
                    }
                    None => {
                        if t == Type::Void || t == Type::Any {
                            self.e(*line, format!("no se puede inferir el tipo de '{}': escribe el tipo", name));
                            Type::Err
                        } else { t }
                    }
                };
                if self.globals.contains_key(name) {
                    self.e(*line, format!("global '{}' duplicada", name));
                } else {
                    self.globals.insert(name.clone(), (decl, *mutable));
                }
            }
        }
        for f in &p.funcs {
            for (_, t) in &f.params { self.validate(t, f.line); }
            self.validate(&f.ret, f.line);
            let mut frame = HashMap::new();
            for (n, t) in &f.params { frame.insert(n.clone(), (t.clone(), f.refs.contains(n))); }
            self.scopes = vec![frame];
            self.ret = Some(f.ret.clone());
            self.in_lambda = f.name.contains("lambda$");
            self.loops = 0;
            self.block(&f.body);
            if f.ret != Type::Void && !always_returns(&f.body) {
                self.e(f.line, format!("la función '{}' debe devolver {} en todos los caminos", f.name, f.ret));
            }
        }
        if let Some((ps, _)) = self.funcs.get("main") {
            if !ps.is_empty() { self.e(1, "main no puede tener parámetros".into()); }
        }
        self.scopes = vec![HashMap::new()];
        self.in_lambda = false;
        self.ret = None;
        self.loops = 0;
        for s in &p.stmts { self.stmt(s); }
    }

    fn block(&mut self, b: &[Stmt]) {
        self.scopes.push(HashMap::new());
        for s in b { self.stmt(s); }
        self.scopes.pop();
    }

        fn lookup(&self, n: &str) -> Option<(Type, bool)> {
        if let Some(x) = self.scopes.iter().rev().find_map(|s| s.get(n).cloned()) { return Some(x); }
        self.globals.get(n).cloned()
    }

    fn declare(&mut self, n: &str, t: Type, m: bool, line: usize) {
        if self.scopes.last().map_or(false, |s| s.contains_key(n)) {
            self.e(line, format!("'{}' ya está declarada en este bloque", n));
        }
        if let Some(s) = self.scopes.last_mut() { s.insert(n.to_string(), (t, m)); }
    }

    fn stmt(&mut self, s: &Stmt) {
        match s {
                        Stmt::Let { global: true, .. } => {}
            Stmt::Let { name, ty, mutable, global: false, init, line } => {
                let t = self.expr(init);
                let decl = match ty {
                    Some(d) => {
                        self.validate(d, *line);
                        let t = self.coerce(d, init, t.clone());
                        if !compat(d, &t) { self.e(*line, format!("'{}' es {} pero el valor es {}", name, d, t)); }
                        d.clone()
                    }
                    None => {
                        if t == Type::Void || t == Type::Any {
                            self.e(*line, format!("no se puede inferir el tipo de '{}': escribe el tipo", name));
                            Type::Err
                        } else { t }
                    }
                };
                self.declare(name, decl, *mutable, *line);
            }
            Stmt::Assign { target, op, value, line } => {
                match root_var(target) {
                    None => self.e(*line, "no se puede asignar a esa expresión".into()),
                    Some(r) => match self.lookup(r) {
                        None => self.e(*line, format!("variable '{}' no declarada", r)),
                        Some((_, false)) => {
                            let hint = if self.in_lambda { " (si es una captura de la función anónima: trabaja con una copia y no puede modificar la variable de fuera)" } else { "" };
                            self.e(*line, format!("'{}' es let (inmutable); usa var{}", r, hint))
                        }
                        _ => {}
                    },
                }
                if let EK::Index(b, _) = &target.k {
                    if self.expr(b) == Type::Json { self.e(*line, "un json es de solo lectura: usa json.set(j, clave, valor) o json.push(j, valor)".into()); }
                    if self.expr(b) == Type::Str { self.e(*line, "los strings son inmutables: no se puede asignar a s[i]".into()); }
                }
                let tt = self.expr(target);
                let tv = self.expr(value);
                if op != "=" && is_vector(&tt) && tv != Type::Err {
                    let f = match op.as_str() { "+=" => Some("__vadd"), "-=" => Some("__vsub"), "*=" => Some("__vscale"), "/=" => Some("__vdiv"), _ => None };
                    let want = if matches!(f, Some("__vadd" | "__vsub")) { tt.clone() } else { Type::Float };
                    let tv = self.coerce(&want, value, tv);
                    match f {
                        Some(f) if tv == want => { self.vassigns.insert(value as *const Expr as usize, f); }
                        _ => self.e(*line, format!("'{}' no válido entre {} y {}", op, tt, tv)),
                    }
                    return;
                }
                let tv = if op == "=" || tt == Type::Float { self.coerce(&tt, value, tv) } else { tv };
                if op == "=" {
                    if !compat(&tt, &tv) { self.e(*line, format!("no se puede asignar {} a {}", tv, tt)); }
                } else if tt != Type::Err && tv != Type::Err {
                    let ok = tt == tv && (tt == Type::Int || tt == Type::Float || (tt == Type::Str && op == "+="));
                    if !ok { self.e(*line, format!("'{}' no válido entre {} y {}", op, tt, tv)); }
                }
            }
            Stmt::Expr(e) => { self.expr(e); }
            Stmt::If { cond, then, els } => {
                self.want_bool(cond);
                self.block(then);
                self.block(els);
            }
            Stmt::While { cond, body } => {
                self.want_bool(cond);
                self.loops += 1;
                self.block(body);
                self.loops -= 1;
            }
            Stmt::Range { var, from, to, body } => {
                for e in [from, to] {
                    let t = self.expr(e);
                    if t != Type::Int && t != Type::Err { self.e(e.line, format!("el rango necesita int, no {}", t)); }
                }
                self.scopes.push(HashMap::new());
                self.declare(var, Type::Int, false, from.line);
                self.loops += 1;
                for s in body { self.stmt(s); }
                self.loops -= 1;
                self.scopes.pop();
            }
            Stmt::Each { var, iter, body } => {
                let t = self.expr(iter);
                let et = match t {
                    Type::Arr(i) => *i,
                    Type::Dict(k, _) => *k,
                    Type::Json => Type::Json,
                    Type::Str => Type::Str,
                    Type::Err => Type::Err,
                    other => { self.e(iter.line, format!("no se puede recorrer {}", other)); Type::Err }
                };
                self.scopes.push(HashMap::new());
                self.declare(var, et, false, iter.line);
                self.loops += 1;
                for s in body { self.stmt(s); }
                self.loops -= 1;
                self.scopes.pop();
            }
            Stmt::Try { body, var, handler } => {
                self.scopes.push(HashMap::new());
                for s in body { self.stmt(s); }
                self.scopes.pop();
                self.scopes.push(HashMap::new());
                if let Some(v) = var { self.declare(v, Type::Str, false, 0); }
                for s in handler { self.stmt(s); }
                self.scopes.pop();
            }
            Stmt::Return(v, line) => {
                let t = match v { Some(e) => self.expr(e), None => Type::Void };
                match self.ret.clone() {
                    None => self.e(*line, "return fuera de una función".into()),
                    Some(r) => {
                        let t = match v { Some(e) => self.coerce(&r, e, t), None => t };
                        if !compat(&r, &t) { self.e(*line, format!("return devuelve {} pero la función devuelve {}", t, r)); }
                    }
                }
            }
            Stmt::Break(l) | Stmt::Continue(l) => {
                if self.loops == 0 { self.e(*l, "break/continue fuera de un bucle".into()); }
            }
        }
    }

    fn want_bool(&mut self, e: &Expr) {
        let t = self.expr(e);
        if t != Type::Bool && t != Type::Err { self.e(e.line, format!("la condición debe ser bool, no {}", t)); }
    }

    /// llamada genérica de lista: deduce los tipos y la anota (`Site`) para que `generics::resolve` genere la función
    fn generic(&mut self, line: usize, base: &str, id: usize, args: &[Expr]) -> Type {
        use crate::generics::{Mode, Site};
        let tys: Vec<Type> = args.iter().map(|a| self.expr(a)).collect();
        if crate::generics::NUMERIC.contains(&base) {
            let want = match base { "sign" => 1, "min" | "max" => 2, _ => 3 };
            if args.len() != want { self.e(line, format!("'{}' espera {} argumento(s), recibió {}", base, want, args.len())); return Type::Err; }
            if tys.iter().any(|t| *t == Type::Err) { return Type::Err; }
            if let Some(t) = tys.iter().find(|t| !matches!(t, Type::Int | Type::Float)) { self.e(line, format!("{} no vale para {}", base, t)); return Type::Err; }
            let elem = if base == "lerp" || tys.contains(&Type::Float) { Type::Float } else { Type::Int };
            let caps = tys.iter().enumerate().map(|(i, t)| (format!("a{}", i), t.clone())).collect();
            let ret = if base == "sign" { Type::Int } else { elem.clone() };
            self.sites.insert(id, Site { base: base.into(), line, elem, aux: Type::Void, mode: Mode::None, caps, lam: None, lam_ret: Type::Void, fty: None });
            return ret;
        }
        let lam = self.lams.get(&id).cloned();
        let short = lam.is_some();
        let fp = crate::generics::fnpos(base);
        let nargs = match base { "reduce" => 2, "join" => 2, "sort" | "uniq" => 1, _ => if short { 1 } else { 2 } };
        let want = if base == "reduce" { if short { 2 } else { 3 } } else { nargs };
        if args.len() != want { self.e(line, format!("'{}' espera {} argumento(s) (la lista y {}), recibió {}", base, want, if fp.is_some() { "la función" } else { "el resto" }, args.len())); return Type::Err; }
        if tys.iter().any(|t| *t == Type::Err) { return Type::Err; }
        let elem = match &tys[0] {
            Type::Arr(t) if !matches!(**t, Type::Any) => (**t).clone(),
            Type::Arr(_) | Type::Any => return Type::Any,
            o => { self.e(line, format!("'{}' necesita una lista, no {}", base, o)); return Type::Err; }
        };
        if base == "join" {
            if tys[1] != Type::Str { self.e(line, format!("argumento 2 de 'join': se esperaba string y llegó {}", tys[1])); return Type::Err; }
            self.sites.insert(id, Site { base: base.into(), line, elem, aux: Type::Str, mode: Mode::None, caps: vec![], lam: None, lam_ret: Type::Void, fty: None });
            return Type::Str;
        }
        let aux = if base == "reduce" { tys[1].clone() } else { Type::Void };
        if base == "reduce" && matches!(aux, Type::Any | Type::Void) { return Type::Any; }
        let (mode, lam_ret, caps, fty) = if let Some(l) = &lam {
            // lambda corta: `_` es el elemento, `acc` el acumulador
            let mut sc = HashMap::new();
            sc.insert("_".to_string(), (elem.clone(), false));
            if base == "reduce" { sc.insert("acc".to_string(), (aux.clone(), false)); }
            self.scopes.push(sc);
            let t = self.expr(l);
            self.scopes.pop();
            let mut names = vec![];
            crate::generics::vars_in(l, &self.lams, &mut names);
            let mut caps: Vec<(String, Type)> = vec![];
            for n in names {
                if n == "_" || (base == "reduce" && n == "acc") || caps.iter().any(|c| c.0 == n) { continue; }
                if let Some((ty, _)) = self.lookup(&n) { if !matches!(ty, Type::Func(..)) { caps.push((n, ty)); } }
            }
            if matches!(t, Type::Any) { return Type::Any; }
            if t == Type::Err { return Type::Err; }
            (Mode::Short, t, caps, None)
        } else if let Some(i) = fp {
            let ft = tys[i].clone();
            let (ps, r) = match &ft { Type::Func(ps, r) => (ps.clone(), (**r).clone()), Type::Err => return Type::Err, o => { self.e(line, format!("'{}' necesita una función, no {}", base, o)); return Type::Err; } };
            let wantp = if base == "reduce" { 2 } else { 1 };
            if ps.len() != wantp { self.e(line, format!("'{}': la función debe tener {} parámetro(s)", base, wantp)); return Type::Err; }
            if !compat(&ps[ps.len() - 1], &elem) { self.e(line, format!("'{}': la función recibe {} pero la lista es de {}", base, ps[ps.len() - 1], elem)); return Type::Err; }
            let named = matches!(&args[i].k, EK::Var(n) if self.lookup(n).is_none() && self.funcs.contains_key(n));
            let m = if named { if let EK::Var(n) = &args[i].k { Mode::Named(n.clone()) } else { Mode::Value } } else { Mode::Value };
            (m, r, vec![], Some(ft))
        } else { (Mode::None, Type::Void, vec![], None) };
        let ret = match base {
            "map" => { if lam_ret == Type::Void { self.e(line, "map: la función no devuelve nada".into()); return Type::Err; } Type::Arr(Box::new(lam_ret.clone())) }
            "filter" => { if lam_ret != Type::Bool { self.e(line, format!("filter: la condición debe ser bool, no {}", lam_ret)); return Type::Err; } Type::Arr(Box::new(elem.clone())) }
            "reduce" => { if !compat(&aux, &lam_ret) { self.e(line, format!("reduce: el acumulador es {} y la función devuelve {}", aux, lam_ret)); return Type::Err; } aux.clone() }
            "each" => Type::Void,
            "tap" => Type::Arr(Box::new(elem.clone())),
            "sort" | "uniq" => { if !matches!(elem, Type::Int | Type::Float | Type::Str | Type::Bool) { self.e(line, format!("{} necesita elementos int, float o string, no {}", base, elem)); return Type::Err; } Type::Arr(Box::new(elem.clone())) }
            "sort_by" => { if !matches!(lam_ret, Type::Int | Type::Float | Type::Str) { self.e(line, format!("sort_by: la clave debe ser int, float o string, no {}", lam_ret)); return Type::Err; } Type::Arr(Box::new(elem.clone())) }
            _ => Type::Err,
        };
        self.sites.insert(id, Site { base: base.into(), line, elem, aux, mode, caps, lam, lam_ret, fty });
        ret
    }

    fn argc(&mut self, line: usize, name: &str, n: usize, got: usize) -> bool {
        if n != got { self.e(line, format!("'{}' espera {} argumento(s), recibió {}", name, n, got)); false } else { true }
    }

    fn expr(&mut self, e: &Expr) -> Type {
        let line = e.line;
        match &e.k {
            EK::Int(_) => Type::Int,
            EK::Float(_) => Type::Float,
            EK::Str(_) => Type::Str,
            EK::Bool(_) => Type::Bool,
            EK::Var(n) => match self.lookup(n) {
                Some((t, _)) => t,
                None => match self.funcs.get(n) {
                    // nombre de función usado como valor
                    Some((ps, r)) => Type::Func(ps.clone(), Box::new(r.clone())),
                    None => {
                        let hint = if self.in_lambda { " (las funciones anónimas no capturan variables de fuera: pásalas como parámetro)" } else { "" };
                        self.e(line, format!("variable '{}' no declarada{}", n, hint));
                        Type::Err
                    }
                },
            },
            EK::Un(op, a) => {
                let t = self.expr(a);
                if t == Type::Err { return Type::Err; }
                if op == "-" && is_vector(&t) {
                    self.vops.insert(e as *const Expr as usize, "__vneg");
                    t
                } else if op == "-" {
                    if t == Type::Int || t == Type::Float { t } else { self.e(line, format!("'-' no vale para {}", t)); Type::Err }
                } else if t == Type::Bool { Type::Bool } else { self.e(line, format!("'!' no vale para {}", t)); Type::Err }
            }
            EK::Bin(op, a, b) => {
                let ta = self.expr(a);
                let tb = self.expr(b);
                let cmp = matches!(op.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||");
                if ta == Type::Err || tb == Type::Err { return if cmp { Type::Bool } else { Type::Err }; }
                let num = |t: &Type| *t == Type::Int || *t == Type::Float;
                if (is_vector(&ta) || is_vector(&tb)) && matches!(op.as_str(), "+" | "-" | "*" | "/") {
                    return self.vector_op(e, op, a, b, ta, tb);
                }
                // int con float: el int se convierte
                let (ta, tb) = if num(&ta) && num(&tb) && ta != tb && op != "%" && op != "&&" && op != "||" {
                    (self.coerce(&Type::Float, a, ta), self.coerce(&Type::Float, b, tb))
                } else { (ta, tb) };
                match op.as_str() {
                    "&&" | "||" => {
                        if ta != Type::Bool || tb != Type::Bool { self.e(line, format!("'{}' necesita bool, recibió {} y {}", op, ta, tb)); }
                        Type::Bool
                    }
                    "==" | "!=" => {
                        if !compat(&ta, &tb) { self.e(line, format!("no se puede comparar {} con {}", ta, tb)); }
                        Type::Bool
                    }
                    "<" | ">" | "<=" | ">=" => {
                        if ta != tb || !(num(&ta) || ta == Type::Str) { self.e(line, format!("'{}' no vale entre {} y {}", op, ta, tb)); }
                        Type::Bool
                    }
                    "+" if ta == Type::Str && tb == Type::Str => Type::Str,
                    "%" => {
                        if ta == Type::Int && tb == Type::Int { Type::Int } else { self.e(line, format!("'%' solo vale entre int, no {} y {}", ta, tb)); Type::Err }
                    }
                    _ => {
                        if ta == tb && num(&ta) { ta } else {
                            self.e(line, format!("'{}' no vale entre {} y {} (usa float(x) o int(x) para convertir)", op, ta, tb));
                            Type::Err
                        }
                    }
                }
            }
            EK::Call(name, args) => {
                if let Some((base, id)) = crate::generics::split(name) { return self.generic(line, base, id, args); }
                // `x.metodo(...)`: se busca `Struct__metodo` según el tipo de `x`
                if let Some((id, f)) = method_split(name) {
                    if args.is_empty() { return Type::Err; }
                    let t0 = self.expr(&args[0]);
                    return match &t0 {
                        Type::Struct(s) => {
                            let full = format!("{}__{}", s, f);
                            if self.funcs.contains_key(&full) {
                                self.msites.insert(id, full.clone());
                                let e2 = Expr { k: EK::Call(full, args.clone()), line };
                                self.expr(&e2)
                            } else {
                                self.e(line, format!("el struct {} no tiene el método '{}'", s, f));
                                Type::Err
                            }
                        }
                        Type::Err => Type::Err,
                        o => { self.e(line, format!("'{}' no es un método: el valor es {} (¿falta `import` del módulo?)", f, o)); Type::Err }
                    };
                }
                let tys: Vec<Type> = args.iter().map(|a| self.expr(a)).collect();
                match name.as_str() {
                    "print" => Type::Void,
                    "input" => { if args.len() > 1 { self.argc(line, name, 1, args.len()); } Type::Str }
                    "len" => {
                        if self.argc(line, name, 1, tys.len()) && !matches!(tys[0], Type::Arr(_) | Type::Dict(..) | Type::Json | Type::Str | Type::Err) {
                            self.e(line, format!("len no vale para {}", tys[0]));
                        }
                        Type::Int
                    }
                    "int" | "float" => {
                        if self.argc(line, name, 1, tys.len()) && !matches!(tys[0], Type::Int | Type::Float | Type::Str | Type::Err | Type::Bool) {
                            self.e(line, format!("{} no vale para {}", name, tys[0]));
                        }
                        if name == "int" { Type::Int } else { Type::Float }
                    }
                    "str" => { self.argc(line, name, 1, tys.len()); Type::Str }
                    "sqrt" => {
                        if self.argc(line, name, 1, tys.len()) && !matches!(self.coerce(&Type::Float, &args[0], tys[0].clone()), Type::Float | Type::Err) {
                            self.e(line, format!("sqrt necesita float, no {}", tys[0]));
                        }
                        Type::Float
                    }
                    "abs" => {
                        if self.argc(line, name, 1, tys.len()) {
                            if matches!(tys[0], Type::Int | Type::Float) { return tys[0].clone(); }
                            if tys[0] != Type::Err { self.e(line, format!("abs no vale para {}", tys[0])); }
                        }
                        Type::Err
                    }
                    "push" => {
                        if !self.argc(line, name, 2, tys.len()) { return Type::Err; }
                        match tys[0].clone() {
                            Type::Arr(inner) => {
                                if *inner == Type::Any { return Type::Arr(Box::new(tys[1].clone())); }
                                let item = self.coerce(&inner, &args[1], tys[1].clone());
                                if !compat(&inner, &item) { self.e(line, format!("push: el array es de {} y el valor es {}", inner, tys[1])); }
                                Type::Arr(inner)
                            }
                            Type::Err => Type::Err,
                            o => { self.e(line, format!("push necesita un array, no {}", o)); Type::Err }
                        }
                    }
                    n if DICT_FUNCS.contains(&n) && !self.funcs.contains_key(n) => {
                        let want = if n == "get" { 3 } else if n == "keys" || n == "values" { 1 } else { 2 };
                        if !self.argc(line, name, want, tys.len()) { return Type::Err; }
                        let (kt, vt) = match tys[0].clone() {
                            Type::Dict(k, v) => (*k, *v),
                            Type::Err => return Type::Err,
                            o => { self.e(line, format!("{} necesita un diccionario, no {}", n, o)); return Type::Err; }
                        };
                        if want >= 2 && !compat(&kt, &tys[1]) { self.e(line, format!("{}: la clave es {} y llegó {}", n, kt, tys[1])); }
                        match n {
                            "has" => Type::Bool,
                            "keys" => Type::Arr(Box::new(kt)),
                            "values" => Type::Arr(Box::new(vt)),
                            "remove" => Type::Dict(Box::new(kt), Box::new(vt)),
                            _ => {
                                if !compat(&vt, &tys[2]) { self.e(line, format!("get: el valor es {} y el valor por defecto es {}", vt, tys[2])); }
                                if vt == Type::Any { tys[2].clone() } else { vt }
                            }
                        }
                    }
                    n if STR_FUNCS.contains(&n) => {
                        let s = Type::Str;
                        let i = Type::Int;
                        let (params, ret): (Vec<Type>, Type) = match n {
                            "substr" => (vec![s.clone(), i.clone(), i.clone()], Type::Str),
                            "upper" | "lower" | "trim" => (vec![s.clone()], Type::Str),
                            "find" => (vec![s.clone(), s.clone()], Type::Int),
                            "contains" | "starts_with" | "ends_with" => (vec![s.clone(), s.clone()], Type::Bool),
                            "replace" => (vec![s.clone(), s.clone(), s.clone()], Type::Str),
                            "split" => (vec![s.clone(), s.clone()], Type::Arr(Box::new(Type::Str))),
                            "join" => (vec![Type::Arr(Box::new(Type::Str)), s.clone()], Type::Str),
                            "repeat" => (vec![s.clone(), i.clone()], Type::Str),
                            "chr" => (vec![i.clone()], Type::Str),
                            _ => (vec![s.clone()], Type::Int), // ord
                        };
                        if self.argc(line, name, params.len(), tys.len()) {
                            for (k, (p, a)) in params.iter().zip(tys.iter()).enumerate() {
                                if !compat(p, a) { self.e(line, format!("argumento {} de '{}': se esperaba {} y llegó {}", k + 1, name, p, a)); }
                            }
                        }
                        ret
                    }
                    n if crate::native::index(n).is_some() => {
                        let (params, rc) = crate::native::sig(crate::native::index(n).unwrap());
                        let ty = |c: char| match c { 'i' => Type::Int, 'f' => Type::Float, 's' => Type::Str, 'b' => Type::Bool, 'a' => Type::Arr(Box::new(Type::Str)), 'l' => Type::Arr(Box::new(Type::Int)), 'j' => Type::Json, 'J' => Type::Arr(Box::new(Type::Json)), 'x' => Type::Any, _ => Type::Void };
                        if self.argc(line, name, params.len(), tys.len()) {
                            for (k, (p, a)) in params.chars().zip(tys.iter()).enumerate() {
                                if p == 'x' { continue; }
                                if p == 'n' { if !matches!(a, Type::Int | Type::Float | Type::Err | Type::Any) { self.e(line, format!("argumento {} de '{}': se esperaba un número y llegó {}", k + 1, name, a)); } continue; }
                                let a = &self.coerce(&ty(p), &args[k], a.clone());
                                if !compat(&ty(p), a) { self.e(line, format!("argumento {} de '{}': se esperaba {} y llegó {}", k + 1, name, ty(p), a)); }
                            }
                        }
                        ty(rc)
                    }
                    "random" => { self.argc(line, name, 1, tys.len()); Type::Int }
                    "window" => { self.argc(line, name, 3, tys.len()); Type::Void }
                    "draw_clear" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "draw_text" => { self.argc(line, name, 4, tys.len()); Type::Void }
                    "ui_media" => { self.argc(line, name, 5, tys.len()); Type::Void }
                    "draw_shape" => { self.argc(line, name, 8, tys.len()); Type::Void }
                    "draw_circle" => { self.argc(line, name, 4, tys.len()); Type::Void }
                    "draw_rect" => { self.argc(line, name, 5, tys.len()); Type::Void }
                    "draw_line" => { self.argc(line, name, 5, tys.len()); Type::Void }
                    "key_down" => { self.argc(line, name, 1, tys.len()); Type::Bool }
                    "mouse_x" | "mouse_y" => { self.argc(line, name, 0, tys.len()); Type::Int }
                    "wait" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "ui_button" => { self.argc(line, name, 5, tys.len()); Type::Int }
                    "ui_textbox" => { self.argc(line, name, 4, tys.len()); Type::Int }
                    "ui_textarea" => { self.argc(line, name, 4, tys.len()); Type::Int }
                    "ui_label" => { self.argc(line, name, 5, tys.len()); Type::Int }
                    "ui_set_text" => { self.argc(line, name, 2, tys.len()); Type::Void }
                    "ui_set" => { self.argc(line, name, 3, tys.len()); Type::Void }
                    "ui_get_text" => { self.argc(line, name, 1, tys.len()); Type::Str }
                    "ui_clicked" => { self.argc(line, name, 1, tys.len()); Type::Bool }
                    "ui_checkbox" => { self.argc(line, name, 5, tys.len()); Type::Int }
                    "ui_select" => { self.argc(line, name, 5, tys.len()); Type::Int }
                    "ui_slider" => { self.argc(line, name, 7, tys.len()); Type::Int }
                    "ui_checked" => { self.argc(line, name, 1, tys.len()); Type::Bool }
                    "ui_value" => { self.argc(line, name, 1, tys.len()); Type::Int }
                                        "ui_theme" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "draw_image" => { self.argc(line, name, 3, tys.len()); Type::Void }
                    "draw_sprite_ex" => { self.argc(line, name, 11, tys.len()); Type::Void }
                    "play_tone" => { self.argc(line, name, 2, tys.len()); Type::Void }
                    "draw_sprite" => { self.argc(line, name, 9, tys.len()); Type::Void }
                    "draw_image_size" => { self.argc(line, name, 5, tys.len()); Type::Void }
                    "play_sound" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "play_sound_loop" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "play_sound_loop_volume" => { self.argc(line, name, 2, tys.len()); Type::Void }
                    "stop_sound" => { self.argc(line, name, 0, tys.len()); Type::Void }
                    "draw_text_size" => { self.argc(line, name, 5, tys.len()); Type::Void }
                    "draw_text_center" => { self.argc(line, name, 4, tys.len()); Type::Void }
                    "ui_font" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "draw_stack" | "draw_stack_space" | "draw_stack_ui" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "draw_stack_text" | "draw_stack_image" => { self.argc(line, name, 3, tys.len()); Type::Void }
                    "draw_stack_end" => { self.argc(line, name, 0, tys.len()); Type::Void }
                    "ui_box" => { self.argc(line, name, 3, tys.len()); Type::Int }
                    "ui_end" => { self.argc(line, name, 0, tys.len()); Type::Void }
                    "ui_web" => { self.argc(line, name, 4, tys.len()); Type::Void }
                    "__native" => Type::Void,
                    "ui_js" => { self.argc(line, name, 1, tys.len()); Type::Void }
                    "ui_web_next" => { self.argc(line, name, 0, tys.len()); Type::Str }
                    "ui_web_serve" => { self.argc(line, name, 2, tys.len()); Type::Str }
                    _ => match self.lookup(name).map(|(t, _)| t) {
                        // variable, parámetro, campo... de tipo función: se llama como cualquier función
                        Some(Type::Func(ps, r)) => {
                            if self.argc(line, name, ps.len(), tys.len()) {
                                for (i, (p, a)) in ps.iter().zip(tys.iter()).enumerate() {
                                    let a = &self.coerce(p, &args[i], a.clone());
                                    if !compat(p, a) { self.e(line, format!("argumento {} de '{}': se esperaba {} y llegó {}", i + 1, name, p, a)); }
                                }
                            }
                            *r
                        }
                        Some(Type::Err) => Type::Err,
                        Some(t) => { self.e(line, format!("'{}' es {} y no se puede llamar", name, t)); Type::Err }
                        None => match self.funcs.get(name).cloned() {
                        None => { self.e(line, format!("función '{}' no existe", name)); Type::Err }
                        Some((ps, r)) => {
                            if self.argc(line, name, ps.len(), tys.len()) {
                                for (i, (p, a)) in ps.iter().zip(tys.iter()).enumerate() {
                                    let a = &self.coerce(p, &args[i], a.clone());
                                    if !compat(p, a) { self.e(line, format!("argumento {} de '{}': se esperaba {} y llegó {}", i + 1, name, p, a)); }
                                }
                                if ps.iter().any(|p| *p == Type::Any) { self.note_types(name, ps.len(), &tys); }
                                if let Some(idx) = self.refs.get(name.as_str()).cloned() {
                                    for &i in &idx {
                                        match &args[i].k {
                                            EK::Var(v) => {
                                                if !matches!(self.lookup(v), Some((_, true))) {
                                                    self.e(line, format!("argumento {} de '{}': '{}' es let; un parámetro ref necesita una variable var", i + 1, name, v));
                                                }
                                                let reps = args.iter().filter(|a| matches!(&a.k, EK::Var(w) if w == v)).count();
                                                if reps > 1 { self.e(line, format!("'{}' se pasa más de una vez a '{}' y uno de los parámetros es ref", v, name)); }
                                            }
                                            // `w.campo` o `w["clave"]` / `w[i]` con raíz en una variable var: el array vuelve a su sitio al terminar
                                            EK::Field(..) | EK::Index(..) => {
                                                let mut root = &args[i];
                                                while let EK::Field(b, _) | EK::Index(b, _) = &root.k { root = b; }
                                                match &root.k {
                                                    EK::Var(v) => {
                                                        if !matches!(self.lookup(v), Some((_, true))) {
                                                            self.e(line, format!("argumento {} de '{}': '{}' es let; un parámetro ref necesita una variable var", i + 1, name, v));
                                                        }
                                                        for (j, a) in args.iter().enumerate() {
                                                            if j != i && idx.contains(&j) && format!("{:?}", a.k) == format!("{:?}", args[i].k) {
                                                                self.e(line, format!("argumento {} de '{}': el mismo lugar se pasa dos veces a parámetros ref", i + 1, name));
                                                            }
                                                        }
                                                    }
                                                    _ => self.e(line, format!("argumento {} de '{}': un parámetro ref necesita una variable o un campo/elemento de una variable", i + 1, name)),
                                                }
                                            }
                                            _ => self.e(line, format!("argumento {} de '{}': un parámetro ref necesita una variable, no una expresión", i + 1, name)),
                                        }
                                    }
                                }
                            }
                            r
                        }
                    },
                    },
                }
            }
            EK::Bind(name, caps) => {
                let tys: Vec<Type> = caps.iter().map(|a| self.expr(a)).collect();
                match self.funcs.get(name).cloned() {
                    Some((ps, r)) if ps.len() >= tys.len() => {
                        for (i, (p, a)) in ps.iter().zip(tys.iter()).enumerate() {
                            if !compat(p, a) { self.e(line, format!("la captura {} de la función anónima: se esperaba {} y llegó {}", i + 1, p, a)); }
                        }
                        let n = tys.len();
                        self.note_types(name, ps.len(), &tys);
                        Type::Func(ps[n..].to_vec(), Box::new(r))
                    }
                    _ => { self.e(line, "función anónima no válida".into()); Type::Err }
                }
            }
            EK::Field(b, f) => {
                let t = self.expr(b);
                match t {
                    Type::Struct(n) => match self.structs.get(&n).and_then(|fs| fs.iter().find(|x| x.0 == *f).map(|x| x.1.clone())) {
                        Some(ft) => ft,
                        None => { self.e(line, format!("{} no tiene el campo '{}'", n, f)); Type::Err }
                    },
                    Type::Err => Type::Err,
                    o => { self.e(line, format!("{} no tiene campos", o)); Type::Err }
                }
            }
            EK::Index(b, i) => {
                let t = self.expr(b);
                let ti = self.expr(i);
                if t == Type::Json {
                    if !matches!(ti, Type::Str | Type::Int | Type::Err) { self.e(line, format!("un json se indexa con string o int, no {}", ti)); }
                    return Type::Json;
                }
                if let Type::Dict(k, v) = &t {
                    if !compat(k, &ti) { self.e(line, format!("la clave del diccionario es {} y llegó {}", k, ti)); }
                    return (**v).clone();
                }
                if ti != Type::Int && ti != Type::Err { self.e(line, format!("el índice debe ser int, no {}", ti)); }
                match t {
                    Type::Arr(x) => *x,
                    Type::Str => Type::Str,
                    Type::Err => Type::Err,
                    o => { self.e(line, format!("no se puede indexar {}", o)); Type::Err }
                }
            }
            EK::Dict(ps) => {
                if ps.is_empty() { return Type::Dict(Box::new(Type::Any), Box::new(Type::Any)); }
                let kt = self.expr(&ps[0].0);
                let vt = self.expr(&ps[0].1);
                if !matches!(kt, Type::Str | Type::Int | Type::Err) { self.e(ps[0].0.line, format!("la clave de un diccionario debe ser string o int, no {}", kt)); }
                for (k, v) in &ps[1..] {
                    let a = self.expr(k);
                    let b = self.expr(v);
                    if !compat(&kt, &a) { self.e(k.line, format!("las claves son {} y esta es {}", kt, a)); }
                    if !compat(&vt, &b) { self.e(v.line, format!("los valores son {} y este es {}", vt, b)); }
                }
                Type::Dict(Box::new(kt), Box::new(vt))
            }
            EK::Arr(xs) => {
                if xs.is_empty() { return Type::Arr(Box::new(Type::Any)); }
                let tys: Vec<Type> = xs.iter().map(|x| self.expr(x)).collect();
                // [1, 2.5] es [float]
                let first = if tys.contains(&Type::Float) && tys[0] == Type::Int { self.coerce(&Type::Float, &xs[0], Type::Int) } else { tys[0].clone() };
                for (x, t) in xs.iter().zip(tys.iter()).skip(1) {
                    let t = self.coerce(&first, x, t.clone());
                    if !compat(&first, &t) { self.e(x.line, format!("el array es de {} y este valor es {}", first, t)); }
                }
                Type::Arr(Box::new(first))
            }
            EK::Lit(name, fields) => {
                let def = match self.structs.get(name).cloned() {
                    Some(d) => d,
                    None => { self.e(line, format!("struct '{}' no existe", name)); return Type::Err; }
                };
                for (fname, v) in fields {
                    let t = self.expr(v);
                    match def.iter().find(|x| x.0 == *fname) {
                        None => self.e(v.line, format!("{} no tiene el campo '{}'", name, fname)),
                        Some((_, ft)) => if !compat(ft, &self.coerce(ft, v, t.clone())) { self.e(v.line, format!("campo '{}' es {} pero el valor es {}", fname, ft, t)); },
                    }
                }
                for (fname, _) in &def {
                    if !fields.iter().any(|x| x.0 == *fname) { self.e(line, format!("falta el campo '{}' en {}", fname, name)); }
                }
                Type::Struct(name.clone())
            }
        }
    }
}



