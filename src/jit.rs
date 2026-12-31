//! JIT con Cranelift para Spork-Basic.
//! Soporta: int, float, bool, string, structs (anidados, por valor), arrays de int/float/bool/string/struct
//! (por valor), funciones, if/while/for, print, y @memo para funciones int -> int.
//! Strings: ver jit_str.rs (propiedad de la memoria y runtime).
//! Si el programa usa algo no soportado (arrays dentro de structs, input...)
//! devuelve Err y main.rs cae al intérprete.
//!
//! Structs: slots de pila de Cranelift, 8 bytes por campo. Una variable struct es un puntero.
//! Arrays: cabecera en heap {len, cap, data}. Copia por valor al asignar/ligar (let b = a).
//! Los parámetros (inmutables) se pasan por puntero. Los arrays NO se liberan (fugas hasta
//! que termina el proceso).
//!
//! @memo: la caché vive en Rust (MEMO). Al entrar en una función @memo int->int se consulta
//! la caché; si está, se devuelve al instante. Antes de cada return se guarda el resultado.
use crate::ast::Type as AType;
use crate::ast::{Expr, FuncDef, Program, Stmt, EK};
use cranelift::codegen::ir::{BlockArg, InstructionData, StackSlot, ValueDef};
use cranelift::prelude::*;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module};
use std::alloc::{alloc_zeroed, realloc, Layout};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::sync::Mutex;

type R<T> = Result<T, String>;

#[path = "jit_str.rs"]
mod strs;
#[path = "jit_dict.rs"]
mod dicts;
#[path = "jit_acc.rs"]
mod acc;
#[path = "jit_json.rs"]
mod jsons;
#[path = "jit_gui.rs"]
mod gui_rt;

// ---------- Runtime al que llama el código JIT ----------

thread_local! {
    static OUT: RefCell<std::io::BufWriter<std::io::Stdout>> = RefCell::new(std::io::BufWriter::new(std::io::stdout()));
}
fn out(s: &str) { OUT.with(|o| { let _ = o.borrow_mut().write_all(s.as_bytes()); }); }
fn flush() { OUT.with(|o| { let _ = o.borrow_mut().flush(); }); }

fn fmt_f(f: f64) -> String {
    if !f.is_finite() { return format!("{}", f); }
    let r: f64 = format!("{:.14e}", f).parse().unwrap_or(f);
    if r == r.trunc() && r.abs() < 1e15 { format!("{:.1}", r) } else { format!("{}", r) }
}

extern "C" fn rt_print_int(v: i64) { out(&v.to_string()); }
extern "C" fn rt_print_float(v: f64) { out(&fmt_f(v)); }
extern "C" fn rt_print_bool(v: i64) { out(if v != 0 { "true" } else { "false" }); }
extern "C" fn rt_print_str(p: *const u8, n: i64) {
    let s = unsafe { std::slice::from_raw_parts(p, n as usize) };
    out(std::str::from_utf8(s).unwrap_or("?"));
}
extern "C" fn rt_print_space() { out(" "); }
extern "C" fn rt_print_nl() { out("\n"); }
extern "C" fn rt_print_comma_if(i: i64) { if i > 0 { out(", "); } }
/// Modo «errores recuperables» (el programa usa `try`): los errores de ejecución no terminan el proceso,
/// se anotan aquí y el código JIT los comprueba tras cada llamada que puede fallar.
static ERR_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// lo lee el código generado (dirección fija): 0 = sin error
static mut ERR_FLAG: i64 = 0;
thread_local! { static ERR_MSG: RefCell<Option<(i64, String)>> = const { RefCell::new(None) }; }

fn err_mode() -> bool { ERR_MODE.load(std::sync::atomic::Ordering::Relaxed) }

/// Anota el error (modo recuperable) o termina el proceso con el mensaje de siempre.
pub(super) fn raise(line: i64, msg: String) {
    if err_mode() {
        ERR_MSG.with(|m| *m.borrow_mut() = Some((line, msg)));
        unsafe { ERR_FLAG = 1; }
        return;
    }
    flush();
    if line > 0 { eprintln!("Error de ejecución: {}: {}", crate::modules::at(line as usize), msg); }
    else { eprintln!("Error de ejecución: {}", msg); }
    std::process::exit(1);
}

/// Mensaje del error pendiente (sin el «línea N:») y limpia el indicador: lo usa `catch`.
extern "C" fn rt_take_err() -> i64 {
    let m = ERR_MSG.with(|m| m.borrow_mut().take()).map(|(_, m)| m).unwrap_or_default();
    unsafe { ERR_FLAG = 0; }
    strs::make(&m)
}

/// Error sin capturar al terminar el programa: se muestra como siempre.
fn report_pending() {
    if unsafe { ERR_FLAG } != 0 {
        if let Some((line, msg)) = ERR_MSG.with(|m| m.borrow_mut().take()) {
            flush();
            if line > 0 { eprintln!("Error de ejecución: {}: {}", crate::modules::at(line as usize), msg); }
            else { eprintln!("Error de ejecución: {}", msg); }
        }
        std::process::exit(1);
    }
}

extern "C" fn rt_div_zero(line: i64) { raise(line, "división por cero".into()); }
/// line == 0: sin número de línea (la negación en el intérprete tampoco lo lleva).
extern "C" fn rt_overflow(line: i64) { raise(line, "desbordamiento de int".into()); }
extern "C" fn rt_index_oob(idx: i64, len: i64, line: i64) { raise(line, format!("índice {} fuera de rango (len {})", idx, len)); }

#[repr(C)]
struct Hdr { len: i64, cap: i64, data: *mut u8 }

fn layout_for(bytes: usize) -> Layout { Layout::from_size_align(bytes.max(8), 8).unwrap() }

extern "C" fn rt_arr_new(len: i64, words: i64) -> *mut Hdr {
    let w = words.max(1) as usize;
    let cap = len.max(4) as usize;
    let data = unsafe { alloc_zeroed(layout_for(cap * w * 8)) };
    Box::into_raw(Box::new(Hdr { len, cap: cap as i64, data }))
}

extern "C" fn rt_arr_push_slot(h: *mut Hdr, words: i64) -> *mut u8 {
    let w = words.max(1) as usize;
    let hd = unsafe { &mut *h };
    if hd.len == hd.cap {
        let old = hd.cap as usize;
        let nc = old * 2;
        hd.data = unsafe { realloc(hd.data, layout_for(old * w * 8), (nc * w * 8).max(8)) };
        hd.cap = nc as i64;
    }
    let p = unsafe { hd.data.add(hd.len as usize * w * 8) };
    hd.len += 1;
    p
}

extern "C" fn rt_arr_clone(h: *mut Hdr, words: i64) -> *mut Hdr {
    let w = words.max(1) as usize;
    let hd = unsafe { &*h };
    let len = hd.len as usize;
    let cap = len.max(4);
    let data = unsafe { alloc_zeroed(layout_for(cap * w * 8)) };
    unsafe { std::ptr::copy_nonoverlapping(hd.data, data, len * w * 8); }
    Box::into_raw(Box::new(Hdr { len: hd.len, cap: cap as i64, data }))
}

/// Libera la cabecera y el buffer de un array (no toca los elementos: strings/structs se comparten al clonar).
extern "C" fn rt_arr_free(h: *mut Hdr, words: i64) {
    if h.is_null() { return; }
    let w = words.max(1) as usize;
    unsafe {
        let hd = Box::from_raw(h);
        std::alloc::dealloc(hd.data, layout_for(hd.cap as usize * w * 8));
    }
}

/// Libera un array de strings: sus elementos (propios del array) y luego el array.
/// Intercambia el contenido de dos arrays sin cambiar sus direcciones (reasignar un parámetro `ref`).
extern "C" fn rt_arr_swap(a: *mut Hdr, b: *mut Hdr) {
    unsafe { std::ptr::swap(a, b) }
}

extern "C" fn rt_arr_free_str(h: *mut Hdr) {
    if h.is_null() { return; }
    unsafe {
        let hd = &*h;
        let data = hd.data as *const i64;
        for i in 0..hd.len as usize { strs::rt_str_free(*data.add(i)); }
    }
    rt_arr_free(h, 1);
}

/// Copia un array de strings clonando cada elemento (los estáticos se comparten).
extern "C" fn rt_arr_clone_str(h: *mut Hdr) -> *mut Hdr {
    let n = rt_arr_clone(h, 1);
    unsafe {
        let hd = &*n;
        let data = hd.data as *mut i64;
        for i in 0..hd.len as usize { *data.add(i) = strs::rt_str_clone(*data.add(i)); }
    }
    n
}

// Arrays anidados: `levels` niveles de arrays por encima de la hoja; `leaf` son las palabras por
// elemento de la hoja, o -1 si la hoja es un array de strings.
extern "C" fn rt_arr_free_nested(h: *mut Hdr, levels: i64, leaf: i64) {
    if h.is_null() { return; }
    if levels == 0 {
        if leaf < 0 { rt_arr_free_str(h) } else { rt_arr_free(h, leaf) }
        return;
    }
    unsafe {
        let hd = &*h;
        let data = hd.data as *const i64;
        for i in 0..hd.len as usize { rt_arr_free_nested(*data.add(i) as *mut Hdr, levels - 1, leaf); }
    }
    rt_arr_free(h, 1);
}

extern "C" fn rt_arr_clone_nested(h: *mut Hdr, levels: i64, leaf: i64) -> *mut Hdr {
    if levels == 0 {
        return if leaf < 0 { rt_arr_clone_str(h) } else { rt_arr_clone(h, leaf) };
    }
    let n = rt_arr_clone(h, 1);
    unsafe {
        let hd = &*n;
        let data = hd.data as *mut i64;
        for i in 0..hd.len as usize { *data.add(i) = rt_arr_clone_nested(*data.add(i) as *mut Hdr, levels - 1, leaf) as i64; }
    }
    n
}

// ---------- Arrays y diccionarios globales sustituidos ----------
//
// Al reasignar un `global` no se puede liberar el valor anterior en el acto: puede estar prestado a quien
// lo recibió como argumento o lo está recorriendo. Se aparta y se libera entre dos sentencias del nivel
// superior (o de `main`, si solo se llama desde ahí), donde no queda ningún préstamo vivo.

/// tipo de basura: 0 = array normal, 1 = array de strings, 2 = diccionario, 3 = struct quitado de un diccionario,
/// 4 = array anidado (words = niveles << 32 | hoja + 1)
static GRAVE: Mutex<Vec<(i64, i64, i64)>> = Mutex::new(Vec::new());
static GRAVE_N: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

extern "C" fn rt_trash(h: i64, kind: i64, words: i64) {
    let mut g = GRAVE.lock().unwrap();
    g.push((h, kind, words));
    GRAVE_N.store(g.len() as i64, std::sync::atomic::Ordering::Relaxed);
}

extern "C" fn rt_drain() {
    let v = std::mem::take(&mut *GRAVE.lock().unwrap());
    GRAVE_N.store(0, std::sync::atomic::Ordering::Relaxed);
    for (h, kind, words) in v {
        match kind {
            0 => rt_arr_free(h as *mut Hdr, words),
            1 => rt_arr_free_str(h as *mut Hdr),
            3 => dicts::free_block(h, words as usize),
            4 => rt_arr_free_nested(h as *mut Hdr, words >> 32, (words & 0xffff_ffff) - 1),
            _ => dicts::rt_dict_free(h),
        }
    }
}

// ---------- Caché @memo ----------

// Clave exacta: los n parámetros int de la llamada (sin colisiones posibles). Una tabla por función,
// para consultar con el propio slice sin reservar memoria, y una caché por hilo, sin candados.
type Memo = ahash::AHashMap<u32, ahash::AHashMap<Vec<i64>, i64>>;
thread_local!(static MEMO: std::cell::RefCell<Memo> = Default::default());

fn memo_args<'a>(args: *const i64, n: i64) -> &'a [i64] {
    unsafe { std::slice::from_raw_parts(args, n as usize) }
}
fn memo_find(fid: u32, args: *const i64, n: i64) -> Option<i64> {
    MEMO.with(|m| m.borrow().get(&fid)?.get(memo_args(args, n)).copied())
}
extern "C" fn rt_memo_has(fid: u32, args: *const i64, n: i64) -> i64 {
    memo_find(fid, args, n).is_some() as i64
}
extern "C" fn rt_memo_get(fid: u32, args: *const i64, n: i64) -> i64 {
    memo_find(fid, args, n).unwrap_or(0)
}
extern "C" fn rt_memo_put(fid: u32, args: *const i64, n: i64, val: i64) {
    MEMO.with(|m| { m.borrow_mut().entry(fid).or_default().insert(memo_args(args, n).to_vec(), val); });
}

// ---------- Tipos y layouts ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Elem { I, F, B, Str, J, S(usize), Fn(usize), A(usize) }

/// Tipo de elemento de los arrays anidados: `Elem::A(i)` es un array cuyos elementos son `NESTED[i]`.
static NESTED: Mutex<Vec<Elem>> = Mutex::new(Vec::new());

fn intern_elem(inner: Elem) -> Elem {
    let mut v = NESTED.lock().unwrap();
    if let Some(i) = v.iter().position(|e| *e == inner) { return Elem::A(i); }
    v.push(inner);
    Elem::A(v.len() - 1)
}

fn inner_elem(i: usize) -> Elem { NESTED.lock().unwrap()[i] }

impl Elem {
    fn ty(self) -> Ty {
        match self { Elem::I => Ty::I, Elem::F => Ty::F, Elem::B => Ty::B, Elem::Str => Ty::Str, Elem::J => Ty::J, Elem::S(i) => Ty::S(i), Elem::Fn(i) => Ty::Fn(i), Elem::A(i) => Ty::A(inner_elem(i)) }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ty { I, F, B, V, Str, J, S(usize), A(Elem), Fn(usize), D(Elem, bool) }

/// Firmas de los tipos función (`Ty::Fn(i)` es la i-ésima). Solo valen firmas con int/float/bool/void:
/// con strings, arrays o structs hay que gestionar su memoria y el programa se ejecuta en el intérprete.
static FSIGS: Mutex<Vec<(Vec<Ty>, Ty)>> = Mutex::new(Vec::new());

fn intern_sig(ps: Vec<Ty>, ret: Ty) -> R<Ty> {
    let scalar = |t: &Ty| matches!(t, Ty::I | Ty::F | Ty::B | Ty::V);
    if !ps.iter().all(|t| scalar(t) && *t != Ty::V) || !scalar(&ret) {
        return Err("JIT: las funciones como valor solo admiten int, float y bool".into());
    }
    let mut v = FSIGS.lock().unwrap();
    if let Some(i) = v.iter().position(|(p, r)| *p == ps && *r == ret) { return Ok(Ty::Fn(i)); }
    v.push((ps, ret));
    Ok(Ty::Fn(v.len() - 1))
}

fn elem_of(t: Ty) -> Option<Elem> {
    match t {
        Ty::I => Some(Elem::I),
        Ty::F => Some(Elem::F),
        Ty::B => Some(Elem::B),
        Ty::Str => Some(Elem::Str),
        Ty::J => Some(Elem::J),
        Ty::S(i) => Some(Elem::S(i)),
        Ty::Fn(i) => Some(Elem::Fn(i)),
        Ty::A(e) => Some(intern_elem(e)),
        _ => None,
    }
}

fn cl(t: Ty) -> Option<types::Type> {
    match t {
        Ty::I => Some(types::I64),
        Ty::F => Some(types::F64),
        Ty::B => Some(types::I8),
        Ty::Str | Ty::J | Ty::S(_) | Ty::A(_) | Ty::Fn(_) | Ty::D(..) => Some(types::I64),
        Ty::V => None,
    }
}

fn cl_ret(t: Ty) -> Option<types::Type> {
    match t { Ty::S(_) | Ty::V => None, o => cl(o) }
}

struct Layout2 { name: String, fields: Vec<(String, Ty, usize)>, words: usize, arrs: bool }

/// structs que contienen arrays (directa o anidadamente): no pueden ser elemento de un array
static ARRS: Mutex<Vec<bool>> = Mutex::new(Vec::new());

fn lay_has_arr(layouts: &Vec<Layout2>, id: usize) -> bool {
    layouts[id].fields.iter().any(|(_, t, _)| match t { Ty::A(_) => true, Ty::S(j) => lay_has_arr(layouts, *j), _ => false })
}

fn ty_of(t: &AType, sids: &HashMap<String, usize>) -> R<Ty> {
    match t {
        AType::Int => Ok(Ty::I),
        AType::Float => Ok(Ty::F),
        AType::Bool => Ok(Ty::B),
        AType::Void => Ok(Ty::V),
        AType::Str => Ok(Ty::Str),
        AType::Json => Ok(Ty::J),
        AType::Struct(n) => sids.get(n).map(|i| Ty::S(*i)).ok_or_else(|| format!("JIT: struct '{}' desconocido", n)),
        AType::Arr(inner) => {
            let it = ty_of(inner, sids)?;
            let e = elem_of(it).ok_or("JIT: arrays de ese tipo aún no soportados")?;
            if let Elem::S(j) = e { if ARRS.lock().unwrap().get(j).copied().unwrap_or(false) { return Err("JIT: un array de structs que contienen arrays aún no está soportado".into()); } }
            Ok(Ty::A(e))
        }
        AType::Dict(k, v) => {
            let ks = match ty_of(k, sids)? { Ty::Str => true, Ty::I => false, _ => return Err("JIT: clave de diccionario no soportada".into()) };
            let e = match ty_of(v, sids)? {
                Ty::I => Elem::I, Ty::F => Elem::F, Ty::B => Elem::B, Ty::Str => Elem::Str, Ty::J => Elem::J,
                Ty::S(j) if !ARRS.lock().unwrap().get(j).copied().unwrap_or(false) => Elem::S(j),
                Ty::A(x) => intern_elem(x),
                _ => return Err("JIT: valor de diccionario no soportado (solo int, float, bool, string, arrays y structs sin arrays)".into()),
            };
            Ok(Ty::D(e, ks))
        }
        AType::Func(ps, r) => {
            let mut pt = Vec::new();
            for p in ps { pt.push(ty_of(p, sids)?); }
            intern_sig(pt, ty_of(r, sids)?)
        }
        o => Err(format!("JIT: el tipo {} aún no está soportado", o)),
    }
}

fn compute_words(id: usize, layouts: &Vec<Layout2>, words: &mut Vec<Option<usize>>, visiting: &mut Vec<bool>) -> R<usize> {
    if let Some(w) = words[id] { return Ok(w); }
    if visiting[id] { return Err("JIT: struct recursivo".into()); }
    visiting[id] = true;
    let mut total = 0;
    for (_, t, _) in &layouts[id].fields {
        total += match t {
            Ty::S(j) => compute_words(*j, layouts, words, visiting)?,
            _ => 1,
        };
    }
    visiting[id] = false;
    words[id] = Some(total);
    Ok(total)
}
#[allow(dead_code)]
struct FInfo { id: FuncId, ret: Ty, memo: bool, ps: Vec<Ty>, wrap: Option<FuncId>, ncap: usize }

/// Un valor de tipo función es un puntero a un bloque `[código, captura0, captura1, ...]`; el código es un
/// envoltorio `(entorno, argumentos...)` que desempaqueta las capturas y llama a la función de verdad.
/// Los bloques de funciones con nombre se internan (uno por función); los de las lambdas con capturas
/// se reservan al crearlas y no se liberan (son pequeños: 8 bytes por captura más 8).
static FN_STATIC: Mutex<Vec<(i64, i64)>> = Mutex::new(Vec::new());
extern "C" fn rt_fn_static(code: i64) -> i64 {
    let mut v = FN_STATIC.lock().unwrap();
    if let Some((_, b)) = v.iter().find(|(c, _)| *c == code) { return *b; }
    let blk = Box::leak(vec![code].into_boxed_slice()).as_ptr() as i64;
    v.push((code, blk));
    blk
}
extern "C" fn rt_closure_new(code: i64, n: i64) -> i64 {
    let mut w = vec![0i64; n as usize + 1];
    w[0] = code;
    Box::leak(w.into_boxed_slice()).as_mut_ptr() as i64
}

pub struct Jit { _module: JITModule, entry: *const u8 }

pub fn run(j: &Jit) {
    let f: extern "C" fn() = unsafe { std::mem::transmute(j.entry) };
    f();
    report_pending();
    flush();
}

fn has_try(b: &[Stmt]) -> bool {
    b.iter().any(|s| match s {
        Stmt::Try { .. } => true,
        Stmt::If { then, els, .. } => has_try(then) || has_try(els),
        Stmt::While { body, .. } | Stmt::Range { body, .. } | Stmt::Each { body, .. } => has_try(body),
        _ => false,
    })
}

/// Borra lo que una compilación/ejecución anterior pudo dejar: firmas de funciones, caché @memo y error pendiente.
fn reset_state() {
    FSIGS.lock().unwrap().clear();
    FN_STATIC.lock().unwrap().clear();
    MEMO.with(|m| m.borrow_mut().clear());
    unsafe { ERR_FLAG = 0; }
    ERR_MSG.with(|m| *m.borrow_mut() = None);
    ERR_MODE.store(false, std::sync::atomic::Ordering::Relaxed);
}

pub fn compile(p: &Program) -> R<Jit> {
    reset_state();
    ERR_MODE.store(has_try(&p.stmts) || p.funcs.iter().any(|f| has_try(&f.body)), std::sync::atomic::Ordering::Relaxed);
    let mut fb = settings::builder();
    fb.set("use_colocated_libcalls", "false").map_err(|e| e.to_string())?;
    fb.set("is_pic", "false").map_err(|e| e.to_string())?;
    fb.set("opt_level", "speed").map_err(|e| e.to_string())?;
    let isa = cranelift_native::builder().map_err(|e| e.to_string())?
        .finish(settings::Flags::new(fb)).map_err(|e| e.to_string())?;
    let mut jb = JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
    let syms: [(&str, *const u8); 30] = [
        ("rt_fn_static", rt_fn_static as *const u8),
        ("rt_closure_new", rt_closure_new as *const u8),
        ("rt_take_err", rt_take_err as *const u8),
        ("rt_print_int", rt_print_int as *const u8),
        ("rt_print_float", rt_print_float as *const u8),
        ("rt_print_bool", rt_print_bool as *const u8),
        ("rt_print_str", rt_print_str as *const u8),
        ("rt_print_space", rt_print_space as *const u8),
        ("rt_print_nl", rt_print_nl as *const u8),
        ("rt_print_comma_if", rt_print_comma_if as *const u8),
        ("rt_div_zero", rt_div_zero as *const u8),
        ("rt_overflow", rt_overflow as *const u8),
        ("rt_index_oob", rt_index_oob as *const u8),
        ("rt_arr_new", rt_arr_new as *const u8),
        ("rt_arr_push_slot", rt_arr_push_slot as *const u8),
        ("rt_arr_clone", rt_arr_clone as *const u8),
        ("rt_arr_free", rt_arr_free as *const u8),
        ("rt_arr_swap", rt_arr_swap as *const u8),
        ("rt_trash", rt_trash as *const u8),
        ("rt_drain", rt_drain as *const u8),
        ("rt_arr_free_str", rt_arr_free_str as *const u8),
        ("rt_arr_free_nested", rt_arr_free_nested as *const u8),
        ("rt_arr_clone_nested", rt_arr_clone_nested as *const u8),
        ("rt_arr_clone_str", rt_arr_clone_str as *const u8),
        ("rt_gui", gui_rt::rt_gui as *const u8),
        ("rt_input", gui_rt::rt_input as *const u8),
        ("rt_native", gui_rt::rt_native as *const u8),
        ("rt_memo_has", rt_memo_has as *const u8),
        ("rt_memo_get", rt_memo_get as *const u8),
        ("rt_memo_put", rt_memo_put as *const u8),
    ];
    for (n, ptr) in syms { jb.symbol(n, ptr); }
    for (n, ptr, _, _) in strs::table().into_iter().chain(dicts::table()).chain(acc::table()).chain(jsons::table()) { jb.symbol(n, ptr); }
    let mut module = JITModule::new(jb);

    let i64t = types::I64;
    let imports: [(&'static str, Vec<types::Type>, Vec<types::Type>); 30] = [
        ("rt_fn_static", vec![i64t], vec![i64t]),
        ("rt_closure_new", vec![i64t, i64t], vec![i64t]),
        ("rt_print_int", vec![i64t], vec![]),
        ("rt_print_float", vec![types::F64], vec![]),
        ("rt_print_bool", vec![i64t], vec![]),
        ("rt_print_str", vec![i64t, i64t], vec![]),
        ("rt_print_space", vec![], vec![]),
        ("rt_print_nl", vec![], vec![]),
        ("rt_print_comma_if", vec![i64t], vec![]),
        ("rt_div_zero", vec![i64t], vec![]),
        ("rt_overflow", vec![i64t], vec![]),
        ("rt_index_oob", vec![i64t, i64t, i64t], vec![]),
        ("rt_arr_new", vec![i64t, i64t], vec![i64t]),
        ("rt_arr_push_slot", vec![i64t, i64t], vec![i64t]),
        ("rt_arr_clone", vec![i64t, i64t], vec![i64t]),
        ("rt_arr_free", vec![i64t, i64t], vec![]),
        ("rt_arr_swap", vec![i64t, i64t], vec![]),
        ("rt_trash", vec![i64t, i64t, i64t], vec![]),
        ("rt_drain", vec![], vec![]),
        ("rt_arr_free_str", vec![i64t], vec![]),
        ("rt_arr_free_nested", vec![i64t, i64t, i64t], vec![]),
        ("rt_arr_clone_nested", vec![i64t, i64t, i64t], vec![i64t]),
        ("rt_arr_clone_str", vec![i64t], vec![i64t]),
        ("rt_gui", vec![i64t, i64t, i64t, i64t, i64t], vec![i64t]),
        ("rt_input", vec![i64t], vec![i64t]),
        ("rt_native", vec![i64t, i64t, i64t, i64t, i64t], vec![i64t]),
        ("rt_take_err", vec![], vec![i64t]),
        ("rt_memo_has", vec![i64t, i64t, i64t], vec![i64t]),
        ("rt_memo_get", vec![i64t, i64t, i64t], vec![i64t]),
        ("rt_memo_put", vec![i64t, i64t, i64t, i64t], vec![]),
    ];
    let mut rt: HashMap<&'static str, FuncId> = HashMap::new();
    for (name, ps, rs) in imports {
        let mut sig = module.make_signature();
        for t in ps { sig.params.push(AbiParam::new(t)); }
        for t in rs { sig.returns.push(AbiParam::new(t)); }
        let id = module.declare_function(name, Linkage::Import, &sig).map_err(|e| e.to_string())?;
        rt.insert(name, id);
    }
    for (name, _, ps, rs) in strs::table().into_iter().chain(dicts::table()).chain(acc::table()).chain(jsons::table()) {
        let mut sig = module.make_signature();
        let ty = |c: char| if c == 'f' { types::F64 } else { types::I64 };
        for c in ps.chars() { sig.params.push(AbiParam::new(ty(c))); }
        for c in rs.chars() { sig.returns.push(AbiParam::new(ty(c))); }
        let id = module.declare_function(name, Linkage::Import, &sig).map_err(|e| e.to_string())?;
        rt.insert(name, id);
    }

    // Layouts de structs
    let mut sids: HashMap<String, usize> = HashMap::new();
    for (i, s) in p.structs.iter().enumerate() { sids.insert(s.name.clone(), i); }
    let mut layouts: Vec<Layout2> = Vec::new();
    for s in &p.structs {
        let mut fields = Vec::new();
        for (n, t) in &s.fields {
            let ft = ty_of(t, &sids).map_err(|e| en_sitio(e, &format!("struct {}", s.name)))?;
            if ft == Ty::V { return Err(en_sitio("JIT: campo void".into(), &format!("struct {}", s.name))); }
            if matches!(ft, Ty::D(..)) { return Err(en_sitio("JIT: diccionarios dentro de structs aún no soportados".into(), &format!("struct {}", s.name))); }
            fields.push((n.clone(), ft, 0usize));
        }
        layouts.push(Layout2 { name: s.name.clone(), fields, words: 0, arrs: false });
    }
    let nl = layouts.len();
    let mut words: Vec<Option<usize>> = vec![None; nl];
    let mut visiting = vec![false; nl];
    for id in 0..nl { compute_words(id, &layouts, &mut words, &mut visiting)?; }
    for id in 0..nl {
        let mut off = 0usize;
        for k in 0..layouts[id].fields.len() {
            let t = layouts[id].fields[k].1;
            layouts[id].fields[k].2 = off;
            off += match t { Ty::S(j) => words[j].unwrap_or(1), _ => 1 };
        }
        layouts[id].words = off;
    }
    for id in 0..nl { let a = lay_has_arr(&layouts, id); layouts[id].arrs = a; }
    for l in &layouts {
        for (n, t, _) in &l.fields {
            if let Ty::A(Elem::S(j)) = t { if layouts[*j].arrs { return Err(format!("JIT: el campo '{}' es un array de structs que contienen arrays", n)); } }
        }
    }
    *ARRS.lock().unwrap() = layouts.iter().map(|l| l.arrs).collect();
    *VOLATILE.lock().unwrap() = volatile_globals(p);

    // Declarar funciones
    let mut funcs: HashMap<String, FInfo> = HashMap::new();
    let mut sigs: Vec<(FuncId, Vec<(String, Ty)>, Ty, &FuncDef)> = Vec::new();
    let mut wraps: Vec<(FuncId, Signature, FuncId, Vec<Ty>, Ty, usize)> = Vec::new();
    // nº de capturas de cada lambda (por sus nodos `Bind`)
    let mut bind_caps: HashMap<String, usize> = HashMap::new();
    {
        let mut all: Vec<Stmt> = p.stmts.clone();
        for f in &p.funcs { all.extend(f.body.iter().cloned()); }
        crate::hof::for_exprs(&mut all, &mut |e: &mut Expr| { if let EK::Bind(n, xs) = &e.k { bind_caps.insert(n.clone(), xs.len()); } });
    }
    for f in &p.funcs {
        let mut ps = Vec::new();
        for (n, t) in &f.params { ps.push((n.clone(), ty_of(t, &sids).map_err(|e| en_sitio(e, &f.name))?)); }
        let ret = ty_of(&f.ret, &sids).map_err(|e| en_sitio(e, &f.name))?;
        let mut sig = module.make_signature();
        if matches!(ret, Ty::S(_)) { sig.params.push(AbiParam::new(types::I64)); }
        for (_, t) in &ps { sig.params.push(AbiParam::new(cl(*t).ok_or("JIT: parámetro void")?)); }
        if let Some(r) = cl_ret(ret) { sig.returns.push(AbiParam::new(r)); }
        let id = module.declare_function(&f.name, Linkage::Export, &sig).map_err(|e| e.to_string())?;
        let ncap = *bind_caps.get(&f.name).unwrap_or(&0);
        let pts: Vec<Ty> = ps.iter().map(|(_, t)| *t).collect();
        let scalar = |t: &Ty| matches!(t, Ty::I | Ty::F | Ty::B);
        let wrap = if pts.iter().all(scalar) && (scalar(&ret) || ret == Ty::V) && ncap <= pts.len() && f.name != "main" {
            let mut ws = module.make_signature();
            ws.params.push(AbiParam::new(types::I64));
            for t in &pts[ncap..] { ws.params.push(AbiParam::new(cl(*t).unwrap())); }
            if let Some(r) = cl_ret(ret) { ws.returns.push(AbiParam::new(r)); }
            Some((module.declare_function(&format!("w${}", f.name), Linkage::Export, &ws).map_err(|e| e.to_string())?, ws))
        } else { None };
        let wid = wrap.as_ref().map(|w| w.0);
        funcs.insert(f.name.clone(), FInfo { id, ret, memo: f.memo, ps: pts.clone(), wrap: wid, ncap });
        if let Some((wid, ws)) = wrap { wraps.push((wid, ws, id, pts, ret, ncap)); }
        sigs.push((id, ps, ret, f));
    }

    // El nivel superior se compila primero: al ejecutar cada `global` fija su tipo y su dirección,
    // y las funciones (que solo necesitan esos datos) se compilan después.
    let mut globals: HashMap<String, (i64, Ty)> = HashMap::new();
    let top_sig = module.make_signature();
    let top_id = module.declare_function("__spork_top", Linkage::Export, &top_sig).map_err(|e| e.to_string())?;
    let main_is_root = only_called_from_top(p);
    define(&mut module, &rt, &funcs, &layouts, &sids, &mut globals, top_id, &[], Ty::V, &p.stmts, true, false, top_id.as_u32(), true, false, None, &[])?;

    for (id, ps, ret, f) in &sigs {
        let root = main_is_root && f.name == "main";
        define(&mut module, &rt, &funcs, &layouts, &sids, &mut globals, *id, ps, *ret, &f.body, false, f.memo, id.as_u32(), root, f.fast, f.accel.as_deref().map(|a| (a, f.line)), &f.refs)
            .map_err(|e| en_sitio(e, &f.name))?;
    }

    for (wid, ws, target, pts, ret, ncap) in &wraps {
        let mut ctx = module.make_context();
        ctx.func.signature = ws.clone();
        let mut fbc = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
            let blk = b.create_block();
            b.append_block_params_for_function_params(blk);
            b.switch_to_block(blk);
            let params: Vec<Value> = b.block_params(blk).to_vec();
            let mut args: Vec<Value> = Vec::new();
            for (i, t) in pts[..*ncap].iter().enumerate() {
                let w = b.ins().load(types::I64, MemFlags::new(), params[0], 8 * (1 + i as i32));
                args.push(match t {
                    Ty::F => b.ins().bitcast(types::F64, MemFlags::new(), w),
                    Ty::B => b.ins().ireduce(types::I8, w),
                    _ => w,
                });
            }
            args.extend_from_slice(&params[1..]);
            let fr = module.declare_func_in_func(*target, b.func);
            let c = b.ins().call(fr, &args);
            let rs: Vec<Value> = b.inst_results(c).to_vec();
            b.ins().return_(&rs);
            let _ = ret;
            b.seal_all_blocks();
            b.finalize();
        }
        module.define_function(*wid, &mut ctx).map_err(|e| format!("JIT: {}", e))?;
        module.clear_context(&mut ctx);
    }

    module.finalize_definitions().map_err(|e| e.to_string())?;
    let entry = module.get_finalized_function(top_id);
    Ok(Jit { _module: module, entry })
}

#[allow(clippy::too_many_arguments)]
fn define(
    module: &mut JITModule, rt: &HashMap<&'static str, FuncId>, funcs: &HashMap<String, FInfo>,
    layouts: &Vec<Layout2>, sids: &HashMap<String, usize>, globals: &mut HashMap<String, (i64, Ty)>,
    id: FuncId, params: &[(String, Ty)], ret: Ty, body: &[Stmt], call_main: bool,
    memo: bool, fid: u32, drains: bool, fast: bool, accel: Option<(&str, usize)>, refs: &[String],
) -> R<()> {
    let mut ctx = module.make_context();
    let mut fbc = FunctionBuilderContext::new();
    let sret_off = if matches!(ret, Ty::S(_)) { 1 } else { 0 };
    if sret_off == 1 { ctx.func.signature.params.push(AbiParam::new(types::I64)); }
    for (_, t) in params { ctx.func.signature.params.push(AbiParam::new(cl(*t).ok_or("JIT: parámetro void")?)); }
    if let Some(r) = cl_ret(ret) { ctx.func.signature.returns.push(AbiParam::new(r)); }
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let sret = if sret_off == 1 { Some(b.block_params(entry)[0]) } else { None };
        let mut tr = Tr {
            b, module, rt, funcs, layouts, sids, globals,
            scopes: vec![HashMap::new()], lets: vec![vec![]], loops: vec![], loop_depth: vec![], ret, sret,
            fid, memo_vars: vec![], memo_slot: None, handlers: vec![], errmode: err_mode(), drains, each_depth: 0, fast, fresh: Default::default(), ref_vars: Default::default(),
        };
        for (i, (n, t)) in params.iter().enumerate() {
            let v = tr.b.block_params(entry)[i + sret_off];
            let var = tr.b.declare_var(cl(*t).unwrap());
            tr.b.def_var(var, v);
            tr.scopes[0].insert(n.clone(), (var, *t));
            if refs.contains(n) { tr.ref_vars.insert(var.as_u32()); }
        }
        // Prólogo de caché para @memo int -> int
        if memo && ret == Ty::I && !params.is_empty() && params.iter().all(|(_, t)| *t == Ty::I) {
            for (n, _) in params {
                if let Some((v, _)) = tr.scopes[0].get(n) { tr.memo_vars.push(*v); }
            }
            let key = tr.memo_fill()?;
            let nk = tr.iconst(params.len() as i64);
            let fids = tr.iconst(fid as i64);
            let has = tr.call_rt_ret("rt_memo_has", &[fids, key, nk]);
            let zero = tr.iconst(0);
            let hit = tr.b.ins().icmp(IntCC::NotEqual, has, zero);
            let hitb = tr.b.create_block();
            let missb = tr.b.create_block();
            tr.b.ins().brif(hit, hitb, &[], missb, &[]);
            tr.b.switch_to_block(hitb);
            let v = tr.call_rt_ret("rt_memo_get", &[fids, key, nk]);
            tr.b.ins().return_(&[v]);
            tr.b.switch_to_block(missb);
        }
        // @acelera: el cuerpo se sustituye por el núcleo nativo
        if let Some((nombre, line)) = accel {
            let arr = Ty::A(Elem::F);
            let (rt_name, firma): (&str, &[Ty]) = match nombre {
                "matmul" => ("rt_acc_matmul", &[arr, arr, arr, Ty::I, Ty::I, Ty::I]),
                "matmul_mat" => ("rt_acc_matmul_mat", &[arr, arr, arr, Ty::I, Ty::I, Ty::I]),
                "punto" => ("rt_acc_punto", &[arr, arr]),
                "suma" => ("rt_acc_suma", &[arr, arr, arr]),
                _ => ("rt_acc_raiz", &[arr, arr]),
            };
            let devuelve = if nombre == "punto" { Ty::F } else { Ty::V };
            if ret != devuelve || params.len() != firma.len() || params.iter().zip(firma).any(|((_, t), f)| t != f) {
                return Err(format!("JIT: @acelera(\"{}\") no coincide con los parámetros de la función", nombre));
            }
            let mut args: Vec<Value> = (0..params.len()).map(|i| tr.b.block_params(entry)[i]).collect();
            args.push(tr.iconst(line as i64));
            if devuelve == Ty::V {
                tr.call_rt(rt_name, &args);
            } else {
                let v = tr.call_rt_ret(rt_name, &args);
                tr.free_scopes_from(0);
                tr.b.ins().return_(&[v]);
                // lo que venga detrás no se ejecuta, pero tiene que ir en algún bloque
                let resto = tr.b.create_block();
                tr.b.switch_to_block(resto);
            }
        }
        for s in if accel.is_some() { &[] as &[Stmt] } else { body } { tr.stmt(s)?; }
        if call_main {
            if let Some(info) = tr.funcs.get("main") {
                let fr = tr.module.declare_func_in_func(info.id, tr.b.func);
                tr.b.ins().call(fr, &[]);
                if tr.errmode { tr.check_err(); }
            }
        }
        tr.default_return();
        tr.b.seal_all_blocks();
        tr.b.finalize();
    }
    module.define_function(id, &mut ctx).map_err(|e| format!("JIT: {}", e))?;
    module.clear_context(&mut ctx);
    Ok(())
}

/// `main` se ejecuta sin préstamos vivos si nadie lo llama, o solo una sentencia suelta del nivel superior.
fn only_called_from_top(p: &Program) -> bool {
    fn count(ss: &[Stmt]) -> usize {
        let mut ss = ss.to_vec();
        let mut n = 0;
        crate::hof::for_exprs(&mut ss, &mut |e: &mut Expr| {
            if matches!(&e.k, EK::Call(f, _) | EK::Var(f) | EK::Bind(f, _) if f == "main") { n += 1; }
        });
        n
    }
    let total = count(&p.stmts) + p.funcs.iter().map(|f| count(&f.body)).sum::<usize>();
    let bare = p.stmts.iter().filter(|s| matches!(s, Stmt::Expr(Expr { k: EK::Call(f, a), .. }) if f == "main" && a.is_empty())).count();
    total == 0 || (total == 1 && bare == 1)
}

/// Variable raíz de un destino (`a`, `a[i]`, `a.f[i]`...).
const FALLIBLE: [&str; 20] = ["rt_dict_slot", "rt_acc_suma", "rt_acc_matmul_mat", "rt_acc_punto", "rt_acc_matmul", "rt_acc_raiz", "rt_dict_get", "rt_json_of", "rt_json_at_str", "rt_json_at_int", "rt_json_len", "rt_json_items", "rt_native", "rt_gui", "rt_str_index", "rt_str_repeat", "rt_str_chr", "rt_str_ord", "rt_str_to_int", "rt_str_to_float"];

fn root_var(e: &Expr) -> Option<&str> {
    match &e.k {
        EK::Var(n) => Some(n),
        EK::Index(b, _) | EK::Field(b, _) => root_var(b),
        _ => None,
    }
}

/// ¿Alguna asignación del bloque (a cualquier profundidad) escribe sobre la variable `n`?
fn body_assigns(body: &[Stmt], n: &str) -> bool {
    body.iter().any(|s| match s {
        Stmt::Assign { target, .. } => root_var(target) == Some(n),
        Stmt::If { then, els, .. } => body_assigns(then, n) || body_assigns(els, n),
        Stmt::While { body, .. } | Stmt::Range { body, .. } | Stmt::Each { body, .. } => body_assigns(body, n),
        Stmt::Try { body, handler, .. } => body_assigns(body, n) || body_assigns(handler, n),
        _ => false,
    })
}

/// ¿Son la misma variable, literal o elemento? (para reconocer `a[i] = push(a[i], x)`)
fn same_simple(a: &Expr, b: &Expr) -> bool {
    match (&a.k, &b.k) {
        (EK::Var(x), EK::Var(y)) => x == y,
        (EK::Int(x), EK::Int(y)) => x == y,
        (EK::Str(x), EK::Str(y)) => x == y,
        (EK::Index(a, i), EK::Index(b, j)) => same_simple(a, b) && same_simple(i, j),
        _ => false,
    }
}

fn stmt_line(s: &Stmt) -> Option<usize> {
    let l = match s {
        Stmt::Let { line, .. } | Stmt::Assign { line, .. } => *line,
        Stmt::Return(_, line) | Stmt::Break(line) | Stmt::Continue(line) => *line,
        Stmt::Expr(e) => e.line,
        Stmt::If { cond, .. } | Stmt::While { cond, .. } => cond.line,
        Stmt::Range { from, .. } => from.line,
        Stmt::Each { iter, .. } => iter.line,
        Stmt::Try { .. } => 0,
    };
    (l > 0).then_some(l)
}

/// Añade al motivo de "sin JIT" dónde está el problema: `[línea 12 de main]`
fn en_sitio(e: String, sitio: &str) -> String {
    if let Some(a) = e.strip_suffix(']') {
        if a.contains(" [línea ") { return format!("{} de {}]", a, sitio); }
    }
    format!("{} [en {}]", e, sitio)
}

/// Globales que alguna función asigna (o pasa a un parámetro `ref`).
static VOLATILE: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

fn volatile_globals(p: &Program) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    let refs: HashMap<&str, Vec<usize>> = p.funcs.iter().filter(|f| !f.refs.is_empty())
        .map(|f| (f.name.as_str(), f.params.iter().enumerate().filter(|(_, (n, _))| f.refs.contains(n)).map(|(i, _)| i).collect())).collect();
    for s in &p.stmts {
        if let Stmt::Let { name, global: true, .. } = s {
            if p.funcs.iter().any(|f| body_assigns(&f.body, name)) { out.insert(name.clone()); }
        }
    }
    let mut all: Vec<Stmt> = p.stmts.clone();
    for f in &p.funcs { all.extend(f.body.iter().cloned()); }
    crate::hof::for_exprs(&mut all, &mut |e: &mut Expr| {
        if let EK::Call(f, args) = &e.k {
            for &i in refs.get(f.as_str()).map(|v| v.as_slice()).unwrap_or(&[]) {
                if let Some(n) = args.get(i).and_then(root_var) { out.insert(n.to_string()); }
            }
        }
    });
    out
}

fn is_place(e: &Expr) -> bool { matches!(e.k, EK::Var(_) | EK::Field(..) | EK::Index(..)) }

struct Tr<'a> {
    b: FunctionBuilder<'a>,
    module: &'a mut JITModule,
    rt: &'a HashMap<&'static str, FuncId>,
    funcs: &'a HashMap<String, FInfo>,
    layouts: &'a Vec<Layout2>,
    sids: &'a HashMap<String, usize>,
    /// Variables `global`: nombre -> (dirección fija en memoria, tipo). Las crea el código de nivel superior.
    globals: &'a mut HashMap<String, (i64, Ty)>,
    scopes: Vec<HashMap<String, (Variable, Ty)>>,
    loops: Vec<(Block, Block)>,
    /// profundidad de `scopes` al entrar en cada bucle (para liberar al hacer break/continue)
    loop_depth: Vec<usize>,
    /// strings propios declarados con `let` en cada ámbito (se liberan al salir)
    lets: Vec<Vec<(Variable, Ty)>>,
    ret: Ty,
    sret: Option<Value>,
    fid: u32,
    memo_vars: Vec<Variable>,
    memo_slot: Option<StackSlot>,
    /// modo errores recuperables: destinos de `catch` abiertos (el último es el más interno)
    handlers: Vec<Block>,
    errmode: bool,
    /// función `@fast`: sin comprobar límites de arrays ni desbordamiento de int
    fast: bool,
    /// en este cuerpo se puede liberar lo apartado entre sentencias (nivel superior o `main`)
    drains: bool,
    /// `for x in ...` abiertos: el array que se recorre puede ser un global prestado
    each_depth: usize,
    /// índices `j[k]` ya generados: su resultado es propio, no prestado
    fresh: std::collections::HashSet<usize>,
    /// variables que son parámetros `ref`
    ref_vars: std::collections::HashSet<u32>,
}

impl<'a> Tr<'a> {
    fn lookup(&self, n: &str) -> Option<(Variable, Ty)> {
        self.scopes.iter().rev().find_map(|s| s.get(n).copied())
    }

    fn iconst(&mut self, v: i64) -> Value { self.b.ins().iconst(types::I64, v) }

    fn call_rt(&mut self, name: &str, args: &[Value]) {
        let id = self.rt[name];
        let fr = self.module.declare_func_in_func(id, self.b.func);
        self.b.ins().call(fr, args);
        if self.errmode && FALLIBLE.contains(&name) { self.check_err(); }
    }

    fn call_rt_ret(&mut self, name: &str, args: &[Value]) -> Value {
        let id = self.rt[name];
        let fr = self.module.declare_func_in_func(id, self.b.func);
        let c = self.b.ins().call(fr, args);
        let r = self.b.inst_results(c)[0];
        if self.errmode && FALLIBLE.contains(&name) { self.check_err(); }
        r
    }

    /// Tras una llamada que puede fallar: si hay un error pendiente, salta al `catch` o sale de la función.
    fn check_err(&mut self) {
        let a = self.iconst(std::ptr::addr_of!(ERR_FLAG) as i64);
        let f = self.b.ins().load(types::I64, MemFlags::new(), a, 0);
        let bad = self.b.create_block();
        let ok = self.b.create_block();
        self.b.ins().brif(f, bad, &[], ok, &[]);
        self.b.set_cold_block(bad);
        self.b.switch_to_block(bad);
        self.unwind();
        self.b.switch_to_block(ok);
    }

    /// Cierra el bloque actual yendo al `catch` más interno o devolviendo un valor vacío (el que llama lo comprobará).
    fn unwind(&mut self) {
        if let Some(h) = self.handlers.last().copied() { self.b.ins().jump(h, &[]); return; }
        match self.ret {
            Ty::V | Ty::S(_) => { self.b.ins().return_(&[]); }
            Ty::I | Ty::Str | Ty::J | Ty::A(_) | Ty::Fn(_) | Ty::D(..) => { let z = self.iconst(0); self.b.ins().return_(&[z]); }
            Ty::F => { let z = self.b.ins().f64const(0.0); self.b.ins().return_(&[z]); }
            Ty::B => { let z = self.b.ins().iconst(types::I8, 0); self.b.ins().return_(&[z]); }
        }
    }

    /// Lee una global: un struct se representa por su dirección; el resto, por el valor cargado.
    fn global_load(&mut self, n: &str) -> Option<(Value, Ty)> {
        let (addr, t) = *self.globals.get(n)?;
        let a = self.iconst(addr);
        Some(match t {
            Ty::S(_) => (a, t),
            _ => { let cty = cl(t).unwrap(); (self.b.ins().load(cty, MemFlags::new(), a, 0), t) }
        })
    }

    /// Asignación a una variable global (`g = e`, `g += e`).
    fn assign_global(&mut self, n: &str, op: &str, value: &Expr, line: usize) -> R<()> {
        let (addr, t) = *self.globals.get(n).ok_or("JIT: variable no encontrada")?;
        let a = self.iconst(addr);
        match t {
            Ty::S(id) => {
                if op != "=" { return Err("JIT: operador compuesto sobre struct".into()); }
                let (src, vt) = self.ex(value)?;
                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                self.copy_struct(a, src, id);
            }
            Ty::D(_, ks) => {
                if op != "=" { return Err("JIT: operador compuesto sobre diccionario".into()); }
                let h = self.b.ins().load(types::I64, MemFlags::new(), a, 0);
                if self.dict_remove_inplace(n, h, ks, value)? { return Ok(()); }
                let (v, vt) = self.own_value(value)?;
                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                // se lee el anterior después de evaluar `value` (que puede haberlo cambiado)
                let old = self.b.ins().load(types::I64, MemFlags::new(), a, 0);
                self.trash(old, t);
                self.b.ins().store(MemFlags::new(), v, a, 0);
            }
            Ty::A(_) => {
                if op != "=" { return Err("JIT: operador compuesto sobre array".into()); }
                let (v, vt) = self.own_value_as(value, t)?;
                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                let old = self.b.ins().load(types::I64, MemFlags::new(), a, 0);
                self.trash(old, t);
                self.b.ins().store(MemFlags::new(), v, a, 0);
            }
            Ty::Str | Ty::J => {
                let rhs: Option<&Expr> = if op == "+=" { Some(value) } else if op == "=" {
                    match &value.k {
                        EK::Bin(o, l, r) if o == "+" && matches!(&l.k, EK::Var(m) if m == n) => Some(&**r),
                        _ => None,
                    }
                } else { None };
                if let Some(rhs) = rhs {
                    let (v, vt) = self.ex(rhs)?;
                    if vt != Ty::Str { return Err("JIT: tipos distintos en asignación".into()); }
                    let cur = self.b.ins().load(types::I64, MemFlags::new(), a, 0);
                    let r = self.call_rt_ret("rt_str_append", &[cur, v]);
                    self.free_str(v, rhs);
                    self.b.ins().store(MemFlags::new(), r, a, 0);
                } else if op == "=" {
                    let (nv, vt) = self.own_value(value)?;
                    if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                    // se lee el valor actual después de evaluar `value` (puede haber llamado a funciones que lo cambian)
                    let cur = self.b.ins().load(types::I64, MemFlags::new(), a, 0);
                    self.call_rt("rt_str_free", &[cur]);
                    self.b.ins().store(MemFlags::new(), nv, a, 0);
                } else {
                    return Err("JIT: operador compuesto no soportado sobre string".into());
                }
            }
            _ => {
                let (v, vt) = self.ex(value)?;
                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                let nv = if op == "=" {
                    v
                } else {
                    let cty = cl(t).unwrap();
                    let cur = self.b.ins().load(cty, MemFlags::new(), a, 0);
                    self.arith(op.trim_end_matches('='), cur, v, t, line)?
                };
                self.b.ins().store(MemFlags::new(), nv, a, 0);
            }
        }
        Ok(())
    }

    /// Libera un string temporal (resultado de una expresión que no es una variable/campo/elemento).
    fn free_str(&mut self, v: Value, e: &Expr) {
        if !self.is_place(e) { self.call_rt("rt_str_free", &[v]); }
    }

    /// Libera un array temporal (resultado de una expresión que no es una variable/campo/elemento).
    fn free_arr(&mut self, v: Value, e: &Expr, el: Elem) {
        if !self.is_place(e) { self.arr_free(v, el); }
    }

    /// Libera un array propio; los de strings liberan también sus elementos.
    fn arr_free(&mut self, h: Value, el: Elem) {
        if matches!(el, Elem::Str | Elem::J) { self.call_rt("rt_arr_free_str", &[h]); }
        else if let Elem::A(i) = el {
            let (lv, leaf) = self.nest_shape(i);
            let (lv, leaf) = (self.iconst(lv), self.iconst(leaf));
            self.call_rt("rt_arr_free_nested", &[h, lv, leaf]);
        }
        else { let w = self.iconst(self.stride(el) as i64); self.call_rt("rt_arr_free", &[h, w]); }
    }

    /// Libera un diccionario temporal (resultado de una expresión que no es una variable/campo/elemento).
    fn free_dict(&mut self, v: Value, e: &Expr) {
        if !self.is_place(e) { self.call_rt("rt_dict_free", &[v]); }
    }

    fn dict_bits(&mut self, v: Value, e: Elem) -> Value {
        match e {
            Elem::F => self.b.ins().bitcast(types::I64, MemFlags::new(), v),
            Elem::B => self.b.ins().uextend(types::I64, v),
            _ => v,
        }
    }

    fn dict_from_bits(&mut self, r: Value, e: Elem) -> Value {
        match e {
            Elem::F => self.b.ins().bitcast(types::F64, MemFlags::new(), r),
            Elem::B => self.b.ins().icmp_imm(IntCC::NotEqual, r, 0),
            _ => r,
        }
    }

    fn dict_new(&mut self, e: Elem, ks: bool) -> Value {
        let k = self.iconst(ks as i64);
        let vk = self.iconst(match e { Elem::I => 0, Elem::F => 1, Elem::B => 2, Elem::S(i) => dicts::STRUCT + self.layouts[i].words as i64, Elem::A(i) => -1 - self.arr_shape(i), _ => 3 });
        self.call_rt_ret("rt_dict_new", &[k, vk])
    }

    /// Evalúa la clave; devuelve (valor, es un string temporal que hay que liberar).
    fn dict_key(&mut self, ke: &Expr, ks: bool) -> R<(Value, bool)> {
        let (k, t) = self.ex(ke)?;
        if t != if ks { Ty::Str } else { Ty::I } { return Err("JIT: tipo de clave distinto al del diccionario".into()); }
        Ok((k, ks && !self.is_place(ke)))
    }

    fn dict_lit(&mut self, ps: &[(Expr, Expr)]) -> R<(Value, Ty)> {
        if ps.is_empty() { return Err("JIT: un diccionario vacío necesita tipo (var {string: int} d = {})".into()); }
        let mut items: Vec<(Value, bool, Value)> = Vec::new();
        let mut kinds: Option<(Elem, bool)> = None;
        for (ke, ve) in ps {
            let (k, kt) = self.ex(ke)?;
            let ks = match kt { Ty::Str => true, Ty::I => false, _ => return Err("JIT: clave de diccionario no soportada".into()) };
            let (v, vt) = self.own_value(ve)?;
            let e = match vt { Ty::I => Elem::I, Ty::F => Elem::F, Ty::B => Elem::B, Ty::Str => Elem::Str, Ty::J => Elem::J, Ty::S(j) if !self.layouts[j].arrs => Elem::S(j), Ty::A(x) => intern_elem(x), _ => return Err("JIT: valor de diccionario no soportado".into()) };
            match kinds { None => kinds = Some((e, ks)), Some(p) => if p != (e, ks) { return Err("JIT: diccionario con tipos distintos".into()); } }
            let bits = self.dict_bits(v, e);
            items.push((k, ks && !self.is_place(ke), bits));
        }
        let (e, ks) = kinds.unwrap();
        let h = self.dict_new(e, ks);
        for (k, tmp, bits) in items {
            self.call_rt("rt_dict_set", &[h, k, bits]);
            if tmp { self.call_rt("rt_str_free", &[k]); }
        }
        Ok((h, Ty::D(e, ks)))
    }

    /// d[k] = v, d[k] += v ...
    fn dict_assign(&mut self, h: Value, e: Elem, ks: bool, ke: &Expr, op: &str, value: &Expr, line: usize) -> R<()> {
        let (k, ktmp) = self.dict_key(ke, ks)?;
        let (v, vt) = if matches!(e, Elem::Str | Elem::J | Elem::A(_)) { self.own_value_as(value, e.ty())? } else { self.ex(value)? };
        if vt != e.ty() { return Err("JIT: tipos distintos en asignación".into()); }
        // int/float con operador compuesto: una sola búsqueda (`v` ya está evaluado, nada mueve el hueco)
        if op != "=" && matches!(e, Elem::I | Elem::F) {
            let l = self.iconst(line as i64);
            let slot = self.call_rt_ret("rt_dict_slot", &[h, k, l]);
            let raw = self.b.ins().load(types::I64, MemFlags::new(), slot, 0);
            let cur = self.dict_from_bits(raw, e);
            let r = self.arith(op.trim_end_matches('='), cur, v, e.ty(), line)?;
            let bits = self.dict_bits(r, e);
            self.b.ins().store(MemFlags::new(), bits, slot, 0);
            if ktmp { self.call_rt("rt_str_free", &[k]); }
            return Ok(());
        }
        let nv = if op == "=" {
            v
        } else {
            if matches!(e, Elem::A(_)) { return Err("JIT: operador compuesto sobre array".into()); }
            let l = self.iconst(line as i64);
            let raw = self.call_rt_ret("rt_dict_get", &[h, k, l]);
            let cur = self.dict_from_bits(raw, e);
            let r = self.arith(op.trim_end_matches('='), cur, v, e.ty(), line)?;
            if e == Elem::Str { self.call_rt("rt_str_free", &[v]); }
            r
        };
        let bits = self.dict_bits(nv, e);
        self.call_rt("rt_dict_set", &[h, k, bits]);
        if ktmp { self.call_rt("rt_str_free", &[k]); }
        Ok(())
    }

    /// d = remove(d, k): quita la clave en el sitio. Devuelve true si la sentencia era de esa forma.
    fn dict_remove_inplace(&mut self, name: &str, h: Value, ks: bool, value: &Expr) -> R<bool> {
        if let EK::Call(f, args) = &value.k {
            if f == "remove" && args.len() == 2 && !self.funcs.contains_key("remove") && matches!(&args[0].k, EK::Var(a) if a == name) {
                let (k, ktmp) = self.dict_key(&args[1], ks)?;
                self.call_rt("rt_dict_remove", &[h, k]);
                if ktmp { self.call_rt("rt_str_free", &[k]); }
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn dict_builtin(&mut self, name: &str, args: &[Expr]) -> R<(Value, Ty)> {
        let need = if name == "get" { 3 } else if matches!(name, "keys" | "values") { 1 } else { 2 };
        if args.len() != need { return Err(format!("JIT: {} espera {} argumentos", name, need)); }
        let (h, t) = self.ex(&args[0])?;
        let Ty::D(e, ks) = t else { return Err(format!("JIT: {} sobre algo que no es un diccionario", name)) };
        match name {
            "keys" | "values" => {
                let r = self.call_rt_ret(if name == "keys" { "rt_dict_keys" } else { "rt_dict_values" }, &[h]);
                self.free_dict(h, &args[0]);
                Ok((r, Ty::A(if name == "keys" { if ks { Elem::Str } else { Elem::I } } else { e })))
            }
            "has" => {
                let (k, ktmp) = self.dict_key(&args[1], ks)?;
                let r = self.call_rt_ret("rt_dict_has", &[h, k]);
                if ktmp { self.call_rt("rt_str_free", &[k]); }
                self.free_dict(h, &args[0]);
                Ok((self.b.ins().icmp_imm(IntCC::NotEqual, r, 0), Ty::B))
            }
            "remove" => {
                let (k, ktmp) = self.dict_key(&args[1], ks)?;
                let h2 = if self.is_place(&args[0]) { self.call_rt_ret("rt_dict_clone", &[h]) } else { h };
                self.call_rt("rt_dict_remove", &[h2, k]);
                if ktmp { self.call_rt("rt_str_free", &[k]); }
                Ok((h2, t))
            }
            _ => {
                let (k, ktmp) = self.dict_key(&args[1], ks)?;
                let empty = matches!(&args[2].k, EK::Arr(xs) if xs.is_empty());
                let (dv, dt) = match e {
                    Elem::A(j) if empty => (self.arr_new(0, inner_elem(j)), e.ty()),
                    _ => self.ex(&args[2])?,
                };
                if dt != e.ty() { return Err("JIT: el valor por defecto de get tiene otro tipo".into()); }
                let bits = self.dict_bits(dv, e);
                let r = self.call_rt_ret("rt_dict_get_or", &[h, k, bits]);
                if ktmp { self.call_rt("rt_str_free", &[k]); }
                if matches!(e, Elem::Str | Elem::J) { self.free_str(dv, &args[2]); }
                // un struct se copia: cambiar el resultado no debe tocar el diccionario
                let r = if let Elem::S(id) = e { self.struct_copy(r, id) } else { r };
                // un array: quien lo recibe es su dueño, así que se copia
                let r = if let Elem::A(j) = e {
                    let c = self.arr_clone(r, inner_elem(j));
                    self.free_arr(dv, &args[2], inner_elem(j));
                    c
                } else { r };
                self.free_dict(h, &args[0]);
                Ok((self.dict_from_bits(r, e), e.ty()))
            }
        }
    }

    /// `is_place` salvo para `j[k]`, que devuelve un valor nuevo que hay que liberar
    fn is_place(&self, e: &Expr) -> bool { is_place(e) && !self.fresh.contains(&(e as *const Expr as usize)) }

    /// Llama a `rt(json, línea)` sin comprobar aún el error: primero hay que liberar los temporales.
    fn json_query(&mut self, rt: &str, h: Value, line: usize) -> Value {
        let l = self.iconst(line as i64);
        let em = self.errmode;
        self.errmode = false;
        let r = self.call_rt_ret(rt, &[h, l]);
        self.errmode = em;
        r
    }

    fn check_pending(&mut self) { if self.errmode { self.check_err(); } }

    /// Cómo convertir a json un valor de tipo `t`.
    fn json_desc(&self, t: Ty) -> R<jsons::Desc> {
        use jsons::Desc;
        Ok(match t {
            Ty::I => Desc::I,
            Ty::F => Desc::F,
            Ty::B => Desc::B,
            Ty::Str => Desc::Str,
            Ty::J => Desc::J,
            Ty::A(e) => Desc::Arr(Box::new(self.json_desc(e.ty())?), self.stride(e)),
            Ty::D(e, ks) => Desc::Dict(ks, Box::new(self.json_desc(e.ty())?)),
            Ty::S(id) => {
                let mut f = Vec::new();
                for (n, ft, off) in &self.layouts[id].fields { f.push((n.clone(), *off, self.json_desc(*ft)?)); }
                Desc::Struct(f)
            }
            _ => return Err("JIT: ese valor no se puede convertir a json".into()),
        })
    }

    /// Argumento "cualquier valor" de `json.*`: devuelve un json propio (hay que liberarlo).
    fn json_value(&mut self, e: &Expr) -> R<Value> {
        // literales: pueden mezclar tipos (`{"a": 1, "b": "x"}`), así que se construyen elemento a elemento
        let pairs: Option<Vec<(Option<&Expr>, &Expr)>> = match &e.k {
            EK::Dict(ps) => Some(ps.iter().map(|(k, v)| (Some(k), v)).collect()),
            EK::Arr(xs) => Some(xs.iter().map(|x| (None, x)).collect()),
            _ => None,
        };
        if let Some(pairs) = pairs {
            let obj = self.iconst(matches!(e.k, EK::Dict(_)) as i64);
            let h = self.call_rt_ret("rt_json_new", &[obj]);
            for (k, v) in pairs {
                let k = match k { Some(k) => Some(self.json_value(k)?), None => None };
                let v = self.json_value(v)?;
                let kv = match k { Some(k) => k, None => self.iconst(0) };
                self.call_rt("rt_json_add", &[h, kv, v]);
                if let Some(k) = k { self.call_rt("rt_str_free", &[k]); }
                self.call_rt("rt_str_free", &[v]);
            }
            return Ok(h);
        }
        let (v, t) = self.ex(e)?;
        let desc = Box::into_raw(Box::new(self.json_desc(t)?)) as i64;
        let w = match t {
            Ty::F => self.b.ins().bitcast(types::I64, MemFlags::new(), v),
            Ty::B => self.b.ins().uextend(types::I64, v),
            _ => v,
        };
        let d = self.iconst(desc);
        let l = self.iconst(e.line as i64);
        let em = self.errmode;
        self.errmode = false;
        let r = self.call_rt_ret("rt_json_of", &[w, d, l]);
        self.errmode = em;
        match t {
            Ty::Str | Ty::J => self.free_str(v, e),
            Ty::A(el) => self.free_arr(v, e, el),
            Ty::D(..) => self.free_dict(v, e),
            _ => {}
        }
        self.check_pending();
        Ok(r)
    }

    fn dead_block(&mut self) {
        let d = self.b.create_block();
        self.b.switch_to_block(d);
    }

    fn default_return(&mut self) {
        self.free_scopes_from(0);
        match self.ret {
            Ty::V | Ty::S(_) => { self.b.ins().return_(&[]); }
            Ty::I | Ty::Str | Ty::J | Ty::A(_) | Ty::Fn(_) | Ty::D(..) => { let z = self.iconst(0); self.b.ins().return_(&[z]); }
            Ty::F => { let z = self.b.ins().f64const(0.0); self.b.ins().return_(&[z]); }
            Ty::B => { let z = self.b.ins().iconst(types::I8, 0); self.b.ins().return_(&[z]); }
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
        self.lets.push(vec![]);
    }

    fn pop_scope(&mut self) {
        let d = self.scopes.len() - 1;
        self.free_scopes_from(d);
        self.scopes.pop();
        self.lets.pop();
    }

    /// Libera los strings locales de los ámbitos `from..` sin cerrarlos (también para break/continue/return).
    fn free_scopes_from(&mut self, from: usize) {
        for i in (from..self.lets.len()).rev() {
            for k in 0..self.lets[i].len() {
                let (v, t) = self.lets[i][k];
                let x = self.b.use_var(v);
                match t {
                    Ty::A(e) => self.arr_free(x, e),
                    Ty::D(..) => self.call_rt("rt_dict_free", &[x]),
                    _ => self.call_rt("rt_str_free", &[x]),
                }
            }
        }
    }

    fn scoped(&mut self, body: &[Stmt]) -> R<()> {
        self.push_scope();
        let mut r = Ok(());
        for s in body { r = self.stmt(s); if r.is_err() { break; } }
        self.pop_scope();
        r
    }

    // ----- memoria de structs -----

    fn new_slot(&mut self, words: usize) -> Value {
        let size = ((words * 8).max(8)) as u32;
        let ss = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, size, 3));
        self.b.ins().stack_addr(types::I64, ss, 0)
    }

    fn copy(&mut self, dst: Value, src: Value, words: usize) {
        for i in 0..words {
            let off = (i * 8) as i32;
            let w = self.b.ins().load(types::I64, MemFlags::new(), src, off);
            self.b.ins().store(MemFlags::new(), w, dst, off);
        }
    }

    /// Copia un struct por valor: los arrays que contiene se clonan (como `let b = a` con un array).
    fn copy_struct(&mut self, dst: Value, src: Value, id: usize) {
        let layouts = self.layouts;
        let lay = &layouts[id];
        if !lay.arrs { let w = lay.words; self.copy(dst, src, w); return; }
        for (_, t, off) in &lay.fields {
            let o = (*off * 8) as i32;
            match t {
                Ty::A(el) => {
                    let h = self.b.ins().load(types::I64, MemFlags::new(), src, o);
                    let c = self.arr_clone(h, *el);
                    self.b.ins().store(MemFlags::new(), c, dst, o);
                }
                Ty::S(j) => {
                    let d2 = self.b.ins().iadd_imm(dst, o as i64);
                    let s2 = self.b.ins().iadd_imm(src, o as i64);
                    self.copy_struct(d2, s2, *j);
                }
                _ => {
                    let w = self.b.ins().load(types::I64, MemFlags::new(), src, o);
                    self.b.ins().store(MemFlags::new(), w, dst, o);
                }
            }
        }
    }

    /// Copia un struct a un hueco nuevo de la pila y devuelve su dirección.
    fn struct_copy(&mut self, src: Value, id: usize) -> Value {
        let words = self.layouts[id].words;
        let d = self.new_slot(words);
        self.copy_struct(d, src, id);
        d
    }

    fn field_addr(&mut self, base: &Expr, f: &str) -> R<(Value, Ty)> {
        let (baddr, bt) = self.ex(base)?;
        let id = match bt { Ty::S(id) => id, _ => return Err("JIT: acceso a campo de algo que no es struct".into()) };
        let layouts = self.layouts;
        let lay = &layouts[id];
        let (_, ft, off) = lay.fields.iter().find(|x| x.0 == f)
            .ok_or_else(|| format!("JIT: {} no tiene el campo '{}'", lay.name, f))?;
        let addr = if *off == 0 { baddr } else { self.b.ins().iadd_imm(baddr, (*off * 8) as i64) };
        Ok((addr, *ft))
    }

    // ----- arrays -----

    fn stride(&self, e: Elem) -> usize {
        match e { Elem::S(i) => self.layouts[i].words.max(1), _ => 1 }
    }

    /// (niveles, hoja) de un array cuyos elementos son arrays `NESTED[i]` (ver rt_arr_free_nested)
    fn nest_shape(&self, i: usize) -> (i64, i64) {
        let mut levels = 1;
        let mut e = inner_elem(i);
        while let Elem::A(j) = e { levels += 1; e = inner_elem(j); }
        (levels, if matches!(e, Elem::Str | Elem::J) { -1 } else { self.stride(e) as i64 })
    }

    /// forma empaquetada (niveles << 32 | hoja + 1) de un array cuyos elementos son `NESTED[i]`,
    /// cuando ese array es el valor de un diccionario
    fn arr_shape(&self, i: usize) -> i64 {
        let mut levels = 0i64;
        let mut e = inner_elem(i);
        while let Elem::A(j) = e { levels += 1; e = inner_elem(j); }
        let leaf = if matches!(e, Elem::Str | Elem::J) { -1 } else { self.stride(e) as i64 };
        (levels << 32) | (leaf + 1)
    }

    fn arr_len(&mut self, h: Value) -> Value { self.b.ins().load(types::I64, MemFlags::new(), h, 0) }
    fn arr_data(&mut self, h: Value) -> Value { self.b.ins().load(types::I64, MemFlags::new(), h, 16) }

    fn arr_new(&mut self, len: i64, e: Elem) -> Value {
        let l = self.iconst(len);
        let w = self.iconst(self.stride(e) as i64);
        self.call_rt_ret("rt_arr_new", &[l, w])
    }

    fn arr_clone(&mut self, h: Value, e: Elem) -> Value {
        if matches!(e, Elem::Str | Elem::J) { return self.call_rt_ret("rt_arr_clone_str", &[h]); }
        if let Elem::A(i) = e {
            let (lv, leaf) = self.nest_shape(i);
            let (lv, leaf) = (self.iconst(lv), self.iconst(leaf));
            return self.call_rt_ret("rt_arr_clone_nested", &[h, lv, leaf]);
        }
        let w = self.iconst(self.stride(e) as i64);
        self.call_rt_ret("rt_arr_clone", &[h, w])
    }

    fn arr_push_slot(&mut self, h: Value, e: Elem) -> Value {
        let w = self.iconst(self.stride(e) as i64);
        self.call_rt_ret("rt_arr_push_slot", &[h, w])
    }

    fn elem_addr(&mut self, h: Value, idx: Value, e: Elem, check: bool, line: usize) -> Value {
        if check && !self.fast {
            let len = self.arr_len(h);
            let oob = self.b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, idx, len);
            let ok = self.b.create_block();
            let bad = self.b.create_block();
            self.b.ins().brif(oob, bad, &[], ok, &[]);
            self.b.set_cold_block(bad);
            self.b.switch_to_block(bad);
            let l = self.iconst(line as i64);
            self.call_rt("rt_index_oob", &[idx, len, l]);
            if self.errmode { self.unwind(); } else { self.b.ins().trap(TrapCode::INTEGER_OVERFLOW); }
            self.b.switch_to_block(ok);
        }
        let data = self.arr_data(h);
        let bytes = (self.stride(e) * 8) as i64;
        let off = self.b.ins().imul_imm(idx, bytes);
        self.b.ins().iadd(data, off)
    }

    fn load_elem(&mut self, addr: Value, e: Elem) -> Value {
        match e {
            Elem::S(_) => addr,
            _ => { let cty = cl(e.ty()).unwrap(); self.b.ins().load(cty, MemFlags::new(), addr, 0) }
        }
    }

    fn store_elem(&mut self, addr: Value, v: Value, e: Elem) {
        match e {
            Elem::S(id) => { self.copy_struct(addr, v, id); }
            _ => { self.b.ins().store(MemFlags::new(), v, addr, 0); }
        }
    }

    fn index_addr_of(&mut self, h: Value, t: Ty, i: &Expr, line: usize) -> R<(Value, Ty)> {
        let e = match t { Ty::A(e) => e, _ => return Err("JIT: índice sobre algo que no es array".into()) };
        let (idx, ti) = self.ex(i)?;
        if ti != Ty::I { return Err("JIT: el índice debe ser int".into()); }
        let addr = self.elem_addr(h, idx, e, true, line);
        Ok((addr, e.ty()))
    }

    fn array_lit(&mut self, xs: &[Expr]) -> R<(Value, Ty)> {
        if xs.is_empty() { return Err("JIT: un array vacío necesita tipo (let [int] xs = [])".into()); }
        let mut vals = Vec::with_capacity(xs.len());
        let mut e0: Option<Elem> = None;
        for x in xs {
            let (v, t) = self.own_value(x)?;
            let e = elem_of(t).ok_or("JIT: elemento de array no soportado")?;
            match e0 { None => e0 = Some(e), Some(p) => if p != e { return Err("JIT: elementos de tipos distintos".into()); } }
            vals.push(v);
        }
        let e = e0.unwrap();
        let h = self.arr_new(xs.len() as i64, e);
        for (i, v) in vals.into_iter().enumerate() {
            let idx = self.iconst(i as i64);
            let addr = self.elem_addr(h, idx, e, false, 0);
            self.store_elem(addr, v, e);
        }
        Ok((h, Ty::A(e)))
    }

    /// Como own_value, pero un `[]` suelto toma el tipo del sitio donde va (`fila = []`).
    fn own_value_as(&mut self, e: &Expr, want: Ty) -> R<(Value, Ty)> {
        if let (EK::Arr(xs), Ty::A(el)) = (&e.k, want) {
            if xs.is_empty() { return Ok((self.arr_new(0, el), want)); }
        }
        self.own_value(e)
    }

    /// Evalúa e; si es un struct/array que viene de un lugar (variable/campo/índice), lo copia.
    fn own_value(&mut self, e: &Expr) -> R<(Value, Ty)> {
        let (v, t) = self.ex(e)?;
        if self.is_place(e) {
            match t {
                Ty::S(id) => {
                    let words = self.layouts[id].words;
                    let d = self.new_slot(words);
                    self.copy_struct(d, v, id);
                    return Ok((d, t));
                }
                Ty::A(el) => {
                    let c = self.arr_clone(v, el);
                    return Ok((c, t));
                }
                Ty::Str | Ty::J => {
                    let c = self.call_rt_ret("rt_str_clone", &[v]);
                    return Ok((c, t));
                }
                Ty::D(..) => {
                    let c = self.call_rt_ret("rt_dict_clone", &[v]);
                    return Ok((c, t));
                }
                _ => {}
            }
        }
        Ok((v, t))
    }

    // ----- @memo -----

    /// Copia los parámetros a un slot de pila (8 bytes cada uno) y devuelve su dirección.
    /// Los parámetros son inmutables, así que el slot sigue valiendo al ejecutar `return`.
    fn memo_fill(&mut self) -> R<Value> {
        let n = self.memo_vars.len() as u32;
        let ss = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, n * 8, 3));
        for (i, v) in self.memo_vars.clone().into_iter().enumerate() {
            let cur = self.b.use_var(v);
            self.b.ins().stack_store(cur, ss, (i * 8) as i32);
        }
        self.memo_slot = Some(ss);
        Ok(self.b.ins().stack_addr(types::I64, ss, 0))
    }

    // ----- print -----

    fn print_lit(&mut self, s: &str) {
        let leaked: &'static str = Box::leak(s.to_string().into_boxed_str());
        let p = self.iconst(leaked.as_ptr() as i64);
        let n = self.iconst(leaked.len() as i64);
        self.call_rt("rt_print_str", &[p, n]);
    }

    fn print_val(&mut self, v: Value, t: Ty, top: bool) -> R<()> {
        match t {
            Ty::I => self.call_rt("rt_print_int", &[v]),
            Ty::F => self.call_rt("rt_print_float", &[v]),
            Ty::B => { let w = self.b.ins().uextend(types::I64, v); self.call_rt("rt_print_bool", &[w]); }
            Ty::V => return Err("JIT: print de void".into()),
            Ty::Fn(_) => self.print_lit("<fn>"),
            // structs: el runtime no conoce sus campos, así que se recorre aquí con el print de struct
            Ty::D(Elem::S(id), ks) => {
                let ke = if ks { Elem::Str } else { Elem::I };
                let ve = Elem::S(id);
                let keys = self.call_rt_ret("rt_dict_keys", &[v]);
                let vals = self.call_rt_ret("rt_dict_values", &[v]);
                self.print_lit("{");
                let len = self.arr_len(keys);
                let iv = self.b.declare_var(types::I64);
                let zero = self.iconst(0);
                self.b.def_var(iv, zero);
                let hb = self.b.create_block();
                let bb = self.b.create_block();
                let xb = self.b.create_block();
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(hb);
                let cur = self.b.use_var(iv);
                let c = self.b.ins().icmp(IntCC::SignedLessThan, cur, len);
                self.b.ins().brif(c, bb, &[], xb, &[]);
                self.b.switch_to_block(bb);
                let cur2 = self.b.use_var(iv);
                self.call_rt("rt_print_comma_if", &[cur2]);
                let ka = self.elem_addr(keys, cur2, ke, false, 0);
                let key = self.load_elem(ka, ke);
                self.print_val(key, ke.ty(), false)?;
                self.print_lit(": ");
                let val = self.elem_addr(vals, cur2, ve, false, 0);
                self.print_val(val, ve.ty(), false)?;
                let one = self.iconst(1);
                let nx = self.b.ins().iadd(cur2, one);
                self.b.def_var(iv, nx);
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(xb);
                self.print_lit("}");
                self.arr_free(keys, ke);
                self.arr_free(vals, ve);
            }
            Ty::D(Elem::A(_), _) => return Err("JIT: print de un diccionario de arrays".into()),
            Ty::D(..) => self.call_rt("rt_print_dict", &[v]),
            Ty::Str | Ty::J => self.call_rt(if top { "rt_print_strh" } else { "rt_print_strq" }, &[v]),
            Ty::S(id) => {
                let layouts = self.layouts;
                let lay = &layouts[id];
                self.print_lit(&format!("{} {{ ", lay.name));
                for (i, (fname, ft, off)) in lay.fields.iter().enumerate() {
                    if i > 0 { self.print_lit(", "); }
                    self.print_lit(&format!("{}: ", fname));
                    let addr = if *off == 0 { v } else { self.b.ins().iadd_imm(v, (*off * 8) as i64) };
                    match ft {
                        Ty::S(_) => self.print_val(addr, *ft, false)?,
                        _ => {
                            let cty = cl(*ft).unwrap();
                            let fv = self.b.ins().load(cty, MemFlags::new(), addr, 0);
                            self.print_val(fv, *ft, false)?;
                        }
                    }
                }
                self.print_lit(" }");
            }
            Ty::A(e) => {
                self.print_lit("[");
                let len = self.arr_len(v);
                let iv = self.b.declare_var(types::I64);
                let zero = self.iconst(0);
                self.b.def_var(iv, zero);
                let hb = self.b.create_block();
                let bb = self.b.create_block();
                let xb = self.b.create_block();
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(hb);
                let cur = self.b.use_var(iv);
                let c = self.b.ins().icmp(IntCC::SignedLessThan, cur, len);
                self.b.ins().brif(c, bb, &[], xb, &[]);
                self.b.switch_to_block(bb);
                let cur2 = self.b.use_var(iv);
                self.call_rt("rt_print_comma_if", &[cur2]);
                let addr = self.elem_addr(v, cur2, e, false, 0);
                let ev = self.load_elem(addr, e);
                self.print_val(ev, e.ty(), false)?;
                let one = self.iconst(1);
                let nx = self.b.ins().iadd(cur2, one);
                self.b.def_var(iv, nx);
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(xb);
                self.print_lit("]");
            }
        }
        Ok(())
    }

    // ----- sentencias -----

    fn stmt(&mut self, s: &Stmt) -> R<()> {
        // el motivo de "sin JIT" lleva la línea de la sentencia más interior que lo provoca
        self.stmt_inner(s).map_err(|e| match stmt_line(s) {
            Some(l) if !e.contains(" [línea ") => format!("{} [línea {}]", e, l),
            _ => e,
        })?;
        if self.drains && self.each_depth == 0 && matches!(s, Stmt::Let { .. } | Stmt::Assign { .. } | Stmt::Expr(_)) {
            self.drain_if_needed();
        }
        Ok(())
    }

    /// `if GRAVE_N != 0 { rt_drain() }`
    fn drain_if_needed(&mut self) {
        let a = self.iconst(&GRAVE_N as *const _ as i64);
        let n = self.b.ins().load(types::I64, MemFlags::new(), a, 0);
        let go = self.b.create_block();
        let cont = self.b.create_block();
        self.b.ins().brif(n, go, &[], cont, &[]);
        self.b.set_cold_block(go);
        self.b.switch_to_block(go);
        self.call_rt("rt_drain", &[]);
        self.b.ins().jump(cont, &[]);
        self.b.switch_to_block(cont);
    }

    fn trash(&mut self, h: Value, t: Ty) {
        let (kind, words) = match t {
            Ty::A(Elem::Str | Elem::J) => (1, 1),
            Ty::A(Elem::A(i)) => { let (lv, leaf) = self.nest_shape(i); (4, (lv << 32) | (leaf + 1)) }
            Ty::A(e) => (0, self.stride(e) as i64),
            _ => (2, 0),
        };
        let k = self.iconst(kind);
        let w = self.iconst(words);
        self.call_rt("rt_trash", &[h, k, w]);
    }

    fn stmt_inner(&mut self, s: &Stmt) -> R<()> {
        match s {
            Stmt::Let { name, ty, init, global, .. } => {
                let empty_arr = matches!(&init.k, EK::Arr(xs) if xs.is_empty());
                let empty_dict = matches!(&init.k, EK::Dict(ps) if ps.is_empty());
                let (v, t) = if empty_dict {
                    let d = ty.as_ref().ok_or("JIT: un diccionario vacío necesita tipo")?;
                    match ty_of(d, self.sids)? {
                        Ty::D(e, ks) => (self.dict_new(e, ks), Ty::D(e, ks)),
                        _ => return Err("JIT: {} solo vale para diccionarios".into()),
                    }
                } else if empty_arr {
                    let d = ty.as_ref().ok_or("JIT: un array vacío necesita tipo")?;
                    match ty_of(d, self.sids)? {
                        Ty::A(e) => { let h = self.arr_new(0, e); (h, Ty::A(e)) }
                        _ => return Err("JIT: [] solo vale para arrays".into()),
                    }
                } else {
                    self.own_value(init)?
                };
                if t == Ty::V { return Err("JIT: valor void en let".into()); }
                if let Some(d) = ty { if ty_of(d, self.sids)? != t { return Err("JIT: tipo de let no coincide".into()); } }
                if *global {
                    // almacenamiento fijo, fuera de la pila: un struct ocupa sus palabras; el resto, una
                    let words = match t { Ty::S(id) => self.layouts[id].words.max(1), _ => 1 };
                    let mem: &'static mut [i64] = Box::leak(vec![0i64; words].into_boxed_slice());
                    let addr = mem.as_mut_ptr() as i64;
                    if self.globals.insert(name.clone(), (addr, t)).is_some() { return Err("JIT: global duplicada".into()); }
                    let a = self.iconst(addr);
                    match t {
                        Ty::S(id) => { self.copy_struct(a, v, id); }
                        _ => { self.b.ins().store(MemFlags::new(), v, a, 0); }
                    }
                    return Ok(());
                }
                let var = self.b.declare_var(cl(t).unwrap());
                self.b.def_var(var, v);
                if let Some(sc) = self.scopes.last_mut() { sc.insert(name.clone(), (var, t)); }
                if matches!(t, Ty::Str | Ty::J | Ty::A(_) | Ty::D(..)) { if let Some(l) = self.lets.last_mut() { l.push((var, t)); } }
            }
            Stmt::Assign { target, op, value, line } => {
                // xs = push(xs, v)  ->  push en el sitio
                if let (EK::Var(t), EK::Call(f, args)) = (&target.k, &value.k) {
                    if op == "=" && f == "push" && args.len() == 2 {
                        if let EK::Var(a) = &args[0].k {
                            if a == t {
                                if let Some((var, Ty::A(e))) = self.lookup(t) {
                                    let (v, vt) = self.own_value(&args[1])?;
                                    if vt != e.ty() { return Err("JIT: push con tipo distinto".into()); }
                                    let h = self.b.use_var(var);
                                    let slot = self.arr_push_slot(h, e);
                                    self.store_elem(slot, v, e);
                                    return Ok(());
                                }
                                if self.lookup(t).is_none() {
                                    if let Some(&(addr, Ty::A(e))) = self.globals.get(t.as_str()) {
                                        let (v, vt) = self.own_value(&args[1])?;
                                        if vt != e.ty() { return Err("JIT: push con tipo distinto".into()); }
                                        let ga = self.iconst(addr);
                                        let h = self.b.ins().load(types::I64, MemFlags::new(), ga, 0);
                                        let slot = self.arr_push_slot(h, e);
                                        self.store_elem(slot, v, e);
                                        return Ok(());
                                    }
                                }
                            }
                        }
                    }
                }
                if let (EK::Index(b, i), EK::Call(f, args)) = (&target.k, &value.k) {
                    if op == "=" && f == "push" && args.len() == 2 {
                        if let EK::Index(b2, i2) = &args[0].k {
                            if same_simple(b, b2) && same_simple(i, i2) {
                                let (h, t) = self.ex(b)?;
                                if let Ty::A(Elem::A(k)) | Ty::D(Elem::A(k), _) = t {
                                    let e = inner_elem(k);
                                    let (v, vt) = self.own_value(&args[1])?;
                                    if vt != e.ty() { return Err("JIT: push con tipo distinto".into()); }
                                    let row = if let Ty::D(_, ks) = t {
                                        let (key, ktmp) = self.dict_key(i, ks)?;
                                        let l = self.iconst(target.line as i64);
                                        let row = self.call_rt_ret("rt_dict_get", &[h, key, l]);
                                        if ktmp { self.call_rt("rt_str_free", &[key]); }
                                        row
                                    } else {
                                        let (addr, _) = self.index_addr_of(h, t, i, target.line)?;
                                        self.b.ins().load(types::I64, MemFlags::new(), addr, 0)
                                    };
                                    let slot = self.arr_push_slot(row, e);
                                    self.store_elem(slot, v, e);
                                    return Ok(());
                                }
                            }
                        }
                    }
                }
                match &target.k {
                    EK::Var(n) => {
                        let (var, t) = match self.lookup(n) {
                            Some(x) => x,
                            None => return self.assign_global(n, op, value, *line),
                        };
                        match t {
                            Ty::S(id) => {
                                if op != "=" { return Err("JIT: operador compuesto sobre struct".into()); }
                                let (src, vt) = self.ex(value)?;
                                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                                let dst = self.b.use_var(var);
                                self.copy_struct(dst, src, id);
                            }
                            Ty::D(_, ks) => {
                                if op != "=" { return Err("JIT: operador compuesto sobre diccionario".into()); }
                                let h = self.b.use_var(var);
                                if self.dict_remove_inplace(n, h, ks, value)? { return Ok(()); }
                                let (v, vt) = self.own_value(value)?;
                                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                                let old = self.b.use_var(var);
                                if self.ref_vars.contains(&var.as_u32()) {
                                    // el que llama conserva `old`: se le da el contenido nuevo y se libera el viejo
                                    self.call_rt("rt_dict_swap", &[old, v]);
                                    self.call_rt("rt_dict_free", &[v]);
                                } else {
                                    self.call_rt("rt_dict_free", &[old]);
                                    self.b.def_var(var, v);
                                }
                            }
                            Ty::A(_) => {
                                if op != "=" { return Err("JIT: operador compuesto sobre array".into()); }
                                let (v, vt) = self.own_value_as(value, t)?;
                                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                                if let Ty::A(e) = t {
                                    let old = self.b.use_var(var);
                                    if self.ref_vars.contains(&var.as_u32()) {
                                        // el que llama conserva `old`: se le da el contenido nuevo y se libera el viejo
                                        self.call_rt("rt_arr_swap", &[old, v]);
                                        self.arr_free(v, e);
                                    } else {
                                        self.arr_free(old, e);
                                        self.b.def_var(var, v);
                                    }
                                }
                            }
                            Ty::Str | Ty::J => {
                                // s += x  y  s = s + x  añaden en el sitio (la variable es la única dueña)
                                let rhs: Option<&Expr> = if op == "+=" { Some(value) } else if op == "=" {
                                    match &value.k {
                                        EK::Bin(o, l, r) if o == "+" && matches!(&l.k, EK::Var(m) if m == n) => Some(&**r),
                                        _ => None,
                                    }
                                } else { None };
                                if let Some(rhs) = rhs {
                                    let (v, vt) = self.ex(rhs)?;
                                    if vt != Ty::Str { return Err("JIT: tipos distintos en asignación".into()); }
                                    let cur = self.b.use_var(var);
                                    let r = self.call_rt_ret("rt_str_append", &[cur, v]);
                                    self.free_str(v, rhs);
                                    self.b.def_var(var, r);
                                } else if op == "=" {
                                    let (nv, vt) = self.own_value(value)?;
                                    if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                                    let cur = self.b.use_var(var);
                                    self.call_rt("rt_str_free", &[cur]);
                                    self.b.def_var(var, nv);
                                } else {
                                    return Err("JIT: operador compuesto no soportado sobre string".into());
                                }
                            }
                            _ => {
                                let (v, vt) = self.ex(value)?;
                                if vt != t { return Err("JIT: tipos distintos en asignación".into()); }
                                let nv = if op == "=" {
                                    v
                                } else {
                                    let cur = self.b.use_var(var);
                                    self.arith(op.trim_end_matches('='), cur, v, t, *line)?
                                };
                                self.b.def_var(var, nv);
                            }
                        }
                    }
                    EK::Field(..) | EK::Index(..) => {
                        let (addr, ft) = match &target.k {
                            EK::Field(b, f) => self.field_addr(b, f)?,
                            EK::Index(b, i) => {
                                let (h, t) = self.ex(b)?;
                                if let Ty::D(e, ks) = t { return self.dict_assign(h, e, ks, i, op, value, *line); }
                                self.index_addr_of(h, t, i, target.line)?
                            }
                            _ => unreachable!(),
                        };
                        let (v, vt) = if matches!(ft, Ty::Str | Ty::J | Ty::A(_)) { self.own_value_as(value, ft)? } else { self.ex(value)? };
                        if vt != ft { return Err("JIT: tipos distintos en asignación".into()); }
                        match ft {
                            Ty::S(id) => {
                                if op != "=" { return Err("JIT: operador compuesto sobre struct".into()); }
                                self.copy_struct(addr, v, id);
                            }
                            Ty::A(_) => {
                                if op != "=" { return Err("JIT: operador compuesto sobre array".into()); }
                                // el array anterior se queda (no se libera: puede compartirse con otra copia);
                                // si es un elemento de otro array sí es solo suyo: se aparta y se libera después
                                if matches!(&target.k, EK::Index(..)) {
                                    let old = self.b.ins().load(types::I64, MemFlags::new(), addr, 0);
                                    self.trash(old, ft);
                                }
                                self.b.ins().store(MemFlags::new(), v, addr, 0);
                            }
                            _ => {
                                let nv = if op == "=" {
                                    v
                                } else {
                                    let cty = cl(ft).unwrap();
                                    let cur = self.b.ins().load(cty, MemFlags::new(), addr, 0);
                                    self.arith(op.trim_end_matches('='), cur, v, ft, *line)?
                                };
                                if ft == Ty::Str && op != "=" { self.call_rt("rt_str_free", &[v]); }
                                if matches!(ft, Ty::Str | Ty::J) && matches!(&target.k, EK::Index(..)) {
                                    // el elemento de un array es propio del array: se libera el anterior
                                    let old = self.b.ins().load(types::I64, MemFlags::new(), addr, 0);
                                    self.call_rt("rt_str_free", &[old]);
                                }
                                self.b.ins().store(MemFlags::new(), nv, addr, 0);
                            }
                        }
                    }
                    _ => return Err("JIT: destino de asignación no soportado".into()),
                }
            }
            Stmt::Expr(e) => {
                let (v, t) = self.ex(e)?;
                match t {
                    Ty::Str | Ty::J => self.free_str(v, e),
                    Ty::A(el) => self.free_arr(v, e, el),
                    Ty::D(..) => self.free_dict(v, e),
                    _ => {}
                }
            }
            Stmt::If { cond, then, els } => {
                if self.has_add(cond, then, els)? { return Ok(()); }
                let (c, _) = self.ex(cond)?;
                let tb = self.b.create_block();
                let eb = self.b.create_block();
                let mb = self.b.create_block();
                self.b.ins().brif(c, tb, &[], eb, &[]);
                self.b.switch_to_block(tb);
                self.scoped(then)?;
                self.b.ins().jump(mb, &[]);
                self.b.switch_to_block(eb);
                self.scoped(els)?;
                self.b.ins().jump(mb, &[]);
                self.b.switch_to_block(mb);
            }
            Stmt::While { cond, body } => {
                let hb = self.b.create_block();
                let bb = self.b.create_block();
                let xb = self.b.create_block();
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(hb);
                let (c, _) = self.ex(cond)?;
                self.b.ins().brif(c, bb, &[], xb, &[]);
                self.b.switch_to_block(bb);
                self.loops.push((hb, xb)); self.loop_depth.push(self.scopes.len());
                let r = self.scoped(body);
                self.loops.pop(); self.loop_depth.pop();
                r?;
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(xb);
            }
            Stmt::Range { var, from, to, body } => {
                let (lo, _) = self.ex(from)?;
                let (hi, _) = self.ex(to)?;
                let iv = self.b.declare_var(types::I64);
                self.b.def_var(iv, lo);
                let hb = self.b.create_block();
                let bb = self.b.create_block();
                let ib = self.b.create_block();
                let xb = self.b.create_block();
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(hb);
                let cur = self.b.use_var(iv);
                let c = self.b.ins().icmp(IntCC::SignedLessThan, cur, hi);
                self.b.ins().brif(c, bb, &[], xb, &[]);
                self.b.switch_to_block(bb);
                self.push_scope();
                if let Some(sc) = self.scopes.last_mut() { sc.insert(var.clone(), (iv, Ty::I)); }
                self.loops.push((ib, xb)); self.loop_depth.push(self.scopes.len() - 1);
                let mut r = Ok(());
                for s in body { r = self.stmt(s); if r.is_err() { break; } }
                self.loops.pop(); self.loop_depth.pop();
                self.pop_scope();
                r?;
                self.b.ins().jump(ib, &[]);
                self.b.switch_to_block(ib);
                let cur2 = self.b.use_var(iv);
                let one = self.iconst(1);
                let nx = self.b.ins().iadd(cur2, one);
                self.b.def_var(iv, nx);
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(xb);
            }
            Stmt::Try { body, var, handler } => {
                let hb = self.b.create_block();
                let cont = self.b.create_block();
                self.handlers.push(hb);
                let r = self.scoped(body);
                self.handlers.pop();
                r?;
                self.b.ins().jump(cont, &[]);
                self.b.switch_to_block(hb);
                self.push_scope();
                if let Some(v) = var {
                    let s = self.call_rt_ret("rt_take_err", &[]);
                    let var = self.b.declare_var(types::I64);
                    self.b.def_var(var, s);
                    if let Some(sc) = self.scopes.last_mut() { sc.insert(v.clone(), (var, Ty::Str)); }
                    if let Some(l) = self.lets.last_mut() { l.push((var, Ty::Str)); }
                } else {
                    let s = self.call_rt_ret("rt_take_err", &[]);
                    self.call_rt("rt_str_free", &[s]);
                }
                for st in handler { self.stmt(st)?; }
                self.pop_scope();
                self.b.ins().jump(cont, &[]);
                self.b.switch_to_block(cont);
            }
            Stmt::Each { var, iter, body } => {
                let (h0, t0) = self.ex(iter)?;
                let chars_tmp = t0 == Ty::Str;
                let dict_tmp = matches!(t0, Ty::D(..));
                let json_tmp = t0 == Ty::J;
                let (h, t) = if json_tmp {
                    let a = self.json_query("rt_json_items", h0, iter.line);
                    self.free_str(h0, iter);
                    self.check_pending();
                    (a, Ty::A(Elem::J))
                } else if chars_tmp {
                    let a = self.call_rt_ret("rt_str_chars", &[h0]);
                    self.free_str(h0, iter);
                    (a, Ty::A(Elem::Str))
                } else if let Ty::D(_, ks) = t0 {
                    // se recorre una copia de las claves (como el intérprete)
                    let a = self.call_rt_ret("rt_dict_keys", &[h0]);
                    self.free_dict(h0, iter);
                    (a, Ty::A(if ks { Elem::Str } else { Elem::I }))
                } else { (h0, t0) };
                let e = match t { Ty::A(e) => e, _ => return Err("JIT: 'for' solo recorre arrays o strings".into()) };
                // si el cuerpo modifica el array que se recorre, se recorre una copia (como el intérprete)
                let snap = !chars_tmp && !dict_tmp && !json_tmp && self.is_place(iter) && root_var(iter).map_or(false, |n| body_assigns(body, n));
                let h = if snap { self.arr_clone(h, e) } else { h };
                let len = self.arr_len(h);
                let iv = self.b.declare_var(types::I64);
                let zero = self.iconst(0);
                self.b.def_var(iv, zero);
                let xv = self.b.declare_var(cl(e.ty()).unwrap());
                let hb = self.b.create_block();
                let bb = self.b.create_block();
                let ib = self.b.create_block();
                let xb = self.b.create_block();
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(hb);
                let cur = self.b.use_var(iv);
                let c = self.b.ins().icmp(IntCC::SignedLessThan, cur, len);
                self.b.ins().brif(c, bb, &[], xb, &[]);
                self.b.switch_to_block(bb);
                let cur2 = self.b.use_var(iv);
                let addr = self.elem_addr(h, cur2, e, false, 0);
                let ev = self.load_elem(addr, e);
                self.b.def_var(xv, ev);
                self.push_scope();
                if let Some(sc) = self.scopes.last_mut() { sc.insert(var.clone(), (xv, e.ty())); }
                self.loops.push((ib, xb)); self.loop_depth.push(self.scopes.len() - 1);
                let mut r = Ok(());
                self.each_depth += 1;
                for s in body { r = self.stmt(s); if r.is_err() { break; } }
                self.each_depth -= 1;
                self.loops.pop(); self.loop_depth.pop();
                self.pop_scope();
                r?;
                self.b.ins().jump(ib, &[]);
                self.b.switch_to_block(ib);
                let cur3 = self.b.use_var(iv);
                let one = self.iconst(1);
                let nx = self.b.ins().iadd(cur3, one);
                self.b.def_var(iv, nx);
                self.b.ins().jump(hb, &[]);
                self.b.switch_to_block(xb);
                if chars_tmp { self.call_rt("rt_str_chars_free", &[h]); }
                else if dict_tmp || json_tmp || snap {
                    self.arr_free(h, e);
                } else { self.free_arr(h, iter, e); }
            }
            Stmt::Return(e, _) => {
                match (e, self.ret) {
                    (None, _) => { self.free_scopes_from(0); self.b.ins().return_(&[]); }
                    (Some(e), Ty::S(id)) => {
                        let (v, t) = self.ex(e)?;
                        if t != self.ret { return Err("JIT: return de otro struct".into()); }
                        let dst = self.sret.ok_or("JIT: falta puntero de retorno")?;
                        self.copy_struct(dst, v, id);
                        self.free_scopes_from(0);
                        self.b.ins().return_(&[]);
                    }
                    (Some(e), _) => {
                        let (v, t) = self.own_value_as(e, self.ret)?;
                        if t != self.ret { return Err("JIT: tipo de retorno distinto".into()); }
                        if let Some(ss) = self.memo_slot {
                            let key = self.b.ins().stack_addr(types::I64, ss, 0);
                            let nk = self.iconst(self.memo_vars.len() as i64);
                            let fids = self.iconst(self.fid as i64);
                            self.call_rt("rt_memo_put", &[fids, key, nk, v]);
                        }
                        self.free_scopes_from(0);
                        self.b.ins().return_(&[v]);
                    }
                }
                self.dead_block();
            }
            Stmt::Break(_) => {
                let (_, x) = *self.loops.last().ok_or("JIT: break fuera de bucle")?;
                let d = *self.loop_depth.last().unwrap();
                self.free_scopes_from(d);
                self.b.ins().jump(x, &[]);
                self.dead_block();
            }
            Stmt::Continue(_) => {
                let (c, _) = *self.loops.last().ok_or("JIT: continue fuera de bucle")?;
                let d = *self.loop_depth.last().unwrap();
                self.free_scopes_from(d);
                self.b.ins().jump(c, &[]);
                self.dead_block();
            }
        }
        Ok(())
    }

    // ----- expresiones -----

    /// Un string leído de una global que alguna función cambia no se puede prestar: quien lo usa puede llamar
    /// (en la misma expresión o dentro de la función que lo recibe) a algo que la reasigne y lo libere. Se copia.
    fn ex(&mut self, e: &Expr) -> R<(Value, Ty)> {
        let (v, t) = self.ex_borrow(e)?;
        if matches!(t, Ty::Str | Ty::J) && self.is_place(e) && root_var(e).map_or(false, |n| self.lookup(n).is_none() && VOLATILE.lock().unwrap().contains(n)) {
            let c = self.call_rt_ret("rt_str_clone", &[v]);
            self.fresh.insert(e as *const Expr as usize);
            return Ok((c, t));
        }
        Ok((v, t))
    }

    fn ex_borrow(&mut self, e: &Expr) -> R<(Value, Ty)> {
        match &e.k {
            EK::Int(i) => Ok((self.iconst(*i), Ty::I)),
            EK::Float(f) => Ok((self.b.ins().f64const(*f), Ty::F)),
            EK::Bool(x) => Ok((self.b.ins().iconst(types::I8, *x as i64), Ty::B)),
            EK::Var(n) => {
                if let Some((var, t)) = self.lookup(n) { return Ok((self.b.use_var(var), t)); }
                if let Some(r) = self.global_load(n) { return Ok(r); }
                // nombre de función usado como valor: su dirección
                if let Some(info) = self.funcs.get(n.as_str()) {
                    let (ps, ret, wrap, ncap) = (info.ps.clone(), info.ret, info.wrap, info.ncap);
                    let t = intern_sig(ps[ncap..].to_vec(), ret)?;
                    let w = wrap.ok_or("JIT: las funciones como valor solo admiten int, float y bool")?;
                    let fr = self.module.declare_func_in_func(w, self.b.func);
                    let addr = self.b.ins().func_addr(types::I64, fr);
                    return Ok((self.call_rt_ret("rt_fn_static", &[addr]), t));
                }
                Err("JIT: variable no encontrada".to_string())
            }
            EK::Bind(name, caps) => {
                let info = self.funcs.get(name.as_str()).ok_or("JIT: lambda no encontrada")?;
                let (ps, ret, wrap) = (info.ps.clone(), info.ret, info.wrap);
                let w = wrap.ok_or("JIT: las funciones anónimas con capturas solo admiten capturas int, float y bool")?;
                let t = intern_sig(ps[caps.len()..].to_vec(), ret)?;
                let mut vals = Vec::new();
                for c in caps { vals.push(self.ex(c)?); }
                let fr = self.module.declare_func_in_func(w, self.b.func);
                let addr = self.b.ins().func_addr(types::I64, fr);
                let n = self.iconst(caps.len() as i64);
                let blk = self.call_rt_ret("rt_closure_new", &[addr, n]);
                for (i, (v, ct)) in vals.into_iter().enumerate() {
                    let word = match ct {
                        Ty::F => self.b.ins().bitcast(types::I64, MemFlags::new(), v),
                        Ty::B => self.b.ins().uextend(types::I64, v),
                        Ty::I => v,
                        _ => return Err("JIT: las funciones anónimas con capturas solo admiten capturas int, float y bool".into()),
                    };
                    self.b.ins().store(MemFlags::new(), word, blk, 8 * (1 + i as i32));
                }
                Ok((blk, t))
            }
            EK::Un(op, a) => {
                let (v, t) = self.ex(a)?;
                match (op.as_str(), t) {
                    ("-", Ty::I) => {
                        let is_min = self.b.ins().icmp_imm(IntCC::Equal, v, i64::MIN);
                        self.trap_if(is_min, "rt_overflow", 0);
                        Ok((self.b.ins().ineg(v), Ty::I))
                    }
                    ("-", Ty::F) => Ok((self.b.ins().fneg(v), Ty::F)),
                    ("!", Ty::B) => { let one = self.b.ins().iconst(types::I8, 1); Ok((self.b.ins().bxor(v, one), Ty::B)) }
                    _ => Err("JIT: operador unario no válido".into()),
                }
            }
            EK::Bin(op, a, b) => self.bin(op, a, b, e.line),
            EK::Call(name, args) => self.call(name, args, e.line),
            EK::Field(b, f) => {
                let (addr, ft) = self.field_addr(b, f)?;
                match ft {
                    Ty::S(_) => Ok((addr, ft)),
                    _ => {
                        let cty = cl(ft).ok_or("JIT: campo void")?;
                        let v = self.b.ins().load(cty, MemFlags::new(), addr, 0);
                        Ok((v, ft))
                    }
                }
            }
            EK::Index(b, i) => {
                let (h, t) = self.ex(b)?;
                if let Ty::D(el, ks) = t {
                    let (k, ktmp) = self.dict_key(i, ks)?;
                    let l = self.iconst(e.line as i64);
                    let raw = self.call_rt_ret("rt_dict_get", &[h, k, l]);
                    if ktmp { self.call_rt("rt_str_free", &[k]); }
                    let raw = if self.is_place(b) { raw } else {
                        let r2 = if matches!(el, Elem::Str | Elem::J) { self.call_rt_ret("rt_str_clone", &[raw]) }
                            else if let Elem::A(j) = el { self.arr_clone(raw, inner_elem(j)) }
                            else if let Elem::S(id) = el { self.struct_copy(raw, id) }
                            else { raw };
                        self.call_rt("rt_dict_free", &[h]);
                        r2
                    };
                    return Ok((self.dict_from_bits(raw, el), el.ty()));
                }
                if t == Ty::J {
                    let (k, kt) = self.ex(i)?;
                    let rt = match kt { Ty::Str => "rt_json_at_str", Ty::I => "rt_json_at_int", _ => return Err("JIT: un json se indexa con string o int".into()) };
                    let l = self.iconst(e.line as i64);
                    // el resultado es propio aunque venga de un índice: se anota para no tratarlo como prestado
                    self.fresh.insert(e as *const Expr as usize);
                    let em = self.errmode;
                    self.errmode = false;
                    let r = self.call_rt_ret(rt, &[h, k, l]);
                    self.errmode = em;
                    if kt == Ty::Str { self.free_str(k, i); }
                    self.free_str(h, b);
                    if em { self.check_err(); }
                    return Ok((r, Ty::J));
                }
                if t == Ty::Str {
                    let (idx, ti) = self.ex(i)?;
                    if ti != Ty::I { return Err("JIT: el índice debe ser int".into()); }
                    let l = self.iconst(e.line as i64);
                    let r = self.call_rt_ret("rt_str_index", &[h, idx, l]);
                    self.free_str(h, b);
                    return Ok((r, Ty::Str));
                }
                let (addr, et) = self.index_addr_of(h, t, i, e.line)?;
                match et {
                    Ty::S(_) => Ok((addr, et)),
                    _ => {
                        let cty = cl(et).ok_or("JIT: elemento void")?;
                        let v = self.b.ins().load(cty, MemFlags::new(), addr, 0);
                        // array temporal (`f()[i]`): se libera una vez leído el elemento
                        if !self.is_place(b) && !matches!(et, Ty::Str | Ty::J) {
                            if let Ty::A(el) = t { self.arr_free(h, el); }
                        }
                        Ok((v, et))
                    }
                }
            }
            EK::Arr(xs) => self.array_lit(xs),
            EK::Dict(ps) => self.dict_lit(ps),
            EK::Lit(name, fields) => {
                let sid = *self.sids.get(name).ok_or_else(|| format!("JIT: struct '{}' desconocido", name))?;
                let layouts = self.layouts;
                let lay = &layouts[sid];
                let tmp = self.new_slot(lay.words);
                for (fname, ft, off) in &lay.fields {
                    let fe = fields.iter().find(|x| x.0 == *fname).map(|x| &x.1)
                        .ok_or_else(|| format!("JIT: falta el campo '{}'", fname))?;
                    let (v, vt) = if matches!(ft, Ty::Str | Ty::J | Ty::A(_)) { self.own_value_as(fe, *ft)? } else { self.ex(fe)? };
                    if vt != *ft { return Err(format!("JIT: el campo '{}' tiene otro tipo", fname)); }
                    let addr = if *off == 0 { tmp } else { self.b.ins().iadd_imm(tmp, (*off * 8) as i64) };
                    match ft {
                        Ty::S(id) => { self.copy_struct(addr, v, *id); }
                        _ => { self.b.ins().store(MemFlags::new(), v, addr, 0); }
                    }
                }
                Ok((tmp, Ty::S(sid)))
            }
            EK::Str(s) => { let h = strs::make_static(s); Ok((self.iconst(h), Ty::Str)) }
        }
    }

    fn bin(&mut self, op: &str, a: &Expr, b: &Expr, line: usize) -> R<(Value, Ty)> {
        if op == "&&" || op == "||" {
            let (l, _) = self.ex(a)?;
            let rhs = self.b.create_block();
            let merge = self.b.create_block();
            self.b.append_block_param(merge, types::I8);
            if op == "&&" {
                self.b.ins().brif(l, rhs, &[], merge, &[BlockArg::Value(l)]);
            } else {
                self.b.ins().brif(l, merge, &[BlockArg::Value(l)], rhs, &[]);
            }
            self.b.switch_to_block(rhs);
            let (r, _) = self.ex(b)?;
            self.b.ins().jump(merge, &[BlockArg::Value(r)]);
            self.b.switch_to_block(merge);
            return Ok((self.b.block_params(merge)[0], Ty::B));
        }
        let (x, tx) = self.ex(a)?;
        // texto + str(n): el número se escribe directamente, sin crear un texto intermedio
        let (y, ty) = match &b.k {
            EK::Call(f, args) if op == "+" && tx == Ty::Str && f == "str" && args.len() == 1 && !self.funcs.contains_key("str") => {
                let (n, tn) = self.ex(&args[0])?;
                if tn == Ty::I {
                    let rt = if self.is_place(a) { "rt_str_concat_int" } else { "rt_str_append_int" };
                    return Ok((self.call_rt_ret(rt, &[x, n]), Ty::Str));
                }
                self.str_of(n, tn, &args[0])?
            }
            _ => self.ex(b)?,
        };
        if tx != ty { return Err("JIT: operandos de tipos distintos".into()); }
        if tx == Ty::J {
            if op != "==" && op != "!=" { return Err("JIT: entre valores json solo valen == y !=".into()); }
            let r = self.call_rt_ret("rt_json_eq", &[x, y]);
            self.free_str(x, a);
            self.free_str(y, b);
            let cc = if op == "==" { IntCC::NotEqual } else { IntCC::Equal };
            return Ok((self.b.ins().icmp_imm(cc, r, 0), Ty::B));
        }
        if tx == Ty::Str { return self.str_bin(op, x, y, a, b); }
        let v = self.arith(op, x, y, tx, line)?;
        let rt = if matches!(op, "<" | ">" | "<=" | ">=" | "==" | "!=") { Ty::B } else { tx };
        Ok((v, rt))
    }

    /// `if has(d, k) { d[k] += v } else { ... }` con d int/float: busca la clave una sola vez.
    /// Devuelve false (sin generar nada) si la sentencia no tiene esa forma.
    fn has_add(&mut self, cond: &Expr, then: &[Stmt], els: &[Stmt]) -> R<bool> {
        let EK::Call(f, args) = &cond.k else { return Ok(false) };
        if f != "has" || args.len() != 2 || self.funcs.contains_key("has") { return Ok(false); }
        let [Stmt::Assign { target, op, value, line }] = then else { return Ok(false) };
        let EK::Index(base, key) = &target.k else { return Ok(false) };
        // solo nombres y literales: nada puede cambiar el diccionario ni la clave entre medias
        let simple = matches!(args[0].k, EK::Var(_)) && same_simple(&args[0], base)
            && matches!(args[1].k, EK::Var(_) | EK::Int(_)) && same_simple(&args[1], key)
            && matches!(value.k, EK::Var(_) | EK::Int(_) | EK::Float(_));
        if !simple || op == "=" { return Ok(false); }
        let (h, t) = self.ex(&args[0])?;
        let Ty::D(e, ks) = t else { return Ok(false) };
        if !matches!(e, Elem::I | Elem::F) { return Ok(false); }
        let (k, _) = self.dict_key(&args[1], ks)?;
        let slot = self.call_rt_ret("rt_dict_find", &[h, k]);
        let tb = self.b.create_block();
        let eb = self.b.create_block();
        let mb = self.b.create_block();
        self.b.ins().brif(slot, tb, &[], eb, &[]);
        self.b.switch_to_block(tb);
        let (v, vt) = self.ex(value)?;
        if vt != e.ty() { return Err("JIT: tipos distintos en asignación".into()); }
        let raw = self.b.ins().load(types::I64, MemFlags::new(), slot, 0);
        let cur = self.dict_from_bits(raw, e);
        let r = self.arith(op.trim_end_matches('='), cur, v, e.ty(), *line)?;
        let bits = self.dict_bits(r, e);
        self.b.ins().store(MemFlags::new(), bits, slot, 0);
        self.b.ins().jump(mb, &[]);
        self.b.switch_to_block(eb);
        self.scoped(els)?;
        self.b.ins().jump(mb, &[]);
        self.b.switch_to_block(mb);
        Ok(true)
    }

    /// str(v) de un valor ya evaluado; `arg` es su expresión de origen.
    fn str_of(&mut self, v: Value, t: Ty, arg: &Expr) -> R<(Value, Ty)> {
        match t {
            Ty::I => Ok((self.call_rt_ret("rt_str_from_int", &[v]), Ty::Str)),
            Ty::F => Ok((self.call_rt_ret("rt_str_from_float", &[v]), Ty::Str)),
            Ty::B => {
                let w = self.b.ins().uextend(types::I64, v);
                Ok((self.call_rt_ret("rt_str_from_bool", &[w]), Ty::Str))
            }
            Ty::Str => {
                // un temporal ya es propio: se reutiliza; una variable se clona
                if self.is_place(arg) { Ok((self.call_rt_ret("rt_str_clone", &[v]), Ty::Str)) } else { Ok((v, Ty::Str)) }
            }
            Ty::J => {
                let r = self.call_rt_ret("rt_json_text", &[v]);
                self.free_str(v, arg);
                Ok((r, Ty::Str))
            }
            _ => Err("JIT: str de structs/arrays aún no soportado".into()),
        }
    }

    /// Operadores entre strings. `a`/`b` son las expresiones de origen (para liberar temporales).
    fn str_bin(&mut self, op: &str, x: Value, y: Value, a: &Expr, b: &Expr) -> R<(Value, Ty)> {
        if op == "+" {
            // el operando izquierdo temporal es propio: se amplía en el sitio
            let r = if self.is_place(a) { self.call_rt_ret("rt_str_concat", &[x, y]) } else { self.call_rt_ret("rt_str_append", &[x, y]) };
            self.free_str(y, b);
            return Ok((r, Ty::Str));
        }
        let r = self.arith(op, x, y, Ty::Str, 0)?;
        self.free_str(x, a);
        self.free_str(y, b);
        Ok((r, Ty::B))
    }

    /// Si `cond` es verdadera llama a `rt` (que termina el programa) con la línea.
    fn trap_if(&mut self, cond: Value, rt: &str, line: usize) {
        let ok = self.b.create_block();
        let bad = self.b.create_block();
        self.b.ins().brif(cond, bad, &[], ok, &[]);
        self.b.set_cold_block(bad);
        self.b.switch_to_block(bad);
        let l = self.iconst(line as i64);
        self.call_rt(rt, &[l]);
        // rt termina el proceso (o, en modo recuperable, anota el error y se sale hacia el catch)
        if self.errmode { self.unwind(); } else { self.b.ins().trap(TrapCode::INTEGER_OVERFLOW); }
        self.b.switch_to_block(ok);
    }

    /// Valor constante de un `Value` definido por `iconst`, si lo es.
    fn const_of(&self, v: Value) -> Option<i64> {
        match self.b.func.dfg.value_def(v) {
            ValueDef::Result(inst, _) => match self.b.func.dfg.insts[inst] {
                InstructionData::UnaryImm { imm, .. } => Some(imm.bits()),
                _ => None,
            },
            _ => None,
        }
    }

    /// `/` y `%` con divisor variable: si los dos operandos caben en 32 bits sin signo se divide
    /// en 32 bits, que en muchas CPU es bastante más rápido que la división de 64 (mismo resultado).
    fn div_rapida(&mut self, op: &str, x: Value, y: Value) -> Value {
        let ambos = self.b.ins().bor(x, y);
        let alto = self.b.ins().ushr_imm(ambos, 32);
        let corta = self.b.create_block();
        let larga = self.b.create_block();
        let fin = self.b.create_block();
        let res = self.b.append_block_param(fin, types::I64);
        self.b.ins().brif(alto, larga, &[], corta, &[]);
        self.b.switch_to_block(corta);
        let x32 = self.b.ins().ireduce(types::I32, x);
        let y32 = self.b.ins().ireduce(types::I32, y);
        let r32 = if op == "/" { self.b.ins().udiv(x32, y32) } else { self.b.ins().urem(x32, y32) };
        let r = self.b.ins().uextend(types::I64, r32);
        self.b.ins().jump(fin, &[r.into()]);
        self.b.switch_to_block(larga);
        let r = if op == "/" { self.b.ins().sdiv(x, y) } else { self.b.ins().srem(x, y) };
        self.b.ins().jump(fin, &[r.into()]);
        self.b.switch_to_block(fin);
        res
    }

    fn arith(&mut self, op: &str, x: Value, y: Value, t: Ty, line: usize) -> R<Value> {
        let icc = |op: &str| match op {
            "<" => Some(IntCC::SignedLessThan), ">" => Some(IntCC::SignedGreaterThan),
            "<=" => Some(IntCC::SignedLessThanOrEqual), ">=" => Some(IntCC::SignedGreaterThanOrEqual),
            "==" => Some(IntCC::Equal), "!=" => Some(IntCC::NotEqual), _ => None,
        };
        let fcc = |op: &str| match op {
            "<" => Some(FloatCC::LessThan), ">" => Some(FloatCC::GreaterThan),
            "<=" => Some(FloatCC::LessThanOrEqual), ">=" => Some(FloatCC::GreaterThanOrEqual),
            "==" => Some(FloatCC::Equal), "!=" => Some(FloatCC::NotEqual), _ => None,
        };
        match t {
            Ty::I => {
                if let Some(cc) = icc(op) { return Ok(self.b.ins().icmp(cc, x, y)); }
                Ok(match op {
                    // como el intérprete: el desbordamiento de int es un error, no se envuelve
                    "+" if self.fast => self.b.ins().iadd(x, y),
                    "-" if self.fast => self.b.ins().isub(x, y),
                    "*" if self.fast => self.b.ins().imul(x, y),
                    "+" => { let (r, of) = self.b.ins().sadd_overflow(x, y); self.trap_if(of, "rt_overflow", line); r }
                    "-" => { let (r, of) = self.b.ins().ssub_overflow(x, y); self.trap_if(of, "rt_overflow", line); r }
                    "*" => { let (r, of) = self.b.ins().smul_overflow(x, y); self.trap_if(of, "rt_overflow", line); r }
                    "/" | "%" => {
                        // con divisor constante (distinto de 0 y -1) no hace falta ninguna comprobación
                        let c = self.const_of(y);
                        if c != Some(0) && c.is_none() {
                            let zero = self.b.ins().icmp_imm(IntCC::Equal, y, 0);
                            self.trap_if(zero, "rt_div_zero", line);
                        } else if c == Some(0) {
                            let one = self.b.ins().iconst(types::I8, 1);
                            self.trap_if(one, "rt_div_zero", line);
                        }
                        if c.is_none() || c == Some(-1) {
                            // i64::MIN / -1 desborda (y en x86 provocaría una excepción de hardware)
                            let is_min = self.b.ins().icmp_imm(IntCC::Equal, x, i64::MIN);
                            let is_m1 = self.b.ins().icmp_imm(IntCC::Equal, y, -1);
                            let both = self.b.ins().band(is_min, is_m1);
                            self.trap_if(both, "rt_overflow", line);
                        }
                        if c.is_none() { self.div_rapida(op, x, y) }
                        else if op == "/" { self.b.ins().sdiv(x, y) }
                        else { self.b.ins().srem(x, y) }
                    }
                    _ => return Err(format!("JIT: operador '{}' no soportado para int", op)),
                })
            }
            Ty::F => {
                if let Some(cc) = fcc(op) { return Ok(self.b.ins().fcmp(cc, x, y)); }
                Ok(match op {
                    "+" => self.b.ins().fadd(x, y),
                    "-" => self.b.ins().fsub(x, y),
                    "*" => self.b.ins().fmul(x, y),
                    "/" => self.b.ins().fdiv(x, y),
                    _ => return Err(format!("JIT: operador '{}' no soportado para float", op)),
                })
            }
            Ty::B => match op {
                "==" => Ok(self.b.ins().icmp(IntCC::Equal, x, y)),
                "!=" => Ok(self.b.ins().icmp(IntCC::NotEqual, x, y)),
                _ => Err("JIT: operador no soportado para bool".into()),
            },
            Ty::Str => {
                if op == "+" { return Ok(self.call_rt_ret("rt_str_concat", &[x, y])); }
                match icc(op) {
                    Some(cc) => { let c = self.call_rt_ret("rt_str_cmp", &[x, y]); Ok(self.b.ins().icmp_imm(cc, c, 0)) }
                    None => Err(format!("JIT: operador '{}' no soportado para string", op)),
                }
            }
            Ty::V | Ty::J | Ty::S(_) | Ty::A(_) | Ty::Fn(_) | Ty::D(..) => Err("JIT: operación no soportada con void/struct/array/función/diccionario".into()),
        }
    }

    fn str_builtin(&mut self, name: &str, args: &[Expr], line: usize) -> R<(Value, Ty)> {
        let mut vals: Vec<(Value, Ty)> = Vec::with_capacity(args.len());
        for a in args { vals.push(self.ex(a)?); }
        let tys: Vec<Ty> = vals.iter().map(|x| x.1).collect();
        let (s, i, arr) = (Ty::Str, Ty::I, Ty::A(Elem::Str));
        let (rt, want, ret, with_line): (&str, Vec<Ty>, Ty, bool) = match name {
            "substr" => ("rt_str_substr", vec![s, i, i], s, false),
            "upper" => ("rt_str_upper", vec![s], s, false),
            "lower" => ("rt_str_lower", vec![s], s, false),
            "trim" => ("rt_str_trim", vec![s], s, false),
            "find" => ("rt_str_find", vec![s, s], i, false),
            "contains" => ("rt_str_contains", vec![s, s], Ty::B, false),
            "starts_with" => ("rt_str_starts", vec![s, s], Ty::B, false),
            "ends_with" => ("rt_str_ends", vec![s, s], Ty::B, false),
            "replace" => ("rt_str_replace", vec![s, s, s], s, false),
            "split" => ("rt_str_split", vec![s, s], arr, false),
            "join" => ("rt_str_join", vec![arr, s], s, false),
            "repeat" => ("rt_str_repeat", vec![s, i], s, true),
            "chr" => ("rt_str_chr", vec![i], s, true),
            "ord" => ("rt_str_ord", vec![s], i, true),
            _ => return Err(format!("JIT: función '{}' no soportada", name)),
        };
        if tys != want { return Err(format!("JIT: argumentos de '{}' con tipos inesperados", name)); }
        let mut cargs: Vec<Value> = vals.iter().map(|x| x.0).collect();
        if with_line { cargs.push(self.iconst(line as i64)); }
        let r = self.call_rt_ret(rt, &cargs);
        for (k, a) in args.iter().enumerate() {
            if tys[k] == Ty::Str { self.free_str(vals[k].0, a); }
        }
        let r = if ret == Ty::B { self.b.ins().icmp_imm(IntCC::NotEqual, r, 0) } else { r };
        Ok((r, ret))
    }

    /// Función incorporada de ventana/UI/sonido/ratón/teclado/random: se ejecuta con el mismo código que el
    /// intérprete (`rt_gui`); los argumentos se pasan en un bloque de pila de palabras de 8 bytes.
    fn host_call(&mut self, name: &str, args: &[Expr], line: usize) -> R<(Value, Ty)> {
        let (params, retc) = gui_rt::sig(name).ok_or("JIT: función incorporada desconocida")?;
        if args.len() != params.len() { return Err(format!("JIT: {} espera {} argumentos", name, params.len())); }
        let n = args.len();
        let ss = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, (n.max(1) * 8) as u32, 3));
        let mut kinds = 0i64;
        let mut tmp_strs: Vec<Value> = Vec::new();
        for (k, (a, pc)) in args.iter().zip(params.chars()).enumerate() {
            let (v, t) = self.ex(a)?;
            match (pc, t) {
                ('i', Ty::I) => {}
                ('s', Ty::Str) => { kinds |= 1 << k; if !self.is_place(a) { tmp_strs.push(v); } }
                _ => return Err(format!("JIT: tipo de argumento no válido en {}", name)),
            }
            self.b.ins().stack_store(v, ss, (k * 8) as i32);
        }
        let ap = self.b.ins().stack_addr(types::I64, ss, 0);
        let bi = gui_rt::bi_ptr(name).ok_or("JIT: función incorporada desconocida")?;
        let bi = self.iconst(bi);
        let kv = self.iconst(kinds);
        let nv = self.iconst(n as i64);
        let lv = self.iconst(line as i64);
        let r = self.call_rt_ret("rt_gui", &[bi, ap, kv, nv, lv]);
        for v in tmp_strs { self.call_rt("rt_str_free", &[v]); }
        Ok(match retc {
            'v' => (self.iconst(0), Ty::V),
            'i' => (r, Ty::I),
            'b' => (self.b.ins().icmp_imm(IntCC::NotEqual, r, 0), Ty::B),
            _ => (r, Ty::Str),
        })
    }

    /// Función nativa de un módulo (`fs.read`...): se ejecuta con el mismo código que el intérprete (`rt_native`).
    fn native_call(&mut self, name: &str, args: &[Expr], line: usize) -> R<(Value, Ty)> {
        let idx = crate::native::index(name).ok_or("JIT: función nativa desconocida")?;
        let (params, retc) = crate::native::sig(idx);
        if name.starts_with("math.") && params.chars().all(|c| c == 'n') && retc == 'f' {
            // math: puras sobre floats; instrucción propia si Cranelift la tiene, si no llamada directa a la función de Rust
            let mut vs = Vec::with_capacity(args.len());
            for a in args {
                let (v, t) = self.ex(a)?;
                vs.push(match t {
                    Ty::F => v,
                    Ty::I => self.b.ins().fcvt_from_sint(types::F64, v),
                    _ => return Err(format!("JIT: argumento no numérico en {}", name)),
                });
            }
            let short = name.rsplit('.').next().unwrap_or(name);
            let r = match (short, vs.as_slice()) {
                ("sqrt", [x]) => self.b.ins().sqrt(*x),
                ("abs", [x]) => self.b.ins().fabs(*x),
                ("floor", [x]) => self.b.ins().floor(*x),
                ("ceil", [x]) => self.b.ins().ceil(*x),
                ("trunc", [x]) => self.b.ins().trunc(*x),
                ("min", [x, y]) => self.b.ins().fmin(*x, *y),
                ("max", [x, y]) => self.b.ins().fmax(*x, *y),
                _ => {
                    let addr = if let Some(f) = crate::native::f1(idx) { f as usize } else if let Some(f) = crate::native::f2(idx) { f as usize } else { return Err("JIT: función matemática desconocida".into()) };
                    let mut sig = Signature::new(self.b.func.signature.call_conv);
                    for _ in 0..vs.len() { sig.params.push(AbiParam::new(types::F64)); }
                    sig.returns.push(AbiParam::new(types::F64));
                    let sr = self.b.import_signature(sig);
                    let p = self.b.ins().iconst(types::I64, addr as i64);
                    let c = self.b.ins().call_indirect(sr, p, &vs);
                    if self.errmode { self.check_err(); }
                    self.b.inst_results(c)[0]
                }
            };
            return Ok((r, Ty::F));
        }
        if args.len() != params.len() { return Err(format!("JIT: {} espera {} argumentos", name, params.len())); }
        let n = args.len();
        let ss = self.b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, (n.max(1) * 8) as u32, 3));
        let mut kinds = 0i64;
        let mut tmp_strs: Vec<Value> = Vec::new();
        let mut tmp_arrs: Vec<(Value, Elem)> = Vec::new();
        for (k, (a, pc)) in args.iter().zip(params.chars()).enumerate() {
            if pc == 'x' {
                let v = self.json_value(a)?;
                kinds |= 1 << (2 * k);
                tmp_strs.push(v);
                self.b.ins().stack_store(v, ss, (k * 8) as i32);
                continue;
            }
            let (v, t) = self.ex(a)?;
            match (pc, t) {
                ('i', Ty::I) | ('b', Ty::B) => {
                    let w = if t == Ty::B { self.b.ins().uextend(types::I64, v) } else { v };
                    self.b.ins().stack_store(w, ss, (k * 8) as i32);
                    continue;
                }
                ('j', Ty::J) => { kinds |= 1 << (2 * k); if !self.is_place(a) { tmp_strs.push(v); } }
                ('f', Ty::F) | ('n', Ty::F) => { kinds |= 2 << (2 * k); }
                ('n', Ty::I) => {
                    let w = self.b.ins().fcvt_from_sint(types::F64, v);
                    self.b.ins().stack_store(w, ss, (k * 8) as i32);
                    kinds |= 2 << (2 * k);
                    continue;
                }
                ('s', Ty::Str) => { kinds |= 1 << (2 * k); if !self.is_place(a) { tmp_strs.push(v); } }
                ('a', Ty::A(Elem::Str)) | ('l', Ty::A(Elem::I)) => {
                    kinds |= 3 << (2 * k);
                    if !self.is_place(a) { tmp_arrs.push((v, if pc == 'a' { Elem::Str } else { Elem::I })); }
                }
                _ => return Err(format!("JIT: tipo de argumento no válido en {}", name)),
            }
            self.b.ins().stack_store(v, ss, (k * 8) as i32);
        }
        let ap = self.b.ins().stack_addr(types::I64, ss, 0);
        let iv = self.iconst(idx as i64);
        let kv = self.iconst(kinds);
        let nv = self.iconst(n as i64);
        let lv = self.iconst(line as i64);
        // el error (si lo hay) se comprueba después de liberar los strings temporales de los argumentos
        let em = self.errmode;
        self.errmode = false;
        let r = self.call_rt_ret("rt_native", &[iv, ap, kv, nv, lv]);
        self.errmode = em;
        for v in tmp_strs { self.call_rt("rt_str_free", &[v]); }
        for (v, el) in tmp_arrs { self.arr_free(v, el); }
        if em { self.check_err(); }
        Ok(match retc {
            'v' => (self.iconst(0), Ty::V),
            'i' => (r, Ty::I),
            'b' => (self.b.ins().icmp_imm(IntCC::NotEqual, r, 0), Ty::B),
            'f' => (self.b.ins().bitcast(types::F64, MemFlags::new(), r), Ty::F),
            'a' => (r, Ty::A(Elem::Str)),
            'l' => (r, Ty::A(Elem::I)),
            'j' => (r, Ty::J),
            'J' => (r, Ty::A(Elem::J)),
            _ => (r, Ty::Str),
        })
    }

    fn call(&mut self, name: &str, args: &[Expr], line: usize) -> R<(Value, Ty)> {
        match name {
            "substr" | "upper" | "lower" | "trim" | "find" | "contains" | "starts_with" | "ends_with"
            | "replace" | "split" | "join" | "repeat" | "chr" | "ord" => self.str_builtin(name, args, line),
            "print" => {
                for (i, a) in args.iter().enumerate() {
                    if i > 0 { self.call_rt("rt_print_space", &[]); }
                    if let EK::Str(s) = &a.k {
                        self.print_lit(s);
                    } else {
                        let (v, t) = self.ex(a)?;
                        self.print_val(v, t, true)?;
                        match t {
                            Ty::Str | Ty::J => self.free_str(v, a),
                            Ty::A(el) => self.free_arr(v, a, el),
                            Ty::D(..) => self.free_dict(v, a),
                            _ => {}
                        }
                    }
                }
                self.call_rt("rt_print_nl", &[]);
                Ok((self.iconst(0), Ty::V))
            }
            "len" => {
                if args.len() != 1 { return Err("JIT: len espera 1 argumento".into()); }
                let (h, t) = self.ex(&args[0])?;
                match t {
                    Ty::A(el) => { let r = self.arr_len(h); self.free_arr(h, &args[0], el); Ok((r, Ty::I)) }
                    Ty::D(..) => { let r = self.call_rt_ret("rt_dict_len", &[h]); self.free_dict(h, &args[0]); Ok((r, Ty::I)) }
                    Ty::Str => {
                        let r = self.call_rt_ret("rt_str_len", &[h]);
                        self.free_str(h, &args[0]);
                        Ok((r, Ty::I))
                    }
                    Ty::J => {
                        let r = self.json_query("rt_json_len", h, line);
                        self.free_str(h, &args[0]);
                        self.check_pending();
                        Ok((r, Ty::I))
                    }
                    _ => Err("JIT: len no soportado para ese tipo".into()),
                }
            }
            "has" | "keys" | "values" | "remove" | "get" if !self.funcs.contains_key(name) => self.dict_builtin(name, args),
            "push" => {
                if args.len() != 2 { return Err("JIT: push espera 2 argumentos".into()); }
                let (a, t) = self.ex(&args[0])?;
                let e = match t { Ty::A(e) => e, _ => return Err("JIT: push necesita un array".into()) };
                let (v, vt) = if matches!(e, Elem::Str | Elem::J | Elem::A(_)) { self.own_value(&args[1])? } else { self.ex(&args[1])? };
                if vt != e.ty() { return Err("JIT: push con tipo distinto".into()); }
                let h2 = if self.is_place(&args[0]) { self.arr_clone(a, e) } else { a };
                let slot = self.arr_push_slot(h2, e);
                self.store_elem(slot, v, e);
                Ok((h2, t))
            }
            "int" | "float" | "sqrt" | "abs" => {
                if args.len() != 1 { return Err("JIT: argumentos incorrectos".into()); }
                let (v, t) = self.ex(&args[0])?;
                match (name, t) {
                    ("int", Ty::I) => Ok((v, Ty::I)),
                    ("int", Ty::F) => Ok((self.b.ins().fcvt_to_sint_sat(types::I64, v), Ty::I)),
                    ("int", Ty::B) => Ok((self.b.ins().uextend(types::I64, v), Ty::I)),
                    ("int", Ty::Str) => {
                        let l = self.iconst(line as i64);
                        let r = self.call_rt_ret("rt_str_to_int", &[v, l]);
                        self.free_str(v, &args[0]);
                        Ok((r, Ty::I))
                    }
                    ("float", Ty::Str) => {
                        let l = self.iconst(line as i64);
                        let r = self.call_rt_ret("rt_str_to_float", &[v, l]);
                        self.free_str(v, &args[0]);
                        Ok((r, Ty::F))
                    }
                    ("float", Ty::I) => Ok((self.b.ins().fcvt_from_sint(types::F64, v), Ty::F)),
                    ("float", Ty::B) => {
                        let w = self.b.ins().uextend(types::I64, v);
                        Ok((self.b.ins().fcvt_from_sint(types::F64, w), Ty::F))
                    }
                    ("float", Ty::F) => Ok((v, Ty::F)),
                    ("sqrt", Ty::F) => Ok((self.b.ins().sqrt(v), Ty::F)),
                    ("abs", Ty::I) => Ok((self.b.ins().iabs(v), Ty::I)),
                    ("abs", Ty::F) => Ok((self.b.ins().fabs(v), Ty::F)),
                    _ => Err("JIT: conversión no soportada".into()),
                }
            }
            "str" => {
                if args.len() != 1 { return Err("JIT: str espera 1 argumento".into()); }
                let (v, t) = self.ex(&args[0])?;
                self.str_of(v, t, &args[0])
            }
            "input" => {
                if args.len() > 1 { return Err("JIT: input espera 0 o 1 argumento".into()); }
                let (p, tmp) = match args.first() {
                    Some(a) => {
                        let (v, t) = self.ex(a)?;
                        if t != Ty::Str { return Err("JIT: el texto de input debe ser string".into()); }
                        (v, !self.is_place(a))
                    }
                    None => (self.iconst(0), false),
                };
                let r = self.call_rt_ret("rt_input", &[p]);
                if tmp { self.call_rt("rt_str_free", &[p]); }
                Ok((r, Ty::Str))
            }
            _ if gui_rt::sig(name).is_some() => self.host_call(name, args, line),
            _ if crate::native::index(name).is_some() => self.native_call(name, args, line),
            _ if self.lookup(name).map_or_else(|| self.globals.get(name).map_or(false, |g| matches!(g.1, Ty::Fn(_))), |(_, t)| matches!(t, Ty::Fn(_))) => {
                // llamada a través de una variable de tipo función
                let (fv, t) = self.ex(&Expr { k: EK::Var(name.to_string()), line })?;
                let Ty::Fn(sid) = t else { return Err("JIT: no es una función".into()) };
                let (ps, ret) = FSIGS.lock().unwrap()[sid].clone();
                let mut vals = Vec::with_capacity(args.len());
                for a in args { vals.push(self.ex(a)?.0); }
                let mut sig = Signature::new(self.b.func.signature.call_conv);
                sig.params.push(AbiParam::new(types::I64));
                for p in &ps { sig.params.push(AbiParam::new(cl(*p).unwrap())); }
                if let Some(r) = cl_ret(ret) { sig.returns.push(AbiParam::new(r)); }
                let sr = self.b.import_signature(sig);
                let code = self.b.ins().load(types::I64, MemFlags::new(), fv, 0);
                let mut cargs = vec![fv];
                cargs.extend(vals);
                let call = self.b.ins().call_indirect(sr, code, &cargs);
                if self.errmode { self.check_err(); }
                match ret {
                    Ty::V => Ok((self.iconst(0), Ty::V)),
                    _ => Ok((self.b.inst_results(call)[0], ret)),
                }
            }
            _ => {
                let info = self.funcs.get(name).ok_or_else(|| format!("JIT: función '{}' no existe", name))?;
                let (id, ret) = (info.id, info.ret);
                let mut vals = Vec::with_capacity(args.len() + 1);
                let mut sret_tmp = None;
                if let Ty::S(sid) = ret {
                    let words = self.layouts[sid].words;
                    let tmp = self.new_slot(words);
                    vals.push(tmp);
                    sret_tmp = Some(tmp);
                }
                let mut tmp_strs: Vec<Value> = Vec::new();
                let mut tmp_arrs: Vec<(Value, Elem)> = Vec::new();
                let mut tmp_dicts: Vec<Value> = Vec::new();
                for a in args {
                    let (v, t) = self.ex(a)?;
                    if matches!(t, Ty::Str | Ty::J) && !self.is_place(a) { tmp_strs.push(v); }
                    if let Ty::A(el) = t { if !self.is_place(a) { tmp_arrs.push((v, el)); } }
                    if matches!(t, Ty::D(..)) && !self.is_place(a) { tmp_dicts.push(v); }
                    vals.push(v);
                }
                let fr = self.module.declare_func_in_func(id, self.b.func);
                let call = self.b.ins().call(fr, &vals);
                for v in tmp_strs { self.call_rt("rt_str_free", &[v]); }
                for v in tmp_dicts { self.call_rt("rt_dict_free", &[v]); }
                for (v, el) in tmp_arrs { self.arr_free(v, el); }
                if self.errmode { self.check_err(); }
                match ret {
                    Ty::V => Ok((self.iconst(0), Ty::V)),
                    Ty::S(_) => Ok((sret_tmp.unwrap(), ret)),
                    _ => Ok((self.b.inst_results(call)[0], ret)),
                }
            }
        }
    }
}
