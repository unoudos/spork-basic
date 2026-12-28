//! JSON: árbol inmutable (`JV`) que comparten los valores del intérprete, con lector y escritor propios
//! (sin dependencias; conserva el orden de las claves y distingue int de float).
//!
//! Las funciones `json.*` de `lib/web/json.sb` llegan aquí desde `native::call`.

use crate::interp::Value;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum JV { Null, Bool(bool), Int(i64), Float(f64), Str(String), Arr(Vec<Rc<JV>>), Obj(Vec<(String, Rc<JV>)>) }

// `==`: en un object no cuenta el orden de las claves (sí se conserva al recorrer y al escribir) y 1 == 1.0
impl PartialEq for JV {
    fn eq(&self, o: &JV) -> bool {
        match (self, o) {
            (JV::Null, JV::Null) => true,
            (JV::Bool(a), JV::Bool(b)) => a == b,
            (JV::Int(a), JV::Int(b)) => a == b,
            (JV::Float(a), JV::Float(b)) => a == b,
            // 1 y 1.0 son el mismo número; comparación exacta (sin pasar el int a float)
            (JV::Int(i), JV::Float(f)) | (JV::Float(f), JV::Int(i)) =>
                *f == f.trunc() && *f >= -9.223372036854775808e18 && *f < 9.223372036854775808e18 && *f as i64 == *i,
            (JV::Str(a), JV::Str(b)) => a == b,
            (JV::Arr(a), JV::Arr(b)) => a == b,
            (JV::Obj(a), JV::Obj(b)) => {
                if a.len() != b.len() { return false; }
                // casi siempre vienen en el mismo orden; el índice solo se monta si no
                let n = a.iter().zip(b.iter()).take_while(|(x, y)| x.0 == y.0 && x.1 == y.1).count();
                if n == a.len() { return true; }
                let rest: std::collections::HashMap<&str, &Rc<JV>> = b[n..].iter().map(|(k, v)| (k.as_str(), v)).collect();
                a[n..].iter().all(|(k, v)| rest.get(k.as_str()).map_or(false, |w| *w == v))
            }
            _ => false,
        }
    }
}

impl JV {
    pub fn kind(&self) -> &'static str {
        match self {
            JV::Null => "null", JV::Bool(_) => "bool", JV::Int(_) | JV::Float(_) => "number",
            JV::Str(_) => "string", JV::Arr(_) => "array", JV::Obj(_) => "object",
        }
    }
    pub fn get(&self, k: &str) -> Option<&Rc<JV>> {
        match self { JV::Obj(o) => o.iter().find(|(n, _)| n == k).map(|(_, v)| v), _ => None }
    }
}

// ---------- lectura ----------

struct P<'a> { s: &'a [u8], i: usize, depth: usize }

impl<'a> P<'a> {
    fn pos(&self) -> (usize, usize) {
        let mut line = 1;
        let mut col = 1;
        for &c in &self.s[..self.i.min(self.s.len())] { if c == b'\n' { line += 1; col = 1; } else if c & 0xC0 != 0x80 { col += 1; } }
        (line, col)
    }
    fn err<T>(&self, msg: &str) -> Result<T, String> {
        let (l, c) = self.pos();
        Err(format!("JSON no válido (texto: línea {}, columna {}): {}", l, c, msg))
    }
    fn ws(&mut self) { while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') { self.i += 1; } }
    fn lit(&mut self, w: &str, v: JV) -> Result<JV, String> {
        if self.s[self.i..].starts_with(w.as_bytes()) { self.i += w.len(); Ok(v) } else { self.err("valor no reconocido") }
    }
    fn val(&mut self) -> Result<JV, String> {
        self.ws();
        if self.i >= self.s.len() { return self.err("el texto termina antes de tiempo"); }
        match self.s[self.i] {
            b'n' => self.lit("null", JV::Null),
            b't' => self.lit("true", JV::Bool(true)),
            b'f' => self.lit("false", JV::Bool(false)),
            b'"' => Ok(JV::Str(self.string()?)),
            b'[' => {
                self.depth += 1;
                if self.depth > 512 { return self.err("demasiado anidado"); }
                self.i += 1;
                let mut v = vec![];
                self.ws();
                if self.i < self.s.len() && self.s[self.i] == b']' { self.i += 1; self.depth -= 1; return Ok(JV::Arr(v)); }
                loop {
                    v.push(Rc::new(self.val()?));
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => { self.i += 1; break; }
                        _ => return self.err("se esperaba ',' o ']'"),
                    }
                }
                self.depth -= 1;
                Ok(JV::Arr(v))
            }
            b'{' => {
                self.depth += 1;
                if self.depth > 512 { return self.err("demasiado anidado"); }
                self.i += 1;
                let mut o: Vec<(String, Rc<JV>)> = vec![];
                self.ws();
                if self.i < self.s.len() && self.s[self.i] == b'}' { self.i += 1; self.depth -= 1; return Ok(JV::Obj(o)); }
                loop {
                    self.ws();
                    if self.s.get(self.i) != Some(&b'"') { return self.err("se esperaba el nombre de una clave entre comillas"); }
                    let k = self.string()?;
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') { return self.err("se esperaba ':'"); }
                    self.i += 1;
                    let v = Rc::new(self.val()?);
                    match o.iter_mut().find(|(n, _)| *n == k) { Some(e) => e.1 = v, None => o.push((k, v)) }
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => { self.i += 1; break; }
                        _ => return self.err("se esperaba ',' o '}'"),
                    }
                }
                self.depth -= 1;
                Ok(JV::Obj(o))
            }
            b'-' | b'0'..=b'9' => self.num(),
            _ => self.err("valor no reconocido"),
        }
    }
    fn num(&mut self) -> Result<JV, String> {
        let st = self.i;
        let mut float = false;
        if self.s[self.i] == b'-' { self.i += 1; }
        while self.i < self.s.len() {
            match self.s[self.i] {
                b'0'..=b'9' => {}
                b'.' | b'e' | b'E' | b'+' | b'-' => float = true,
                _ => break,
            }
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.s[st..self.i]).unwrap_or("");
        if !float { if let Ok(n) = t.parse::<i64>() { return Ok(JV::Int(n)); } }
        match t.parse::<f64>() { Ok(f) if f.is_finite() => Ok(JV::Float(f)), _ => { self.i = st; self.err("número no válido") } }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.i + 4 > self.s.len() { return self.err("secuencia \\u incompleta"); }
        let t = std::str::from_utf8(&self.s[self.i..self.i + 4]).unwrap_or("");
        let n = u32::from_str_radix(t, 16).or_else(|_| self.err("secuencia \\u no válida"))?;
        self.i += 4;
        Ok(n)
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out: Vec<u8> = vec![];
        loop {
            let Some(&c) = self.s.get(self.i) else { return self.err("texto sin cerrar (falta '\"')") };
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let Some(&e) = self.s.get(self.i) else { return self.err("texto sin cerrar") };
                    self.i += 1;
                    let ch = match e {
                        b'"' => '"', b'\\' => '\\', b'/' => '/', b'b' => '\u{8}', b'f' => '\u{c}',
                        b'n' => '\n', b'r' => '\r', b't' => '\t',
                        b'u' => {
                            let mut n = self.hex4()?;
                            if (0xD800..0xDC00).contains(&n) && self.s[self.i..].starts_with(b"\\u") {
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xDC00..0xE000).contains(&lo) { n = 0x10000 + ((n - 0xD800) << 10) + (lo - 0xDC00); }
                            }
                            char::from_u32(n).unwrap_or('\u{FFFD}')
                        }
                        _ => return self.err("escape no válido en el texto"),
                    };
                    let mut b = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
                }
                0..=0x1f => { self.i -= 1; return self.err("carácter de control sin escapar en el texto"); }
                _ => out.push(c),
            }
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}

pub fn parse(text: &str) -> Result<JV, String> {
    let mut p = P { s: text.as_bytes(), i: 0, depth: 0 };
    let v = p.val()?;
    p.ws();
    if p.i < p.s.len() { return p.err("hay texto después del valor"); }
    Ok(v)
}

// ---------- escritura ----------

fn esc(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"), '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn fnum(f: f64) -> String { if f == f.trunc() && f.abs() < 1e15 { format!("{:.1}", f) } else { format!("{}", f) } }

pub fn write(v: &JV, pretty: bool, ind: usize, out: &mut String) {
    let nl = |out: &mut String, n: usize| { if pretty { out.push('\n'); for _ in 0..n { out.push_str("  "); } } };
    match v {
        JV::Null => out.push_str("null"),
        JV::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JV::Int(i) => out.push_str(&i.to_string()),
        JV::Float(f) => out.push_str(&fnum(*f)),
        JV::Str(s) => esc(s, out),
        JV::Arr(a) if a.is_empty() => out.push_str("[]"),
        JV::Obj(o) if o.is_empty() => out.push_str("{}"),
        JV::Arr(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 { out.push(','); }
                nl(out, ind + 1);
                write(x, pretty, ind + 1, out);
            }
            nl(out, ind);
            out.push(']');
        }
        JV::Obj(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 { out.push(','); }
                nl(out, ind + 1);
                esc(k, out);
                out.push(':');
                if pretty { out.push(' '); }
                write(x, pretty, ind + 1, out);
            }
            nl(out, ind);
            out.push('}');
        }
    }
}

pub fn text(v: &JV, pretty: bool) -> String { let mut s = String::new(); write(v, pretty, 0, &mut s); s }

// ---------- valores del lenguaje <-> JSON ----------

thread_local! {
    /// nombre y campos de cada struct (los fija el intérprete al empezar), para convertir structs a objetos
    static STRUCTS: std::cell::RefCell<Vec<(String, Vec<String>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn set_structs(v: Vec<(String, Vec<String>)>) { STRUCTS.with(|s| *s.borrow_mut() = v); }

pub fn of(v: &Value) -> Result<JV, String> {
    Ok(match v {
        Value::Int(i) => JV::Int(*i),
        Value::Float(f) => { if !f.is_finite() { return Err("json: NaN e infinito no existen en JSON".into()); } JV::Float(*f) }
        Value::Bool(b) => JV::Bool(*b),
        Value::Str(s) => JV::Str(s.to_string()),
        Value::Unit => JV::Null,
        Value::Json(j) => (**j).clone(),
        Value::Arr(a) => JV::Arr(a.iter().map(|x| of(x).map(Rc::new)).collect::<Result<_, _>>()?),
        Value::Dict(d) => {
            let mut o: Vec<(String, Rc<JV>)> = vec![];
            for (k, x) in d.iter() {
                let ks = match k { Value::Str(s) => s.to_string(), Value::Int(i) => i.to_string(), _ => return Err("json: clave no válida".into()) };
                o.push((ks, Rc::new(of(x)?)));
            }
            JV::Obj(o)
        }
        Value::Struct(sid, fs) => {
            let names = STRUCTS.with(|s| s.borrow().get(*sid).map(|x| x.1.clone())).ok_or("json: struct desconocido")?;
            let mut o = vec![];
            for (n, x) in names.iter().zip(fs.iter()) { o.push((n.clone(), Rc::new(of(x)?))); }
            JV::Obj(o)
        }
        Value::Func(_) | Value::Closure(..) => return Err("json: una función no se puede convertir".into()),
    })
}

fn arg_json<'a>(v: &'a Value) -> Result<&'a Rc<JV>, String> {
    match v { Value::Json(j) => Ok(j), _ => Err("json: se esperaba un valor json".into()) }
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    let js = |v: JV| Json(Rc::new(v));
    let st = |s: String| Str(Rc::new(s));
    Ok(match (name, a) {
        ("json.parse", [Str(t)]) => js(parse(t)?),
        ("json.encode", [x]) => st(text(&of(x)?, false)),
        ("json.pretty", [x]) => st(text(&of(x)?, true)),
        ("json.of", [x]) => js(of(x)?),
        ("json.kind", [j]) => st(arg_json(j)?.kind().to_string()),
        ("json.len", [j]) => Int(match &**arg_json(j)? {
            JV::Arr(v) => v.len(), JV::Obj(o) => o.len(), JV::Str(s) => s.chars().count(),
            o => return Err(format!("json.len: un {} no tiene longitud", o.kind())),
        } as i64),
        ("json.keys", [j]) => match &**arg_json(j)? {
            JV::Obj(o) => Arr(Rc::new(o.iter().map(|(k, _)| st(k.clone())).collect())),
            o => return Err(format!("json.keys: se esperaba un object y es un {}", o.kind())),
        },
        ("json.items", [j]) => match &**arg_json(j)? {
            JV::Arr(v) => Arr(Rc::new(v.iter().map(|x| Json(x.clone())).collect())),
            JV::Obj(o) => Arr(Rc::new(o.iter().map(|(_, x)| Json(x.clone())).collect())),
            o => return Err(format!("json.items: se esperaba un array u object y es un {}", o.kind())),
        },
        ("json.has", [j, Str(k)]) => Bool(arg_json(j)?.get(k).is_some()),
        ("json.get", [j, Str(k)]) => Json(arg_json(j)?.get(k).cloned().unwrap_or_else(|| Rc::new(JV::Null))),
        ("json.to_str", [j]) => match &**arg_json(j)? { JV::Str(s) => st(s.clone()), o => st(text(o, false)) },
        ("json.to_int", [j]) => match &**arg_json(j)? {
            JV::Int(i) => Int(*i),
            JV::Float(f) if *f == f.trunc() && f.abs() < 9.2e18 => Int(*f as i64),
            o => return Err(format!("json.to_int: no es un entero ({})", if matches!(o, JV::Float(_)) { "tiene decimales".to_string() } else { format!("es un {}", o.kind()) })),
        },
        ("json.to_float", [j]) => match &**arg_json(j)? {
            JV::Int(i) => Float(*i as f64), JV::Float(f) => Float(*f),
            o => return Err(format!("json.to_float: no es un número (es un {})", o.kind())),
        },
        ("json.to_bool", [j]) => match &**arg_json(j)? {
            JV::Bool(b) => Bool(*b),
            o => return Err(format!("json.to_bool: no es un bool (es un {})", o.kind())),
        },
        ("json.set", [j, Str(k), v]) => {
            let v = arg_json(v)?.clone();
            let mut o = match &**arg_json(j)? { JV::Obj(o) => o.clone(), JV::Null => vec![], x => return Err(format!("json.set: se esperaba un object y es un {}", x.kind())) };
            match o.iter_mut().find(|(n, _)| **n == **k) { Some(e) => e.1 = v, None => o.push((k.to_string(), v)) }
            js(JV::Obj(o))
        }
        ("json.push", [j, v]) => {
            let v = arg_json(v)?.clone();
            let mut a = match &**arg_json(j)? { JV::Arr(a) => a.clone(), JV::Null => vec![], x => return Err(format!("json.push: se esperaba un array y es un {}", x.kind())) };
            a.push(v);
            js(JV::Arr(a))
        }
        ("json.read", [Str(p)]) => {
            let b = std::fs::read(p.as_str()).map_err(|e| format!("no puedo leer '{}': {}", p, e))?;
            js(parse(&String::from_utf8_lossy(&b)).map_err(|m| format!("{}: {}", p, m))?)
        }
        ("json.write", [Str(p), x]) => {
            let mut t = text(&of(x)?, true);
            t.push('\n');
            std::fs::write(p.as_str(), t).map_err(|e| format!("no puedo escribir '{}': {}", p, e))?;
            Unit
        }
        _ => return Err("llamada a función nativa no válida".into()),
    })
}

/// índice `j[k]` / `j[i]` sobre un valor json
pub fn index(j: &Rc<JV>, k: &Value) -> Result<Value, String> {
    match (&**j, k) {
        (JV::Obj(_), Value::Str(s)) => match j.get(s) {
            Some(v) => Ok(Value::Json(v.clone())),
            None => Err(format!("la clave \"{}\" no existe en el objeto JSON", s)),
        },
        (JV::Arr(a), Value::Int(i)) => match if *i < 0 { None } else { a.get(*i as usize) } {
            Some(v) => Ok(Value::Json(v.clone())),
            None => Err(format!("índice {} fuera de rango (len {})", i, a.len())),
        },
        (o, Value::Str(_)) => Err(format!("un {} JSON no se puede indexar con un texto", o.kind())),
        (o, _) => Err(format!("un {} JSON no se puede indexar con un número", o.kind())),
    }
}

/// `xml.*`: el árbol XML es un `json` (ver `xml.rs`)
pub fn call_xml(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    Ok(match (name, a) {
        ("xml.parse", [Str(t)]) => Json(Rc::new(crate::xml::parse(t)?)),
        ("xml.read", [Str(p)]) => {
            let b = std::fs::read(p.as_str()).map_err(|e| format!("no puedo leer '{}': {}", p, e))?;
            Json(Rc::new(crate::xml::parse(&String::from_utf8_lossy(&b)).map_err(|m| format!("{}: {}", p, m))?))
        }
        ("xml.encode", [j]) => Str(Rc::new(crate::xml::encode(arg_json(j)?, false)?)),
        ("xml.pretty", [j]) => Str(Rc::new(crate::xml::encode(arg_json(j)?, true)?)),
        ("xml.write", [Str(p), j]) => {
            let t = crate::xml::encode(arg_json(j)?, true)?;
            std::fs::write(p.as_str(), t).map_err(|e| format!("no puedo escribir '{}': {}", p, e))?;
            Unit
        }
        _ => return Err("llamada a función nativa no válida".into()),
    })
}
