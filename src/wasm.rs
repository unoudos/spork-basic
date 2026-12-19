//! Destino `#@wasm`: compila con Rust los bloques rs{ ... } del programa a WebAssembly (sin intérprete).
//! Deja junto al programa <nombre>.rs.wasm, <nombre>.rs.js, <nombre>.rs.json y <nombre>.rs.html (ver rs.rs).
use crate::lexer::{lex, Kind};
use std::path::Path;
use std::process::exit;

fn fail(m: &str) -> ! { eprintln!("{}", m); exit(1) }

/// Primera línea con código `.sb` fuera de rs{} (el lexer convierte cada bloque en `__native("rs", "...")`)
fn outside(src: &str) -> Option<usize> {
    let t = lex(src).ok()?;
    let mut i = 0;
    while i < t.len() {
        if t[i].kind == Kind::Eof { break; }
        if t[i].text == "__native" { i += 6; continue; }
        return Some(t[i].line);
    }
    None
}

pub fn run_target(file: &str) {
    let path = Path::new(file);
    let dir = path.parent().map(|p| if p.as_os_str().is_empty() { Path::new(".") } else { p }).unwrap_or(Path::new("."));
    let src = std::fs::read_to_string(file).unwrap_or_else(|e| fail(&format!("No puedo leer {}: {}", file, e)));
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "programa".into());
    if let Some(l) = outside(&src) { eprintln!("Aviso: línea {}: #@wasm solo compila los bloques rs{{}}; el código .sb de fuera no entra en el wasm.", l); }
    match crate::rs::build_wasm(&src, dir, &stem) {
        Ok(Some(_)) => {}
        Ok(None) => fail("#@wasm necesita al menos un bloque rs{ ... } con funciones `pub fn`."),
        Err(e) => fail(&format!("rs{{}}: {}", e)),
    }
}
