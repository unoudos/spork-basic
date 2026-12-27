//! Runtime de diccionarios para el JIT: `{string|int: int|float|bool|string}`, ordenados por inserción.
//!
//! Un diccionario es un puntero a `JD`. Los valores se guardan como palabras de 64 bits
//! (int, bits del float, 0/1 para bool, o un string propio del diccionario). Las lecturas de strings
//! devuelven el string guardado *prestado* (como los elementos de un array): quien lo quiera lo clona.
use super::strs::{fail, make, rt_str_clone, rt_str_free, text};
use super::{fmt_f, out, rt_arr_new};
use ahash::AHashMap as HashMap;

enum K { I(i64), S(String) }

pub struct JD {
    ents: Vec<Option<(K, i64)>>,
    idx_i: HashMap<i64, usize>,
    idx_s: HashMap<String, usize>,
    kstr: bool,
    /// 0 int, 1 float, 2 bool, 3 string
    vkind: i64,
}

impl JD {
    fn find(&self, k: i64) -> Option<usize> {
        if self.kstr { self.idx_s.get(text(k)).copied() } else { self.idx_i.get(&k).copied() }
    }
    fn len(&self) -> usize { if self.kstr { self.idx_s.len() } else { self.idx_i.len() } }
    fn drop_val(&self, v: i64) { if self.vkind == 3 { rt_str_free(v); } }
    fn iter(&self) -> impl Iterator<Item = &(K, i64)> { self.ents.iter().flatten() }
}

fn d<'a>(h: i64) -> &'a mut JD { unsafe { &mut *(h as *mut JD) } }

pub extern "C" fn rt_dict_new(kstr: i64, vkind: i64) -> i64 {
    Box::into_raw(Box::new(JD { ents: Vec::new(), idx_i: HashMap::default(), idx_s: HashMap::default(), kstr: kstr != 0, vkind })) as i64
}

pub extern "C" fn rt_dict_free(h: i64) {
    if h == 0 { return; }
    let b = unsafe { Box::from_raw(h as *mut JD) };
    if b.vkind == 3 { for (_, v) in b.iter() { rt_str_free(*v); } }
}

pub extern "C" fn rt_dict_clone(h: i64) -> i64 {
    let s = d(h);
    let mut n = JD { ents: Vec::with_capacity(s.len()), idx_i: HashMap::default(), idx_s: HashMap::default(), kstr: s.kstr, vkind: s.vkind };
    for (k, v) in s.iter() {
        let v2 = if s.vkind == 3 { rt_str_clone(*v) } else { *v };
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
    match s.find(k) {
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

/// get(d, k, def): para strings devuelve siempre una copia propia (el llamador la libera).
pub extern "C" fn rt_dict_get_or(h: i64, k: i64, def: i64) -> i64 {
    let s = d(h);
    let v = match s.find(k) { Some(i) => s.ents[i].as_ref().unwrap().1, None => def };
    if s.vkind == 3 { make(text(v)) } else { v }
}

pub extern "C" fn rt_dict_has(h: i64, k: i64) -> i64 { d(h).find(k).is_some() as i64 }
pub extern "C" fn rt_dict_len(h: i64) -> i64 { d(h).len() as i64 }

pub extern "C" fn rt_dict_remove(h: i64, k: i64) {
    let s = d(h);
    let Some(i) = s.find(k) else { return };
    let (key, v) = s.ents[i].take().unwrap();
    s.drop_val(v);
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
    let str_vals = s.vkind == 3;
    arr_of(s.len(), s.iter().map(|(_, v)| if str_vals { rt_str_clone(*v) } else { *v }))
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
            _ => out(&format!("\"{}\"", text(*v))),
        }
    }
    out("}");
}

pub fn table() -> Vec<(&'static str, *const u8, &'static str, &'static str)> {
    vec![
        ("rt_dict_new", rt_dict_new as *const u8, "ii", "i"),
        ("rt_dict_free", rt_dict_free as *const u8, "i", ""),
        ("rt_dict_clone", rt_dict_clone as *const u8, "i", "i"),
        ("rt_dict_set", rt_dict_set as *const u8, "iii", ""),
        ("rt_dict_get", rt_dict_get as *const u8, "iii", "i"),
        ("rt_dict_get_or", rt_dict_get_or as *const u8, "iii", "i"),
        ("rt_dict_has", rt_dict_has as *const u8, "ii", "i"),
        ("rt_dict_len", rt_dict_len as *const u8, "i", "i"),
        ("rt_dict_remove", rt_dict_remove as *const u8, "ii", ""),
        ("rt_dict_keys", rt_dict_keys as *const u8, "i", "i"),
        ("rt_dict_values", rt_dict_values as *const u8, "i", "i"),
        ("rt_print_dict", rt_print_dict as *const u8, "i", ""),
    ]
}
