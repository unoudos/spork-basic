//! `text` (utilidades de texto) y `re` (expresiones regulares).

use crate::interp::Value;
use regex::Regex;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn st(s: String) -> Value { Value::Str(Rc::new(s)) }
fn strs(v: Vec<String>) -> Value { Value::Arr(Rc::new(v.into_iter().map(st).collect())) }

thread_local! { static CACHE: RefCell<HashMap<String, Regex>> = RefCell::new(HashMap::new()); }

pub fn reset() { CACHE.with(|c| c.borrow_mut().clear()); }

fn rx(p: &str) -> Result<Regex, String> {
    CACHE.with(|c| {
        if let Some(r) = c.borrow().get(p) { return Ok(r.clone()); }
        let r = Regex::new(p).map_err(|e| {
            let m = e.to_string();
            let first = m.lines().last().unwrap_or(&m).trim().to_string();
            format!("expresión regular no válida '{}': {}", p, first)
        })?;
        let mut c = c.borrow_mut();
        if c.len() > 256 { c.clear(); }
        c.insert(p.to_string(), r.clone());
        Ok(r)
    })
}

fn char_pos(s: &str, byte: usize) -> i64 { s[..byte].chars().count() as i64 }

fn pad(s: &str, w: i64, ch: &str, left: bool, center: bool) -> String {
    let n = s.chars().count() as i64;
    let c = ch.chars().next().unwrap_or(' ');
    if w <= n { return s.to_string(); }
    let total = (w - n) as usize;
    let (l, r) = if center { (total / 2, total - total / 2) } else if left { (total, 0) } else { (0, total) };
    format!("{}{}{}", c.to_string().repeat(l), s, c.to_string().repeat(r))
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64enc(b: &[u8]) -> String {
    let mut o = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(B64[(n >> 18) as usize & 63] as char);
        o.push(B64[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    o
}

fn b64dec(s: &str) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    let mut buf = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        if c == b'=' || c.is_ascii_whitespace() { continue; }
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63,
            _ => return Err(format!("base64 no válido (carácter '{}')", c as char)) } as u32;
        buf = buf << 6 | v;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((buf >> bits) as u8); buf &= (1 << bits) - 1; }
    }
    Ok(out)
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    Ok(match (name, a) {
        // ---- text ----
        ("text.pad_left", [Str(s), Int(w), Str(c)]) => st(pad(s, *w, c, true, false)),
        ("text.pad_right", [Str(s), Int(w), Str(c)]) => st(pad(s, *w, c, false, false)),
        ("text.center", [Str(s), Int(w), Str(c)]) => st(pad(s, *w, c, false, true)),
        ("text.trim_left", [Str(s)]) => st(s.trim_start().to_string()),
        ("text.trim_right", [Str(s)]) => st(s.trim_end().to_string()),
        ("text.reverse", [Str(s)]) => st(s.chars().rev().collect()),
        ("text.count", [Str(s), Str(sub)]) => Int(if sub.is_empty() { 0 } else { s.matches(sub.as_str()).count() as i64 }),
        ("text.index_of", [Str(s), Str(sub), Int(from)]) => {
            let skip: usize = s.chars().take((*from).max(0) as usize).map(|c| c.len_utf8()).sum();
            Int(match s[skip.min(s.len())..].find(sub.as_str()) { Some(o) => char_pos(s, skip + o), None => -1 })
        }
        ("text.last_index_of", [Str(s), Str(sub)]) => Int(match s.rfind(sub.as_str()) { Some(o) => char_pos(s, o), None => -1 }),
        ("text.lines", [Str(s)]) => strs(s.lines().map(|l| l.to_string()).collect()),
        ("text.words", [Str(s)]) => strs(s.split_whitespace().map(|l| l.to_string()).collect()),
        ("text.capitalize", [Str(s)]) => {
            let mut c = s.chars();
            st(match c.next() { Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(), None => String::new() })
        }
        ("text.title", [Str(s)]) => {
            let mut out = String::new();
            let mut start = true;
            for c in s.chars() {
                if c.is_alphanumeric() { if start { out.extend(c.to_uppercase()); } else { out.extend(c.to_lowercase()); } start = false; } else { out.push(c); start = true; }
            }
            st(out)
        }
        ("text.is_int", [Str(s)]) => Bool(s.trim().parse::<i64>().is_ok()),
        ("text.is_float", [Str(s)]) => Bool(s.trim().parse::<f64>().map_or(false, |f| f.is_finite())),
        ("text.is_blank", [Str(s)]) => Bool(s.trim().is_empty()),
        ("text.is_alpha", [Str(s)]) => Bool(!s.is_empty() && s.chars().all(|c| c.is_alphabetic())),
        ("text.is_digit", [Str(s)]) => Bool(!s.is_empty() && s.chars().all(|c| c.is_ascii_digit())),
        ("text.left", [Str(s), Int(n)]) => st(s.chars().take((*n).max(0) as usize).collect()),
        ("text.right", [Str(s), Int(n)]) => { let l = s.chars().count(); st(s.chars().skip(l.saturating_sub((*n).max(0) as usize)).collect()) }
        ("text.strip_prefix", [Str(s), Str(p)]) => st(s.strip_prefix(p.as_str()).unwrap_or(s).to_string()),
        ("text.strip_suffix", [Str(s), Str(p)]) => st(s.strip_suffix(p.as_str()).unwrap_or(s).to_string()),
        ("text.replace_first", [Str(s), Str(f), Str(t)]) => st(if f.is_empty() { s.to_string() } else { s.replacen(f.as_str(), t, 1) }),
        ("text.fixed", [Float(x), Int(d)]) => st(format!("{:.*}", (*d).clamp(0, 30) as usize, x)),
        ("text.hex", [Int(n)]) => st(format!("{:x}", n)),
        ("text.bin", [Int(n)]) => st(format!("{:b}", n)),
        ("text.from_hex", [Str(s)]) => Int(i64::from_str_radix(s.trim().trim_start_matches("0x"), 16).map_err(|_| format!("'{}' no es un número hexadecimal", s))?),
        ("text.from_bin", [Str(s)]) => Int(i64::from_str_radix(s.trim().trim_start_matches("0b"), 2).map_err(|_| format!("'{}' no es un número binario", s))?),
        ("text.base64", [Str(s)]) => st(b64enc(s.as_bytes())),
        ("text.from_base64", [Str(s)]) => st(String::from_utf8_lossy(&b64dec(s)?).into_owned()),
        ("text.format", [Str(f), Arr(args)]) => {
            let mut out = String::new();
            let mut it = args.iter();
            let cs: Vec<char> = f.chars().collect();
            let mut i = 0;
            while i < cs.len() {
                if cs[i] == '{' && cs.get(i + 1) == Some(&'}') {
                    match it.next() { Some(Str(s)) => out.push_str(s), _ => return Err("text.format: faltan argumentos para los {}".into()) }
                    i += 2;
                } else if cs[i] == '{' && cs.get(i + 1) == Some(&'{') { out.push('{'); i += 2; }
                else if cs[i] == '}' && cs.get(i + 1) == Some(&'}') { out.push('}'); i += 2; }
                else { out.push(cs[i]); i += 1; }
            }
            st(out)
        }
        // ---- re ----
        ("re.is_match", [Str(p), Str(s)]) => Bool(rx(p)?.is_match(s)),
        ("re.pos", [Str(p), Str(s)]) => Int(match rx(p)?.find(s) { Some(m) => char_pos(s, m.start()), None => -1 }),
        ("re.find", [Str(p), Str(s)]) => st(rx(p)?.find(s).map_or(String::new(), |m| m.as_str().to_string())),
        ("re.groups", [Str(p), Str(s)]) => match rx(p)?.captures(s) {
            Some(c) => strs(c.iter().map(|m| m.map_or(String::new(), |m| m.as_str().to_string())).collect()),
            None => strs(vec![]),
        },
        ("re.find_all", [Str(p), Str(s)]) => strs(rx(p)?.find_iter(s).map(|m| m.as_str().to_string()).collect()),
        ("re.replace", [Str(p), Str(s), Str(r)]) => st(rx(p)?.replace_all(s, r.as_str()).into_owned()),
        ("re.replace_first", [Str(p), Str(s), Str(r)]) => st(rx(p)?.replace(s, r.as_str()).into_owned()),
        ("re.split", [Str(p), Str(s)]) => strs(rx(p)?.split(s).map(|x| x.to_string()).collect()),
        ("re.escape", [Str(s)]) => st(regex::escape(s)),
        _ => return Err("llamada a función nativa no válida".into()),
    })
}
