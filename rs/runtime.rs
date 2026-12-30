//== float
fn sb_float(f: f64) -> String {
    if !f.is_finite() { return format!("{}", f); }
    let r: f64 = format!("{:.14e}", f).parse().unwrap_or(f);
    if r == r.trunc() && r.abs() < 1e15 { format!("{:.1}", r) } else { format!("{}", r) }
}

//== show
trait SbShow { fn show(&self) -> String; }
impl SbShow for i64 { fn show(&self) -> String { self.to_string() } }
impl SbShow for bool { fn show(&self) -> String { self.to_string() } }
impl SbShow for f64 { fn show(&self) -> String { sb_float(*self) } }
impl SbShow for String { fn show(&self) -> String { format!("\"{}\"", self) } }
impl<T: SbShow> SbShow for Vec<T> {
    fn show(&self) -> String { format!("[{}]", self.iter().map(|x| x.show()).collect::<Vec<String>>().join(", ")) }
}

//== catint
fn sb_cat_int(a: &str, n: i64) -> String {
    let mut d = [0u8; 20];
    let mut i = d.len();
    let mut u = n.unsigned_abs();
    loop {
        i -= 1;
        d[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 { break; }
    }
    if n < 0 { i -= 1; d[i] = b'-'; }
    let mut s = String::with_capacity(a.len() + d.len() - i);
    s.push_str(a);
    for &c in &d[i..] { s.push(c as char); }
    s
}

//== dict
/// hash rápido para claves cortas (no protege de claves elegidas para colisionar)
#[derive(Default, Clone, Copy)]
struct SbHash(u64);
impl SbHash { fn add(&mut self, w: u64) { self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95); } }
impl std::hash::Hasher for SbHash {
    fn write(&mut self, mut b: &[u8]) {
        while b.len() >= 8 { self.add(u64::from_le_bytes(b[..8].try_into().unwrap())); b = &b[8..]; }
        if b.len() >= 4 { self.add(u32::from_le_bytes(b[..4].try_into().unwrap()) as u64); b = &b[4..]; }
        for &c in b { self.add(c as u64); }
    }
    fn write_u8(&mut self, c: u8) { self.add(c as u64); }
    fn write_u64(&mut self, w: u64) { self.add(w); }
    fn write_i64(&mut self, w: i64) { self.add(w as u64); }
    fn write_usize(&mut self, w: usize) { self.add(w as u64); }
    fn finish(&self) -> u64 { self.0.rotate_left(26) }
}
type SbHashing = std::hash::BuildHasherDefault<SbHash>;

/// diccionario que conserva el orden de inserción
#[derive(Clone)]
struct SbDict<K, V> { keys: Vec<K>, map: std::collections::HashMap<K, V, SbHashing> }
impl<K, V> Default for SbDict<K, V> { fn default() -> Self { SbDict { keys: Vec::new(), map: Default::default() } } }
impl<K: std::hash::Hash + Eq, V: PartialEq> PartialEq for SbDict<K, V> { fn eq(&self, o: &Self) -> bool { self.map == o.map } }
impl<K: std::hash::Hash + Eq + Clone + SbShow, V: Clone> SbDict<K, V> {
    fn new() -> Self { Default::default() }
    fn from(v: Vec<(K, V)>) -> Self { let mut d = Self::new(); for (k, x) in v { d.set(k, x); } d }
    fn set(&mut self, k: K, v: V) { if !self.map.contains_key(&k) { self.keys.push(k.clone()); } self.map.insert(k, v); }
    fn at(&self, k: &K) -> &V { match self.map.get(k) { Some(v) => v, None => panic!("la clave {} no existe en el diccionario", k.show()) } }
    fn at_mut(&mut self, k: &K) -> &mut V { match self.map.get_mut(k) { Some(v) => v, None => panic!("la clave {} no existe en el diccionario", k.show()) } }
    fn has(&self, k: &K) -> bool { self.map.contains_key(k) }
    fn find_mut(&mut self, k: &K) -> Option<&mut V> { self.map.get_mut(k) }
    fn get(&self, k: &K, def: V) -> V { self.map.get(k).cloned().unwrap_or(def) }
    fn remove(&mut self, k: &K) { if self.map.remove(k).is_some() { self.keys.retain(|x| x != k); } }
    fn len(&self) -> usize { self.keys.len() }
    fn keys(&self) -> Vec<K> { self.keys.clone() }
    fn values(&self) -> Vec<V> { self.keys.iter().map(|k| self.map[k].clone()).collect() }
}
impl<K: std::hash::Hash + Eq + Clone + SbShow, V: Clone + SbShow> SbShow for SbDict<K, V> {
    fn show(&self) -> String { format!("{{{}}}", self.keys.iter().map(|k| format!("{}: {}", k.show(), self.map[k].show())).collect::<Vec<String>>().join(", ")) }
}

//== err
enum SbFlow<R> { Next, Ret(R), Break, Cont }
/// mensaje de un error, con las mismas palabras que spk
fn sb_msg(e: Box<dyn std::any::Any + Send>) -> String {
    let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
    if m == "attempt to divide by zero" || m == "attempt to calculate the remainder with a divisor of zero" { return "división por cero".into(); }
    if m.starts_with("attempt to") && m.ends_with("with overflow") { return "desbordamiento de int".into(); }
    if let Some(r) = m.strip_prefix("index out of bounds: the len is ") {
        if let Some((len, i)) = r.split_once(" but the index is ") {
            return format!("índice {} fuera de rango (len {})", i.parse::<u64>().map(|x| x as i64).unwrap_or(0), len);
        }
    }
    m
}
fn sb_err_fail(m: &str) { std::panic::panic_any(m.to_string()) }

//== conv
fn sb_int(s: &str) -> i64 { s.trim().parse().unwrap_or_else(|_| panic!("'{}' no es un int", s)) }
fn sb_to_float(s: &str) -> f64 { s.trim().parse().unwrap_or_else(|_| panic!("'{}' no es un float", s)) }
fn sb_chr(n: i64) -> String {
    u32::try_from(n).ok().and_then(char::from_u32).unwrap_or_else(|| panic!("chr: {} no es un carácter Unicode válido", n)).to_string()
}
fn sb_ord(s: &str) -> i64 { s.chars().next().expect("ord: el string está vacío") as i64 }
fn sb_char_at(s: &str, i: i64) -> String {
    usize::try_from(i).ok().and_then(|k| s.chars().nth(k)).unwrap_or_else(|| panic!("índice {} fuera de rango (len {})", i, s.chars().count())).to_string()
}

//== input
fn sb_input(prompt: &str) -> String {
    use std::io::Write;
    print!("{}", prompt);
    let _ = std::io::stdout().flush();
    let mut l = String::new();
    let _ = std::io::stdin().read_line(&mut l);
    l.trim_end_matches(|c| c == '\r' || c == '\n').to_string()
}

//== random
fn sb_random(n: i64) -> i64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static RNG: AtomicU64 = AtomicU64::new(0);
    let mut x = RNG.load(Ordering::Relaxed);
    if x == 0 { x = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64 | 1; }
    x ^= x << 13; x ^= x >> 7; x ^= x << 17;
    RNG.store(x, Ordering::Relaxed);
    (x % n.max(1) as u64) as i64
}

//== text
fn sb_chars_before(s: &str, byte: usize) -> i64 { s[..byte].chars().count() as i64 }
fn sb_pad(s: &str, w: i64, ch: &str, left: bool, center: bool) -> String {
    let n = s.chars().count() as i64;
    let c = ch.chars().next().unwrap_or(' ');
    if w <= n { return s.to_string(); }
    let total = (w - n) as usize;
    let (l, r) = if center { (total / 2, total - total / 2) } else if left { (total, 0) } else { (0, total) };
    format!("{}{}{}", c.to_string().repeat(l), s, c.to_string().repeat(r))
}
fn sb_text_pad_left(s: &str, w: i64, c: &str) -> String { sb_pad(s, w, c, true, false) }
fn sb_text_pad_right(s: &str, w: i64, c: &str) -> String { sb_pad(s, w, c, false, false) }
fn sb_text_center(s: &str, w: i64, c: &str) -> String { sb_pad(s, w, c, false, true) }
fn sb_text_trim_left(s: &str) -> String { s.trim_start().to_string() }
fn sb_text_trim_right(s: &str) -> String { s.trim_end().to_string() }
fn sb_text_reverse(s: &str) -> String { s.chars().rev().collect() }
fn sb_text_count(s: &str, sub: &str) -> i64 { if sub.is_empty() { 0 } else { s.matches(sub).count() as i64 } }
fn sb_text_index_of(s: &str, sub: &str, from: i64) -> i64 {
    let skip: usize = s.chars().take(from.max(0) as usize).map(|c| c.len_utf8()).sum();
    match s[skip.min(s.len())..].find(sub) { Some(o) => sb_chars_before(s, skip + o), None => -1 }
}
fn sb_text_last_index_of(s: &str, sub: &str) -> i64 { match s.rfind(sub) { Some(o) => sb_chars_before(s, o), None => -1 } }
fn sb_text_lines(s: &str) -> Vec<String> { s.lines().map(|l| l.to_string()).collect() }
fn sb_text_words(s: &str) -> Vec<String> { s.split_whitespace().map(|l| l.to_string()).collect() }
fn sb_text_capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() { Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(), None => String::new() }
}
fn sb_text_title(s: &str) -> String {
    let mut out = String::new();
    let mut start = true;
    for c in s.chars() {
        if c.is_alphanumeric() { if start { out.extend(c.to_uppercase()); } else { out.extend(c.to_lowercase()); } start = false; }
        else { out.push(c); start = true; }
    }
    out
}
fn sb_text_is_int(s: &str) -> bool { s.trim().parse::<i64>().is_ok() }
fn sb_text_is_float(s: &str) -> bool { s.trim().parse::<f64>().map_or(false, |f| f.is_finite()) }
fn sb_text_is_blank(s: &str) -> bool { s.trim().is_empty() }
fn sb_text_is_alpha(s: &str) -> bool { !s.is_empty() && s.chars().all(|c| c.is_alphabetic()) }
fn sb_text_is_digit(s: &str) -> bool { !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) }
fn sb_text_left(s: &str, n: i64) -> String { s.chars().take(n.max(0) as usize).collect() }
fn sb_text_right(s: &str, n: i64) -> String { let l = s.chars().count(); s.chars().skip(l.saturating_sub(n.max(0) as usize)).collect() }
fn sb_text_strip_prefix(s: &str, p: &str) -> String { s.strip_prefix(p).unwrap_or(s).to_string() }
fn sb_text_strip_suffix(s: &str, p: &str) -> String { s.strip_suffix(p).unwrap_or(s).to_string() }
fn sb_text_replace_first(s: &str, f: &str, t: &str) -> String { if f.is_empty() { s.to_string() } else { s.replacen(f, t, 1) } }
fn sb_text_fixed(x: f64, d: i64) -> String { format!("{:.*}", d.max(0).min(30) as usize, x) }
fn sb_text_hex(n: i64) -> String { format!("{:x}", n) }
fn sb_text_bin(n: i64) -> String { format!("{:b}", n) }
fn sb_text_from_hex(s: &str) -> i64 { i64::from_str_radix(s.trim().trim_start_matches("0x"), 16).unwrap_or_else(|_| panic!("'{}' no es un número hexadecimal", s)) }
fn sb_text_from_bin(s: &str) -> i64 { i64::from_str_radix(s.trim().trim_start_matches("0b"), 2).unwrap_or_else(|_| panic!("'{}' no es un número binario", s)) }
const SB_B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn sb_text_base64(s: &str) -> String {
    let mut o = String::new();
    for c in s.as_bytes().chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(SB_B64[(n >> 18) as usize & 63] as char);
        o.push(SB_B64[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { SB_B64[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { SB_B64[n as usize & 63] as char } else { '=' });
    }
    o
}
fn sb_text_from_base64(s: &str) -> String {
    let mut out = vec![];
    let mut buf = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        if c == b'=' || c.is_ascii_whitespace() { continue; }
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63,
            _ => panic!("base64 no válido (carácter '{}')", c as char) } as u32;
        buf = buf << 6 | v;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((buf >> bits) as u8); buf &= (1 << bits) - 1; }
    }
    String::from_utf8_lossy(&out).into_owned()
}
fn sb_text_format(f: &str, args: &Vec<String>) -> String {
    let mut out = String::new();
    let mut it = args.iter();
    let cs: Vec<char> = f.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '{' && cs.get(i + 1) == Some(&'}') {
            match it.next() { Some(s) => out.push_str(s), None => panic!("text.format: faltan argumentos para los {{}}") }
            i += 2;
        } else if cs[i] == '{' && cs.get(i + 1) == Some(&'{') { out.push('{'); i += 2; }
        else if cs[i] == '}' && cs.get(i + 1) == Some(&'}') { out.push('}'); i += 2; }
        else { out.push(cs[i]); i += 1; }
    }
    out
}

//== re
fn sb_rx(p: &str) -> regex::Regex {
    regex::Regex::new(p).unwrap_or_else(|e| { let m = e.to_string(); panic!("expresión regular no válida '{}': {}", p, m.lines().last().unwrap_or("").trim()) })
}
fn sb_re_is_match(p: &str, s: &str) -> bool { sb_rx(p).is_match(s) }
fn sb_re_pos(p: &str, s: &str) -> i64 { match sb_rx(p).find(s) { Some(m) => s[..m.start()].chars().count() as i64, None => -1 } }
fn sb_re_find(p: &str, s: &str) -> String { sb_rx(p).find(s).map_or(String::new(), |m| m.as_str().to_string()) }
fn sb_re_groups(p: &str, s: &str) -> Vec<String> {
    match sb_rx(p).captures(s) { Some(c) => c.iter().map(|m| m.map_or(String::new(), |m| m.as_str().to_string())).collect(), None => vec![] }
}
fn sb_re_find_all(p: &str, s: &str) -> Vec<String> { sb_rx(p).find_iter(s).map(|m| m.as_str().to_string()).collect() }
fn sb_re_replace(p: &str, s: &str, r: &str) -> String { sb_rx(p).replace_all(s, r).into_owned() }
fn sb_re_replace_first(p: &str, s: &str, r: &str) -> String { sb_rx(p).replace(s, r).into_owned() }
fn sb_re_split(p: &str, s: &str) -> Vec<String> { sb_rx(p).split(s).map(|x| x.to_string()).collect() }
fn sb_re_escape(s: &str) -> String { regex::escape(s) }

//== fs
fn sb_io<T>(r: std::io::Result<T>, what: &str, p: &str) -> T {
    r.unwrap_or_else(|e| {
        let why = match e.kind() {
            std::io::ErrorKind::NotFound => "no existe".to_string(),
            std::io::ErrorKind::PermissionDenied => "sin permiso".to_string(),
            _ => e.to_string(),
        };
        panic!("no puedo {} '{}': {}", what, p, why)
    })
}
fn sb_fs_read(p: &str) -> String { String::from_utf8_lossy(&sb_io(std::fs::read(p), "leer", p)).into_owned() }
fn sb_fs_write(p: &str, t: &str) { sb_io(std::fs::write(p, t.as_bytes()), "escribir", p) }
fn sb_fs_append(p: &str, t: &str) {
    use std::io::Write;
    let mut f = sb_io(std::fs::OpenOptions::new().create(true).append(true).open(p), "escribir", p);
    sb_io(f.write_all(t.as_bytes()), "escribir", p)
}
fn sb_fs_exists(p: &str) -> bool { std::path::Path::new(p).exists() }
fn sb_fs_is_dir(p: &str) -> bool { std::path::Path::new(p).is_dir() }
fn sb_fs_size(p: &str) -> i64 { sb_io(std::fs::metadata(p), "leer", p).len() as i64 }
fn sb_fs_remove(p: &str) {
    let path = std::path::Path::new(p);
    sb_io(if path.is_dir() { std::fs::remove_dir(path) } else { std::fs::remove_file(path) }, "borrar", p)
}
fn sb_fs_mkdir(p: &str) { sb_io(std::fs::create_dir_all(p), "crear la carpeta", p) }
fn sb_fs_lines(p: &str) -> Vec<String> { sb_fs_read(p).lines().map(|l| l.to_string()).collect() }
fn sb_fs_list(p: &str) -> Vec<String> {
    let mut v: Vec<String> = sb_io(std::fs::read_dir(p), "listar", p).filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}
fn sb_fs_read_bytes(p: &str, from: i64, n: i64) -> Vec<i64> {
    use std::io::{Read, Seek, SeekFrom};
    if from < 0 || n < 0 { panic!("fs.read_bytes: inicio y cuantos no pueden ser negativos"); }
    let mut f = sb_io(std::fs::File::open(p), "leer", p);
    sb_io(f.seek(SeekFrom::Start(from as u64)), "leer", p);
    let mut buf = Vec::new();
    sb_io(f.take(n as u64).read_to_end(&mut buf), "leer", p);
    buf.into_iter().map(|b| b as i64).collect()
}
fn sb_fs_write_bytes(p: &str, v: &Vec<i64>) {
    let b: Vec<u8> = v.iter().map(|x| (*x).max(0).min(255) as u8).collect();
    sb_io(std::fs::write(p, b), "escribir", p)
}

//== os
fn sb_os_args() -> Vec<String> { std::env::args().skip(1).collect() }
fn sb_os_env(n: &str) -> String { std::env::var(n).unwrap_or_default() }
fn sb_os_has_env(n: &str) -> bool { std::env::var_os(n).is_some() }
fn sb_os_set_env(n: &str, v: &str) { std::env::set_var(n, v) }
fn sb_os_platform() -> String { std::env::consts::OS.to_string() }
fn sb_os_cwd() -> String { std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default() }
fn sb_os_chdir(p: &str) { if let Err(e) = std::env::set_current_dir(p) { panic!("no puedo cambiar a '{}': {}", p, e) } }
fn sb_os_exit(c: i64) { std::process::exit(c as i32) }
fn sb_shell(cmd: &str) -> std::process::Command {
    let mut c = std::process::Command::new(if cfg!(windows) { "cmd" } else { "sh" });
    c.arg(if cfg!(windows) { "/C" } else { "-c" }).arg(cmd);
    c
}
fn sb_os_run(cmd: &str) -> i64 { sb_shell(cmd).status().map(|s| s.code().unwrap_or(-1) as i64).unwrap_or_else(|e| panic!("no puedo ejecutar '{}': {}", cmd, e)) }
fn sb_os_output(cmd: &str) -> String {
    let o = sb_shell(cmd).output().unwrap_or_else(|e| panic!("no puedo ejecutar '{}': {}", cmd, e));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

//== time
fn sb_secs() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() }
fn sb_time_now() -> f64 { sb_secs() }
fn sb_time_millis() -> i64 { (sb_secs() * 1000.0) as i64 }
fn sb_time_clock() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}
fn sb_time_sleep(s: f64) { if s > 0.0 { std::thread::sleep(std::time::Duration::from_secs_f64(s)) } }

//== chrono
fn sb_parts<T: chrono::TimeZone>(d: chrono::DateTime<T>) -> Vec<i64> {
    use chrono::{Datelike, Timelike};
    vec![d.year() as i64, d.month() as i64, d.day() as i64, d.hour() as i64, d.minute() as i64, d.second() as i64, d.weekday().number_from_monday() as i64]
}
fn sb_utc(t: f64) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp_millis((t * 1000.0).floor() as i64).unwrap_or_else(|| panic!("time: instante no válido"))
}
fn sb_time_utc(t: f64) -> Vec<i64> { sb_parts(sb_utc(t)) }
fn sb_time_local(t: f64) -> Vec<i64> { sb_parts(sb_utc(t).with_timezone(&chrono::Local)) }
fn sb_time_format_utc(t: f64, f: &str) -> String { sb_utc(t).format(f).to_string() }
fn sb_time_format(t: f64, f: &str) -> String { sb_utc(t).with_timezone(&chrono::Local).format(f).to_string() }
fn sb_naive(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> chrono::NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(y as i32, mo as u32, d as u32).and_then(|x| x.and_hms_opt(h as u32, mi as u32, s as u32))
        .unwrap_or_else(|| panic!("time: fecha no válida"))
}
fn sb_time_make_utc(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> f64 { sb_naive(y, mo, d, h, mi, s).and_utc().timestamp() as f64 }
fn sb_time_make(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> f64 {
    sb_naive(y, mo, d, h, mi, s).and_local_timezone(chrono::Local).earliest().map(|x| x.timestamp() as f64).unwrap_or_else(|| panic!("time: fecha no válida"))
}

//== jsonfn
type SbJ = std::rc::Rc<JV>;
impl Default for JV { fn default() -> Self { JV::Null } }
impl SbShow for SbJ { fn show(&self) -> String { text(self, false) } }
trait SbToJson { fn to_j(&self) -> JV; }
impl SbToJson for i64 { fn to_j(&self) -> JV { JV::Int(*self) } }
impl SbToJson for f64 { fn to_j(&self) -> JV { if !self.is_finite() { panic!("json: NaN e infinito no existen en JSON"); } JV::Float(*self) } }
impl SbToJson for bool { fn to_j(&self) -> JV { JV::Bool(*self) } }
impl SbToJson for String { fn to_j(&self) -> JV { JV::Str(self.clone()) } }
impl SbToJson for SbJ { fn to_j(&self) -> JV { (**self).clone() } }
impl<T: SbToJson> SbToJson for Vec<T> { fn to_j(&self) -> JV { JV::Arr(self.iter().map(|x| SbJ::new(x.to_j())).collect()) } }
fn sb_js(v: JV) -> SbJ { SbJ::new(v) }
fn sb_json_parse(t: &str) -> SbJ { sb_js(parse(t).unwrap_or_else(|e| panic!("{}", e))) }
fn sb_json_encode<T: SbToJson>(x: &T) -> String { text(&x.to_j(), false) }
fn sb_json_pretty<T: SbToJson>(x: &T) -> String { text(&x.to_j(), true) }
fn sb_json_of<T: SbToJson>(x: &T) -> SbJ { sb_js(x.to_j()) }
fn sb_json_kind(j: &SbJ) -> String { j.kind().to_string() }
fn sb_json_len(j: &SbJ) -> i64 {
    (match &**j { JV::Arr(v) => v.len(), JV::Obj(o) => o.len(), JV::Str(s) => s.chars().count(), o => panic!("json.len: un {} no tiene longitud", o.kind()) }) as i64
}
fn sb_json_keys(j: &SbJ) -> Vec<String> {
    match &**j { JV::Obj(o) => o.iter().map(|(k, _)| k.clone()).collect(), o => panic!("json.keys: se esperaba un object y es un {}", o.kind()) }
}
fn sb_json_items(j: &SbJ) -> Vec<SbJ> {
    match &**j { JV::Arr(v) => v.clone(), JV::Obj(o) => o.iter().map(|(_, x)| x.clone()).collect(), o => panic!("json.items: se esperaba un array u object y es un {}", o.kind()) }
}
fn sb_json_has(j: &SbJ, k: &str) -> bool { j.get(k).is_some() }
fn sb_json_get(j: &SbJ, k: &str) -> SbJ { j.get(k).cloned().unwrap_or_else(|| sb_js(JV::Null)) }
fn sb_json_to_str(j: &SbJ) -> String { match &**j { JV::Str(s) => s.clone(), o => text(o, false) } }
fn sb_json_to_int(j: &SbJ) -> i64 {
    match &**j {
        JV::Int(i) => *i,
        JV::Float(f) if *f == f.trunc() && f.abs() < 9.2e18 => *f as i64,
        JV::Float(_) => panic!("json.to_int: no es un entero (tiene decimales)"),
        o => panic!("json.to_int: no es un entero (es un {})", o.kind()),
    }
}
fn sb_json_to_float(j: &SbJ) -> f64 { match &**j { JV::Int(i) => *i as f64, JV::Float(f) => *f, o => panic!("json.to_float: no es un número (es un {})", o.kind()) } }
fn sb_json_to_bool(j: &SbJ) -> bool { match &**j { JV::Bool(b) => *b, o => panic!("json.to_bool: no es un bool (es un {})", o.kind()) } }
fn sb_json_set(j: &SbJ, k: &str, v: &SbJ) -> SbJ {
    let mut o = match &**j { JV::Obj(o) => o.clone(), JV::Null => vec![], x => panic!("json.set: se esperaba un object y es un {}", x.kind()) };
    match o.iter_mut().find(|(n, _)| n == k) { Some(e) => e.1 = v.clone(), None => o.push((k.to_string(), v.clone())) }
    sb_js(JV::Obj(o))
}
fn sb_json_push(j: &SbJ, v: &SbJ) -> SbJ {
    let mut a = match &**j { JV::Arr(a) => a.clone(), JV::Null => vec![], x => panic!("json.push: se esperaba un array y es un {}", x.kind()) };
    a.push(v.clone());
    sb_js(JV::Arr(a))
}
fn sb_json_read(p: &str) -> SbJ {
    let b = std::fs::read(p).unwrap_or_else(|e| panic!("no puedo leer '{}': {}", p, e));
    sb_js(parse(&String::from_utf8_lossy(&b)).unwrap_or_else(|m| panic!("{}: {}", p, m)))
}
fn sb_json_write<T: SbToJson>(p: &str, x: &T) {
    let mut t = text(&x.to_j(), true);
    t.push('\n');
    if let Err(e) = std::fs::write(p, t) { panic!("no puedo escribir '{}': {}", p, e) }
}
/// `j["clave"]` y `j[0]`
fn sb_jkey(j: &SbJ, k: &str) -> SbJ {
    if !matches!(&**j, JV::Obj(_)) { panic!("un {} JSON no se puede indexar con un texto", j.kind()); }
    j.get(k).cloned().unwrap_or_else(|| panic!("la clave \"{}\" no existe en el objeto JSON", k))
}
fn sb_jidx(j: &SbJ, i: i64) -> SbJ {
    match &**j {
        JV::Arr(a) => a.get(i as usize).cloned().unwrap_or_else(|| panic!("índice {} fuera de rango (len {})", i, a.len())),
        o => panic!("un {} JSON no se puede indexar con un número", o.kind()),
    }
}

//== xmlfn
fn sb_xml_parse(t: &str) -> SbJ { sb_js(sbx::parse(t).unwrap_or_else(|e| panic!("{}", e))) }
fn sb_xml_read(p: &str) -> SbJ {
    let b = std::fs::read(p).unwrap_or_else(|e| panic!("no puedo leer '{}': {}", p, e));
    sb_js(sbx::parse(&String::from_utf8_lossy(&b)).unwrap_or_else(|m| panic!("{}: {}", p, m)))
}
fn sb_xml_encode(j: &SbJ) -> String { sbx::encode(j, false).unwrap_or_else(|e| panic!("{}", e)) }
fn sb_xml_pretty(j: &SbJ) -> String { sbx::encode(j, true).unwrap_or_else(|e| panic!("{}", e)) }
fn sb_xml_write(p: &str, j: &SbJ) { if let Err(e) = std::fs::write(p, sb_xml_pretty(j)) { panic!("no puedo escribir '{}': {}", p, e) } }
