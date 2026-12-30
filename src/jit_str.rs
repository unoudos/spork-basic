//! Runtime de strings para el JIT (lo llama el código generado por Cranelift).
//!
//! Un string es un puntero a una cabecera `JStr { len, cap, ptr, ascii }` (len en bytes UTF-8).
//!
//! Propiedad de la memoria:
//!   * `cap == 0`  -> estático (literal del programa): nunca se libera ni se modifica.
//!   * `cap  > 0`  -> propio: lo posee una sola variable local, o es un temporal recién creado.
//!   * Los strings guardados en structs y arrays se comparten por valor y NO se liberan
//!     (fugas hasta que termina el proceso, igual que los arrays).
//!   * El JIT clona al copiar desde una variable/campo/elemento, así que dos dueños nunca
//!     comparten un string propio; `rt_str_append` puede entonces crecer el buffer en el sitio.
//!
//! Los mensajes de error coinciden con los del intérprete (`Error de ejecución: línea N: ...`).
use super::{layout_for, out, rt_arr_new, Hdr};
use std::sync::OnceLock;

#[repr(C)]
pub struct JStr { len: i64, cap: i64, ptr: *mut u8, ascii: i64, buf: [u8; INLINE] }

/// Los textos cortos propios van dentro de la cabecera (`ptr` apunta a `buf`): una sola reserva.
const INLINE: usize = 24;

fn in_buf(j: &JStr) -> bool { std::ptr::eq(j.ptr, j.buf.as_ptr()) }

/// String propio con `x` seguido de `y`.
fn join(x: &[u8], y: &[u8], ascii: bool) -> i64 {
    let n = x.len() + y.len();
    if n > INLINE {
        let mut v = Vec::with_capacity(n);
        v.extend_from_slice(x);
        v.extend_from_slice(y);
        return from_vec(v, ascii);
    }
    let mut j = Box::new(JStr { len: n as i64, cap: INLINE as i64, ptr: std::ptr::null_mut(), ascii: ascii as i64, buf: [0; INLINE] });
    j.buf[..x.len()].copy_from_slice(x);
    j.buf[x.len()..n].copy_from_slice(y);
    j.ptr = j.buf.as_mut_ptr();
    Box::into_raw(j) as i64
}

/// Añade `y` al string propio `a` (`y` no puede apuntar dentro de `a`).
fn grow(a: i64, y: &[u8]) {
    let ja = unsafe { &mut *(a as *mut JStr) };
    let (len, inline) = (ja.len as usize, in_buf(ja));
    if inline && len + y.len() <= INLINE {
        ja.buf[len..len + y.len()].copy_from_slice(y);
        ja.len = (len + y.len()) as i64;
        ja.ptr = ja.buf.as_mut_ptr();
        return;
    }
    let mut v = if inline {
        let mut v = Vec::with_capacity((len + y.len()).max(2 * INLINE));
        v.extend_from_slice(&ja.buf[..len]);
        v
    } else {
        unsafe { Vec::from_raw_parts(ja.ptr, len, ja.cap as usize) }
    };
    v.extend_from_slice(y);
    ja.ptr = v.as_mut_ptr();
    ja.len = v.len() as i64;
    ja.cap = v.capacity() as i64;
    std::mem::forget(v);
}

/// Cifras de `n` sin reservar memoria.
fn digits(n: i64, buf: &mut [u8; 20]) -> &[u8] {
    use std::io::Write;
    let mut rest: &mut [u8] = &mut buf[..];
    let _ = write!(rest, "{}", n);
    let used = 20 - rest.len();
    &buf[..used]
}

/// Error de ejecución: termina el proceso o, si el programa usa `try`, lo anota y devuelve un valor vacío.
pub(super) fn fail<T: Default>(line: i64, msg: &str) -> T {
    super::raise(line, msg.to_string());
    T::default()
}

fn jstr<'a>(h: i64) -> Option<&'a JStr> {
    if h == 0 { None } else { Some(unsafe { &*(h as *const JStr) }) }
}

pub(super) fn text<'a>(h: i64) -> &'a str {
    match jstr(h) {
        None => "",
        Some(j) => unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(j.ptr, j.len as usize)) },
    }
}

fn is_ascii(h: i64) -> bool { jstr(h).map_or(true, |j| j.ascii != 0) }

/// String propio a partir de bytes UTF-8 válidos.
fn from_vec(mut v: Vec<u8>, ascii: bool) -> i64 {
    if v.capacity() == 0 { v.reserve(8); }
    let j = Box::new(JStr { len: v.len() as i64, cap: v.capacity() as i64, ptr: v.as_mut_ptr(), ascii: ascii as i64, buf: [0; INLINE] });
    std::mem::forget(v);
    Box::into_raw(j) as i64
}

pub(super) fn make(s: &str) -> i64 { join(s.as_bytes(), &[], s.is_ascii()) }

/// String estático (literal): lo crea el JIT al compilar. Vive hasta el final del proceso.
pub fn make_static(s: &str) -> i64 {
    let leaked: &'static str = Box::leak(s.to_string().into_boxed_str());
    Box::into_raw(Box::new(JStr { len: leaked.len() as i64, cap: 0, ptr: leaked.as_ptr() as *mut u8, ascii: s.is_ascii() as i64, buf: [0; INLINE] })) as i64
}

/// Strings estáticos de un carácter ASCII: indexar o recorrer no reserva memoria.
fn ascii_char(b: u8) -> i64 {
    static TABLE: OnceLock<Vec<usize>> = OnceLock::new();
    let t = TABLE.get_or_init(|| (0u8..128).map(|c| make_static(&(c as char).to_string()) as usize).collect());
    t[b as usize] as i64
}

fn char_str(c: char) -> i64 {
    if c.is_ascii() { ascii_char(c as u8) } else { make(&c.to_string()) }
}

/// marca en `ascii` de un JStr que no es texto sino un valor json: `ptr` es un `Box<Rc<JV>>`
const JSON_MARK: i64 = 2;

pub(super) fn box_json(j: std::rc::Rc<crate::json::JV>) -> i64 {
    let p = Box::into_raw(Box::new(j)) as *mut u8;
    Box::into_raw(Box::new(JStr { len: 0, cap: 1, ptr: p, ascii: JSON_MARK, buf: [0; INLINE] })) as i64
}

pub(super) fn json_ref<'a>(h: i64) -> Option<&'a std::rc::Rc<crate::json::JV>> {
    jstr(h).filter(|j| j.ascii == JSON_MARK).map(|j| unsafe { &*(j.ptr as *const std::rc::Rc<crate::json::JV>) })
}

pub(super) fn json_mut<'a>(h: i64) -> Option<&'a mut std::rc::Rc<crate::json::JV>> {
    jstr(h).filter(|j| j.ascii == JSON_MARK).map(|j| unsafe { &mut *(j.ptr as *mut std::rc::Rc<crate::json::JV>) })
}

pub extern "C" fn rt_str_free(h: i64) {
    if let Some(j) = jstr(h) {
        if j.ascii == JSON_MARK {
            unsafe {
                drop(Box::from_raw(j.ptr as *mut std::rc::Rc<crate::json::JV>));
                drop(Box::from_raw(h as *mut JStr));
            }
            return;
        }
        if j.cap == 0 { return; }
        unsafe {
            if !in_buf(j) { drop(Vec::from_raw_parts(j.ptr, j.len as usize, j.cap as usize)); }
            drop(Box::from_raw(h as *mut JStr));
        }
    }
}

pub extern "C" fn rt_str_clone(h: i64) -> i64 {
    if let Some(j) = json_ref(h) { return box_json(j.clone()); }
    match jstr(h) { None => make(""), Some(j) => if j.cap == 0 { h } else { make(text(h)) } }
}

pub extern "C" fn rt_str_concat(a: i64, b: i64) -> i64 {
    join(text(a).as_bytes(), text(b).as_bytes(), is_ascii(a) && is_ascii(b))
}

/// a + str(n) en una sola reserva.
pub extern "C" fn rt_str_concat_int(a: i64, n: i64) -> i64 {
    let mut d = [0u8; 20];
    join(text(a).as_bytes(), digits(n, &mut d), is_ascii(a))
}

/// a + str(n) consumiendo `a`, como `rt_str_append`.
pub extern "C" fn rt_str_append_int(a: i64, n: i64) -> i64 {
    if jstr(a).map_or(true, |j| j.cap == 0) { return rt_str_concat_int(a, n); }
    let mut d = [0u8; 20];
    grow(a, digits(n, &mut d));
    a
}

/// a + b consumiendo `a`: si `a` es propio crece en el sitio (amortizado O(1)); si es estático, crea uno nuevo.
pub extern "C" fn rt_str_append(a: i64, b: i64) -> i64 {
    let ja = match jstr(a) { None => return rt_str_clone(b), Some(j) => j };
    if ja.cap == 0 { return rt_str_concat(a, b); }
    let b_ascii = is_ascii(b);
    // si b es el mismo string que a, se copia antes de tocarlo
    if a == b { let y = text(b).as_bytes().to_vec(); grow(a, &y); } else { grow(a, text(b).as_bytes()); }
    if !b_ascii { unsafe { (*(a as *mut JStr)).ascii = 0; } }
    a
}

pub extern "C" fn rt_str_cmp(a: i64, b: i64) -> i64 { text(a).cmp(text(b)) as i64 }

pub extern "C" fn rt_str_len(h: i64) -> i64 {
    match jstr(h) { None => 0, Some(j) => if j.ascii != 0 { j.len } else { text(h).chars().count() as i64 } }
}

pub extern "C" fn rt_str_index(h: i64, k: i64, line: i64) -> i64 {
    let s = text(h);
    if is_ascii(h) {
        if k >= 0 && (k as usize) < s.len() { return ascii_char(s.as_bytes()[k as usize]); }
    } else if k >= 0 {
        if let Some(c) = s.chars().nth(k as usize) { return char_str(c); }
    }
    fail(line, &format!("índice {} fuera de rango (len {})", k, rt_str_len(h)))
}

pub extern "C" fn rt_str_substr(h: i64, st: i64, n: i64) -> i64 {
    let (st, n) = (st.max(0) as usize, n.max(0) as usize);
    let s = text(h);
    if is_ascii(h) {
        let a = st.min(s.len());
        let b = a.saturating_add(n).min(s.len());
        return make(&s[a..b]);
    }
    make(&s.chars().skip(st).take(n).collect::<String>())
}

pub extern "C" fn rt_str_upper(h: i64) -> i64 { make(&text(h).to_uppercase()) }
pub extern "C" fn rt_str_lower(h: i64) -> i64 { make(&text(h).to_lowercase()) }
pub extern "C" fn rt_str_trim(h: i64) -> i64 { make(text(h).trim()) }

pub extern "C" fn rt_str_find(h: i64, sub: i64) -> i64 {
    let s = text(h);
    match s.find(text(sub)) {
        Some(off) => if is_ascii(h) { off as i64 } else { s[..off].chars().count() as i64 },
        None => -1,
    }
}
pub extern "C" fn rt_str_contains(h: i64, sub: i64) -> i64 { text(h).contains(text(sub)) as i64 }
pub extern "C" fn rt_str_starts(h: i64, p: i64) -> i64 { text(h).starts_with(text(p)) as i64 }
pub extern "C" fn rt_str_ends(h: i64, p: i64) -> i64 { text(h).ends_with(text(p)) as i64 }

pub extern "C" fn rt_str_replace(h: i64, from: i64, to: i64) -> i64 {
    let f = text(from);
    if f.is_empty() { return make(text(h)); }
    make(&text(h).replace(f, text(to)))
}

/// Construye un array del JIT (Hdr, 1 palabra por elemento) con los strings dados.
fn array_of(items: Vec<i64>) -> i64 {
    let arr = rt_arr_new(items.len() as i64, 1);
    let data = unsafe { (*arr).data as *mut i64 };
    for (i, h) in items.into_iter().enumerate() { unsafe { *data.add(i) = h; } }
    arr as i64
}

pub extern "C" fn rt_str_split(h: i64, sep: i64) -> i64 {
    let (s, sp) = (text(h), text(sep));
    // si el texto es ASCII, los trozos también: no hace falta volver a mirarlos
    let ascii = is_ascii(h);
    let trozo = |t: &str| from_vec(t.as_bytes().to_vec(), ascii || t.is_ascii());
    let mut letras = sp.chars();
    let items: Vec<i64> = match (letras.next(), letras.next()) {
        (None, _) => s.chars().map(char_str).collect(),
        // un separador de un solo carácter se busca bastante más rápido como `char`
        (Some(c), None) => s.split(c).map(trozo).collect(),
        _ => s.split(sp).map(trozo).collect(),
    };
    array_of(items)
}

pub extern "C" fn rt_str_chars(h: i64) -> i64 { array_of(text(h).chars().map(char_str).collect()) }

/// Libera un array creado por `rt_str_chars` (sus elementos, su buffer y su cabecera).
pub extern "C" fn rt_str_chars_free(arr: i64) {
    if arr == 0 { return; }
    unsafe {
        let hd = Box::from_raw(arr as *mut Hdr);
        let data = hd.data as *mut i64;
        for i in 0..hd.len as usize { rt_str_free(*data.add(i)); }
        std::alloc::dealloc(hd.data, layout_for(hd.cap as usize * 8));
    }
}

pub extern "C" fn rt_str_join(arr: i64, sep: i64) -> i64 {
    let hd = unsafe { &*(arr as *const Hdr) };
    let data = hd.data as *const i64;
    let sp = text(sep);
    // tamaño exacto de antemano, para reservar una sola vez
    let total: usize = (0..hd.len as usize).map(|i| text(unsafe { *data.add(i) }).len()).sum::<usize>()
        + sp.len() * (hd.len as usize).saturating_sub(1);
    let mut v: Vec<u8> = Vec::with_capacity(total.max(8));
    let mut ascii = is_ascii(sep);
    for i in 0..hd.len as usize {
        let e = unsafe { *data.add(i) };
        if i > 0 { v.extend_from_slice(sp.as_bytes()); }
        v.extend_from_slice(text(e).as_bytes());
        ascii &= is_ascii(e);
    }
    from_vec(v, ascii)
}

pub extern "C" fn rt_str_repeat(h: i64, n: i64, line: i64) -> i64 {
    if n < 0 { return fail(line, "repeat: el número de veces no puede ser negativo"); }
    let s = text(h);
    if (s.len() as i64).saturating_mul(n) > 1_000_000_000 { return fail(line, "repeat: resultado demasiado grande"); }
    from_vec(s.repeat(n as usize).into_bytes(), is_ascii(h))
}

pub extern "C" fn rt_str_chr(n: i64, line: i64) -> i64 {
    match u32::try_from(n).ok().and_then(char::from_u32) {
        Some(c) => char_str(c),
        None => fail(line, &format!("chr: {} no es un carácter Unicode válido", n)),
    }
}

pub extern "C" fn rt_str_ord(h: i64, line: i64) -> i64 {
    match text(h).chars().next() {
        Some(c) => c as i64,
        None => fail(line, "ord: el string está vacío"),
    }
}

pub extern "C" fn rt_str_from_int(v: i64) -> i64 {
    let mut d = [0u8; 20];
    join(digits(v, &mut d), &[], true)
}
pub extern "C" fn rt_str_from_float(v: f64) -> i64 { make(&super::fmt_f(v)) }
pub extern "C" fn rt_str_from_bool(v: i64) -> i64 { make(if v != 0 { "true" } else { "false" }) }

pub extern "C" fn rt_str_to_int(h: i64, line: i64) -> i64 {
    match text(h).trim().parse::<i64>() {
        Ok(v) => v,
        Err(_) => fail(line, &format!("'{}' no es un int", text(h))),
    }
}
pub extern "C" fn rt_str_to_float(h: i64, line: i64) -> f64 {
    match text(h).trim().parse::<f64>() {
        Ok(v) => v,
        Err(_) => fail(line, &format!("'{}' no es un float", text(h))),
    }
}

// un json se imprime igual suelto que dentro de un array o struct: sin comillas añadidas
pub extern "C" fn rt_print_strh(h: i64) {
    match json_ref(h) { Some(j) => out(&crate::json::text(j, false)), None => out(text(h)) }
}
pub extern "C" fn rt_print_strq(h: i64) {
    if json_ref(h).is_some() { rt_print_strh(h); return; }
    out("\""); out(text(h)); out("\"");
}

/// (nombre, puntero, parámetros, retornos); 'i' = i64, 'f' = f64.
pub fn table() -> Vec<(&'static str, *const u8, &'static str, &'static str)> {
    vec![
        ("rt_str_free", rt_str_free as *const u8, "i", ""),
        ("rt_str_clone", rt_str_clone as *const u8, "i", "i"),
        ("rt_str_concat", rt_str_concat as *const u8, "ii", "i"),
        ("rt_str_append", rt_str_append as *const u8, "ii", "i"),
        ("rt_str_concat_int", rt_str_concat_int as *const u8, "ii", "i"),
        ("rt_str_append_int", rt_str_append_int as *const u8, "ii", "i"),
        ("rt_str_cmp", rt_str_cmp as *const u8, "ii", "i"),
        ("rt_str_len", rt_str_len as *const u8, "i", "i"),
        ("rt_str_index", rt_str_index as *const u8, "iii", "i"),
        ("rt_str_substr", rt_str_substr as *const u8, "iii", "i"),
        ("rt_str_upper", rt_str_upper as *const u8, "i", "i"),
        ("rt_str_lower", rt_str_lower as *const u8, "i", "i"),
        ("rt_str_trim", rt_str_trim as *const u8, "i", "i"),
        ("rt_str_find", rt_str_find as *const u8, "ii", "i"),
        ("rt_str_contains", rt_str_contains as *const u8, "ii", "i"),
        ("rt_str_starts", rt_str_starts as *const u8, "ii", "i"),
        ("rt_str_ends", rt_str_ends as *const u8, "ii", "i"),
        ("rt_str_replace", rt_str_replace as *const u8, "iii", "i"),
        ("rt_str_split", rt_str_split as *const u8, "ii", "i"),
        ("rt_str_chars", rt_str_chars as *const u8, "i", "i"),
        ("rt_str_chars_free", rt_str_chars_free as *const u8, "i", ""),
        ("rt_str_join", rt_str_join as *const u8, "ii", "i"),
        ("rt_str_repeat", rt_str_repeat as *const u8, "iii", "i"),
        ("rt_str_chr", rt_str_chr as *const u8, "ii", "i"),
        ("rt_str_ord", rt_str_ord as *const u8, "ii", "i"),
        ("rt_str_from_int", rt_str_from_int as *const u8, "i", "i"),
        ("rt_str_from_float", rt_str_from_float as *const u8, "f", "i"),
        ("rt_str_from_bool", rt_str_from_bool as *const u8, "i", "i"),
        ("rt_str_to_int", rt_str_to_int as *const u8, "ii", "i"),
        ("rt_str_to_float", rt_str_to_float as *const u8, "ii", "f"),
        ("rt_print_strh", rt_print_strh as *const u8, "i", ""),
        ("rt_print_strq", rt_print_strq as *const u8, "i", ""),
    ]
}
