//! Runtime de diccionarios para el JIT: `{string|int: int|float|bool|string|struct|array}`, ordenados por inserción.
//!
//! Un diccionario es un puntero a `JD`. Los valores se guardan como palabras de 64 bits
//! (int, bits del float, 0/1 para bool, o un string propio del diccionario). Las lecturas de strings
//! devuelven el string guardado *prestado* (como los elementos de un array): quien lo quiera lo clona.
//!
//! Un struct (sin arrays) se guarda en un bloque propio del diccionario y también se lee prestado. Al
//! reasignar la clave se escribe encima del mismo bloque, y al quitarla el bloque va a la basura
//! (`rt_trash`), así que un préstamo nunca queda colgando.
//!
//! Un array es propio del diccionario y se lee prestado; al reasignar o quitar la clave el anterior
//! también va a la basura.
use super::strs::{fail, make, rt_str_clone, rt_str_free, text};
use super::{fmt_f, out, rt_arr_clone_nested, rt_arr_free_nested, rt_arr_new, rt_trash};
use ahash::AHashMap as HashMap;

enum K { I(i64), S(String) }

pub struct JD {
    ents: Vec<Option<(K, i64)>>,
    idx_i: HashMap<i64, usize>,
    idx_s: HashMap<String, usize>,
    kstr: bool,
    /// 0 int, 1 float, 2 bool, 3 string, STRUCT + nº de palabras;
    /// negativo: array, -1 - forma (forma = niveles << 32 | hoja + 1, ver rt_arr_free_nested)
    vkind: i64,
}

impl JD {
    fn find(&self, k: i64) -> Option<usize> {
        if self.kstr { self.idx_s.get(text(k)).copied() } else { self.idx_i.get(&k).copied() }
    }
    fn len(&self) -> usize { if self.kstr { self.idx_s.len() } else { self.idx_i.len() } }
    fn words(&self) -> usize { if self.vkind >= STRUCT { (self.vkind - STRUCT).max(1) as usize } else { 0 } }
    /// (niveles, hoja) si los valores son arrays
    fn shape(&self) -> Option<(i64, i64)> {
        if self.vkind >= 0 { return None; }
        let f = -1 - self.vkind;
        Some((f >> 32, (f & 0xffff_ffff) - 1))
    }
    fn drop_val(&self, v: i64) {
        if self.vkind == 3 { rt_str_free(v); }
        // puede estar prestado: se aparta y se libera después
        if self.vkind < 0 { rt_trash(v, 4, -1 - self.vkind); }
    }
    /// copia propia de un valor (para strings y arrays; los demás tal cual)
    fn copy_val(&self, v: i64) -> i64 {
        if self.vkind == 3 { return rt_str_clone(v); }
        match self.shape() { Some((lv, leaf)) => rt_arr_clone_nested(v as *mut _, lv, leaf) as i64, None => v }
    }
    fn iter(&self) -> impl Iterator<Item = &(K, i64)> { self.ents.iter().flatten() }
}

pub const STRUCT: i64 = 100;

fn block(src: i64, words: usize) -> i64 {
    let mut b = vec![0i64; words].into_boxed_slice();
    unsafe { std::ptr::copy_nonoverlapping(src as *const i64, b.as_mut_ptr(), words); }
    Box::into_raw(b) as *mut i64 as i64
}

pub fn free_block(p: i64, words: usize) {
    unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p as *mut i64, words))); }
}

fn d<'a>(h: i64) -> &'a mut JD { unsafe { &mut *(h as *mut JD) } }

pub extern "C" fn rt_dict_new(kstr: i64, vkind: i64) -> i64 {
    Box::into_raw(Box::new(JD { ents: Vec::new(), idx_i: HashMap::default(), idx_s: HashMap::default(), kstr: kstr != 0, vkind })) as i64
}

/// Intercambia el contenido de dos diccionarios sin cambiar sus direcciones (reasignar un parámetro `ref`).
pub extern "C" fn rt_dict_swap(a: i64, b: i64) {
    unsafe { std::ptr::swap(a as *mut JD, b as *mut JD) }
}

pub extern "C" fn rt_dict_free(h: i64) {
    if h == 0 { return; }
    let b = unsafe { Box::from_raw(h as *mut JD) };
    if b.vkind == 3 { for (_, v) in b.iter() { rt_str_free(*v); } }
    if let Some((lv, leaf)) = b.shape() { for (_, v) in b.iter() { rt_arr_free_nested(*v as *mut _, lv, leaf); } }
    let w = b.words();
    if w > 0 { for (_, v) in b.iter() { free_block(*v, w); } }
}

pub extern "C" fn rt_dict_clone(h: i64) -> i64 {
    let s = d(h);
    let mut n = JD { ents: Vec::with_capacity(s.len()), idx_i: HashMap::default(), idx_s: HashMap::default(), kstr: s.kstr, vkind: s.vkind };
    for (k, v) in s.iter() {
        let v2 = if s.words() > 0 { block(*v, s.words()) } else { s.copy_val(*v) };
        let pos = n.ents.len();
        match k {
            K::I(i) => { n.idx_i.insert(*i, pos); n.ents.push(Some((K::I(*i), v2))); }
            K::S(t) => { n.idx_s.insert(t.clone(), pos); n.ents.push(Some((K::S(t.clone()), v2))); }
        }
    }
    Box::into_raw(Box::new(n)) as i64
}

/// d[k] = v (toma posesión de `v` si es un string)
pub extern "C" fn rt_dict_set(h: i64, k: i64, v: i64) {
    let s = d(h);
    let w = s.words();
    let found = s.find(k);
    // struct: `v` es la dirección del original; se copia al bloque del diccionario
    let v = if w == 0 { v } else if let Some(i) = found {
        let dst = s.ents[i].as_ref().unwrap().1;
        unsafe { std::ptr::copy(v as *const i64, dst as *mut i64, w); }
        return;
    } else { block(v, w) };
    match found {
        Some(i) => {
            let old = std::mem::replace(&mut s.ents[i].as_mut().unwrap().1, v);
            s.drop_val(old);
        }
        None => {
            let pos = s.ents.len();
            if s.kstr { let t = text(k).to_string(); s.idx_s.insert(t.clone(), pos); s.ents.push(Some((K::S(t), v))); }
            else { s.idx_i.insert(k, pos); s.ents.push(Some((K::I(k), v))); }
        }
    }
}

fn show_key(s: &JD, k: i64) -> String { if s.kstr { format!("\"{}\"", text(k)) } else { k.to_string() } }

pub extern "C" fn rt_dict_get(h: i64, k: i64, line: i64) -> i64 {
    let s = d(h);
    match s.find(k) {
        Some(i) => s.ents[i].as_ref().unwrap().1,
        None => fail(line, &format!("la clave {} no existe en el diccionario", show_key(s, k))),
    }
}

/// d[k] += v con int/float: dirección del valor, para leer y escribir buscando la clave una sola vez.
/// La dirección solo vale hasta la siguiente inserción o borrado en el diccionario.
pub extern "C" fn rt_dict_slot(h: i64, k: i64, line: i64) -> i64 {
    let s = d(h);
    match s.find(k) {
        Some(i) => &mut s.ents[i].as_mut().unwrap().1 as *mut i64 as i64,
        None => fail(line, &format!("la clave {} no existe en el diccionario", show_key(s, k))),
    }
}

/// `if has(d, k) { d[k] += v }`: dirección del valor, o 0 si la clave no está.
pub extern "C" fn rt_dict_find(h: i64, k: i64) -> i64 {
    let s = d(h);
    match s.find(k) {
        Some(i) => &mut s.ents[i].as_mut().unwrap().1 as *mut i64 as i64,
        None => 0,
    }
}

/// get(d, k, def): para strings devuelve siempre una copia propia (el llamador la libera).
pub extern "C" fn rt_dict_get_or(h: i64, k: i64, def: i64) -> i64 {
    let s = d(h);
    let v = match s.find(k) { Some(i) => s.ents[i].as_ref().unwrap().1, None => def };
    if s.vkind == 3 { rt_str_clone(v) } else { v }
}

pub extern "C" fn rt_dict_has(h: i64, k: i64) -> i64 { d(h).find(k).is_some() as i64 }
pub extern "C" fn rt_dict_len(h: i64) -> i64 { d(h).len() as i64 }

pub extern "C" fn rt_dict_remove(h: i64, k: i64) {
    let s = d(h);
    let Some(i) = s.find(k) else { return };
    let (key, v) = s.ents[i].take().unwrap();
    s.drop_val(v);
    if s.words() > 0 { rt_trash(v, 3, s.words() as i64); }
    match key { K::I(x) => { s.idx_i.remove(&x); } K::S(t) => { s.idx_s.remove(&t); } }
    if s.ents.len() > 32 && s.ents.len() > 2 * s.len() {
        s.ents.retain(|e| e.is_some());
        for (j, e) in s.ents.iter().enumerate() {
            match e { Some((K::I(x), _)) => { s.idx_i.insert(*x, j); } Some((K::S(t), _)) => { s.idx_s.insert(t.clone(), j); } None => {} }
        }
    }
}

fn arr_of(n: usize, f: impl Iterator<Item = i64>) -> i64 {
    let a = rt_arr_new(n as i64, 1);
    let data = unsafe { (*a).data as *mut i64 };
    for (i, w) in f.enumerate() { unsafe { *data.add(i) = w; } }
    a as i64
}

pub extern "C" fn rt_dict_keys(h: i64) -> i64 {
    let s = d(h);
    arr_of(s.len(), s.iter().map(|(k, _)| match k { K::I(i) => *i, K::S(t) => make(t) }))
}

pub extern "C" fn rt_dict_values(h: i64) -> i64 {
    let s = d(h);
    let w = s.words();
    if w > 0 {
        let a = rt_arr_new(s.len() as i64, w as i64);
        let data = unsafe { (*a).data as *mut i64 };
        for (i, (_, v)) in s.iter().enumerate() { unsafe { std::ptr::copy_nonoverlapping(*v as *const i64, data.add(i * w), w); } }
        return a as i64;
    }
    arr_of(s.len(), s.iter().map(|(_, v)| s.copy_val(*v)))
}

/// pares (clave, valor) en el orden de inserción
pub(super) fn entries(h: i64) -> Vec<(i64, i64)> {
    let s = d(h);
    s.iter().map(|(k, v)| (match k { K::I(i) => *i, K::S(t) => make(t) }, *v)).collect()
}

pub extern "C" fn rt_print_dict(h: i64) {
    let s = d(h);
    out("{");
    for (n, (k, v)) in s.iter().enumerate() {
        if n > 0 { out(", "); }
        match k { K::I(i) => out(&i.to_string()), K::S(t) => out(&format!("\"{}\"", t)) }
        out(": ");
        match s.vkind {
            0 => out(&v.to_string()),
            1 => out(&fmt_f(f64::from_bits(*v as u64))),
            2 => out(if *v != 0 { "true" } else { "false" }),
            _ => super::strs::rt_print_strq(*v),
        }
    }
    out("}");
}

pub fn table() -> Vec<(&'static str, *const u8, &'static str, &'static str)> {
    vec![
        ("rt_dict_new", rt_dict_new as *const u8, "ii", "i"),
        ("rt_dict_free", rt_dict_free as *const u8, "i", ""),
        ("rt_dict_swap", rt_dict_swap as *const u8, "ii", ""),
        ("rt_dict_clone", rt_dict_clone as *const u8, "i", "i"),
        ("rt_dict_set", rt_dict_set as *const u8, "iii", ""),
        ("rt_dict_get", rt_dict_get as *const u8, "iii", "i"),
        ("rt_dict_slot", rt_dict_slot as *const u8, "iii", "i"),
        ("rt_dict_find", rt_dict_find as *const u8, "ii", "i"),
        ("rt_dict_get_or", rt_dict_get_or as *const u8, "iii", "i"),
        ("rt_dict_has", rt_dict_has as *const u8, "ii", "i"),
        ("rt_dict_len", rt_dict_len as *const u8, "i", "i"),
        ("rt_dict_remove", rt_dict_remove as *const u8, "ii", ""),
        ("rt_dict_keys", rt_dict_keys as *const u8, "i", "i"),
        ("rt_dict_values", rt_dict_values as *const u8, "i", "i"),
        ("rt_print_dict", rt_print_dict as *const u8, "i", ""),
    ]
}
