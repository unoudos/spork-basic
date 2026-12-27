//! XML -> árbol `json` (ver `lib/web/xml.sb`): cada elemento es
//!   {"name": "etiqueta", "attrs": {"k": "v"}, "text": "texto directo", "children": [elementos...]}
//! Parser propio, sin dependencias: prólogo, comentarios, CDATA, entidades, DOCTYPE (se ignora).

use crate::json::JV;
use std::rc::Rc;

struct P<'a> { s: &'a [u8], i: usize, depth: usize }

fn is_name(c: u8) -> bool { c.is_ascii_alphanumeric() || matches!(c, b'_' | b':' | b'-' | b'.') || c >= 0x80 }

impl<'a> P<'a> {
    fn err<T>(&self, msg: &str) -> Result<T, String> {
        let mut line = 1;
        let mut col = 1;
        for &c in &self.s[..self.i.min(self.s.len())] { if c == b'\n' { line += 1; col = 1; } else if c & 0xC0 != 0x80 { col += 1; } }
        Err(format!("XML no válido (texto: línea {}, columna {}): {}", line, col, msg))
    }
    fn starts(&self, w: &str) -> bool { self.s[self.i..].starts_with(w.as_bytes()) }
    fn ws(&mut self) { while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn skip_to(&mut self, end: &str, what: &str) -> Result<(), String> {
        match self.s[self.i..].windows(end.len()).position(|w| w == end.as_bytes()) {
            Some(p) => { self.i += p + end.len(); Ok(()) }
            None => self.err(&format!("{} sin cerrar", what)),
        }
    }
    fn name(&mut self) -> Result<String, String> {
        let st = self.i;
        while self.i < self.s.len() && is_name(self.s[self.i]) { self.i += 1; }
        if st == self.i { return self.err("se esperaba un nombre"); }
        Ok(String::from_utf8_lossy(&self.s[st..self.i]).into_owned())
    }
    fn entities(&self, raw: &[u8]) -> Result<String, String> {
        let t = String::from_utf8_lossy(raw).into_owned();
        if !t.contains('&') { return Ok(t); }
        let mut out = String::new();
        let mut rest = t.as_str();
        while let Some(p) = rest.find('&') {
            out.push_str(&rest[..p]);
            let after = &rest[p + 1..];
            let Some(q) = after.find(';') else { return self.err("'&' sin ';' (usa &amp;)") };
            let ent = &after[..q];
            match ent {
                "lt" => out.push('<'), "gt" => out.push('>'), "amp" => out.push('&'), "quot" => out.push('"'), "apos" => out.push('\''),
                _ if ent.starts_with("#x") || ent.starts_with("#X") => out.push(u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32).unwrap_or('\u{FFFD}')),
                _ if ent.starts_with('#') => out.push(ent[1..].parse::<u32>().ok().and_then(char::from_u32).unwrap_or('\u{FFFD}')),
                _ => return self.err(&format!("entidad desconocida '&{};'", ent)),
            }
            rest = &after[q + 1..];
        }
        out.push_str(rest);
        Ok(out)
    }
    fn element(&mut self) -> Result<JV, String> {
        self.depth += 1;
        if self.depth > 512 { return self.err("demasiado anidado"); }
        self.i += 1; // '<'
        let name = self.name()?;
        let mut attrs: Vec<(String, Rc<JV>)> = vec![];
        loop {
            self.ws();
            match self.s.get(self.i) {
                None => return self.err("etiqueta sin cerrar"),
                Some(b'/') => {
                    if self.s.get(self.i + 1) != Some(&b'>') { return self.err("se esperaba '>' tras '/'"); }
                    self.i += 2;
                    self.depth -= 1;
                    return Ok(mk(name, attrs, String::new(), vec![]));
                }
                Some(b'>') => { self.i += 1; break; }
                _ => {
                    let k = self.name()?;
                    self.ws();
                    if self.s.get(self.i) != Some(&b'=') { return self.err("se esperaba '=' después del atributo"); }
                    self.i += 1;
                    self.ws();
                    let q = match self.s.get(self.i) { Some(&q) if q == b'"' || q == b'\'' => q, _ => return self.err("el valor del atributo va entre comillas") };
                    self.i += 1;
                    let st = self.i;
                    while self.i < self.s.len() && self.s[self.i] != q { self.i += 1; }
                    if self.i >= self.s.len() { return self.err("atributo sin cerrar"); }
                    let v = self.entities(&self.s[st..self.i])?;
                    self.i += 1;
                    if attrs.iter().any(|(n, _)| *n == k) { return self.err(&format!("atributo '{}' repetido", k)); }
                    attrs.push((k, Rc::new(JV::Str(v))));
                }
            }
        }
        let mut text = String::new();
        let mut kids: Vec<Rc<JV>> = vec![];
        loop {
            if self.i >= self.s.len() { return self.err(&format!("falta cerrar <{}>", name)); }
            if self.starts("</") {
                self.i += 2;
                let close = self.name()?;
                self.ws();
                if self.s.get(self.i) != Some(&b'>') { return self.err("se esperaba '>'"); }
                self.i += 1;
                if close != name { return self.err(&format!("</{}> no coincide con <{}>", close, name)); }
                break;
            } else if self.starts("<!--") { self.i += 4; self.skip_to("-->", "comentario")?; }
            else if self.starts("<![CDATA[") {
                self.i += 9;
                let st = self.i;
                self.skip_to("]]>", "CDATA")?;
                text.push_str(&String::from_utf8_lossy(&self.s[st..self.i - 3]));
            } else if self.starts("<?") { self.i += 2; self.skip_to("?>", "instrucción")?; }
            else if self.s[self.i] == b'<' { kids.push(Rc::new(self.element()?)); }
            else {
                let st = self.i;
                while self.i < self.s.len() && self.s[self.i] != b'<' { self.i += 1; }
                text.push_str(&self.entities(&self.s[st..self.i])?);
            }
        }
        self.depth -= 1;
        Ok(mk(name, attrs, text.trim().to_string(), kids))
    }
}

fn mk(name: String, attrs: Vec<(String, Rc<JV>)>, text: String, kids: Vec<Rc<JV>>) -> JV {
    JV::Obj(vec![
        ("name".into(), Rc::new(JV::Str(name))),
        ("attrs".into(), Rc::new(JV::Obj(attrs))),
        ("text".into(), Rc::new(JV::Str(text))),
        ("children".into(), Rc::new(JV::Arr(kids))),
    ])
}

pub fn parse(text: &str) -> Result<JV, String> {
    let mut p = P { s: text.as_bytes(), i: 0, depth: 0 };
    if p.s.starts_with(&[0xEF, 0xBB, 0xBF]) { p.i = 3; }
    loop {
        p.ws();
        if p.starts("<?") { p.i += 2; p.skip_to("?>", "instrucción")?; }
        else if p.starts("<!--") { p.i += 4; p.skip_to("-->", "comentario")?; }
        else if p.starts("<!") {
            // DOCTYPE (con posible subconjunto interno entre corchetes)
            let mut depth = 0;
            while p.i < p.s.len() { match p.s[p.i] { b'[' => depth += 1, b']' => depth -= 1, b'>' if depth <= 0 => break, _ => {} } p.i += 1; }
            if p.i >= p.s.len() { return p.err("DOCTYPE sin cerrar"); }
            p.i += 1;
        } else { break; }
    }
    if p.i >= p.s.len() || p.s[p.i] != b'<' { return p.err("se esperaba un elemento raíz '<...>'"); }
    let root = p.element()?;
    loop {
        p.ws();
        if p.starts("<!--") { p.i += 4; p.skip_to("-->", "comentario")?; } else if p.starts("<?") { p.i += 2; p.skip_to("?>", "instrucción")?; } else { break; }
    }
    if p.i < p.s.len() { return p.err("hay texto después del elemento raíz"); }
    Ok(root)
}

// ---------- escritura ----------

fn esc(s: &str, attr: bool) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' if attr => o.push_str("&quot;"), c => o.push(c) }
    }
    o
}

fn write(v: &JV, pretty: bool, ind: usize, out: &mut String) -> Result<(), String> {
    let name = match v.get("name").map(|x| &**x) { Some(JV::Str(s)) => s.clone(), _ => return Err("xml.encode: cada elemento necesita un \"name\" de texto".into()) };
    let pad = |out: &mut String, n: usize| { if pretty { for _ in 0..n { out.push_str("  "); } } };
    pad(out, ind);
    out.push('<');
    out.push_str(&name);
    if let Some(JV::Obj(at)) = v.get("attrs").map(|x| &**x) {
        for (k, x) in at {
            let val = match &**x { JV::Str(s) => s.clone(), o => crate::json::text(o, false) };
            out.push_str(&format!(" {}=\"{}\"", k, esc(&val, true)));
        }
    }
    let text = match v.get("text").map(|x| &**x) { Some(JV::Str(s)) => s.as_str(), _ => "" };
    let kids: &[Rc<JV>] = match v.get("children").map(|x| &**x) { Some(JV::Arr(a)) => a, _ => &[] };
    if text.is_empty() && kids.is_empty() { out.push_str("/>"); if pretty { out.push('\n'); } return Ok(()); }
    out.push('>');
    if kids.is_empty() {
        out.push_str(&esc(text, false));
    } else {
        if pretty { out.push('\n'); }
        if !text.is_empty() { pad(out, ind + 1); out.push_str(&esc(text, false)); if pretty { out.push('\n'); } }
        for k in kids { write(k, pretty, ind + 1, out)?; }
        pad(out, ind);
    }
    out.push_str(&format!("</{}>", name));
    if pretty { out.push('\n'); }
    Ok(())
}

pub fn encode(v: &JV, pretty: bool) -> Result<String, String> {
    let mut s = String::new();
    write(v, pretty, 0, &mut s)?;
    Ok(s)
}
