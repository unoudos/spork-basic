#[derive(Debug, Clone, PartialEq)]
pub enum Kind { Int, Float, Str, /** string con `#{expr}`: las expresiones van entre \u{1} y \u{2} */ IStr, Ident, Kw, Sym, Eof }

#[derive(Debug, Clone)]
pub struct Token { pub kind: Kind, pub text: String, pub line: usize }

pub const KEYWORDS: [&str; 17] = [
    "let", "var", "global", "func", "struct", "if", "else", "while",
    "for", "in", "return", "break", "continue", "true", "false", "try", "catch",
];

fn tok(kind: Kind, text: String, line: usize) -> Token { Token { kind, text, line } }

pub fn lex(src: &str) -> Result<Vec<Token>, String> {
    let c: Vec<char> = src.chars().collect();
    let (mut i, mut line) = (0usize, 1usize);
    let mut out: Vec<Token> = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' { line += 1; i += 1; continue; }
        if ch.is_whitespace() || ch == ';' { i += 1; continue; }
        // comentario de varias líneas: <# ... #> (como en PowerShell)
        if ch == '<' && c.get(i + 1) == Some(&'#') {
            let start_line = line;
            i += 2;
            while i < c.len() && !(c[i] == '#' && c.get(i + 1) == Some(&'>')) { if c[i] == '\n' { line += 1; } i += 1; }
            if i >= c.len() { return Err(format!("línea {}: comentario <# sin cerrar (falta #>)", start_line)); }
            i += 2;
            continue;
        }
        if ch == '\u{27}' { return Err(format!("línea {}: ' ya no es comentario: usa // (los textos van con comillas dobles)", line)); }
        if ch == '#' || (ch == '/' && c.get(i + 1) == Some(&'/')) {
            let st = i;
            while i < c.len() && c[i] != '\n' { i += 1; }
            if ch == '#' { let l: String = c[st..i].iter().collect(); if let Some(r) = l.strip_prefix("#@crate ") { crate::rs::add_crate(r.trim()); } else if let Some(r) = l.strip_prefix("#@cflags ") { crate::rs::add_cflags(r.trim()); } else if let Some(r) = l.strip_prefix("#@cc ") { crate::rs::set_cc(r.trim()); } else if l.trim() == "#@mimalloc" { crate::rs::set_mimalloc(); } }
            continue;
        }
        // `kt { ... }`, `ts { ... }`, `js { ... }`, `html { ... }`: código nativo del destino, se copia tal cual
        if ch.is_alphabetic() {
            let mut j = i; while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') { j += 1; }
            let word: String = c[i..j].iter().collect();
            if matches!(word.as_str(), "cs" | "kt" | "ts" | "js" | "html" | "rs" | "c") {
                let mut k = j; while k < c.len() && (c[k] == ' ' || c[k] == '\t') { k += 1; }
                let prev_ok = match out.last() { None => true, Some(t) => !(t.kind == Kind::Kw && matches!(t.text.as_str(), "if" | "while" | "in" | "for" | "return" | "switch" | "match" | "case")) && t.text != "." && !(word == "c" && t.line == line) };
                if k < c.len() && c[k] == '{' && prev_ok {
                    if word == "cs" { return Err(format!("línea {}: los bloques cs{{}} ya no existen (C# se ha quitado de spk)", line)); }
                    let start_line = line;
                    let mut depth = 0usize; let mut m = k; let mut code = String::new();
                    loop {
                        if m >= c.len() { return Err(format!("línea {}: bloque '{} {{' sin cerrar", start_line, word)); }
                        let x = c[m];
                        if x == '\n' { line += 1; }
                        // cadenas y comentarios del código nativo: las llaves de dentro no cuentan
                        // en Rust, `'a` es un tiempo de vida, no el principio de un carácter
                        let lifetime = word == "rs" && x == '\'' && c.get(m + 1) != Some(&'\\') && c.get(m + 2) != Some(&'\'');
                        if !lifetime && (x == '"' || x == '\'' || x == '`') {
                            code.push(x); m += 1;
                            while m < c.len() && c[m] != x { if c[m] == '\\' && m + 1 < c.len() { code.push(c[m]); m += 1; } if c[m] == '\n' { line += 1; } code.push(c[m]); m += 1; }
                            if m < c.len() { code.push(c[m]); m += 1; }
                            continue;
                        }
                        if x == '/' && c.get(m + 1) == Some(&'/') { while m < c.len() && c[m] != '\n' { code.push(c[m]); m += 1; } continue; }
                        if x == '/' && c.get(m + 1) == Some(&'*') { while m + 1 < c.len() && !(c[m] == '*' && c[m + 1] == '/') { if c[m] == '\n' { line += 1; } code.push(c[m]); m += 1; } code.push_str("*/"); m = (m + 2).min(c.len()); continue; }
                        if x == '{' { depth += 1; if depth == 1 { m += 1; continue; } }
                        if x == '}' { depth -= 1; if depth == 0 { m += 1; break; } }
                        code.push(x); m += 1;
                    }
                    if word == "rs" { crate::rs::add_block(code.trim_matches(|ch: char| ch == '\n' || ch == '\r')); }
                    if word == "c" { crate::rs::add_cblock(code.trim_matches(|ch: char| ch == '\n' || ch == '\r')); }
                    out.push(tok(Kind::Ident, "__native".into(), start_line));
                    out.push(tok(Kind::Sym, "(".into(), start_line));
                    out.push(tok(Kind::Str, word, start_line));
                    out.push(tok(Kind::Sym, ",".into(), start_line));
                    out.push(tok(Kind::Str, code.trim_matches(|ch: char| ch == '\n' || ch == '\r').to_string(), start_line));
                    out.push(tok(Kind::Sym, ")".into(), start_line));
                    i = m;
                    continue;
                }
            }
        }
        if ch == '"' {
            i += 1;
            let mut s = String::new();
            let mut interp = false;
            loop {
                if i >= c.len() { return Err(format!("línea {}: cadena sin cerrar", line)); }
            if c[i] == '\n' { line += 1; }
                let d = c[i];
                if d == '"' { i += 1; break; }
                // interpolación: #{expresión}
                if d == '#' && c.get(i + 1) == Some(&'{') {
                    i += 2;
                    let mut depth = 1;
                    let mut e = String::new();
                    loop {
                        if i >= c.len() || c[i] == '\n' { return Err(format!("línea {}: '#{{' sin cerrar", line)); }
                        let x = c[i];
                        if x == '"' {
                            // cadena dentro de la expresión: se copia entera
                            e.push(x);
                            i += 1;
                            loop {
                                if i >= c.len() || c[i] == '\n' { return Err(format!("línea {}: cadena sin cerrar dentro de '#{{'", line)); }
                                let y = c[i];
                                e.push(y);
                                i += 1;
                                if y == '\\' { if let Some(z) = c.get(i) { e.push(*z); i += 1; } continue; }
                                if y == '"' { break; }
                            }
                            continue;
                        }
                        if x == '{' { depth += 1; }
                        if x == '}' { depth -= 1; if depth == 0 { i += 1; break; } }
                        e.push(x);
                        i += 1;
                    }
                    if e.trim().is_empty() { return Err(format!("línea {}: interpolación vacía '#{{}}'", line)); }
                    s.push('\u{1}');
                    s.push_str(&e);
                    s.push('\u{2}');
                    interp = true;
                    continue;
                }
                if d == '\\' {
                    i += 1;
                    match c.get(i) {
                        Some('n') => s.push('\n'),
                        Some('t') => s.push('\t'),
                        Some('r') => s.push('\r'),
                        Some('"') => s.push('"'),
                        Some('\\') => s.push('\\'),
                        Some('#') => s.push('#'),
                        _ => return Err(format!("línea {}: escape no válido en cadena", line)),
                    }
                    i += 1;
                    continue;
                }
                s.push(d);
                i += 1;
            }
            out.push(tok(if interp { Kind::IStr } else { Kind::Str }, s, line));
            continue;
        }
        if ch.is_ascii_digit() {
            let st = i;
            while i < c.len() && c[i].is_ascii_digit() { i += 1; }
            let mut is_float = false;
            if c.get(i) == Some(&'.') && c.get(i + 1).map_or(false, |d| d.is_ascii_digit()) {
                is_float = true;
                i += 1;
                while i < c.len() && c[i].is_ascii_digit() { i += 1; }
            }
            let text: String = c[st..i].iter().collect();
            out.push(tok(if is_float { Kind::Float } else { Kind::Int }, text, line));
            continue;
        }
        if ch.is_alphabetic() || ch == '_' {
            let st = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1; }
            let text: String = c[st..i].iter().collect();
            // `fn` es sinónimo de `func`
            let text = if text == "fn" { "func".to_string() } else { text };
            let kind = if KEYWORDS.contains(&text.as_str()) { Kind::Kw } else { Kind::Ident };
            out.push(tok(kind, text, line));
            continue;
        }
        // `a..=b`: rango que incluye el final
        if ch == '.' && c.get(i + 1) == Some(&'.') && c.get(i + 2) == Some(&'=') {
            out.push(tok(Kind::Sym, "..=".to_string(), line));
            i += 3;
            continue;
        }
        if i + 1 < c.len() {
            let two: String = [ch, c[i + 1]].iter().collect();
            if ["==", "!=", "<=", ">=", "&&", "||", "->", "=>", "|>", "..", "+=", "-=", "*=", "/=", "%=", "++", "--"].contains(&two.as_str()) {
                out.push(tok(Kind::Sym, two, line));
                i += 2;
                continue;
            }
        }
        if "+-*/%<>=!(){}[],.:@|".contains(ch) {
            out.push(tok(Kind::Sym, ch.to_string(), line));
            i += 1;
            continue;
        }
        return Err(format!("línea {}: carácter no válido '{}'", line, ch));
    }
    out.push(tok(Kind::Eof, String::new(), line));
    Ok(out)
}
