//! Runtime de `json` para el JIT.
//!
//! Un valor json es un `JStr` marcado (ver `strs::box_json`), así que se copia y libera igual que un
//! string: `rt_str_clone` / `rt_str_free`. El árbol es inmutable y se comparte con `Rc`.
use super::strs::{box_json, fail, json_ref, make, text};
use super::{dicts, Hdr};
use crate::interp::Value;
use crate::json::JV;
use std::rc::Rc;

/// Cómo leer un valor del lenguaje para convertirlo a json (lo fija el JIT al compilar).
pub(super) enum Desc {
    I, F, B, Str, J,
    /// elemento y palabras que ocupa cada uno
    Arr(Box<Desc>, usize),
    /// (nombre del campo, desplazamiento en palabras, tipo)
    Struct(Vec<(String, usize, Desc)>),
    Dict(bool, Box<Desc>),
}

fn node(h: i64) -> Rc<JV> { json_ref(h).cloned().unwrap_or_else(|| Rc::new(JV::Null)) }

/// `w` es la palabra del valor; para un struct es su dirección.
fn build(w: i64, d: &Desc) -> Result<Rc<JV>, String> {
    Ok(match d {
        Desc::I => Rc::new(JV::Int(w)),
        Desc::B => Rc::new(JV::Bool(w & 0xff != 0)),
        Desc::F => {
            let f = f64::from_bits(w as u64);
            if !f.is_finite() { return Err("json: NaN e infinito no existen en JSON".into()); }
            Rc::new(JV::Float(f))
        }
        Desc::Str => Rc::new(JV::Str(text(w).to_string())),
        Desc::J => node(w),
        Desc::Arr(el, stride) => {
            let h = unsafe { &*(w as *const Hdr) };
            let data = h.data as *const i64;
            let mut v = Vec::with_capacity(h.len as usize);
            for i in 0..h.len as usize {
                let p = unsafe { data.add(i * stride) };
                let x = if matches!(**el, Desc::Struct(_)) { p as i64 } else { unsafe { *p } };
                v.push(build(x, el)?);
            }
            Rc::new(JV::Arr(v))
        }
        Desc::Struct(fields) => {
            let mut o = Vec::with_capacity(fields.len());
            for (n, off, fd) in fields {
                let p = unsafe { (w as *const i64).add(*off) };
                let x = if matches!(fd, Desc::Struct(_)) { p as i64 } else { unsafe { *p } };
                o.push((n.clone(), build(x, fd)?));
            }
            Rc::new(JV::Obj(o))
        }
        Desc::Dict(kstr, el) => {
            let mut o = Vec::new();
            for (k, v) in dicts::entries(w) {
                let k = if *kstr { let s = text(k).to_string(); super::strs::rt_str_free(k); s } else { k.to_string() };
                o.push((k, build(v, el)?));
            }
            Rc::new(JV::Obj(o))
        }
    })
}

extern "C" fn rt_json_of(w: i64, desc: i64, line: i64) -> i64 {
    match build(w, unsafe { &*(desc as *const Desc) }) { Ok(j) => box_json(j), Err(m) => fail(line, &m) }
}

/// objeto (`obj != 0`) o array vacío, para los literales `{...}` y `[...]` pasados como json
extern "C" fn rt_json_new(obj: i64) -> i64 {
    box_json(Rc::new(if obj != 0 { JV::Obj(Vec::new()) } else { JV::Arr(Vec::new()) }))
}

/// añade `v` al literal que se está construyendo; `key` (un json) solo se usa en los objetos
extern "C" fn rt_json_add(h: i64, key: i64, v: i64) {
    let v = node(v);
    let k = if key == 0 { None } else {
        Some(match &*node(key) { JV::Str(s) => s.clone(), o => crate::json::text(o, false) })
    };
    let Some(j) = super::strs::json_mut(h) else { return };
    match Rc::make_mut(j) {
        JV::Arr(a) => a.push(v),
        JV::Obj(o) => {
            let k = k.unwrap_or_default();
            match o.iter_mut().find(|(n, _)| *n == k) { Some(e) => e.1 = v, None => o.push((k, v)) }
        }
        _ => {}
    }
}

fn index(h: i64, k: Value, line: i64) -> i64 {
    match crate::json::index(&node(h), &k) {
        Ok(Value::Json(j)) => box_json(j),
        Ok(_) => box_json(Rc::new(JV::Null)),
        Err(m) => { super::raise(line, m); box_json(Rc::new(JV::Null)) }
    }
}

extern "C" fn rt_json_at_str(h: i64, k: i64, line: i64) -> i64 { index(h, Value::Str(Rc::new(text(k).to_string())), line) }
extern "C" fn rt_json_at_int(h: i64, i: i64, line: i64) -> i64 { index(h, Value::Int(i), line) }
fn native(name: &str, h: i64, line: i64) -> Option<Value> {
    match crate::json::call(name, &[Value::Json(node(h))]) { Ok(v) => Some(v), Err(m) => { super::raise(line, m); None } }
}

extern "C" fn rt_json_len(h: i64, line: i64) -> i64 {
    match native("json.len", h, line) { Some(Value::Int(n)) => n, _ => 0 }
}

/// elementos de un array o valores de un object, como array de json (lo usa `for x in j`)
extern "C" fn rt_json_items(h: i64, line: i64) -> i64 {
    // mismo mensaje que el `for` del intérprete
    if !matches!(&*node(h), JV::Arr(_) | JV::Obj(_)) { super::raise(line, "for: el json no es un array ni un object".into()); }
    let items = match crate::json::call("json.items", &[Value::Json(node(h))]) { Ok(Value::Arr(v)) => v, _ => Rc::new(Vec::new()) };
    let a = super::rt_arr_new(items.len() as i64, 1);
    let data = unsafe { (*a).data as *mut i64 };
    for (i, it) in items.iter().enumerate() {
        if let Value::Json(j) = it { unsafe { *data.add(i) = box_json(j.clone()); } }
    }
    a as i64
}

/// `==` entre dos json: compara los árboles, como el intérprete
extern "C" fn rt_json_eq(a: i64, b: i64) -> i64 { (node(a) == node(b)) as i64 }

extern "C" fn rt_json_text(h: i64) -> i64 { make(&crate::json::text(&node(h), false)) }

/// (nombre, puntero, parámetros, retornos), como las tablas de strings y diccionarios
pub fn table() -> Vec<(&'static str, *const u8, &'static str, &'static str)> {
    vec![
        ("rt_json_of", rt_json_of as *const u8, "iii", "i"),
        ("rt_json_new", rt_json_new as *const u8, "i", "i"),
        ("rt_json_add", rt_json_add as *const u8, "iii", ""),
        ("rt_json_at_str", rt_json_at_str as *const u8, "iii", "i"),
        ("rt_json_at_int", rt_json_at_int as *const u8, "iii", "i"),
        ("rt_json_len", rt_json_len as *const u8, "ii", "i"),
        ("rt_json_items", rt_json_items as *const u8, "ii", "i"),
        ("rt_json_eq", rt_json_eq as *const u8, "ii", "i"),
        ("rt_json_text", rt_json_text as *const u8, "i", "i"),
    ]
}
