//! Módulos: `import a b`, `import a as x`, `from a import f g as h`.
//!
//! Un módulo es un archivo `.sb` que se busca, en este orden, junto al programa, en `lib/` junto al programa
//! y en la biblioteca estándar incrustada en el ejecutable (carpeta `lib/` del proyecto).
//!
//! El enlazador junta todos los módulos en un único `Program` antes de comprobar tipos: los nombres
//! de cada módulo se prefijan (`math.sqrt`, `ui.Punto`) y las referencias (alias, `from`) se resuelven
//! aquí, así que el comprobador, el intérprete y el JIT no saben nada de módulos.
//!
//! `@native("nombre") func f(...)` declara en un módulo una función que es una función incorporada
//! del lenguaje; las llamadas se sustituyen por la incorporada.
use crate::ast::*;
use crate::checker::{BUILTINS, STR_FUNCS};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

/// Biblioteca estándar incrustada: (nombre del módulo, código).
const LIB: &[(&str, &str)] = &[
    ("ui", include_str!("../lib/graficos/ui.sb")),
    ("numspk", include_str!("../lib/mat/numspk.sb")),
    ("draw", include_str!("../lib/graficos/draw.sb")),
    ("estilo", include_str!("../lib/graficos/estilo.sb")),
    ("game", include_str!("../lib/graficos/game.sb")),
    ("chartjs", include_str!("../lib/graficos/chartjs.sb")),
    ("pltjs", include_str!("../lib/graficos/pltjs.sb")),
    ("plt", include_str!("../lib/graficos/plt.sb")),
    ("spk3d", include_str!("../lib/graficos/spk3d.sb")),
    ("fs", include_str!("../lib/datos/fs.sb")),
    ("os", include_str!("../lib/os.sb")),
    ("sql", include_str!("../lib/datos/sql.sb")),
    ("local_storage", include_str!("../lib/datos/local_storage.sb")),
    ("session_storage", include_str!("../lib/datos/session_storage.sb")),
    ("time", include_str!("../lib/time.sb")),
    ("net", include_str!("../lib/web/net.sb")),
    ("err", include_str!("../lib/err.sb")),
    ("text", include_str!("../lib/text.sb")),
    ("re", include_str!("../lib/re.sb")),
    ("xml", include_str!("../lib/web/xml.sb")),
    ("serial", include_str!("../lib/hardware/serial.sb")),
    ("audio", include_str!("../lib/hardware/audio.sb")),
    ("mix", include_str!("../lib/hardware/mix.sb")),
    ("evt", include_str!("../lib/evt.sb")),
    ("wifi", include_str!("../lib/hardware/wifi.sb")),
    ("json", include_str!("../lib/web/json.sb")),
    ("csv", include_str!("../lib/web/csv.sb")),
    ("math", include_str!("../lib/mat/math.sb")),
    ("stats", include_str!("../lib/mat/stats.sb")),
    ("mat", include_str!("../lib/mat/mat.sb")),
    ("complex", include_str!("../lib/mat/complex.sb")),
    ("sdr", include_str!("../lib/hardware/sdr.sb")),
    ("calc", include_str!("../lib/mat/calc.sb")),
    ("azar", include_str!("../lib/mat/azar.sb")),
    ("decimal", include_str!("../lib/mat/decimal.sb")),
    ("panda", include_str!("../lib/datos/panda.sb")),
    ("adsb", include_str!("../lib/hardware/adsb.sb")),
    ("aviones", include_str!("../lib/web/aviones.sb")),
    ("mapa", include_str!("../lib/web/mapa.sb")),
    ("path", include_str!("../lib/datos/path.sb")),
    ("hash", include_str!("../lib/datos/hash.sb")),
    ("zip", include_str!("../lib/datos/zip.sb")),
    ("config", include_str!("../lib/datos/config.sb")),
    ("coleccion", include_str!("../lib/datos/coleccion.sb")),
    ("calendario", include_str!("../lib/calendario/calendario.sb")),
    ("calendarios", include_str!("../lib/calendario/calendarios.sb")),
    ("cal_sol", include_str!("../lib/calendario/cal_sol.sb")),
    ("cal_horas", include_str!("../lib/calendario/cal_horas.sb")),
    ("cal_festivos", include_str!("../lib/calendario/cal_festivos.sb")),
    ("cal_curio", include_str!("../lib/calendario/cal_curio.sb")),
    ("cal_agenda", include_str!("../lib/calendario/cal_agenda.sb")),
    ("cal_datos", include_str!("../lib/calendario/cal_datos.sb")),
];

struct Module {
    name: String,
    funcs: HashSet<String>,
    structs: HashSet<String>,
    globals: HashSet<String>,
    /// nombre local -> función incorporada
    natives: HashMap<String, String>,
}

#[derive(Clone)]
enum Res { Func(String), Struct(String), Global(String), Native(String) }

impl Module {
    fn member(&self, m: &str) -> Option<Res> {
        let q = |n: &str| format!("{}.{}", self.name, n);
        if let Some(b) = self.natives.get(m) { return Some(Res::Native(b.clone())); }
        if self.funcs.contains(m) { return Some(Res::Func(q(m))); }
        if self.structs.contains(m) { return Some(Res::Struct(q(m))); }
        if self.globals.contains(m) { return Some(Res::Global(q(m))); }
        None
    }
}

struct Scope<'a> {
    mods: HashMap<String, String>,
    from: HashMap<String, Res>,
    /// nombre local de un `from` -> (módulo, nombre en el módulo), para elegir por número de argumentos
    origin: HashMap<String, (String, String)>,
    own: Option<&'a Module>,
    all: &'a HashMap<String, Module>,
    ctx: String,
}

struct Rw<'a, 'b> {
    sc: &'b Scope<'a>,
    locals: HashSet<String>,
    /// variables del nivel superior del programa o módulo (una llamada `v.f(...)` con `v` de ellas es un método)
    tops: HashSet<String>,
    err: Option<String>,
}

impl<'a, 'b> Rw<'a, 'b> {
    fn fail(&mut self, line: usize, msg: String) {
        if self.err.is_none() { self.err = Some(format!("{}línea {}: {}", self.sc.ctx, line, msg)); }
    }

    fn module_member(&mut self, a: &str, f: &str, line: usize) -> Option<Res> {
        let canon = match self.sc.mods.get(a) {
            Some(c) => c,
            None => { self.fail(line, format!("el módulo '{}' no está importado (escribe `import {}`)", a, a)); return None; }
        };
        match self.sc.all.get(canon).and_then(|m| m.member(f)) {
            Some(r) => Some(r),
            None => { self.fail(line, format!("el módulo '{}' no tiene '{}'", canon, f)); None }
        }
    }

    /// Una función de módulo puede tener variantes por número de argumentos: `fill__4` atiende `fill(a, b, c, d)`.
    fn variant(&self, module: &str, f: &str, n: usize) -> Option<String> {
        let v = format!("{}__{}", f, n);
        let found = match self.sc.own {
            Some(own) if own.name == module => own.funcs.contains(&v),
            _ => self.sc.all.get(module).is_some_and(|m| m.funcs.contains(&v)),
        };
        found.then(|| format!("{}.{}", module, v))
    }

    fn struct_name(&mut self, n: &mut String, line: usize) {
        if let Some((a, f)) = n.clone().split_once('.') {
            match self.module_member(a, f, line) {
                Some(Res::Struct(m)) => *n = m,
                Some(_) => self.fail(line, format!("'{}' no es un tipo", n)),
                None => {}
            }
            return;
        }
        if let Some(own) = self.sc.own {
            if own.structs.contains(n.as_str()) { *n = format!("{}.{}", own.name, n); return; }
        }
        if let Some(Res::Struct(m)) = self.sc.from.get(n.as_str()) { *n = m.clone(); }
    }

    fn ty(&mut self, t: &mut Type, line: usize) {
        match t {
            Type::Struct(n) => self.struct_name(n, line),
            Type::Arr(i) => self.ty(i, line),
            Type::Dict(k, v) => { self.ty(k, line); self.ty(v, line); }
            Type::Func(ps, r) => { for p in ps.iter_mut() { self.ty(p, line); } self.ty(r, line); }
            _ => {}
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        let line = e.line;
        // módulo.CONSTANTE
        if let EK::Field(b, f) = &e.k {
            if let EK::Var(a) = &b.k {
                if self.sc.mods.contains_key(a.as_str()) && !self.locals.contains(a.as_str()) {
                    let (a, f) = (a.clone(), f.clone());
                    match self.module_member(&a, &f, line) {
                        Some(Res::Global(m)) | Some(Res::Func(m)) | Some(Res::Native(m)) => e.k = EK::Var(m),
                        Some(_) => self.fail(line, format!("'{}.{}' no es una constante (¿falta llamarla con paréntesis?)", a, f)),
                        None => {}
                    }
                    return;
                }
            }
        }
        match &mut e.k {
            EK::Int(_) | EK::Float(_) | EK::Str(_) | EK::Bool(_) => {}
            EK::Var(n) => {
                if !self.locals.contains(n.as_str()) {
                    if let Some(own) = self.sc.own {
                        if own.globals.contains(n.as_str()) { *n = format!("{}.{}", own.name, n); return; }
                        // nombre de función usado como valor (argumento de otra función)
                        if let Some(b) = own.natives.get(n.as_str()) { *n = b.clone(); return; }
                        if own.funcs.contains(n.as_str()) { *n = format!("{}.{}", own.name, n); return; }
                    }
                    if let Some(Res::Global(m)) | Some(Res::Func(m)) | Some(Res::Native(m)) = self.sc.from.get(n.as_str()) { *n = m.clone(); }
                }
            }
            EK::Un(_, b) => self.expr(b),
            EK::Bin(_, a, b) => { self.expr(a); self.expr(b); }
            EK::Index(a, b) => { self.expr(a); self.expr(b); }
            EK::Field(b, _) => self.expr(b),
            EK::Arr(xs) => for x in xs { self.expr(x); },
            EK::Dict(ps) => for (k, v) in ps { self.expr(k); self.expr(v); },
            EK::Bind(n, xs) => {
                for x in xs.iter_mut() { self.expr(x); }
                if let Some(own) = self.sc.own { if own.funcs.contains(n.as_str()) { *n = format!("{}.{}", own.name, n); } }
            }
            EK::Lit(n, fields) => {
                self.struct_name(n, line);
                for (_, v) in fields { self.expr(v); }
            }
            EK::Call(name, args) => {
                for a in args.iter_mut() { self.expr(a); }
                if let Some((a, f)) = name.clone().split_once('.') {
                    // `x.metodo(...)` con `x` una variable (no un módulo): llamada a un método, que se resuelve al conocer su tipo
                    if self.locals.contains(a) || ((self.tops.contains(a) || self.sc.own.is_some_and(|o| o.globals.contains(a))) && !self.sc.mods.contains_key(a)) {
                        let mut recv = Expr { k: EK::Var(a.to_string()), line };
                        self.expr(&mut recv);
                        args.insert(0, recv);
                        *name = method_name(f);
                        return;
                    }
                    if let Some(v) = self.sc.mods.get(a).and_then(|c| self.variant(c, f, args.len())) { *name = v; return; }
                    match self.module_member(a, f, line) {
                        Some(Res::Func(m)) | Some(Res::Native(m)) => *name = m,
                        Some(_) => self.fail(line, format!("'{}' no es una función", name)),
                        None => {}
                    }
                    return;
                }
                if self.locals.contains(name.as_str()) { return; } // parámetro de tipo función
                if let Some(own) = self.sc.own {
                    if let Some(v) = self.variant(&own.name, name, args.len()) { *name = v; return; }
                    if let Some(b) = own.natives.get(name.as_str()) { *name = b.clone(); return; }
                    if own.funcs.contains(name.as_str()) { *name = format!("{}.{}", own.name, name); return; }
                }
                if let Some(v) = self.sc.origin.get(name.as_str()).and_then(|(m, f)| self.variant(m, f, args.len())) { *name = v; return; }
                if let Some(Res::Func(m)) | Some(Res::Native(m)) = self.sc.from.get(name.as_str()) { *name = m.clone(); }
            }
        }
    }

    fn stmts(&mut self, b: &mut [Stmt]) { for s in b { self.stmt(s); } }

    fn stmt(&mut self, s: &mut Stmt) {
        match s {
            Stmt::Let { ty, init, line, .. } => {
                if let Some(t) = ty { self.ty(t, *line); }
                self.expr(init);
            }
            Stmt::Assign { target, value, .. } => { self.expr(target); self.expr(value); }
            Stmt::Expr(e) => self.expr(e),
            Stmt::If { cond, then, els } => { self.expr(cond); self.stmts(then); self.stmts(els); }
            Stmt::While { cond, body } => { self.expr(cond); self.stmts(body); }
            Stmt::Range { from, to, body, .. } => { self.expr(from); self.expr(to); self.stmts(body); }
            Stmt::Each { iter, body, .. } => { self.expr(iter); self.stmts(body); }
            Stmt::Try { body, handler, .. } => { self.stmts(body); self.stmts(handler); }
            Stmt::Return(e, _) => { if let Some(e) = e { self.expr(e); } }
            Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }
}

fn collect_locals(b: &[Stmt], out: &mut HashSet<String>) {
    for s in b {
        match s {
            Stmt::Let { name, global: false, .. } => { out.insert(name.clone()); }
            Stmt::If { then, els, .. } => { collect_locals(then, out); collect_locals(els, out); }
            Stmt::While { body, .. } => collect_locals(body, out),
            Stmt::Range { var, body, .. } | Stmt::Each { var, body, .. } => { out.insert(var.clone()); collect_locals(body, out); }
            Stmt::Try { body, var, handler } => { if let Some(v) = var { out.insert(v.clone()); } collect_locals(body, out); collect_locals(handler, out); }
            _ => {}
        }
    }
}

/// Los literales de struct que no dan un campo con valor por defecto (`float vx = 0.0`) lo reciben.
fn fill_defaults(p: &mut Program) {
    let defs: HashMap<String, Vec<(String, Expr)>> = p.structs.iter().filter(|s| !s.defaults.is_empty()).map(|s| (s.name.clone(), s.defaults.clone())).collect();
    if defs.is_empty() { return; }
    let mut f = |e: &mut Expr| {
        if let EK::Lit(n, fs) = &mut e.k {
            if let Some(ds) = defs.get(n.as_str()) {
                for (fname, d) in ds {
                    if !fs.iter().any(|(k, _)| k == fname) { fs.push((fname.clone(), d.clone())); }
                }
            }
        }
    };
    crate::hof::for_exprs(&mut p.stmts, &mut f);
    for fd in p.funcs.iter_mut() { crate::hof::for_exprs(&mut fd.body, &mut f); }
}

/// Reescribe un programa (el principal o un módulo) con su ámbito de importaciones.
fn rewrite(p: &mut Program, sc: &Scope) -> R<()> {
    let mut err: Option<String> = None;
    let mut keep = |e: Option<String>| { if err.is_none() { err = e; } };
    let mut tops: HashSet<String> = HashSet::new();
    collect_locals(&p.stmts, &mut tops);
    // una variable global con el nombre de un módulo importado haría ambiguo `a.f()` (¿módulo o método?)
    for s in p.stmts.iter() {
        if let Stmt::Let { name, line, .. } = s {
            if sc.mods.contains_key(name) {
                return Err(format!("{}: '{}' ya es un módulo importado; cambia el nombre de la variable o el alias del import (así `{}.algo()` no es ambiguo)", at(*line), name, name));
            }
        }
    }
    for s in p.structs.iter_mut() {
        let mut rw = Rw { sc, locals: HashSet::new(), tops: tops.clone(), err: None };
        for (_, t) in s.fields.iter_mut() { rw.ty(t, s.line); }
        for (_, d) in s.defaults.iter_mut() { rw.expr(d); }
        keep(rw.err);
    }
    for f in p.funcs.iter_mut() {
        let mut locals: HashSet<String> = f.params.iter().map(|(n, _)| n.clone()).collect();
        collect_locals(&f.body, &mut locals);
        let mut rw = Rw { sc, locals, tops: tops.clone(), err: None };
        for (_, t) in f.params.iter_mut() { rw.ty(t, f.line); }
        rw.ty(&mut f.ret, f.line);
        rw.stmts(&mut f.body);
        keep(rw.err);
    }
    let mut locals = HashSet::new();
    collect_locals(&p.stmts, &mut locals);
    let mut rw = Rw { sc, locals, tops, err: None };
    rw.stmts(&mut p.stmts);
    keep(rw.err);
    match err { Some(e) => Err(e), None => Ok(()) }
}

/// Los módulos numeran sus líneas a partir de `n * 1_000_000` para que un error en código de librería
/// diga de qué archivo es (`línea 90 de mat`). `at` convierte el número guardado en el texto que se muestra.
static MODS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Olvida los módulos numerados (el modo interactivo vuelve a enlazar en cada entrada).
pub fn reset_names() { MODS.lock().unwrap().clear(); }

pub fn at(line: usize) -> String {
    if line >= 1_000_000 {
        let names = MODS.lock().unwrap();
        if let Some(n) = names.get(line / 1_000_000 - 1) { return format!("línea {} de {}", line % 1_000_000, n); }
    }
    format!("línea {}", line)
}

fn shift_expr(e: &mut Expr, b: usize) {
    e.line += b;
    match &mut e.k {
        EK::Un(_, x) | EK::Field(x, _) => shift_expr(x, b),
        EK::Bin(_, l, r) | EK::Index(l, r) => { shift_expr(l, b); shift_expr(r, b); }
        EK::Call(_, xs) | EK::Arr(xs) | EK::Bind(_, xs) => for x in xs { shift_expr(x, b) },
        EK::Lit(_, fs) => for (_, x) in fs { shift_expr(x, b) },
        EK::Dict(ps) => for (k, v) in ps { shift_expr(k, b); shift_expr(v, b); },
        _ => {}
    }
}

fn shift_stmts(ss: &mut [Stmt], b: usize) {
    for s in ss {
        match s {
            Stmt::Let { init, line, .. } => { *line += b; shift_expr(init, b); }
            Stmt::Assign { target, value, line, .. } => { *line += b; shift_expr(target, b); shift_expr(value, b); }
            Stmt::Expr(e) => shift_expr(e, b),
            Stmt::If { cond, then, els } => { shift_expr(cond, b); shift_stmts(then, b); shift_stmts(els, b); }
            Stmt::While { cond, body } => { shift_expr(cond, b); shift_stmts(body, b); }
            Stmt::Range { from, to, body, .. } => { shift_expr(from, b); shift_expr(to, b); shift_stmts(body, b); }
            Stmt::Each { iter, body, .. } => { shift_expr(iter, b); shift_stmts(body, b); }
            Stmt::Try { body, handler, .. } => { shift_stmts(body, b); shift_stmts(handler, b); }
            Stmt::Return(e, l) => { *l += b; if let Some(e) = e { shift_expr(e, b); } }
            Stmt::Break(l) | Stmt::Continue(l) => *l += b,
        }
    }
}

fn shift_program(p: &mut Program, b: usize) {
    for s in p.structs.iter_mut() { s.line += b; }
    for f in p.funcs.iter_mut() { f.line += b; shift_stmts(&mut f.body, b); }
    shift_stmts(&mut p.stmts, b);
}

struct Linker {
    dir: PathBuf,
    /// carpeta del archivo que se está cargando
    here: Vec<PathBuf>,
    files: HashMap<String, PathBuf>,
    mods: HashMap<String, Module>,
    structs: Vec<StructDef>,
    funcs: Vec<FuncDef>,
    stmts: Vec<Stmt>,
    loading: Vec<String>,
    /// firma de las funciones incorporadas declaradas con @native, por nombre completo
    sigs: HashMap<String, crate::hof::Sig>,
}

impl Linker {
    /// Librería (`import mat`): la de la carpeta `lib/` del programa o la que trae spk.
    fn library(&self, name: &str) -> Option<(String, Option<PathBuf>)> {
        let d = self.dir.join("lib");
        if let Ok(t) = std::fs::read_to_string(d.join(format!("{}.sb", name))) { return Some((t, Some(d))); }
        LIB.iter().find(|(n, _)| *n == name).map(|(_, t)| (t.to_string(), None))
    }

    /// Archivo (`import "ruta"`): relativo a quien lo importa y, si no, a la carpeta del programa.
    fn find_file(&self, path: &str) -> Option<PathBuf> {
        let mut p = PathBuf::from(path.replace('\\', "/"));
        if p.extension().is_none_or(|e| e != "sb") { p = PathBuf::from(format!("{}.sb", p.display())); }
        self.here.last().into_iter().chain([&self.dir]).map(|d| d.join(&p)).find(|f| f.is_file())
    }

    fn reserved(n: &str) -> bool { BUILTINS.contains(&n) || STR_FUNCS.contains(&n) }

    /// Carga los módulos de `imports` y devuelve (alias -> módulo, nombre local -> recurso).
    fn scope_for(&mut self, imports: &[Import], ctx: &str) -> R<(HashMap<String, String>, HashMap<String, Res>, HashMap<String, (String, String)>)> {
        let mut mods: HashMap<String, String> = HashMap::new();
        let mut from: HashMap<String, Res> = HashMap::new();
        let mut origin: HashMap<String, (String, String)> = HashMap::new();
        for im in imports {
            let key = self.load(im, ctx)?;
            let m = &self.mods[&key];
            if im.names.is_empty() {
                let a = im.alias.clone().unwrap_or_else(|| im.module.clone());
                match mods.get(&a) {
                    Some(prev) if *prev != key => return Err(format!("{}línea {}: el nombre '{}' ya se usa para otro import; dale otro con 'as'", ctx, im.line, a)),
                    _ => { mods.insert(a, key.clone()); }
                }
            } else {
                for (n, alias) in &im.names {
                    let r = m.member(n).ok_or_else(|| format!("{}línea {}: el módulo '{}' no tiene '{}'", ctx, im.line, im.module, n))?;
                    let local = alias.clone().unwrap_or_else(|| n.clone());
                    origin.insert(local.clone(), (key.clone(), n.clone()));
                    if from.insert(local.clone(), r).is_some() {
                        return Err(format!("{}línea {}: el nombre '{}' está importado dos veces", ctx, im.line, local));
                    }
                }
            }
        }
        Ok((mods, from, origin))
    }

    /// Carga lo que pide `im` y devuelve el nombre interno del módulo.
    fn load(&mut self, im: &Import, ctx: &str) -> R<String> {
        let line = im.line;
        let mut found: Option<PathBuf> = None;
        let key = match &im.file {
            None => im.module.clone(),
            Some(path) => {
                if im.module == "rs" || LIB.iter().any(|(n, _)| *n == im.module) {
                    return Err(format!("{}línea {}: '{}' es el nombre de una librería y no se puede usar para un archivo: renómbralo (la librería es `import {}`, sin comillas)", ctx, line, im.module, im.module));
                }
                let f = self.find_file(path).ok_or_else(|| format!("{}línea {}: no encuentro el archivo '{}'", ctx, line, path))?;
                let f = f.canonicalize().unwrap_or(f);
                // puede haber una librería propia en `lib/` con el mismo nombre
                let key = if self.library(&im.module).is_some() { format!("{}_sb", im.module) } else { im.module.clone() };
                if self.files.get(&key).is_some_and(|prev| *prev != f) { return Err(format!("{}línea {}: hay dos archivos distintos que se llaman '{}'", ctx, line, im.module)); }
                self.files.insert(key.clone(), f.clone());
                found = Some(f);
                key
            }
        };
        let name = key.as_str();
        if self.mods.contains_key(name) { return Ok(key); }
        if self.loading.iter().any(|n| n == name) {
            let mut chain = self.loading.clone();
            chain.push(name.to_string());
            return Err(format!("{}línea {}: importación circular: {}", ctx, line, chain.join(" -> ")));
        }
        if found.is_none() && name == "rs" && crate::rs::has_group("rs") {
            // módulo virtual: las `pub fn` de los bloques rs{} del programa
            let mut me = Module { name: name.to_string(), funcs: HashSet::new(), structs: HashSet::new(), globals: HashSet::new(), natives: HashMap::new() };
            for (n, params, ret) in crate::rs::exports("rs").map_err(|e| format!("{}línea {}: rs{{}}: {}", ctx, line, e))? {
                let ty = |c: char| match c { 'i' => Type::Int, 'f' => Type::Float, 'b' => Type::Bool, 's' => Type::Str, _ => Type::Void };
                let b = format!("rs.rs.{}", n);
                me.natives.insert(n, b.clone());
                self.sigs.insert(b, (params.chars().map(ty).collect(), ty(ret)));
            }
            self.mods.insert(name.to_string(), me);
            return Ok(key);
        }
        let (src, origin) = match &found {
            Some(f) => (std::fs::read_to_string(f).map_err(|e| format!("{}línea {}: no puedo leer '{}': {}", ctx, line, f.display(), e))?, f.parent().map(|d| d.to_path_buf())),
            None => self.library(name).ok_or_else(|| {
                if self.dir.join(format!("{}.sb", name)).is_file() { format!("{}línea {}: no encuentro la librería '{}'. Si es un archivo tuyo, ponlo entre comillas: import \"{}\"", ctx, line, name, name) }
                else { format!("{}línea {}: no encuentro el módulo '{}'", ctx, line, name) }
            })?,
        };
        let mctx = format!("módulo '{}': ", im.module);
        let parent = origin.clone();
        crate::rs::set_origin(origin.map(|d| (d, name.to_string())));
        let lexed = crate::lexer::lex(&src);
        crate::rs::set_origin(None);
        let toks = lexed.map_err(|e| format!("{}{}", mctx, e))?;
        let mut prog = crate::parser::Parser::new(toks).program().map_err(|e| format!("{}{}", mctx, e))?;
        crate::capture::lift(&mut prog);
        // bloques rs{} del módulo: sus `pub fn` pasan a ser funciones nativas del módulo
        let has_rs = crate::rs::has_group(name);
        if has_rs {
            prog.stmts.retain(|s| !matches!(s, Stmt::Expr(Expr { k: EK::Call(n, a), .. }) if n == "__native" && matches!(a.first(), Some(Expr { k: EK::Str(l), .. }) if l == "rs" || l == "c")));
        }

        for s in &prog.stmts {
            match s {
                Stmt::Let { global: true, .. } => {}
                _ => return Err(format!("{}un módulo solo puede declarar funciones, structs y `global let`/`global var`", mctx)),
            }
        }

        self.loading.push(name.to_string());
        if let Some(d) = &parent { self.here.push(d.clone()); }
        let mut imports = std::mem::take(&mut prog.imports);
        if name != "math" { auto_math(&mut prog, &mut imports); }
        // `fail(mensaje)` también se usa sin importar dentro de un módulo, igual que en el programa
        if name != "err" {
            let bound = imports.iter().any(|i| i.alias.as_deref() == Some("fail") || i.module == "err" || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == "fail"));
            let own = prog.funcs.iter().any(|f| f.name == "fail") || prog.stmts.iter().any(|s| matches!(s, Stmt::Let { name: n, global: true, .. } if n == "fail"));
            if !bound && !own { imports.push(Import { module: "err".into(), file: None, alias: None, names: vec![("fail".into(), None)], line: 0 }); }
        }
        let scope_parts = self.scope_for(&imports, &mctx);
        if parent.is_some() { self.here.pop(); }
        self.loading.pop();
        let (mods, from, origin) = scope_parts?;

        let mut me = Module { name: name.to_string(), funcs: HashSet::new(), structs: HashSet::new(), globals: HashSet::new(), natives: HashMap::new() };
        for st in &prog.structs { me.structs.insert(st.name.clone()); }
        if has_rs {
            for (n, params, ret) in crate::rs::exports(name).map_err(|e| format!("{}rs{{}}: {}", mctx, e))? {
                let ty = |c: char| match c { 'i' => Type::Int, 'f' => Type::Float, 'b' => Type::Bool, 's' => Type::Str, _ => Type::Void };
                let b = format!("rs.{}.{}", name, n);
                me.natives.insert(n, b.clone());
                self.sigs.insert(b, (params.chars().map(ty).collect(), ty(ret)));
            }
        }
        for f in &prog.funcs {
            // `draw.push()` / `ui.pop()`: estos módulos pueden usar `push`, porque siempre se llama con prefijo
            let estilo = f.name == "push" && matches!(name, "draw" | "ui");
            if f.native.is_none() && Self::reserved(&f.name) && !estilo { return Err(format!("{}línea {}: '{}' es un nombre reservado del lenguaje", mctx, f.line, f.name)); }
            match &f.native {
                Some(b) => {
                    let known = if b.contains('.') { crate::native::index(b).is_some() } else { Self::reserved(b) };
                    if !known {
                        return Err(format!("{}línea {}: @native(\"{}\") no es una función incorporada", mctx, f.line, b));
                    }
                    me.natives.insert(f.name.clone(), b.clone());
                    self.sigs.insert(b.clone(), (f.params.iter().map(|(_, t)| t.clone()).collect(), f.ret.clone()));
                }
                None => { me.funcs.insert(f.name.clone()); }
            }
        }
        for s in &prog.stmts { if let Stmt::Let { name, .. } = s { me.globals.insert(name.clone()); } }
        for f in &prog.funcs {
            if f.native.is_some() && !f.body.is_empty() { return Err(format!("{}línea {}: una función @native no lleva cuerpo", mctx, f.line)); }
        }

        {
            let sc = Scope { mods, from, origin, own: Some(&me), all: &self.mods, ctx: mctx.clone() };
            rewrite(&mut prog, &sc)?;
        }

        let base = {
            let mut names = MODS.lock().unwrap();
            names.push(format!("{}.sb", im.module));
            names.len() * 1_000_000
        };
        shift_program(&mut prog, base);
        for mut st in prog.structs { st.name = format!("{}.{}", name, st.name); self.structs.push(st); }
        for mut f in prog.funcs {
            if f.native.is_some() { continue; }
            f.name = format!("{}.{}", name, f.name);
            self.funcs.push(f);
        }
        for mut s in prog.stmts {
            if let Stmt::Let { name: n, .. } = &mut s { *n = format!("{}.{}", name, n); }
            self.stmts.push(s);
        }
        self.mods.insert(name.to_string(), me);
        Ok(key)
    }
}

/// Funciones de `math` que se usan sin `import` (y sus constantes). `min`, `max`, `clamp`, `sign` y `lerp`
/// no están aquí: admiten int y float y las genera `generics.rs`.
const MATH_CALLS: [&str; 16] = ["sin", "cos", "tan", "asin", "acos", "atan", "atan2", "exp", "ln", "log2", "log10", "pow", "floor", "ceil", "round", "trunc"];
const MATH_CONSTS: [&str; 2] = ["PI", "E"];

/// `from math import ...` implícito, solo con lo que se usa y el programa no declara ni importa.
fn auto_math(prog: &mut Program, imports: &mut Vec<Import>) {
    let mut calls: HashSet<String> = HashSet::new();
    let mut vars: HashSet<String> = HashSet::new();
    let mut note = |e: &mut Expr| match &e.k { EK::Call(n, _) => { calls.insert(n.clone()); } EK::Var(n) => { vars.insert(n.clone()); } _ => {} };
    crate::hof::for_exprs(&mut prog.stmts, &mut note);
    for f in prog.funcs.iter_mut() { crate::hof::for_exprs(&mut f.body, &mut note); }
    let own = crate::hof::declared(prog);
    let wanted = MATH_CALLS.iter().filter(|n| calls.contains(**n)).chain(MATH_CONSTS.iter().filter(|n| vars.contains(**n)));
    for name in wanted {
        let bound = imports.iter().any(|i| i.alias.as_deref() == Some(*name) || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == *name));
        if !bound && !own.contains(*name) { imports.push(Import { module: "math".into(), file: None, alias: None, names: vec![(name.to_string(), None)], line: 0 }); }
    }
    // vectores y matrices de `mat`, también sin `import`
    for (name, inner) in [("dot", "dot"), ("cross", "cross"), ("transpose", "transpose"), ("matmul", "mul")] {
        let bound = imports.iter().any(|i| i.alias.as_deref() == Some(name) || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == name));
        if calls.contains(name) && !bound && !own.contains(name) { imports.push(Import { module: "mat".into(), file: None, alias: None, names: vec![(inner.to_string(), Some(name.to_string()))], line: 0 }); }
    }
}

thread_local! { pub static SPK3D_SCRIPT: std::cell::Cell<bool> = std::cell::Cell::new(false); }

/// Resuelve los `import` de `main` y devuelve un programa sin importaciones.
/// `dir` es la carpeta del programa (donde se buscan los módulos del usuario).
pub fn link(mut main: Program, dir: &Path) -> R<Program> {
    let mut lk = Linker { dir: dir.to_path_buf(), here: vec![], files: HashMap::new(), mods: HashMap::new(), structs: vec![], funcs: vec![], stmts: vec![], loading: vec![], sigs: HashMap::new() };
    let mut imports = std::mem::take(&mut main.imports);
    // comandos globales (como en Spork): `download(url, ruta)` y `fail(mensaje)` equivalen a
    // `from net import download` / `from err import fail`, salvo que el programa ya use ese nombre
    for (module, name) in [("net", "download"), ("err", "fail")] {
        let bound = imports.iter().any(|i| i.alias.as_deref() == Some(name) || i.module == name || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == name));
        let own = main.funcs.iter().any(|f| f.name == name) || main.stmts.iter().any(|s| matches!(s, Stmt::Let { name: n, global: true, .. } if n == name));
        if !bound && !own { imports.push(Import { module: module.into(), file: None, alias: None, names: vec![(name.into(), None)], line: 0 }); }
    }
    // estilo SmallBasic: las funciones de juego (`frame`, `hit_rect`, `pressed`…) se usan sin `import game`, solo si el programa las llama
    // y no define ni importa ese nombre
    {
        let mut used: HashSet<String> = HashSet::new();
        let mut note = |e: &mut Expr| { if let EK::Call(n, _) = &e.k { used.insert(n.clone()); } };
        crate::hof::for_exprs(&mut main.stmts, &mut note);
        for f in main.funcs.iter_mut() { crate::hof::for_exprs(&mut f.body, &mut note); }
        for name in ["frame", "secs", "pressed", "hit_point_rect", "hit_rect", "hit_circle", "hit_circle_rect", "sprite_frame", "anim_frame", "sprite_cell", "beep", "boom", "coin", "tilemap_draw", "tile_at"] {
            if !used.contains(name) { continue; }
            let bound = imports.iter().any(|i| i.alias.as_deref() == Some(name) || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == name));
            let own = main.funcs.iter().any(|f| f.name == name) || main.stmts.iter().any(|s| matches!(s, Stmt::Let { name: n, global: true, .. } if n == name));
            if !bound && !own { imports.push(Import { module: "game".into(), file: None, alias: None, names: vec![(name.into(), None)], line: 0 }); }
        }
    }
    auto_math(&mut main, &mut imports);
    // scripts de Spk3d: `#@spk3d` en la primera línea trae todas las funciones del módulo sin `import`
    if SPK3D_SCRIPT.with(|c| c.get()) {
        const N: &[&str] = &["decir","decir_a","elegir","aviso","sonido","esperar","azar","guardar","leer","guardar_txt","leer_txt","dar","dar_n","quitar","quitar_n","tiene","cuenta","abrir","cerrar","ir","poner","suelo","aparecer","aparecer_ex","quitar_cosa","curar","dar_arma","batalla","descansar","al_empezar","al_matar","al_fotograma","mover","caja_fisica","bola_fisica","empujar","cosa_x","cosa_y","cosa_alto","jugador_x","jugador_y","jugador_z"];
        const M: &[&str] = &["al_entrar","al_salir","al_hablar","al_recoger"];
        let mut names: Vec<&str> = N.to_vec(); names.extend(M.iter()); names.push("cada");
        for name in names {
            let bound = imports.iter().any(|i| i.alias.as_deref() == Some(name) || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == name));
            let own = main.funcs.iter().any(|f| f.name == name);
            if !bound && !own { imports.push(Import { module: "spk3d".into(), file: None, alias: None, names: vec![(name.into(), None)], line: 0 }); }
        }
    }
    // rs{} en el propio programa: sus `pub fn` se llaman directamente (`suma(2, 3)`) sin `import rs`
    if crate::rs::has_group("rs") && !imports.iter().any(|i| i.module == "rs" && !i.names.is_empty()) {
        let names: Vec<(String, Option<String>)> = crate::rs::exports("rs").map_err(|e| format!("rs{{}}: {}", e))?.into_iter()
            .filter(|(n, _, _)| !main.funcs.iter().any(|f| f.name == *n) && !imports.iter().any(|i| i.alias.as_deref() == Some(n.as_str()) || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == n)))
            .map(|(n, _, _)| (n, None)).collect();
        if !names.is_empty() { imports.push(Import { module: "rs".into(), file: None, alias: None, names, line: 0 }); }
    }
    let (mods, from, origin) = lk.scope_for(&imports, "")?;

    // los nombres importados no pueden chocar con lo que define el programa
    let mut defined: HashSet<&str> = HashSet::new();
    for f in &main.funcs { defined.insert(&f.name); }
    for s in &main.structs { defined.insert(&s.name); }
    for st in &main.stmts { if let Stmt::Let { name, global: true, .. } = st { defined.insert(name); } }
    for n in mods.keys().chain(from.keys()) {
        if defined.contains(n.as_str()) {
            let line = imports.iter().find(|i| i.alias.as_deref() == Some(n) || i.module == *n || i.names.iter().any(|(a, b)| b.as_deref().unwrap_or(a) == n)).map_or(0, |i| i.line);
            return Err(format!("línea {}: el nombre '{}' importado choca con una definición del programa", line, n));
        }
    }

    {
        let sc = Scope { mods, from, origin, own: None, all: &lk.mods, ctx: String::new() };
        rewrite(&mut main, &sc)?;
    }

    lk.structs.extend(main.structs);
    lk.funcs.extend(main.funcs);
    lk.stmts.extend(main.stmts);
    let mut out = Program { imports: vec![], structs: lk.structs, funcs: lk.funcs, stmts: lk.stmts, form: None };
    fill_defaults(&mut out);
    crate::hof::specialize(&mut out, &lk.sigs)?;
    Ok(out)
}
