//! Bloques `rs { ... }`: código Rust nativo. Se compila a una cdylib (con las dependencias `#@crate`) y se carga con libloading.
//! Las `pub fn` del bloque quedan disponibles como `rs.nombre(...)` (programa principal, con `import rs`) o como
//! `modulo.nombre(...)` (bloque dentro de `modulo.sb`: la dll se deja al lado, `modulo.dll`, y solo se recompila si cambia el código).
//! Tipos admitidos: i64, f64, bool, String, &str (parámetros) y los mismos o () (retorno).
#![allow(dead_code)]
use crate::interp::Value;
use std::cell::RefCell;
use std::path::PathBuf;
#[allow(unused_imports)]
use std::rc::Rc;
use std::sync::Mutex;

#[repr(C)]
#[derive(Clone, Copy)]
struct Val { i: i64, f: f64, p: *const u8, n: usize }

struct Func { full: String, name: String, params: &'static str, ret: char, ptr: usize, free: usize }
struct Group { name: String, origin: Option<PathBuf>, blocks: Vec<String>, crates: Vec<String>, cblocks: Vec<String>, cflags: Vec<String>, cc: Option<String>, built: bool, err: Option<String> }
struct State { groups: Vec<Group>, funcs: Vec<Func> }

static ST: Mutex<State> = Mutex::new(State { groups: Vec::new(), funcs: Vec::new() });
thread_local! { static CUR: RefCell<Option<(PathBuf, String)>> = RefCell::new(None); }

/// carpeta y nombre del módulo cuyo código se está leyendo (None = programa principal)
pub fn set_origin(o: Option<(PathBuf, String)>) { CUR.with(|c| *c.borrow_mut() = o); }

/// carpeta y nombre del programa principal: su `rs{}` / `c{}` deja ahí `<nombre>.dll`
static MAIN: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);
pub fn set_main(file: &std::path::Path) {
    let dir = file.parent().filter(|p| !p.as_os_str().is_empty()).map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    *MAIN.lock().unwrap() = file.file_stem().map(|s| (dir, s.to_string_lossy().into_owned()));
}

/// dónde dejar la dll: al lado del módulo, o al lado del programa principal
/// (ahí no se pisa una dll que ya exista y no la haya hecho spk)
#[cfg(not(target_arch = "wasm32"))]
fn beside_of(origin: &Option<PathBuf>, gname: &str, suffix: &str, ext: &str) -> Option<PathBuf> {
    if let Some(d) = origin { return Some(d.join(format!("{gname}{suffix}.{ext}"))); }
    let (dir, stem) = MAIN.lock().unwrap().clone()?;
    let b = dir.join(format!("{stem}{suffix}.{ext}"));
    if b.exists() && dll_hash(&b).is_none() {
        eprintln!("Aviso: {} ya existe y no es de spk; no la toco", b.display());
        return None;
    }
    Some(b)
}

/// `#@rs` / `spk rs`: los `rs{}` van directos al Rust generado; aquí no se compila ninguna dll, solo se leen las firmas
static DIRECT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_direct() { DIRECT.store(true, std::sync::atomic::Ordering::Relaxed); }

/// firmas de las `pub fn` sin compilar; en modo directo, las que usan otros tipos quedan solo para el propio Rust
#[cfg(not(target_arch = "wasm32"))]
fn signatures(gname: &str, blocks: &[String]) -> Vec<Func> {
    let mut v = Vec::new();
    'f: for (name, ps, ret) in parse_fns(&blocks.join("\n\n")) {
        let mut codes = String::new();
        for (_, t) in &ps { match code_of(t).filter(|c| *c != 'v') { Some(c) => codes.push(c), None => continue 'f } }
        let Some(rc) = code_of(&ret) else { continue };
        v.push(Func { full: format!("{}.{}", gname, name), name, params: Box::leak(codes.into_boxed_str()), ret: rc, ptr: 0, free: 0 });
    }
    v
}

fn group<'a>(s: &'a mut State) -> &'a mut Group {
    let cur = CUR.with(|c| c.borrow().clone());
    let name = cur.as_ref().map(|c| c.1.clone()).unwrap_or_else(|| "rs".to_string());
    if let Some(i) = s.groups.iter().position(|g| g.name == name) { return &mut s.groups[i]; }
    s.groups.push(Group { name, origin: cur.map(|c| c.0), blocks: vec![], crates: vec![], cblocks: vec![], cflags: vec![], cc: None, built: false, err: None });
    s.groups.last_mut().unwrap()
}

pub fn add_block(code: &str) {
    let mut s = ST.lock().unwrap();
    let g = group(&mut s);
    if !g.blocks.iter().any(|b| b == code) { g.blocks.push(code.to_string()); g.built = false; }
}
/// `#@mimalloc`: el ejecutable de `spk rs` usa mimalloc como gestor de memoria
static MIMALLOC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_mimalloc() { MIMALLOC.store(true, std::sync::atomic::Ordering::Relaxed); }
pub fn mimalloc() -> bool { MIMALLOC.load(std::sync::atomic::Ordering::Relaxed) }

pub fn add_crate(dep: &str) {
    let mut s = ST.lock().unwrap();
    let g = group(&mut s);
    if !g.crates.iter().any(|b| b == dep) { g.crates.push(dep.to_string()); g.built = false; }
}

pub fn add_cblock(code: &str) {
    let mut s = ST.lock().unwrap();
    let g = group(&mut s);
    if !g.cblocks.iter().any(|b| b == code) { g.cblocks.push(code.to_string()); g.built = false; }
}
/// `#@cc C:/msys64/mingw64/bin/gcc.exe`: compilador de C a usar (si no, SPK_CC o gcc/clang/cc del PATH)
pub fn set_cc(c: &str) {
    let mut s = ST.lock().unwrap();
    let g = group(&mut s);
    let c = c.trim().trim_matches('"').to_string();
    if g.cc.as_deref() != Some(c.as_str()) { g.cc = Some(c); g.built = false; }
}
/// `#@cflags -lgmp -O3`: opciones extra para el compilador de C
pub fn add_cflags(f: &str) {
    let mut s = ST.lock().unwrap();
    let g = group(&mut s);
    for w in f.split_whitespace() { if !g.cflags.iter().any(|b| b == w) { g.cflags.push(w.to_string()); g.built = false; } }
}

/// para el emisor de Rust: (grupo, bloques `rs{}`, dependencias `#@crate`, ¿tiene bloques `c{}`?)
pub fn sources() -> Vec<(String, Vec<String>, Vec<String>, bool)> {
    ST.lock().unwrap().groups.iter().map(|g| (g.name.clone(), g.blocks.clone(), g.crates.clone(), !g.cblocks.is_empty())).collect()
}

pub fn has_group(name: &str) -> bool { ST.lock().unwrap().groups.iter().any(|g| g.name == name && (!g.blocks.is_empty() || !g.cblocks.is_empty())) }

fn ensure(s: &mut State, gi: usize) {
    if s.groups[gi].built { return; }
    s.groups[gi].built = true;
    let (name, origin, blocks, crates, cblocks, cflags) = { let g = &s.groups[gi]; (g.name.clone(), g.origin.clone(), g.blocks.clone(), g.crates.clone(), g.cblocks.clone(), { let mut f = g.cflags.clone(); if let Some(c) = &g.cc { f.insert(0, format!("\u{1}CC={}", c)); } f }) };
    #[cfg(not(target_arch = "wasm32"))]
    let r = if DIRECT.load(std::sync::atomic::Ordering::Relaxed) && cblocks.is_empty() { Ok(signatures(&name, &blocks)) } else { build_all(&name, origin, &blocks, &crates, &cblocks, &cflags) };
    #[cfg(target_arch = "wasm32")]
    let r = { let _ = (&cblocks, &cflags); build(&name, origin, &blocks, &crates) };
    match r {
        Ok(f) => { s.funcs.retain(|x| !x.full.starts_with(&format!("{}.", name))); s.funcs.extend(f); }
        Err(e) => { eprintln!("rs{{}}: {}", e); s.groups[gi].err = Some(e); }
    }
}

/// `rest` = "grupo.función"
pub fn lookup(rest: &str) -> Option<usize> {
    let mut s = ST.lock().unwrap();
    let (g, _) = rest.split_once('.')?;
    let gi = s.groups.iter().position(|x| x.name == g)?;
    ensure(&mut s, gi);
    s.funcs.iter().position(|f| f.full == rest)
}

pub fn sig(k: usize) -> (&'static str, char) { let s = ST.lock().unwrap(); (s.funcs[k].params, s.funcs[k].ret) }

#[cfg(not(target_arch = "wasm32"))]
pub fn call(k: usize, a: &[Value]) -> Result<Value, String> {
    let (ptr, ret, free) = { let s = ST.lock().unwrap(); (s.funcs[k].ptr, s.funcs[k].ret, s.funcs[k].free) };
    let mut bufs: Vec<Val> = Vec::with_capacity(a.len());
    for v in a {
        bufs.push(match v {
            Value::Int(i) => Val { i: *i, f: *i as f64, p: std::ptr::null(), n: 0 },
            Value::Float(f) => Val { i: *f as i64, f: *f, p: std::ptr::null(), n: 0 },
            Value::Bool(b) => Val { i: *b as i64, f: 0.0, p: std::ptr::null(), n: 0 },
            Value::Str(s) => Val { i: 0, f: 0.0, p: s.as_ptr(), n: s.len() },
            _ => return Err("rs{}: tipo de argumento no soportado".into()),
        });
    }
    let mut out = Val { i: 0, f: 0.0, p: std::ptr::null(), n: 0 };
    let f: extern "C" fn(*const Val, *mut Val) = unsafe { std::mem::transmute(ptr) };
    f(bufs.as_ptr(), &mut out);
    Ok(match ret {
        'i' => Value::Int(out.i),
        'f' => Value::Float(out.f),
        'b' => Value::Bool(out.i != 0),
        's' => {
            let s = unsafe { String::from_utf8_lossy(std::slice::from_raw_parts(out.p, out.n)).into_owned() };
            let fr: extern "C" fn(*const u8, usize) = unsafe { std::mem::transmute(free) };
            fr(out.p, out.n);
            Value::Str(Rc::new(s))
        }
        _ => Value::Unit,
    })
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "spk")]
extern "C" {
    fn rs_call(name: *const u8, name_len: usize, args: *const Val, n: usize, out: *mut Val, buf: *mut u8, cap: usize) -> i32;
    fn rs_fetch(buf: *mut u8, cap: usize);
}

/// En WebAssembly el Rust de rs{} vive en otro módulo wasm: el pegamento JS (`sb_wasm.js`, opción `rs`) atiende la llamada.
#[cfg(target_arch = "wasm32")]
pub fn call(k: usize, a: &[Value]) -> Result<Value, String> {
    let (name, ret) = { let s = ST.lock().unwrap(); (s.funcs[k].name.clone(), s.funcs[k].ret) };
    let mut bufs: Vec<Val> = Vec::with_capacity(a.len());
    for v in a {
        bufs.push(match v {
            Value::Int(i) => Val { i: *i, f: *i as f64, p: std::ptr::null(), n: 0 },
            Value::Float(f) => Val { i: *f as i64, f: *f, p: std::ptr::null(), n: 0 },
            Value::Bool(b) => Val { i: *b as i64, f: 0.0, p: std::ptr::null(), n: 0 },
            Value::Str(s) => Val { i: 0, f: 0.0, p: s.as_ptr(), n: s.len() },
            _ => return Err("rs{}: tipo de argumento no soportado".into()),
        });
    }
    let mut out = Val { i: 0, f: 0.0, p: std::ptr::null(), n: 0 };
    let mut buf = vec![0u8; 4096];
    let rc = unsafe { rs_call(name.as_ptr(), name.len(), bufs.as_ptr(), bufs.len(), &mut out, buf.as_mut_ptr(), buf.len()) };
    if rc != 0 { return Err(format!("rs.{}: falló la llamada (¿falta cargar el wasm de rs{{}} en el pegamento JS, opción `rs`?)", name)); }
    Ok(match ret {
        'i' => Value::Int(out.i),
        'f' => Value::Float(out.f),
        'b' => Value::Bool(out.i != 0),
        's' => {
            if out.n > buf.len() { buf = vec![0u8; out.n]; unsafe { rs_fetch(buf.as_mut_ptr(), buf.len()) }; }
            Value::Str(Rc::new(String::from_utf8_lossy(&buf[..out.n]).into_owned()))
        }
        _ => Value::Unit,
    })
}

/// En WebAssembly no se compila nada: solo se leen las firmas de las `pub fn`.
#[cfg(target_arch = "wasm32")]
fn build(gname: &str, _origin: Option<PathBuf>, blocks: &[String], _crates: &[String]) -> Result<Vec<Func>, String> {
    let mut v = Vec::new();
    for (name, ps, ret) in parse_fns(&blocks.join("\n\n")) {
        let mut codes = String::new();
        for (_, t) in &ps { codes.push(code_of(t).filter(|c| *c != 'v').ok_or_else(|| format!("fn {}: tipo de parámetro no soportado '{}'", name, t))?); }
        let rc = code_of(&ret).ok_or_else(|| format!("fn {}: tipo de retorno no soportado '{}'", name, ret))?;
        v.push(Func { full: format!("{}.{}", gname, name), name, params: Box::leak(codes.into_boxed_str()), ret: rc, ptr: 0, free: 0 });
    }
    Ok(v)
}

/// Compila (si hace falta) y devuelve (nombre, parámetros, retorno) de cada función del grupo.
pub fn exports(group: &str) -> Result<Vec<(String, &'static str, char)>, String> {
    let mut s = ST.lock().unwrap();
    let gi = s.groups.iter().position(|g| g.name == group).ok_or("sin bloques rs{} ni c{}")?;
    ensure(&mut s, gi);
    if let Some(e) = &s.groups[gi].err { return Err(e.clone()); }
    let pre = format!("{}.", group);
    Ok(s.funcs.iter().filter(|f| f.full.starts_with(&pre)).map(|f| (f.name.clone(), f.params, f.ret)).collect())
}

/// (nombre, [(param, tipo)], retorno) de cada `pub fn` de nivel superior
fn parse_fns(code: &str) -> Vec<(String, Vec<(String, String)>, String)> {
    let mut v = Vec::new();
    let b: Vec<char> = code.chars().collect();
    let mut depth = 0i32; let mut i = 0;
    while i < b.len() {
        match b[i] {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && b[i] == 'p' && b[i..].starts_with(&['p', 'u', 'b', ' ']) && (i == 0 || !b[i - 1].is_alphanumeric()) {
            let rest: String = b[i + 4..].iter().collect();
            let rest = rest.trim_start();
            if let Some(r) = rest.strip_prefix("fn ") {
                if let Some(op) = r.find('(') {
                    let name = r[..op].trim().to_string();
                    let mut d = 0; let mut cl = None;
                    for (k, ch) in r[op..].char_indices() { if ch == '(' { d += 1 } else if ch == ')' { d -= 1; if d == 0 { cl = Some(op + k); break; } } }
                    if let Some(cl) = cl {
                        let ps: Vec<(String, String)> = r[op + 1..cl].split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).map(|x| x.split_once(':').map(|(n, t)| (n.trim().to_string(), t.trim().to_string())).unwrap_or_default()).collect();
                        let after = &r[cl + 1..];
                        let ret = after.split('{').next().unwrap_or("").trim().strip_prefix("->").map(|t| t.trim().to_string()).unwrap_or_default();
                        v.push((name, ps, ret));
                    }
                }
            }
        }
        i += 1;
    }
    v
}

fn code_of(t: &str) -> Option<char> { Some(match t { "i64" => 'i', "f64" => 'f', "bool" => 'b', "String" | "&str" => 's', "" | "()" => 'v', _ => return None }) }

fn hash(s: &str) -> u64 { let mut h = 0xcbf29ce484222325u64; for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); } h }

struct Prep { lib: String, deps: String, h: String, meta: Vec<(String, String, char)>, parsed: Vec<(String, Vec<(String, String)>, String)> }

fn prepare(blocks: &[String], crates: &[String]) -> Result<Prep, String> {
    let user = blocks.join("\n\n");
    let mut shims = String::new();
    let mut meta: Vec<(String, String, char)> = Vec::new();
    let parsed = parse_fns(&user);
    for (name, ps, ret) in &parsed {
        let mut args = String::new(); let mut codes = String::new();
        for (k, (_, t)) in ps.iter().enumerate() {
            let c = code_of(t).filter(|c| *c != 'v').ok_or_else(|| format!("fn {}: tipo de parámetro no soportado '{}' (usa i64, f64, bool, String, &str)", name, t))?;
            codes.push(c);
            args += &match t.as_str() {
                "i64" => format!("(*a.add({k})).i"),
                "f64" => format!("(*a.add({k})).f"),
                "bool" => format!("((*a.add({k})).i != 0)"),
                "String" => format!("String::from_utf8_lossy(std::slice::from_raw_parts((*a.add({k})).p, (*a.add({k})).n)).into_owned()"),
                _ => format!("std::str::from_utf8_unchecked(std::slice::from_raw_parts((*a.add({k})).p, (*a.add({k})).n))"),
            };
            args.push(',');
        }
        let rc = code_of(ret).ok_or_else(|| format!("fn {}: tipo de retorno no soportado '{}'", name, ret))?;
        let store = match rc { 'i' => "(*o).i = r;", 'f' => "(*o).f = r;", 'b' => "(*o).i = r as i64;", 's' => "let b = r.into_boxed_str(); (*o).p = b.as_ptr(); (*o).n = b.len(); std::mem::forget(b);", _ => "let _ = r;" };
        shims += &format!("#[no_mangle] pub unsafe extern \"C\" fn __spk_{name}(a: *const __SpkVal, o: *mut __SpkVal) {{ let r = {name}({args}); {store} }}\n");
        meta.push((name.clone(), codes, rc));
    }
    if meta.is_empty() { return Err("el bloque rs{} no tiene ninguna `pub fn`".into()); }
    let lib = format!(
        "#![allow(unused)]\n#[repr(C)] #[derive(Clone, Copy)] pub struct __SpkVal {{ pub i: i64, pub f: f64, pub p: *const u8, pub n: usize }}\n#[no_mangle] pub unsafe extern \"C\" fn __spk_free(p: *const u8, n: usize) {{ drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p as *mut u8, n) as *mut str)); }}\n#[no_mangle] pub extern \"C\" fn __spk_alloc(n: usize) -> *mut u8 {{ let mut v = Vec::<u8>::with_capacity(n); let p = v.as_mut_ptr(); std::mem::forget(v); p }}\n{}\n{shims}", blocks.join("\n\n"));
    let deps = deps_of(crates);
    let h = format!("{:016x}", hash(&format!("{}{}", lib, deps)));
    let lib = format!("{lib}#[no_mangle] pub extern \"C\" fn __spk_hash() -> *const u8 {{ b\"{h}\\0\".as_ptr() }}\n");
    Ok(Prep { lib, deps, h, meta, parsed })
}

fn spk_ty(t: &str) -> &'static str { match t { "i64" => "int", "f64" => "float", "bool" => "bool", "String" | "&str" => "string", _ => "void" } }

/// descripción de las funciones en JSON: sirve de documentación y para generar bindings
#[cfg(not(target_arch = "wasm32"))]
fn json_of(module: &str, target: &str, file: &str, p: &Prep) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let mut fs = Vec::new();
    for (name, ps, ret) in &p.parsed {
        let params: Vec<String> = ps.iter().map(|(n, t)| format!("{{\"name\": {}, \"type\": {}, \"spk\": {}}}", q(n), q(t), q(spk_ty(t)))).collect();
        let sp: Vec<String> = ps.iter().map(|(n, t)| format!("{} {}", spk_ty(t), n)).collect();
        let r = spk_ty(ret);
        let spk = format!("{}.{}({}){}", module, name, sp.join(", "), if r == "void" { String::new() } else { format!(" -> {}", r) });
        fs.push(format!("    {{\"name\": {}, \"params\": [{}], \"returns\": {}, \"spk\": {}}}", q(name), params.join(", "), q(if ret.is_empty() { "()" } else { ret }), q(&spk)));
    }
    format!("{{\n  \"module\": {},\n  \"target\": {},\n  \"file\": {},\n  \"hash\": {},\n  \"functions\": [\n{}\n  ]\n}}\n", q(module), q(target), q(file), q(&p.h), fs.join(",\n"))
}

#[cfg(not(target_arch = "wasm32"))]
fn write_if_changed(p: &std::path::Path, t: &str) { if std::fs::read_to_string(p).ok().as_deref() != Some(t) { let _ = std::fs::write(p, t); } }

#[cfg(not(target_arch = "wasm32"))]
fn cargo_build(p: &Prep, target: Option<&str>) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("spk_rs").join(format!("{}{}", p.h, if target.is_some() { "-wasm" } else { "" }));
    let cname = format!("spk_rs_{}", p.h);
    let file = if target.is_some() { format!("{}.wasm", cname) } else if cfg!(windows) { format!("{}.dll", cname) } else if cfg!(target_os = "macos") { format!("lib{}.dylib", cname) } else { format!("lib{}.so", cname) };
    let mut built = dir.join("target");
    if let Some(t) = target { built = built.join(t); }
    let built = built.join("release").join(&file);
    if !built.exists() {
        std::fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("Cargo.toml"), format!("[package]\nname = \"{cname}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[dependencies]\n{}\n[profile.release]\nopt-level = 2\n", p.deps)).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("src").join("lib.rs"), &p.lib).map_err(|e| e.to_string())?;
        eprintln!("rs{{}}: compilando con cargo{}...", target.map(|t| format!(" ({})", t)).unwrap_or_default());
        let mut c = std::process::Command::new("cargo");
        c.args(["build", "--release", "--quiet"]).current_dir(&dir);
        if let Some(t) = target { c.args(["--target", t]); }
        let o = c.output().map_err(|e| format!("no puedo ejecutar cargo: {}", e))?;
        if !o.status.success() {
            let err = String::from_utf8_lossy(&o.stderr).into_owned();
            let hint = if target.is_some() && err.contains("target may not be installed") { "\n(instala el destino con: rustup target add wasm32-unknown-unknown)" } else { "" };
            return Err(format!("cargo falló:\n{}{}", err, hint));
        }
    }
    Ok(built)
}

#[cfg(not(target_arch = "wasm32"))]
fn build_all(gname: &str, origin: Option<PathBuf>, blocks: &[String], crates: &[String], cblocks: &[String], cflags: &[String]) -> Result<Vec<Func>, String> {
    let mut v = Vec::new();
    if !blocks.is_empty() { v.extend(build(gname, origin.clone(), blocks, crates)?); }
    if !cblocks.is_empty() { v.extend(c_build(gname, origin, cblocks, cflags, blocks.is_empty())?); }
    Ok(v)
}

#[cfg(not(target_arch = "wasm32"))]
fn build(gname: &str, origin: Option<PathBuf>, blocks: &[String], crates: &[String]) -> Result<Vec<Func>, String> {
    let p = prepare(blocks, crates)?;
    let h = p.h.clone();
    let ext = if cfg!(windows) { "dll" } else if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let beside = beside_of(&origin, gname, "", ext);
    if let Some(d) = &origin { write_if_changed(&d.join(format!("{}.json", gname)), &json_of(gname, "native", &format!("{}.{}", gname, ext), &p)); }
    // ¿ya hay una dll al lado del módulo con este mismo código? entonces no hace falta cargo
    if let Some(b) = &beside { if b.exists() && dll_hash(b).as_deref() == Some(h.as_str()) { return load(gname, b, p.meta); } }
    let built = cargo_build(&p, None)?;
    let use_path = match &beside {
        Some(b) => match std::fs::copy(&built, b) { Ok(_) => b.clone(), Err(e) => { eprintln!("rs{{}}: no puedo dejar {}: {}", b.display(), e); built.clone() } },
        None => built.clone(),
    };
    load(gname, &use_path, p.meta)
}

fn deps_of(crates: &[String]) -> String {
    crates.iter().map(|d| match d.split_once('=') { Some((n, v)) => format!("{} = {}\n", n.trim(), v.trim()), None => { let mut it = d.split_whitespace(); let n = it.next().unwrap_or(""); format!("{} = \"{}\"\n", n, it.next().unwrap_or("*")) } }).collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn dll_hash(p: &std::path::Path) -> Option<String> {
    let p = &std::fs::canonicalize(p).ok()?;
    unsafe {
        let l = libloading::Library::new(p).ok()?;
        let f: libloading::Symbol<extern "C" fn() -> *const u8> = l.get(b"__spk_hash\0").ok()?;
        let q = f();
        let mut n = 0; while *q.add(n) != 0 { n += 1; }
        Some(String::from_utf8_lossy(std::slice::from_raw_parts(q, n)).into_owned())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load(gname: &str, path: &std::path::Path, meta: Vec<(String, String, char)>) -> Result<Vec<Func>, String> {
    let path = &std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let l = unsafe { libloading::Library::new(path) }.map_err(|e| format!("no puedo cargar {}: {}", path.display(), e))?;
    let l: &'static libloading::Library = Box::leak(Box::new(l));
    let free: libloading::Symbol<*const ()> = unsafe { l.get(b"__spk_free\0") }.map_err(|e| e.to_string())?;
    let free = *free as usize;
    let mut funcs = Vec::new();
    for (name, codes, rc) in meta {
        let sym: libloading::Symbol<*const ()> = unsafe { l.get(format!("__spk_{}\0", name).as_bytes()) }.map_err(|e| e.to_string())?;
        funcs.push(Func { full: format!("{}.{}", gname, name), name, params: Box::leak(codes.into_boxed_str()), ret: rc, ptr: *sym as usize, free });
    }
    Ok(funcs)
}

#[cfg(not(target_arch = "wasm32"))]
const WASM_GLUE: &str = r#"
const __enc = new TextEncoder(), __dec = new TextDecoder();
async function __load(src) {
  const bytes = src instanceof Uint8Array ? src : new Uint8Array(await (await fetch(src)).arrayBuffer());
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const x = instance.exports, V = 24; // Val { i: i64 @0, f: f64 @8, p: u32 @16, n: u32 @20 }
  const api = {};
  for (const fn of __SIG) {
    api[fn.name] = (...args) => {
      const base = x.__spk_alloc(V * (args.length + 1)), strs = [];
      let dv = new DataView(x.memory.buffer);
      args.forEach((v, k) => {
        const o = base + V * k, t = fn.params[k].type;
        if (t === 'i64') dv.setBigInt64(o, BigInt(v), true);
        else if (t === 'f64') dv.setFloat64(o + 8, +v, true);
        else if (t === 'bool') dv.setBigInt64(o, v ? 1n : 0n, true);
        else { const b = __enc.encode(String(v)), p = x.__spk_alloc(b.length || 1); new Uint8Array(x.memory.buffer, p, b.length).set(b); dv = new DataView(x.memory.buffer); dv.setUint32(o + 16, p, true); dv.setUint32(o + 20, b.length, true); strs.push([p, b.length || 1]); }
      });
      const out = base + V * args.length;
      x['__spk_' + fn.name](base, out);
      dv = new DataView(x.memory.buffer);
      let r;
      switch (fn.returns) {
        case 'i64': { const b = dv.getBigInt64(out, true); r = (b >= -9007199254740991n && b <= 9007199254740991n) ? Number(b) : b; break; }
        case 'f64': r = dv.getFloat64(out + 8, true); break;
        case 'bool': r = dv.getBigInt64(out, true) !== 0n; break;
        case 'String': { const p = dv.getUint32(out + 16, true), n = dv.getUint32(out + 20, true); r = __dec.decode(new Uint8Array(x.memory.buffer, p, n)); x.__spk_free(p, n); break; }
        default: r = undefined;
      }
      for (const [p, n] of strs) x.__spk_free(p, n);
      x.__spk_free(base, V * (args.length + 1));
      return r;
    };
  }
  Object.defineProperty(api, '__sig', { value: Object.fromEntries(__SIG.map(f => [f.name, f])) });
  return api;
}
"#;

/// `#@wasm` con bloques rs{}: compila el Rust a wasm32-unknown-unknown y deja junto al programa
/// <n>.rs.wasm, <n>.rs.js (pegamento), <n>.rs.json (descripción) y <n>.rs.html (prueba, todo dentro).
/// Devuelve (ruta del wasm, texto del pegamento) o None si el programa no tiene rs{}.
#[cfg(not(target_arch = "wasm32"))]
pub fn build_wasm(src: &str, dir: &std::path::Path, stem: &str) -> Result<Option<(PathBuf, String)>, String> {
    set_origin(Some((dir.to_path_buf(), stem.to_string())));
    let lexed = crate::lexer::lex(src);
    set_origin(None);
    lexed?;
    let (blocks, crates) = {
        let s = ST.lock().unwrap();
        match s.groups.iter().find(|g| g.name == stem) { Some(g) if !g.blocks.is_empty() => (g.blocks.clone(), g.crates.clone()), _ => return Ok(None) }
    };
    let p = prepare(&blocks, &crates)?;
    let built = cargo_build(&p, Some("wasm32-unknown-unknown"))?;
    let wasm = std::fs::read(&built).map_err(|e| e.to_string())?;
    let json = json_of(stem, "wasm", &format!("{}.rs.wasm", stem), &p);
    let sig: Vec<String> = p.parsed.iter().map(|(n, ps, r)| format!("{{name:{:?},params:[{}],returns:{:?}}}", n, ps.iter().map(|(_, t)| format!("{{type:{:?}}}", t)).collect::<Vec<_>>().join(","), if r.is_empty() { "()" } else { r.as_str() })).collect();
    let sig = format!("const __SIG = [{}];\n", sig.join(","));
    let glue = format!("// {stem}.rs.wasm: funciones de rs{{}}. Uso:  import load from './{stem}.rs.js';  const m = await load();  m.{first}(...)\n{sig}{WASM_GLUE}\nexport default function load(src = new URL('{stem}.rs.wasm', import.meta.url)) {{ return __load(src); }}\n", first = p.parsed[0].0);
    write_if_changed(&dir.join(format!("{}.rs.wasm", stem)), "");
    std::fs::write(dir.join(format!("{}.rs.wasm", stem)), &wasm).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{}.rs.js", stem)), &glue).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{}.rs.json", stem)), &json).map_err(|e| e.to_string())?;
    // página de prueba: wasm en base64 y pegamento dentro, se abre con doble clic
    let b64 = b64(&wasm);
    let forms: String = p.parsed.iter().map(|(n, ps, r)| {
        let inputs: String = ps.iter().map(|(pn, t)| format!("<label>{pn}: <input data-t=\"{t}\" size=\"10\"></label> ")).collect();
        format!("<div class=\"f\" data-fn=\"{n}\"><code>{n}({})</code> -&gt; {}<br>{inputs}<button>llamar</button> <output></output></div>\n", ps.iter().map(|(a, t)| format!("{a}: {t}")).collect::<Vec<_>>().join(", "), if r.is_empty() { "()" } else { r.as_str() })
    }).collect();
    let html = format!("<!doctype html><meta charset=\"utf-8\"><title>{stem} (rs wasm)</title>\n<style>body{{font:15px system-ui;margin:2em;max-width:44em}}.f{{border:1px solid #8884;border-radius:8px;padding:.7em;margin:.6em 0}}output{{font-weight:bold}}</style>\n<h2>{stem}.rs.wasm</h2>\n{forms}<script type=\"module\">\n{sig}{WASM_GLUE}\nconst b = Uint8Array.from(atob(\"{b64}\"), c => c.charCodeAt(0));\nconst m = await __load(b);\nwindow.{stem_js} = m;\ndocument.querySelectorAll('.f').forEach(d => d.querySelector('button').onclick = () => {{ const o = d.querySelector('output'); try {{ o.textContent = String(m[d.dataset.fn](...[...d.querySelectorAll('input')].map(i => i.dataset.t === 'bool' ? i.value === 'true' : (i.dataset.t === 'i64' || i.dataset.t === 'f64') ? Number(i.value) : i.value))); }} catch (e) {{ o.textContent = 'error: ' + e; }} }});\n</script>\n", stem_js = stem.replace(|c: char| !c.is_alphanumeric(), "_"));
    std::fs::write(dir.join(format!("{}.rs.html", stem)), html).map_err(|e| e.to_string())?;
    println!("rs{{}} -> wasm: {0}.rs.wasm, {0}.rs.js, {0}.rs.json, {0}.rs.html", stem);
    Ok(Some((dir.join(format!("{}.rs.wasm", stem)), glue)))
}

#[cfg(not(target_arch = "wasm32"))]
fn b64(d: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char); o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

// ───────────────────────── bloques c { ... } ─────────────────────────
// Código C nativo: se compila con gcc/clang/cc (o el de `#@cc ruta` / la variable SPK_CC) a una DLL y se carga igual que las de rs{}.
// Las funciones de nivel superior que no sean `static` y usen tipos admitidos quedan como `modulo.nombre(...)`.
// Tipos: enteros (long long, int, long, int64_t, size_t…), double/float, bool y `const char *` / `char *`.
// Un `char *` devuelto se copia y NO se libera: devuelve un literal o un buffer `static`.

#[cfg(not(target_arch = "wasm32"))]
struct CFn { name: String, params: Vec<(String, char)>, ret_c: String, ret: char }

#[cfg(not(target_arch = "wasm32"))]
fn c_code(t: &str, is_ret: bool) -> Option<char> {
    let t: String = t.split_whitespace().filter(|w| !matches!(*w, "const" | "signed" | "unsigned" | "volatile" | "register" | "extern")).collect::<Vec<_>>().join(" ");
    let stars = t.matches('*').count();
    let base: String = t.replace('*', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    if stars == 1 { return if base == "char" { Some('s') } else { None }; }
    if stars > 1 { return None; }
    match base.as_str() {
        "long long" | "long" | "int" | "short" | "int64_t" | "int32_t" | "int16_t" | "int8_t" | "size_t" | "ssize_t" | "intptr_t" | "long int" | "long long int" | "char" => Some('i'),
        "double" | "float" | "long double" => Some('f'),
        "bool" | "_Bool" => Some('b'),
        "void" if is_ret => Some('v'),
        _ => None,
    }
}

/// quita comentarios y líneas de preprocesador (las deja en blanco para no perder el orden)
#[cfg(not(target_arch = "wasm32"))]
fn c_strip(code: &str) -> String {
    let b: Vec<char> = code.chars().collect();
    let mut o = String::new(); let mut i = 0; let mut line_start = true;
    while i < b.len() {
        let c = b[i];
        if c == '/' && b.get(i + 1) == Some(&'/') { while i < b.len() && b[i] != '\n' { i += 1; } continue; }
        if c == '/' && b.get(i + 1) == Some(&'*') { i += 2; while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') { i += 1; } i += 2; o.push(' '); continue; }
        if line_start && c == '#' { while i < b.len() && b[i] != '\n' { if b[i] == '\\' && b.get(i + 1) == Some(&'\n') { i += 1; } i += 1; } continue; }
        if c == '"' || c == '\'' { o.push(c); i += 1; while i < b.len() && b[i] != c { if b[i] == '\\' && i + 1 < b.len() { o.push(b[i]); i += 1; } o.push(b[i]); i += 1; } if i < b.len() { o.push(c); i += 1; } line_start = false; continue; }
        if c == '\n' { line_start = true; } else if !c.is_whitespace() { line_start = false; }
        o.push(c); i += 1;
    }
    o
}

/// (exportadas, saltadas con el motivo)
#[cfg(not(target_arch = "wasm32"))]
fn parse_c_fns(code: &str) -> (Vec<CFn>, Vec<String>) {
    let src = c_strip(code);
    let b: Vec<char> = src.chars().collect();
    let (mut ok, mut skipped) = (Vec::new(), Vec::new());
    let mut depth = 0i32; let mut head = String::new(); let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '"' || c == '\'' { let st = i; i += 1; while i < b.len() && b[i] != c { if b[i] == '\\' { i += 1; } i += 1; } i += 1; if depth == 0 { head.extend(b[st..i.min(b.len())].iter()); } continue; }
        if c == '{' {
            if depth == 0 {
                let h = head.trim().to_string();
                if h.ends_with(')') && !h.contains('=') {
                    if let Some(op) = h.find('(') {
                        let pre = h[..op].trim();
                        let is_static = pre.split_whitespace().any(|w| w == "static");
                        let name_start = pre.rfind(|ch: char| !(ch.is_alphanumeric() || ch == '_')).map(|k| k + 1).unwrap_or(0);
                        let name = pre[name_start..].to_string();
                        let ret_c = pre[..name_start].replace("inline", "").replace("static", "").trim().to_string();
                        let inner = &h[op + 1..h.len() - 1];
                        if !is_static && !name.is_empty() && !name.starts_with("__spk") {
                            let mut params = Vec::new(); let mut bad: Option<String> = None;
                            let plist: Vec<&str> = inner.split(',').map(|x| x.trim()).filter(|x| !x.is_empty() && *x != "void").collect();
                            for p in plist {
                                let ps = p.trim_end_matches(|ch: char| ch == '[' || ch == ']' || ch.is_ascii_digit());
                                let ns = ps.rfind(|ch: char| !(ch.is_alphanumeric() || ch == '_')).map(|k| k + 1).unwrap_or(0);
                                let (ty, nm) = (ps[..ns].trim(), &ps[ns..]);
                                // `long long` sin nombre de parámetro: todo es tipo
                                let (ty, _nm) = if ty.is_empty() { (nm, "") } else { (ty, nm) };
                                match c_code(ty, false) { Some(k) if k != 'v' && p == ps => params.push((ty.to_string(), k)), _ => { bad = Some(format!("parámetro '{}'", p)); break; } }
                            }
                            let rk = c_code(&ret_c, true);
                            if bad.is_none() && rk.is_none() { bad = Some(format!("retorno '{}'", ret_c)); }
                            match (bad, rk) { (None, Some(rk)) => ok.push(CFn { name, params, ret_c, ret: rk }), (Some(m), _) => skipped.push(format!("{} ({} no admitido)", name, m)), _ => {} }
                        }
                    }
                }
                head.clear();
            }
            depth += 1; i += 1; continue;
        }
        if c == '}' { depth -= 1; i += 1; if depth == 0 { head.clear(); } continue; }
        if depth == 0 { if c == ';' { head.clear(); } else { head.push(c); } }
        i += 1;
    }
    (ok, skipped)
}

#[cfg(not(target_arch = "wasm32"))]
fn c_find_compiler() -> Result<String, String> {
    if let Ok(c) = std::env::var("SPK_CC") { if !c.trim().is_empty() { return Ok(c); } }
    for c in ["gcc", "clang", "cc", "tcc"] {
        if std::process::Command::new(c).arg("--version").output().map(|o| o.status.success()).unwrap_or(false) { return Ok(c.to_string()); }
    }
    Err("no encuentro un compilador de C (gcc, clang o cc). Instálalo y ponlo en el PATH, o indica uno con la variable SPK_CC".into())
}

#[cfg(not(target_arch = "wasm32"))]
fn c_build(gname: &str, origin: Option<PathBuf>, blocks: &[String], cflags: &[String], only: bool) -> Result<Vec<Func>, String> {
    let user = blocks.join("\n\n");
    let (fns, skipped) = parse_c_fns(&user);
    if fns.is_empty() {
        return Err(format!("el bloque c{{}} no tiene ninguna función exportable (no `static`, con tipos admitidos: enteros, double, bool, char *){}", if skipped.is_empty() { String::new() } else { format!(". Saltadas: {}", skipped.join(", ")) }));
    }
    let mut shims = String::new();
    let mut meta: Vec<(String, String, char)> = Vec::new();
    let mut parsed: Vec<(String, Vec<(String, String)>, String)> = Vec::new();
    for f in &fns {
        let (mut pre, mut args, mut post, mut codes) = (String::new(), String::new(), String::new(), String::new());
        let mut pj: Vec<(String, String)> = Vec::new();
        for (k, (ty, c)) in f.params.iter().enumerate() {
            codes.push(*c);
            let rt = match c { 'i' => "i64", 'f' => "f64", 'b' => "bool", _ => "String" };
            pj.push((format!("a{}", k), rt.to_string()));
            if k > 0 { args.push_str(", "); }
            match c {
                'i' | 'f' => args += &format!("({}) a[{k}].{}", ty, if *c == 'i' { "i" } else { "f" }),
                'b' => args += &format!("(a[{k}].i != 0)"),
                _ => { pre += &format!("char *s{k} = __spk_dup(a[{k}].p, a[{k}].n); "); args += &format!("({}) s{k}", ty); post += &format!("free(s{k}); "); }
            }
        }
        let call = format!("{}({})", f.name, args);
        let body = match f.ret {
            'i' => format!("{pre}{} r = {call}; {post}o->i = (long long) r;", f.ret_c),
            'f' => format!("{pre}{} r = {call}; {post}o->f = (double) r;", f.ret_c),
            'b' => format!("{pre}{} r = {call}; {post}o->i = r ? 1 : 0;", f.ret_c),
            's' => format!("{pre}{} r = {call}; {post}{{ const char *q = r ? r : \"\"; size_t n = strlen(q); char *b = (char *) malloc(n + 1); memcpy(b, q, n + 1); o->p = (const unsigned char *) b; o->n = n; }}", f.ret_c),
            _ => format!("{pre}{call}; {post}(void) o;"),
        };
        shims += &format!("SPK_EXPORT void __spk_{}(const __SpkVal *a, __SpkVal *o) {{ (void) a; {} }}\n", f.name, body);
        meta.push((f.name.clone(), codes, f.ret));
        parsed.push((f.name.clone(), pj, match f.ret { 'i' => "i64", 'f' => "f64", 'b' => "bool", 's' => "String", _ => "" }.to_string()));
    }
    let head = "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <stdint.h>\n#include <stdbool.h>\n#include <stddef.h>\n#ifdef _WIN32\n#define SPK_EXPORT __declspec(dllexport)\n#else\n#define SPK_EXPORT __attribute__((visibility(\"default\")))\n#endif\ntypedef struct { long long i; double f; const unsigned char *p; size_t n; } __SpkVal;\nstatic char *__spk_dup(const unsigned char *p, size_t n) { char *b = (char *) malloc(n + 1); if (n) memcpy(b, p, n); b[n] = 0; return b; }\nSPK_EXPORT void __spk_free(const unsigned char *p, size_t n) { (void) n; free((void *) p); }\n";
    let mut cflags: Vec<String> = cflags.to_vec();
    let cc_dir = cflags.iter().position(|f| f.starts_with("\u{1}CC=")).map(|k| cflags.remove(k)[4..].to_string());
    let cc = match cc_dir { Some(c) => c, None => c_find_compiler()? };
    let h = format!("{:016x}", hash(&format!("{}{}{}{}{}", head, user, shims, cflags.join(" "), cc)));
    let lib = format!("{head}\n#line 1 \"{gname}.c\"\n{user}\n\n{shims}SPK_EXPORT const char *__spk_hash(void) {{ return \"{h}\"; }}\n");
    let ext = if cfg!(windows) { "dll" } else if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let stem = if only { gname.to_string() } else { format!("{}_c", gname) };
    let beside = beside_of(&origin, gname, if only { "" } else { "_c" }, ext);
    let pp = Prep { lib: String::new(), deps: String::new(), h: h.clone(), meta: meta.clone(), parsed };
    if let Some(d) = &origin { write_if_changed(&d.join(format!("{}.json", stem)), &json_of(gname, "native-c", &format!("{}.{}", stem, ext), &pp)); }
    if let Some(b) = &beside { if b.exists() && dll_hash(b).as_deref() == Some(h.as_str()) { return load(gname, b, meta); } }
    let dir = std::env::temp_dir().join("spk_rs").join(format!("{}-c", h));
    let built = dir.join(format!("spk_c_{}.{}", h, ext));
    if !built.exists() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let src = dir.join("lib.c");
        std::fs::write(&src, &lib).map_err(|e| e.to_string())?;
        eprintln!("c{{}}: compilando con {}...", cc);
        let mut c = std::process::Command::new(&cc);
        c.arg("-O2").arg("-shared");
        if !cfg!(windows) { c.arg("-fPIC"); }
        c.arg("-o").arg(&built).arg(&src);
        for f in &cflags { c.arg(f); }
        if !cfg!(windows) { c.arg("-lm"); }
        let o = c.output().map_err(|e| format!("no puedo ejecutar '{}': {}", cc, e))?;
        if !o.status.success() { return Err(format!("{} falló:\n{}", cc, String::from_utf8_lossy(&o.stderr))); }
    }
    let use_path = match &beside {
        Some(b) => match std::fs::copy(&built, b) { Ok(_) => b.clone(), Err(e) => { eprintln!("c{{}}: no puedo dejar {}: {}", b.display(), e); built.clone() } },
        None => built.clone(),
    };
    load(gname, &use_path, meta)
}
