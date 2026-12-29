//! Emisor de JavaScript / TypeScript / HTML: traduce el programa ya enlazado, comprobado y podado (el mismo AST
//! que ejecutan el intérprete, el JIT y el emisor de Kotlin) a un único archivo con su runtime (`ts/runtime.js`).
//! int = bigint (con comprobación de desbordamiento de 64 bits), float = number. Los arrays, diccionarios y structs
//! se copian al asignarlos desde un lugar (`sb_cp`), igual que en el intérprete.
use crate::ast::*;
use std::collections::{BTreeMap, HashMap, HashSet};

const RUNTIME: &str = include_str!("../ts/runtime.js");
const UI_RUNTIME: &str = include_str!("../ts/ui_web.js");

/// builtins de ventana, dibujo y widgets (en `html` se dibujan en un lienzo; en los demás destinos no existen)
pub const GUI_BUILTINS: &[&str] = &[
    "window", "draw_clear", "draw_text", "draw_text_size", "draw_text_center", "ui_font",
    "draw_stack", "draw_stack_text", "draw_stack_image", "draw_stack_space", "draw_stack_ui", "draw_stack_end", "draw_circle", "draw_rect", "draw_line", "draw_shape", "draw_image", "draw_image_size", "draw_sprite", "draw_sprite_ex", "play_tone",
    "ui_button", "ui_textbox", "ui_textarea", "ui_label", "ui_checkbox", "ui_select", "ui_slider", "ui_box", "ui_end", "ui_set_text",
    "ui_get_text", "ui_media", "ui_set", "ui_clicked", "ui_checked", "ui_value", "ui_theme", "key_down", "mouse_x", "mouse_y", "play_sound", "play_sound_loop",
    "play_sound_loop_volume", "stop_sound",
];

/// `#@int53` en el programa principal: `int` se genera como number (exacto hasta 2^53-1) en vez de bigint.
/// Solo afecta a este emisor; el intérprete, el JIT y Kotlin lo ignoran.
pub static INT53: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn has_int53(code: &str) -> bool { code.split('\n').any(|l| l.trim_matches(|c| c == ' ' || c == '\t' || c == '\r') == "#@int53") }

const MAX53: i64 = 9007199254740991;

/// variable o número: se puede escribir dos veces sin repetir trabajo ni efectos
fn is_simple(e: &Expr) -> bool { matches!(e.k, EK::Var(_) | EK::Int(_)) }

#[derive(Clone, Copy, PartialEq)]
pub enum Out { Ts, Js, Html, HtmlAssets, Spk3d }

/// primera línea de los `.js` que genera spk: así se distinguen de un `.js` del usuario con el mismo nombre
const JS_MARK: &str = "// Generado por spk (#@html). No lo edites a mano.";

/// Archivos de `assets/` de una página `HtmlAssets`: un solo `js/<nombre>.js` con el programa y solo las funciones del
/// runtime y de la UI que usa, más el CSS. Devuelve la página ya apuntando a ese `.js` y los archivos (nombre, contenido).
/// `taken(n)`: el `js/n` ya existe y no lo generó spk (se usa entonces `<nombre>.app.js` para no pisarlo).
pub fn web_assets(page: &str, stem: &str, taken: &dyn Fn(&str) -> bool) -> (String, Vec<(String, String)>) {
    const RT: &str = "<script src=\"assets/js/sb_runtime.js\"></script>\n";
    const UI: &str = "<script src=\"assets/js/sb_ui.js\"></script>\n";
    let css = ("css/sb_ui.css".to_string(), UI_CSS.to_string());
    let same = || (page.to_string(), vec![css.clone()]);
    let Some(start) = page.find(RT) else { return same() };
    let mut rest = &page[start + RT.len()..];
    let uses_ui = rest.starts_with(UI);
    if uses_ui { rest = &rest[UI.len()..]; }
    let Some(rest) = rest.strip_prefix("<script>\n") else { return same() };
    let Some(end) = rest.find("</script>") else { return same() };
    let (prog, tail) = (&rest[..end], &rest[end + "</script>".len()..]);
    let ui = if uses_ui { ui_parts(prog) } else { String::new() };
    let rt = shake(RUNTIME, &[prog, &ui]);
    // una página generada con `min` lleva `const sb_p0=` (sin espacios): el runtime y la UI también se minifican
    let min = prog.starts_with("const sb_p0=");
    let f = |t: String| if min { minjs(&t) } else { t };
    // el programa va al final: `sb_lineOf` cuenta las líneas desde `sb_p0` e ignora las de antes
    let js = format!("{}\n{}{}// ---- programa ----\n{}", JS_MARK, f(rt), f(ui), prog);
    let mut base: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    if base.is_empty() { base = "app".to_string(); }
    let mut name = format!("{}.js", base);
    if prog.contains(&format!("js/{}", name)) || taken(&name) { name = format!("{}.app.js", base); }
    let new_page = format!("{}<script src=\"assets/js/{}\"></script>{}", &page[..start], name, tail);
    (new_page, vec![(format!("js/{}", name), js), css])
}

/// La UI que necesita `prog`: quita los bloques `//@si grupo` … `//@fin` de `ui_web.js` cuyos builtins no aparecen en él y
/// luego las funciones sueltas que no se llaman. Ante la duda (un nombre que sale solo en un texto) el grupo se queda.
fn ui_parts(prog: &str) -> String {
    let words = idents(prog);
    let any = |pre: &str| words.iter().any(|w| w.starts_with(pre));
    let has = |name: &str| words.iter().any(|w| *w == name);
    // SVG y centrado solo los pide `ui.theme("svg"|"center")`: con los literales "light" y "dark" no hacen falta
    let vista = prog.match_indices("ui_ui_theme").any(|(i, m)| {
        let a = &prog[i + m.len()..];
        !(a.starts_with("(\"light\")") || a.starts_with("(\"dark\")"))
    });
    let used = |g: &str| match g {
        "widgets" => has("ui_draw_stack_ui") || words.iter().any(|w| w.starts_with("ui_ui_") && !matches!(*w, "ui_ui_theme" | "ui_ui_font" | "ui_ui_media")),
        "props" => has("ui_ui_set"),
        "stack" => any("ui_draw_stack"),
        "theme" => has("ui_ui_theme"),
        "vista" => vista,
        "media" => has("ui_ui_media"),
        "images" => vista || any("ui_draw_image") || any("ui_draw_sprite") || any("ui_draw_stack"),
        "sound" => any("ui_play_") || has("ui_stop_sound"),
        _ => true,
    };
    let mut out = String::with_capacity(UI_RUNTIME.len());
    let mut skip = false;
    for l in UI_RUNTIME.lines() {
        let t = l.trim();
        if let Some(g) = t.strip_prefix("//@si ") { skip = !used(g.trim()); continue; }
        if t == "//@fin" { skip = false; continue; }
        if !skip { out.push_str(l); out.push('\n'); }
    }
    shake(&out, &[prog])
}

/// ¿este `.js` lo generó spk?
pub fn is_generated_js(code: &str) -> bool { code.starts_with(JS_MARK) }

/// Minificado conservador de JS generado: quita comentarios de línea completa, sangrías y líneas vacías.
/// No renombra nada y respeta las plantillas con `` ` `` de varias líneas, así que no cambia el comportamiento.
fn minjs(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut in_tpl = false;
    for l in src.lines() {
        let was = in_tpl;
        let (mut n, mut esc) = (0, false);
        for c in l.chars() {
            if esc { esc = false; continue; }
            if c == '\\' { esc = true; } else if c == '`' { n += 1; }
        }
        if n % 2 == 1 { in_tpl = !in_tpl; }
        if was { out.push_str(l); out.push('\n'); continue; }
        let t = l.trim();
        if t.is_empty() || t.starts_with("//") { continue; }
        out.push_str(t);
        out.push('\n');
    }
    out
}

/// Quita las líneas `sb_line = N;` del JS y las pasa a un mapa «línea del JS generado -> línea del .sb» (pares [desde, línea]).
/// El runtime lo usa solo al fallar: `sb_p0` guarda la posición de la primera línea del programa en la pila.
fn line_map(prog: &str, min: bool) -> String {
    let mut out = String::with_capacity(prog.len());
    let mut pairs: Vec<String> = vec![];
    let (mut cur, mut last, mut idx) = (0usize, usize::MAX, 2usize);
    for l in prog.lines() {
        let t = l.trim();
        if let Some(n) = t.strip_prefix("sb_line = ").and_then(|x| x.strip_suffix(';')).and_then(|x| x.parse::<usize>().ok()) { cur = n; continue; }
        if cur != last && !t.is_empty() { pairs.push(idx.to_string()); pairs.push(cur.to_string()); last = cur; }
        out.push_str(l);
        out.push('\n');
        idx += 1;
    }
    if min { format!("const sb_p0=new Error().stack;\nconst sb_map=[{}];\n{}", pairs.join(","), out) }
    else { format!("const sb_p0 = new Error().stack;\nconst sb_map = [{}];\n{}", pairs.join(", "), out) }
}

/// funciones nativas con versión en `ts/runtime.js` (`nat_<módulo>_<nombre>`)
/// natives que en la página son `async` (el programa las espera con `await`)
const HTML_ASYNC: &[&str] = &["time.sleep", "os.gps_start", "net.get", "net.download", "net.ws_connect", "net.ws_send", "net.ws_recv", "net.ws_ready", "net.ws_open", "net.ws_close", "sql.open", "sql.close", "sql.run", "sql.exec", "sql.exec_with", "sql.last_id", "sql.query", "sql.query_with"];

const TS_NATIVES: &[&str] = &[
    "err.fail",
    "json.parse", "json.encode", "json.pretty", "json.of", "json.kind", "json.len", "json.keys", "json.items", "json.has",
    "json.get", "json.to_str", "json.to_int", "json.to_float", "json.to_bool", "json.set", "json.push", "xml.parse",
    "math.sqrt", "math.abs", "math.sin", "math.cos", "math.tan", "math.asin", "math.acos", "math.atan", "math.sinh", "math.cosh",
    "math.tanh", "math.exp", "math.log", "math.log2", "math.log10", "math.floor", "math.ceil", "math.round", "math.trunc",
    "math.cbrt", "math.pow", "math.atan2", "math.min", "math.max", "math.hypot",
    "text.pad_left", "text.pad_right", "text.center", "text.trim_left", "text.trim_right", "text.reverse", "text.count",
    "text.index_of", "text.last_index_of", "text.lines", "text.words", "text.capitalize", "text.title", "text.is_int",
    "text.is_float", "text.is_blank", "text.is_alpha", "text.is_digit", "text.left", "text.right", "text.strip_prefix",
    "text.strip_suffix", "text.replace_first", "text.fixed", "text.hex", "text.bin", "text.from_hex", "text.from_bin", "text.format",
    "text.base64", "text.from_base64", "net.encode",
    "os.gps_start", "os.gps_next", "os.gps_stop", "os.vibrate", "os.background", "os.platform", "os.cwd", "os.env", "os.has_env", "os.set_env", "os.exit", "os.args", "os.chdir", "os.run", "os.output",
    "time.millis", "time.now", "time.clock", "time.sleep", "time.local", "time.utc", "time.format", "time.format_utc", "time.make", "time.make_utc",
    "re.is_match", "re.pos", "re.find", "re.groups", "re.find_all", "re.replace", "re.replace_first", "re.split", "re.escape",
    "fs.read", "fs.read_bytes", "fs.write", "fs.append", "fs.exists", "fs.is_dir", "fs.size", "fs.remove", "fs.mkdir", "fs.lines",
    "fs.list", "fs.write_bytes", "fs.write_png", "ui.pixels",
    "audio.mic_open", "audio.mic_rate", "audio.mic_available", "audio.mic_read", "audio.mic_close",
    "local_storage.get", "local_storage.has", "local_storage.set", "local_storage.remove", "local_storage.clear", "local_storage.keys", "session_storage.get", "session_storage.has", "session_storage.set", "session_storage.remove", "session_storage.clear", "session_storage.keys",
];

const RESERVED: &[&str] = &[
    "arguments", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do", "else",
    "enum", "eval", "export", "extends", "false", "finally", "for", "function", "if", "implements", "import", "in", "instanceof",
    "interface", "let", "new", "null", "package", "private", "protected", "public", "return", "static", "super", "switch", "this",
    "throw", "true", "try", "typeof", "undefined", "var", "void", "while", "with", "yield", "constructor", "Map", "Array", "String",
    "Number", "Object", "Math", "Date", "Error", "Symbol", "BigInt", "Boolean", "Buffer", "process", "require", "window", "document",
];

fn id(n: &str) -> String {
    if n == "main" { return "sb_main".into(); }
    let mut s = String::new();
    for c in n.chars() {
        match c {
            '.' => s.push_str("__"),
            '$' => s.push('_'),
            c if c.is_alphanumeric() || c == '_' => s.push(c),
            _ => s.push('_'),
        }
    }
    if RESERVED.contains(&s.as_str()) { format!("{}_", s) } else { s }
}

fn lit_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"), '"' => o.push_str("\\\""),
            '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            '\u{2028}' => o.push_str("\\u2028"), '\u{2029}' => o.push_str("\\u2029"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// accesos `(array, índice)` y contadores circulares que no necesitan comprobación
struct Free { guard: String, idx: HashSet<(String, String)>, inc: HashSet<String> }

struct Em<'a> {
    structs: HashMap<&'a str, &'a StructDef>,
    funcs: HashMap<&'a str, &'a FuncDef>,
    globals: HashMap<&'a str, Type>,
    out: String,
    ind: usize,
    errs: Vec<String>,
    scopes: Vec<HashMap<String, Option<Type>>>,
    params: HashSet<String>,
    uid: usize,
    linenames: BTreeMap<usize, String>,
    /// línea ya anotada por la cabecera de un `if` (la primera sentencia de su cuerpo no la repite)
    skip_line: usize,
    noline: bool,
    types: bool,
    top_async: bool,
    html: bool,
    async_fns: HashSet<String>,
    async_vals: bool,
    i53: bool,
    where_: usize,
    /// dentro de la copia rápida de un `for`: lo que se ha demostrado que no se puede salir
    free: Option<Free>,
    /// líneas que necesitan su error de desborde ya creado
    ovfl: std::collections::BTreeSet<usize>,
}

fn is_place(e: &Expr) -> bool { matches!(e.k, EK::Var(_) | EK::Field(..) | EK::Index(..)) }
fn scalar(t: &Option<Type>) -> bool { matches!(t, Some(Type::Int | Type::Float | Type::Bool | Type::Str | Type::Void | Type::Func(..))) }

/// Genera el programa. `Ts`: TypeScript con tipos; `Js`: JavaScript sin tipos; `Html`: página autónoma con la salida en un `<pre>`.
fn has_call(e: &Expr) -> bool {
    match &e.k {
        EK::Call(..) | EK::Bind(..) => true,
        EK::Un(_, a) | EK::Field(a, _) => has_call(a),
        EK::Bin(_, a, b) | EK::Index(a, b) => has_call(a) || has_call(b),
        EK::Arr(xs) => xs.iter().any(has_call),
        EK::Lit(_, fs) => fs.iter().any(|(_, x)| has_call(x)),
        EK::Dict(ps) => ps.iter().any(|(k, v)| has_call(k) || has_call(v)),
        _ => false,
    }
}

fn idents(t: &str) -> Vec<&str> {
    t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty()).collect()
}

/// Deja del runtime solo lo que el programa usa (y lo que eso usa a su vez). El runtime está escrito en bloques de primer
/// nivel (cada declaración empieza en columna 0 y las funciones terminan con `}` en columna 0), así que se parte por ahí.
fn shake(rt: &str, roots: &[&str]) -> String {
    let mut items: Vec<String> = vec![];
    for l in rt.lines() {
        if !items.is_empty() && (l.starts_with(' ') || l.starts_with('}') || l.starts_with(')') || l.starts_with(']') || l.is_empty()) {
            if let Some(last) = items.last_mut() { last.push('\n'); last.push_str(l); }
        } else { items.push(l.to_string()); }
    }
    let mut defs: Vec<Vec<String>> = vec![];
    for it in &items {
        let first = it.lines().next().unwrap_or("");
        let mut d: Vec<String> = vec![];
        for kw in ["function ", "async function ", "const ", "let ", "class "] {
            if let Some(r) = first.strip_prefix(kw) { if let Some(n) = idents(r).first() { d.push(n.to_string()); } }
        }
        // `const a = .., b = ..;` y `let x = 0, y = 0;`
        if first.starts_with("const ") || first.starts_with("let ") {
            let b = it.as_bytes();
            for (i, _) in it.match_indices(", ") {
                let rest = &it[i + 2..];
                let w: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$').collect();
                if !w.is_empty() && rest[w.len()..].trim_start().starts_with('=') && !rest[w.len()..].trim_start().starts_with("=>") && i < b.len() { d.push(w); }
            }
        }
        defs.push(d);
    }
    let mut keep = vec![false; items.len()];
    let mut want: HashSet<String> = HashSet::new();
    let mut work: Vec<String> = vec![];
    for r in roots { for w in idents(r) { if want.insert(w.to_string()) { work.push(w.to_string()); } } }
    for (i, d) in defs.iter().enumerate() {
        // bloques que no declaran nada (comentarios aparte): se mantienen
        if d.is_empty() && !items[i].starts_with("//") && !items[i].trim().is_empty() {
            keep[i] = true;
            for w in idents(&items[i]) { if want.insert(w.to_string()) { work.push(w.to_string()); } }
        }
    }
    while let Some(w) = work.pop() {
        for (i, d) in defs.iter().enumerate() {
            if !keep[i] && d.iter().any(|x| *x == w) {
                keep[i] = true;
                for t in idents(&items[i]) { if want.insert(t.to_string()) { work.push(t.to_string()); } }
            }
        }
    }
    let mut out = String::new();
    for (i, it) in items.iter().enumerate() { if keep[i] { out.push_str(it.trim_end()); out.push('\n'); } }
    out
}

/// `min`: sin seguimiento de línea (`sb_line`): archivo más pequeño y rápido; los errores salen sin número de línea
pub fn emit_opts(p: &Program, kind: Out, title: &str, min: bool) -> Result<String, String> {
    // los `html{}` del nivel principal van escritos en la página, antes del programa: así sus <script> se ejecutan
    let mut page_html = String::new();
    let page = matches!(kind, Out::Html | Out::HtmlAssets);
    let stmts: Vec<Stmt> = p.stmts.iter().filter(|s| {
        if let Stmt::Expr(Expr { k: EK::Call(n, a), .. }) = s {
            if page && n == "__native" {
                if let [Expr { k: EK::Str(t), .. }, Expr { k: EK::Str(code), .. }] = a.as_slice() {
                    if t == "html" { page_html.push('\n'); page_html.push_str(code.trim()); return false; }
                }
            }
        }
        true
    }).cloned().collect();
    let mut em = Em {
        structs: p.structs.iter().map(|s| (s.name.as_str(), s)).collect(),
        funcs: p.funcs.iter().map(|f| (f.name.as_str(), f)).collect(),
        globals: HashMap::new(),
        out: String::new(), ind: 0, errs: vec![], scopes: vec![], params: HashSet::new(), uid: 0, linenames: Default::default(), skip_line: 0, noline: false,
        types: kind == Out::Ts, top_async: false, html: matches!(kind, Out::Html | Out::HtmlAssets | Out::Spk3d), async_fns: HashSet::new(), async_vals: false,
        i53: INT53.load(std::sync::atomic::Ordering::Relaxed), where_: 0, free: None, ovfl: Default::default(),
    };
    em.analyze_async(p);
    let uses_ui = em.uses_ui(p);
    for s in &p.stmts {
        if let Stmt::Let { name, ty: Some(t), global: true, .. } = s { em.globals.insert(name.as_str(), t.clone()); }
    }
    for s in &p.structs { em.strukt(s); }
    for s in &p.stmts {
        if let Stmt::Let { name, ty, global: true, line, .. } = s {
            match ty {
                Some(t) => {
                    let a = em.ann(t);
                    let d = em.default_of(t);
                    em.line(&format!("let {}{} = {};", id(name), a, d));
                }
                None => em.errs.push(format!("línea {}: no se puede deducir el tipo de la global '{}'", line, name)),
            }
        }
    }
    for f in &p.funcs { if !f.name.starts_with("spk3d.") { em.func(f); } }
    em.line(if em.top_async { "async function sb_top() {" } else { "function sb_top() {" });
    em.ind += 1;
    em.scopes.push(HashMap::new());
    em.stmts(&stmts);
    em.scopes.pop();
    em.ind -= 1;
    em.line("}");
    let ln: Vec<(usize, String)> = em.linenames.iter().map(|(k, v)| (*k, v.clone())).collect();
    for (k, v) in ln { em.line(&format!("sb_lineNames.set({}, {});", k, lit_str(&v))); }
    for l in std::mem::take(&mut em.ovfl) { em.line(&format!("const sb_ov{} = sb_ovfl({});", l, l)); }
    let aw = |b: bool| if b { "await " } else { "" };
    let has_main = em.funcs.contains_key("main");
    let main_async = has_main && em.async_fns.contains("main");
    let run = if em.top_async || main_async {
        format!("sb_run(async () => {{ {}sb_top();{} }});", aw(em.top_async), if has_main { format!(" {}sb_main();", aw(main_async)) } else { String::new() })
    } else if has_main { "sb_run(() => { sb_top(); sb_main(); });".to_string() } else { "sb_run(() => { sb_top(); });".to_string() };
    if kind == Out::Spk3d {
        em.line("sb_args = [];");
        em.line(&format!("sb_run(async () => {{ {}sb_top();{} }});", aw(em.top_async), if has_main { format!(" {}sb_main();", aw(main_async)) } else { String::new() }));
    } else {
        em.line(if matches!(kind, Out::Html | Out::HtmlAssets) { "sb_args = [];" } else { "sb_args = process.argv.slice(2);" });
        em.line(&run);
    }
    if !em.errs.is_empty() { return Err(em.errs.join("\n")); }
    let prog = em.out;
    let ui_text = if matches!(kind, Out::Html) && uses_ui { ui_parts(&prog) } else { String::new() };
    let rt = shake(RUNTIME, &[&prog, &ui_text]);
    // `min`: además se quitan comentarios, sangrías y líneas vacías (sin renombrar: mismo comportamiento)
    let (rt, prog) = if min && kind != Out::Ts { (minjs(&rt), minjs(&prog)) } else { (rt, prog) };
    let prog = line_map(&prog, min);
    let ui_min: String = if min { minjs(&ui_text) } else { ui_text };
    Ok(match kind {
        Out::Ts => format!("// Generado por `spk ts`. No lo edites a mano. Ejecutar: bun archivo.ts\n// @ts-nocheck\n{}\n// ---- programa ----\n{}", rt, prog),
        Out::Spk3d => format!("// Generado por spk (#@spk3d). Script de Spk3d: no lo edites a mano.\n{}\n{}", rt, prog.replace("sb_args = process.argv.slice(2);\n", "")),
        Out::Js => format!("// Generado por `spk js`. No lo edites a mano. Ejecutar: node archivo.js\n{}\n// ---- programa ----\n{}", rt, prog),
        Out::HtmlAssets => {
            let t = title.replace('&', "&amp;").replace('<', "&lt;");
            let (body, ui, css) = if uses_ui {
                ("<canvas id=\"spk-canvas\" width=\"800\" height=\"500\"></canvas><div id=\"spk-ui-layer\"></div>", "<script src=\"assets/js/sb_ui.js\"></script>\n", "<link rel=\"stylesheet\" href=\"assets/css/sb_ui.css\">")
            } else { ("<pre id=\"spork-console\"></pre>", "", "<link rel=\"stylesheet\" href=\"assets/css/sb_ui.css\">") };
            format!("<!doctype html>\n<html data-theme=\"dark\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{}</title>\n{}</head>\n<body>{}{}\n<script src=\"assets/js/sb_runtime.js\"></script>\n{}<script>\n{}</script></body></html>\n", t, css, body, page_html, ui, prog.replace("</script", "<\\/script"))
        }
        Out::Html => {
            let t = title.replace('&', "&amp;").replace('<', "&lt;");
            let esc = |x: &str| x.replace("</script", "<\\/script");
            let (body, ui) = if uses_ui {
                ("<canvas id=\"spk-canvas\" width=\"800\" height=\"500\"></canvas><div id=\"spk-ui-layer\"></div>", ui_min.as_str())
            } else { ("<pre id=\"spork-console\"></pre>", "") };
            format!("<!doctype html>\n<html data-theme=\"dark\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{}</title>\n<style>{}</style></head>\n<body>{}{}\n<script>\n{}\n{}\n// ---- programa ----\n{}</script></body></html>\n", t, UI_CSS, body, page_html, esc(&rt), esc(ui), esc(&prog))
        }
    })
}

impl<'a> Em<'a> {
    fn uses_ui(&self, p: &Program) -> bool {
        let mut found = false;
        let mut fs: Vec<Stmt> = p.stmts.clone();
        for f in &p.funcs { fs.extend(f.body.iter().cloned()); }
        crate::hof::for_exprs(&mut fs, &mut |e| if let EK::Call(n, _) = &e.k { if GUI_BUILTINS.contains(&n.as_str()) || n == "wait" { found = true; } });
        found && self.html
    }

    /// ¿esta llamada puede esperar? (`wait` y `time.sleep` en el navegador; funciones que las llaman, de forma transitiva)
    fn is_async_call(&self, n: &str) -> bool {
        (self.html && (n == "wait" || HTML_ASYNC.contains(&n))) || self.async_fns.contains(n) || matches!(n, "spk3d.decir" | "spk3d.decir_a" | "spk3d.elegir" | "spk3d.esperar" | "spk3d.batalla")
    }

    /// calcula qué funciones del usuario son `async` (llaman, directa o indirectamente, a `wait`); solo en `html`
    fn analyze_async(&mut self, p: &Program) {
        if !self.html { return; }
        loop {
            let mut changed = false;
            // ¿alguna función async se usa como valor? entonces las llamadas indirectas también esperan
            let mut vals = false;
            let mut all: Vec<Stmt> = p.stmts.clone();
            for f in &p.funcs { all.extend(f.body.iter().cloned()); }
            let fnames = self.async_fns.clone();
            crate::hof::for_exprs(&mut all, &mut |e| match &e.k { EK::Var(n) | EK::Bind(n, _) if fnames.contains(n) => vals = true, _ => {} });
            self.async_vals = vals;
            for f in &p.funcs {
                if self.async_fns.contains(&f.name) { continue; }
                if self.body_async(&f.body) { self.async_fns.insert(f.name.clone()); changed = true; }
            }
            if !changed { break; }
        }
        self.top_async = self.body_async(&p.stmts);
    }

    fn body_async(&self, body: &[Stmt]) -> bool {
        let mut b = body.to_vec();
        let mut found = false;
        crate::hof::for_exprs(&mut b, &mut |e| if let EK::Call(n, _) = &e.k {
            let indirect = !self.funcs.contains_key(n.as_str()) && crate::native::index(n).is_none() && !GUI_BUILTINS.contains(&n.as_str()) && n != "wait" && !matches!(n.as_str(), "print" | "len" | "int" | "float" | "str" | "sqrt" | "abs" | "random" | "input" | "substr" | "upper" | "lower" | "trim" | "find" | "contains" | "starts_with" | "ends_with" | "replace" | "split" | "join" | "repeat" | "chr" | "ord" | "has" | "keys" | "values" | "remove" | "get" | "push");
            if self.is_async_call(n) || (indirect && self.async_vals) { found = true; }
        });
        found
    }

    fn line(&mut self, s: &str) {
        for _ in 0..self.ind { self.out.push_str("  "); }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn ty(&mut self, t: &Type) -> String {
        match t {
            Type::Int => if self.i53 { "number".into() } else { "bigint".into() }, Type::Float => "number".into(), Type::Str => "string".into(), Type::Bool => "boolean".into(),
            Type::Void => "void".into(), Type::Any | Type::Err | Type::Json => "any".into(),
            Type::Arr(e) => format!("Array<{}>", self.ty(e)),
            Type::Dict(k, v) => format!("Map<{}, {}>", self.ty(k), self.ty(v)),
            Type::Struct(n) => id(n),
            Type::Func(ps, r) => {
                let a: Vec<String> = ps.iter().enumerate().map(|(i, x)| format!("p{}: {}", i, self.ty(x))).collect();
                format!("({}) => {}", a.join(", "), self.ty(r))
            }
        }
    }
    /// `: tipo` si se genera TypeScript, vacío si es JavaScript
    fn ann(&mut self, t: &Type) -> String { if self.types { format!(": {}", self.ty(t)) } else { String::new() } }

    fn default_of(&mut self, t: &Type) -> String {
        match t {
            Type::Int => if self.i53 { "0".into() } else { "0n".into() }, Type::Float => "0".into(), Type::Str => "\"\"".into(), Type::Bool => "false".into(),
            Type::Arr(_) => "[]".into(), Type::Dict(..) => "new Map()".into(),
            _ => if self.types { "undefined as any".into() } else { "undefined".into() },
        }
    }

    fn strukt(&mut self, s: &StructDef) {
        let n = id(&s.name);
        self.line(&format!("class {} {{", n));
        self.ind += 1;
        if self.types { for (f, t) in &s.fields { let k = self.ty(t); self.line(&format!("{}: {};", id(f), k)); } }
        let params: Vec<String> = s.fields.iter().map(|(f, t)| { let a = self.ann(t); format!("{}{}", id(f), a) }).collect();
        self.line(&format!("constructor({}) {{", params.join(", ")));
        for (f, _) in &s.fields { self.line(&format!("  this.{} = {};", id(f), id(f))); }
        self.line("}");
        let show: Vec<String> = s.fields.iter().map(|(f, t)| {
            let v = format!("this.{}", id(f));
            let v = if self.i53 { self.big(v, Some(t)) } else { v };
            format!("\"{}: \" + sb_show({})", f, v)
        }).collect();
        let body = if show.is_empty() { "\"\"".to_string() } else { show.join(" + \", \" + ") };
        self.line(&format!("sbShow() {{ return \"{} {{ \" + {} + \" }}\"; }}", s.name, body));
        let ff: Vec<String> = s.fields.iter().map(|(f, _)| format!("[\"{}\", this.{}]", f, id(f))).collect();
        self.line(&format!("sbFields() {{ return [{}]; }}", ff.join(", ")));
        let cp: Vec<String> = s.fields.iter().map(|(f, _)| format!("sb_cp(this.{})", id(f))).collect();
        self.line(&format!("sbCopy() {{ return new {}({}); }}", n, cp.join(", ")));
        self.ind -= 1;
        self.line("}");
    }

    fn func(&mut self, f: &FuncDef) {
        let ps: Vec<String> = f.params.iter().map(|(n, t)| { let a = self.ann(t); format!("{}{}", id(n), a) }).collect();
        let ret = if f.ret == Type::Void || !self.types { String::new() } else { format!(": {}", self.ty(&f.ret)) };
        let name = id(&f.name);
        let impl_name = if f.memo { format!("{}__impl", name) } else { name.clone() };
        if f.memo {
            let args: Vec<String> = f.params.iter().map(|(n, _)| id(n)).collect();
            self.line(&format!("const {}__memo = new Map();", name));
            let asy = if self.async_fns.contains(&f.name) { "async " } else { "" };
            self.line(&format!("{}function {}({}){} {{", asy, name, ps.join(", "), ret));
            self.line(&format!("  const sb_k = [{}].join(','); if ({}__memo.has(sb_k)) return {}__memo.get(sb_k);", args.join(", "), name, name));
            self.line(&format!("  const r = {}{}({}); {}__memo.set(sb_k, r); return r;", if asy.is_empty() { "" } else { "await " }, impl_name, args.join(", "), name));
            self.line("}");
        }
        let asy = if self.async_fns.contains(&f.name) { "async " } else { "" };
        self.line(&format!("{}function {}({}){} {{", asy, impl_name, ps.join(", "), ret));
        self.ind += 1;
        let mut sc = HashMap::new();
        self.params.clear();
        for (n, t) in &f.params { sc.insert(n.clone(), Some(t.clone())); self.params.insert(n.clone()); }
        self.scopes.push(sc);
        self.stmts(&f.body);
        self.scopes.pop();
        if f.ret != Type::Void && !crate::checker::always_returns(&f.body) { self.line("throw new SbError(\"la función no devuelve ningún valor\");"); }
        self.params.clear();
        self.ind -= 1;
        self.line("}");
    }

    fn lookup(&self, n: &str) -> Option<&Option<Type>> {
        for s in self.scopes.iter().rev() { if let Some(t) = s.get(n) { return Some(t); } }
        None
    }
    fn declare(&mut self, n: &str, t: Option<Type>) { if let Some(s) = self.scopes.last_mut() { s.insert(n.to_string(), t); } }

    // ---- int53 ----
    fn err53(&mut self, what: &str) { let m = format!("línea {}: int53 {}", self.where_, what); if !self.errs.contains(&m) { self.errs.push(m); } }
    fn need(&mut self, e: &Expr) -> Option<Type> {
        let t = self.infer(e);
        if t.is_none() { self.err53("no puede saber el tipo de una expresión; decláralo en una variable con su tipo"); }
        t
    }
    /// cómo pasar a bigint los int que hay dentro de un valor de tipo `t`: None = no hay ninguno
    fn desc(t: &Type) -> Option<String> {
        match t {
            Type::Int => Some("'i'".into()),
            Type::Arr(e) => Self::desc(e).map(|d| format!("['a', {}]", d)),
            Type::Dict(k, v) => {
                let (a, b) = (Self::desc(k), Self::desc(v));
                if a.is_none() && b.is_none() { None } else { Some(format!("['m', {}, {}]", a.unwrap_or_else(|| "0".into()), b.unwrap_or_else(|| "0".into()))) }
            }
            _ => None,
        }
    }
    /// código tal como lo espera el runtime (int = bigint)
    fn big(&self, code: String, t: Option<&Type>) -> String {
        match t {
            Some(Type::Int) => format!("BigInt({})", code),
            Some(t) => match Self::desc(t) { Some(d) => format!("sb_big({}, {})", code, d), None => code },
            None => code,
        }
    }
    fn shown(&mut self, e: &Expr) -> String { let c = self.ex(e); let t = self.need(e); self.big(c, t.as_ref()) }
    /// `b[i]` con b array y b, i simples: el acceso se escribe en el sitio
    fn direct(&self, b: &Expr, i: &Expr) -> bool { self.i53 && matches!(b.k, EK::Var(_)) && is_simple(i) && matches!(self.infer(b), Some(Type::Arr(_))) }
    /// operación aritmética según los tipos
    fn arith(&mut self, op: &str, x: String, y: String, l: &Expr, rhs: &Expr) -> String {
        let (a, b) = (self.infer(l), self.infer(rhs));
        let raw = |t: &Option<Type>| matches!(t, Some(Type::Float) | Some(Type::Str));
        if raw(&a) || raw(&b) { return format!("({} {} {})", x, op, y); }
        if a.is_none() && b.is_none() { self.err53(&format!("no puede saber si '{}' opera con int o float; declara el tipo", op)); return "0".into(); }
        if a.or(b) != Some(Type::Int) { self.err53(&format!("no admite '{}' con este tipo", op)); return "0".into(); }
        if op == "/" { return format!("sb_idiv({}, {})", x, y); }
        if op == "%" { return format!("sb_irem({}, {})", x, y); }
        // un índice circular es menor que su límite: sumarle 1 no puede desbordar
        if self.ring_step(op, l, rhs) { return format!("({} + {})", x, y); }
        // la comprobación va en el sitio (en una función común V8 trataría el resultado como genérico); `* ... + 0` evita -0
        if is_simple(l) && is_simple(rhs) {
            let r = if op == "*" { format!("{} * {} + 0", x, y) } else { format!("{} {} {}", x, op, y) };
            format!("({r} <= {m} && {r} >= -{m} || sb_ovf(), {r})", r = r, m = MAX53)
        } else { format!("sb_ck53({} {} {})", x, op, y) }
    }
    /// ¿se ha demostrado que este acceso no se puede salir? (dentro de la copia rápida de un `for`)
    fn inside(&self, b: &Expr, i: &Expr) -> bool {
        match (&self.free, &b.k, &i.k) { (Some(f), EK::Var(b), EK::Var(i)) => f.idx.contains(&(b.clone(), i.clone())), _ => false }
    }
    fn ring_step(&self, op: &str, l: &Expr, rhs: &Expr) -> bool {
        op == "+" && matches!(rhs.k, EK::Int(1)) && matches!((&self.free, &l.k), (Some(f), EK::Var(n)) if f.inc.contains(n))
    }
    /// `x op y` entre int que va directo a una variable: la comprobación puede ser una sentencia con `throw`, sin llamadas
    fn overflows(&self, op: &str, l: &Expr, rhs: &Expr) -> bool {
        if !self.i53 || !matches!(op, "+" | "-" | "*") { return false; }
        let (a, b) = (self.infer(l), self.infer(rhs));
        if [&a, &b].iter().any(|t| t.is_some() && **t != Some(Type::Int)) || (a.is_none() && b.is_none()) { return false; }
        !self.ring_step(op, l, rhs)
    }
    fn check_line(&mut self, v: &str) {
        self.ovfl.insert(self.where_);
        self.line(&format!("if ({v} > {m} || {v} < -{m}) throw sb_ov{l};", v = v, m = MAX53, l = self.where_));
    }
    fn checked_assign(&mut self, target: &Expr, op: &str, x: String, y: String) {
        self.line("{");
        self.ind += 1;
        self.line(&format!("const sb_t = {} {} {}{};", x, op, y, if op == "*" { " + 0" } else { "" }));
        self.check_line("sb_t");
        self.assign(target, "sb_t".into());
        self.ind -= 1;
        self.line("}");
    }
    /// copia rápida de un `for`: qué se puede quitar y la condición que hay que comprobar antes
    fn unchecked(&mut self, var: &str, body: &[Stmt], from: &str, end: &str) -> Option<Free> {
        let info = {
            let outer = |n: &str| self.lookup(n).is_some() || self.globals.contains_key(n);
            let user = |n: &str| self.funcs.contains_key(n) || self.lookup(n).is_some() || self.globals.contains_key(n);
            crate::ring::analyze(var, body, &outer, &user)?
        };
        let is_int = |em: &Self, n: &str| em.infer(&Expr { k: EK::Var(n.to_string()), line: 0 }) == Some(Type::Int);
        let rings: Vec<(String, Expr)> = info.rings.into_iter().filter(|(k, l)| is_int(self, k) && match &l.k { EK::Var(n) => is_int(self, n), _ => true }).collect();
        let access: Vec<crate::ring::Access> = info.access.into_iter().filter(|a| {
            self.direct(&a.arr, &Expr { k: EK::Var(a.idx.clone()), line: 0 }) && a.ring.as_ref().map_or(true, |r| rings.iter().any(|x| x.0 == *r))
        }).collect();
        if access.is_empty() { return None; }
        let mut guard: Vec<String> = vec![];
        let mut lims: HashMap<String, String> = HashMap::new();
        for (k, l) in &rings { let l = self.ex(l); lims.insert(k.clone(), l); }
        for (k, _) in &rings { let n = id(k); guard.push(format!("{} >= 0 && {} < {}", n, n, lims[k])); }
        for a in &access {
            let arr = self.ex(&a.arr);
            let g = match &a.ring {
                Some(r) => format!("{} <= {}.length", lims[r], arr),
                None => format!("({f} >= {e} || {f} >= 0 && {e} <= {a}.length)", f = from, e = end, a = arr),
            };
            if !guard.contains(&g) { guard.push(g); }
        }
        Some(Free {
            guard: guard.join(" && "),
            idx: access.into_iter().map(|a| (a.name, a.idx)).collect(),
            inc: rings.into_iter().map(|r| r.0).collect(),
        })
    }
    fn for_loop(&mut self, var: &str, body: &[Stmt], head: &str) {
        self.line(head);
        self.ind += 1;
        let mut sc = HashMap::new();
        sc.insert(var.to_string(), Some(Type::Int));
        self.scopes.push(sc);
        self.stmts(body);
        self.scopes.pop();
        self.ind -= 1;
        self.line("}");
    }
    /// tipo que devuelven las funciones incorporadas y nativas (además de las que ya resuelve `infer`)
    fn infer53(&self, e: &Expr) -> Option<Option<Type>> {
        let arr = |t: Type| Type::Arr(Box::new(t));
        match &e.k {
            EK::Lit(n, _) => Some(Some(Type::Struct(n.clone()))),
            EK::Dict(ps) => Some(ps.first().and_then(|(k, v)| Some(Type::Dict(Box::new(self.infer(k)?), Box::new(self.infer(v)?))))),
            EK::Bin(op, a, b) if matches!(op.as_str(), "+" | "-" | "*" | "/" | "%") => {
                let (a, b) = (self.infer(a), self.infer(b));
                Some(if a == Some(Type::Float) || b == Some(Type::Float) { Some(Type::Float) } else { a.or(b) })
            }
            EK::Bind(n, caps) => Some(self.funcs.get(n.as_str()).map(|f| Type::Func(f.params.iter().skip(caps.len()).map(|p| p.1.clone()).collect(), Box::new(f.ret.clone())))),
            EK::Call(n, args) if !self.funcs.contains_key(n.as_str()) => {
                let v = match self.lookup(n) { Some(t) => t.clone(), None => self.globals.get(n.as_str()).cloned() };
                if let Some(v) = v { return Some(match v { Type::Func(_, r) => Some(*r), _ => None }); }
                let a = args.first().and_then(|x| self.infer(x));
                Some(match n.as_str() {
                    "abs" => a,
                    "input" => Some(Type::Str),
                    "split" => Some(arr(Type::Str)),
                    "keys" => match a { Some(Type::Dict(k, _)) => Some(arr(*k)), _ => None },
                    "values" => match a { Some(Type::Dict(_, v)) => Some(arr(*v)), _ => None },
                    "get" => match a { Some(Type::Dict(_, v)) => Some(*v), _ => None },
                    "push" | "remove" => a,
                    "ui_button" | "ui_textbox" | "ui_textarea" | "ui_label" | "ui_checkbox" | "ui_select" | "ui_slider" | "ui_box"
                    | "ui_value" | "mouse_x" | "mouse_y" => Some(Type::Int),
                    "ui_get_text" | "ui_web_next" => Some(Type::Str),
                    "ui_clicked" | "ui_checked" | "key_down" => Some(Type::Bool),
                    _ => match crate::native::index(n) {
                        Some(i) => match crate::native::sig(i).1 {
                            'i' => Some(Type::Int), 'f' => Some(Type::Float), 's' => Some(Type::Str), 'b' => Some(Type::Bool),
                            'a' => Some(arr(Type::Str)), 'l' => Some(arr(Type::Int)), 'j' => Some(Type::Json), 'J' => Some(arr(Type::Json)),
                            'v' => Some(Type::Void), _ => None,
                        },
                        None => return None,
                    },
                })
            }
            _ => None,
        }
    }

    // ---- tipos aproximados (solo para saber si hace falta copiar) ----
    fn infer(&self, e: &Expr) -> Option<Type> {
        if self.i53 { if let Some(t) = self.infer53(e) { return t; } }
        match &e.k {
            EK::Int(_) => Some(Type::Int), EK::Float(_) => Some(Type::Float), EK::Str(_) => Some(Type::Str), EK::Bool(_) => Some(Type::Bool),
            EK::Var(n) => match self.lookup(n) {
                Some(t) => t.clone(),
                None => match self.globals.get(n.as_str()) {
                    Some(t) => Some(t.clone()),
                    None => self.funcs.get(n.as_str()).map(|f| Type::Func(f.params.iter().map(|p| p.1.clone()).collect(), Box::new(f.ret.clone()))),
                },
            },
            EK::Arr(xs) => xs.first().and_then(|x| self.infer(x)).map(|t| Type::Arr(Box::new(t))),
            EK::Un(op, a) => if op == "!" { Some(Type::Bool) } else { self.infer(a) },
            EK::Bin(op, a, _) => match op.as_str() {
                "<" | ">" | "<=" | ">=" | "==" | "!=" | "&&" | "||" => Some(Type::Bool),
                _ => self.infer(a),
            },
            EK::Call(n, _) => {
                if let Some(f) = self.funcs.get(n.as_str()) { return Some(f.ret.clone()); }
                match n.as_str() {
                    "math.sqrt" | "math.sin" | "math.cos" | "math.tan" | "math.asin" | "math.acos" | "math.atan" | "math.atan2" | "math.sinh" | "math.cosh" | "math.tanh" | "math.exp" | "math.log" | "math.log2" | "math.log10" | "math.pow" | "math.floor" | "math.ceil" | "math.round" | "math.trunc" | "math.cbrt" | "math.hypot" => Some(Type::Float),
                    "len" | "int" | "find" | "ord" | "random" => Some(Type::Int),
                    "str" | "substr" | "upper" | "lower" | "trim" | "replace" | "join" | "repeat" | "chr" => Some(Type::Str),
                    "float" | "sqrt" => Some(Type::Float),
                    "contains" | "starts_with" | "ends_with" | "has" => Some(Type::Bool),
                    _ => None,
                }
            }
            EK::Field(b, f) => match self.infer(b) {
                Some(Type::Struct(s)) => self.structs.get(s.as_str()).and_then(|d| d.fields.iter().find(|x| x.0 == *f)).map(|x| x.1.clone()),
                _ => None,
            },
            EK::Index(b, _) => match self.infer(b) {
                Some(Type::Arr(t)) => Some(*t), Some(Type::Dict(_, v)) => Some(*v), Some(Type::Str) => Some(Type::Str), Some(Type::Json) if self.i53 => Some(Type::Json), _ => None,
            },
            _ => None,
        }
    }

    /// ¿puede el contador de `for` ser un Number? Devuelve su valor inicial si arranca en un literal pequeño y en el
    /// cuerpo únicamente indexa arrays o va dentro de float(); en cualquier otro caso sigue siendo BigInt
    fn num_loop(&self, var: &str, from: &Expr, body: &[Stmt]) -> Option<i64> {
        let n = match &from.k { EK::Int(n) if !self.types && !self.i53 && *n >= i32::MIN as i64 && *n <= i32::MAX as i64 => *n, _ => return None };
        let (mut declared, mut bases) = (Vec::new(), Vec::new());
        if !num_stmts(body, var, &mut declared, &mut bases) || declared.iter().any(|d| d == var) { return None; }
        let ok = bases.iter().all(|b: &Expr| root(b).map_or(false, |x| !declared.iter().any(|d| d == x)) && matches!(self.infer(b), Some(Type::Arr(_))));
        if ok { Some(n) } else { None }
    }

    fn floats(&self, a: &Expr, b: &Expr) -> bool { matches!(self.infer(a), Some(Type::Float)) && matches!(self.infer(b), Some(Type::Float)) }

    /// valor que se va a guardar en algún sitio: si viene de un lugar y es agregado, se copia
    fn owned(&mut self, e: &Expr) -> String {
        let s = self.ex(e);
        if is_place(e) && !scalar(&self.infer(e)) { format!("sb_cp({})", s) } else { s }
    }

    fn ex(&mut self, e: &Expr) -> String {
        match &e.k {
            EK::Int(i) => {
                if !self.i53 { return if *i < 0 { format!("({}n)", i) } else { format!("{}n", i) }; }
                if *i > MAX53 || *i < -MAX53 { self.err53(&format!("no admite el número {}", i)); }
                if *i < 0 { format!("({})", i) } else { format!("{}", i) }
            }
            EK::Float(f) => {
                if f.is_nan() { "NaN".into() } else if f.is_infinite() { if *f > 0.0 { "Infinity".into() } else { "(-Infinity)".into() } }
                else if *f < 0.0 || (*f == 0.0 && f.is_sign_negative()) { format!("({:?})", f) } else { format!("{:?}", f) }
            }
            EK::Str(s) => lit_str(s),
            EK::Bool(b) => b.to_string(),
            EK::Var(n) => id(n),
            EK::Un(op, e1) => {
                let a = self.ex(e1);
                if op != "-" { return format!("(!{})", a); }
                if !self.i53 { return format!("sb_neg({})", a); }
                if self.need(e1) == Some(Type::Float) { format!("(-{})", a) } else { format!("(0 - {})", a) }
            }
            EK::Bin(op, a, b) => {
                let (x, y) = (self.ex(a), self.ex(b));
                if self.i53 {
                    let op = op.as_str();
                    if op == "==" || op == "!=" {
                        if matches!(self.infer(a).or_else(|| self.infer(b)), Some(Type::Int | Type::Float | Type::Str | Type::Bool)) { return format!("({} {}= {})", x, op, y); }
                        return format!("{}({}, {})", if op == "==" { "sb_eq" } else { "sb_ne" }, x, y);
                    }
                    return if matches!(op, "+" | "-" | "*" | "/" | "%") { self.arith(op, x, y, a, b) } else { format!("({} {} {})", x, op, y) };
                }
                // float con float: el operador de JS hace lo mismo que la función auxiliar
                if matches!(op.as_str(), "+" | "-" | "*" | "/" | "%") && self.floats(a, b) { return format!("({} {} {})", x, op, y); }
                match op.as_str() {
                    "+" => format!("sb_add({}, {})", x, y), "-" => format!("sb_sub({}, {})", x, y), "*" => format!("sb_mul({}, {})", x, y),
                    "/" => format!("sb_div({}, {})", x, y), "%" => format!("sb_rem({}, {})", x, y),
                    "==" => format!("sb_eq({}, {})", x, y), "!=" => format!("sb_ne({}, {})", x, y),
                    _ => format!("({} {} {})", x, op, y),
                }
            }
            EK::Call(n, args) => self.call(n, args),
            EK::Field(b, f) => format!("{}.{}", self.ex(b), id(f)),
            EK::Index(eb, ei) => {
                let (b, i) = (self.ex(eb), self.ex(ei));
                if self.inside(eb, ei) { return format!("{}[{}]", b, i); }
                if self.direct(eb, ei) { return format!("({i} >= 0 && {i} < {b}.length || sb_oob({b}, {i}), {b}[{i}])", i = i, b = b); }
                format!("{}({}, {})", if self.i53 { "sb_at53" } else { "sb_idx" }, b, i)
            }
            EK::Arr(xs) => { let v: Vec<String> = xs.iter().map(|x| self.owned(x)).collect(); format!("[{}]", v.join(", ")) }
            EK::Dict(ps) => {
                let v: Vec<String> = ps.iter().map(|(k, x)| { let (a, b) = (self.owned(k), self.owned(x)); format!("[{}, {}]", a, b) }).collect();
                format!("sb_dict({})", v.join(", "))
            }
            EK::Lit(n, fs) => {
                let order: Vec<String> = match self.structs.get(n.as_str()) { Some(d) => d.fields.iter().map(|x| x.0.clone()).collect(), None => fs.iter().map(|x| x.0.clone()).collect() };
                let mut v: Vec<String> = vec![];
                for f in &order {
                    match fs.iter().find(|x| x.0 == *f) { Some((_, x)) => { let o = self.owned(x); v.push(o); } None => v.push("undefined".into()) }
                }
                format!("new {}({})", id(n), v.join(", "))
            }
            EK::Bind(n, caps) => {
                let Some(f) = self.funcs.get(n.as_str()).copied() else { self.errs.push(format!("línea {}: lambda '{}' no encontrada", e.line, n)); return "null".into(); };
                self.uid += 1;
                let u = self.uid;
                let mut cn: Vec<String> = vec![];
                let mut cv: Vec<String> = vec![];
                for (i, c) in caps.iter().enumerate() { cn.push(format!("c{}_{}", u, i)); let v = self.owned(c); cv.push(v); }
                let rest: Vec<(String, Type)> = f.params.iter().skip(caps.len()).cloned().collect();
                let decl: Vec<String> = rest.iter().map(|(p, t)| { let a = self.ann(t); format!("{}{}", id(p), a) }).collect();
                let mut call = cn.clone();
                call.extend(rest.iter().map(|(p, _)| id(p)));
                let rt = if f.ret == Type::Void || !self.types { String::new() } else { format!(": {}", self.ty(&f.ret)) };
                format!("(({}) => ({}){} => {}({}))({})", cn.join(", "), decl.join(", "), rt, id(n), call.join(", "), cv.join(", "))
            }
        }
    }

    fn args(&mut self, a: &[Expr]) -> Vec<String> { a.iter().map(|x| self.ex(x)).collect() }

    /// llamada a la API de Spk3d: `spk3d.al_hablar` → `alHablar`, con await en las que esperan y números en vez de bigint
    fn spk3d_call(&mut self, n: &str, a: &[Expr]) -> String {
        let v: Vec<String> = self.args(a).iter().map(|x| format!("sb_js({})", x)).collect();
        let base = &n["spk3d.".len()..];
        match base {
            "guardar" | "guardar_txt" => return format!("(v[{}] = {})", v[0], v[1]),
            "leer" => return format!("BigInt(v[{}] || 0)", v[0]),
            "leer_txt" => return format!("String(v[{}] ?? \"\")", v[0]),
            _ => {}
        }
        let js = match base { "decir_a" => "decir", "dar_n" => "dar", "quitar_n" => "quitar", "aparecer_ex" => "aparecer", b => b };
        let mut name = String::new();
        let mut up = false;
        for c in js.chars() { if c == '_' { up = true; } else if up { name.extend(c.to_uppercase()); up = false; } else { name.push(c); } }
        let c = format!("{}({})", name, v.join(", "));
        match base {
            "decir" | "decir_a" | "esperar" | "batalla" => format!("(await {})", c),
            "elegir" => format!("BigInt(await {})", c),
            "cuenta" | "azar" => format!("BigInt({})", c),
            _ => c,
        }
    }

    fn call53(&mut self, n: &str, a: &[Expr]) -> Option<String> {
        Some(match n {
            "print" => { let v: Vec<String> = a.iter().map(|x| self.shown(x)).collect(); format!("sb_print({})", v.join(", ")) }
            "str" => format!("sb_str({})", self.shown(&a[0])),
            "len" => format!("sb_len53({})", self.args(a)[0]),
            "int" => format!("sb_int53({})", self.args(a)[0]),
            "float" => {
                let t = self.infer(&a[0]);
                let x = self.args(a).remove(0);
                if matches!(t, Some(Type::Int | Type::Float)) { x } else { format!("sb_float({})", x) }
            }
            "abs" => format!("Math.abs({})", self.args(a)[0]),
            "random" => format!("Number(sb_random(BigInt({})))", self.args(a)[0]),
            "find" | "ord" => format!("Number(sb_{}({}))", n, self.args(a).join(", ")),
            "chr" => format!("sb_chr(BigInt({}))", self.args(a)[0]),
            "repeat" => { let x = self.args(a); format!("sb_repeat({}, BigInt({}))", x[0], x[1]) }
            _ => return None,
        })
    }

    fn call(&mut self, n: &str, a: &[Expr]) -> String {
        if self.i53 {
            if n.starts_with("spk3d.") { self.err53("no vale en programas de spk3d"); return "null".into(); }
            if !self.funcs.contains_key(n) && self.lookup(n).is_none() && !self.globals.contains_key(n) {
                if let Some(c) = self.call53(n, a) { return c; }
            }
        }
        if n.starts_with("spk3d.") { return self.spk3d_call(n, a); }
        if self.funcs.contains_key(n) { let v = self.args(a); let c = format!("{}({})", id(n), v.join(", ")); return if self.async_fns.contains(n) { format!("(await {})", c) } else { c }; }
        if self.lookup(n).is_some() || self.globals.contains_key(n) { let v = self.args(a); let c = format!("{}({})", id(n), v.join(", ")); return if self.async_vals { format!("(await {})", c) } else { c }; }
        let v = self.args(a);
        // sin página propia (node): `ui.web` abre el archivo en el navegador del sistema y termina
        if n == "ui_web" && !self.html { return format!("nat_ui_web({})", v.first().cloned().unwrap_or_default()); }
        if GUI_BUILTINS.contains(&n) || n == "wait" {
            let g: Vec<String> = if self.i53 { v.iter().zip(a).map(|(x, e)| { let t = self.infer(e); self.big(x.clone(), t.as_ref()) }).collect() } else { v };
            let c = if self.html || n == "wait" { format!("ui_{}({})", n, g.join(", ")) } else { format!("sb_unsupported({})", lit_str(n)) };
            let r = if n == "wait" && self.html { format!("(await {})", c) } else { c };
            return if self.i53 && matches!(n, "mouse_x" | "mouse_y" | "ui_value") { format!("sb_num({})", r) } else { r };
        }
        match n {
            "print" => format!("sb_print({})", v.join(", ")),
            "len" | "int" | "float" | "str" | "sqrt" | "abs" | "random" | "input" | "substr" | "upper" | "lower" | "trim" | "find"
            | "contains" | "starts_with" | "ends_with" | "replace" | "split" | "join" | "repeat" | "chr" | "ord"
            | "has" | "keys" | "values" | "remove" | "get" => format!("sb_{}({})", n, v.join(", ")),
            "push" => { let x = self.owned(&a[1]); format!("sb_push({}, {})", v[0], x) }
            _ if crate::native::index(n).is_some() => {
                if TS_NATIVES.contains(&n) || (self.html && HTML_ASYNC.contains(&n)) {
                    let (params, ret) = crate::native::sig(crate::native::index(n).unwrap());
                    let kinds: Vec<char> = params.chars().collect();
                    let mut conv: Vec<String> = vec![];
                    for (i, (x, c)) in v.iter().zip(kinds).enumerate() {
                        conv.push(if c == 'n' || c == 'f' { format!("sb_n({})", x) }
                            else if !self.i53 || matches!(c, 's' | 'b' | 'a') { x.clone() }
                            else if c == 'i' { format!("BigInt({})", x) }
                            else if c == 'l' { format!("sb_big({}, ['a', 'i'])", x) }
                            else { let t = self.need(&a[i]); self.big(x.clone(), t.as_ref()) });
                    }
                    let c = format!("nat_{}({})", n.replace('.', "_"), conv.join(", "));
                    let r = if self.html && HTML_ASYNC.contains(&n) { format!("(await {})", c) } else { c };
                    if self.i53 && matches!(ret, 'i' | 'l' | 'x') { format!("sb_num({})", r) } else { r }
                } else { format!("sb_unsupported({})", lit_str(n)) }
            }
            _ => format!("sb_unsupported({})", lit_str(n)),
        }
    }

    fn assign(&mut self, target: &Expr, val: String) {
        match &target.k {
            EK::Index(eb, ei) => {
                let (b, i) = (self.ex(eb), self.ex(ei));
                let plain = !val.is_empty() && val.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
                if self.inside(eb, ei) { self.line(&format!("{}[{}] = {};", b, i, val)); }
                else if self.direct(eb, ei) && plain {
                    self.line(&format!("if (!({i} >= 0 && {i} < {b}.length)) sb_oob({b}, {i});", i = i, b = b));
                    self.line(&format!("{}[{}] = {};", b, i, val));
                } else { self.line(&format!("{}({}, {}, {});", if self.i53 { "sb_put53" } else { "sb_set" }, b, i, val)); }
            }
            _ => { let t = self.ex(target); self.line(&format!("{} = {};", t, val)); }
        }
    }

    fn block(&mut self, b: &[Stmt]) {
        self.ind += 1;
        self.scopes.push(HashMap::new());
        self.stmts(b);
        self.scopes.pop();
        self.ind -= 1;
    }

    fn stmts(&mut self, b: &[Stmt]) { for s in b { self.stmt(s); } }

    fn stmt(&mut self, s: &Stmt) {
        let ln = match s {
            Stmt::Let { line, .. } | Stmt::Assign { line, .. } => Some(*line),
            Stmt::Expr(e) => Some(e.line),
            Stmt::If { cond, .. } | Stmt::While { cond, .. } => Some(cond.line),
            Stmt::Return(Some(_), l) => Some(*l),
            _ => None,
        };
        let skip = std::mem::take(&mut self.skip_line);
        if let Some(l) = ln { if l > 0 { self.where_ = l; } }
        if let Some(l) = ln { if l > 0 && l != skip && !self.noline { if l >= 1_000_000 { self.linenames.insert(l, crate::modules::at(l)); } self.line(&format!("sb_line = {};", l)); } }
        match s {
            Stmt::Let { name, ty, mutable, global, init, .. } => {
                if let EK::Bin(op, l, r) = &init.k {
                    if self.overflows(op, l, r) {
                        let (x, y) = (self.ex(l), self.ex(r));
                        if *global { self.checked_assign(&Expr { k: EK::Var(name.clone()), line: init.line }, op, x, y); return; }
                        let t = match ty { Some(t) => Some(t.clone()), None => self.infer(init) };
                        let ann = match ty { Some(t) => self.ann(t), None => String::new() };
                        self.line(&format!("{} {}{} = {} {} {}{};", if *mutable { "let" } else { "const" }, id(name), ann, x, op, y, if op == "*" { " + 0" } else { "" }));
                        self.check_line(&id(name));
                        self.declare(name, t);
                        return;
                    }
                }
                let v = self.owned(init);
                if *global { self.line(&format!("{} = {};", id(name), v)); return; }
                let t = match ty { Some(t) => Some(t.clone()), None => self.infer(init) };
                let ann = match ty { Some(t) => self.ann(t), None => String::new() };
                self.line(&format!("{} {}{} = {};", if *mutable { "let" } else { "const" }, id(name), ann, v));
                self.declare(name, t);
            }
            Stmt::Assign { target, op, value, .. } => {
                if op == "=" {
                    if let (EK::Var(tn), EK::Call(f, args)) = (&target.k, &value.k) {
                        if let Some(EK::Var(an)) = args.first().map(|x| &x.k) {
                            if an == tn && self.lookup(f).is_none() && !self.funcs.contains_key(f.as_str()) {
                                if f == "push" && args.len() == 2 { let x = self.owned(&args[1]); self.line(&format!("{}.push({});", id(tn), x)); return; }
                                if f == "remove" && args.len() == 2 { let k = self.ex(&args[1]); self.line(&format!("{}.delete({});", id(tn), k)); return; }
                            }
                        }
                    }
                    if let EK::Bin(o, l, r) = &value.k {
                        if self.overflows(o, l, r) { let (x, y) = (self.ex(l), self.ex(r)); self.checked_assign(target, o, x, y); return; }
                    }
                    let v = self.owned(value);
                    self.assign(target, v);
                } else {
                    let f = match op.as_str() { "+=" => "sb_add", "-=" => "sb_sub", "*=" => "sb_mul", "/=" => "sb_div", _ => "sb_rem" };
                    let cur = self.ex(target);
                    let v = self.ex(value);
                    if self.overflows(&op[..1], target, value) { self.checked_assign(target, &op[..1], cur, v); return; }
                    let r = if self.i53 { self.arith(&op[..1], cur, v, target, value) }
                        else if self.floats(target, value) { format!("({} {} {})", cur, &op[..1], v) } else { format!("{}({}, {})", f, cur, v) };
                    self.assign(target, r);
                }
            }
            Stmt::Expr(Expr { k: EK::Call(n, a), .. }) if n == "__native" => {
                if let [Expr { k: EK::Str(t), .. }, Expr { k: EK::Str(code), .. }] = a.as_slice() {
                    // js{} en cualquier salida JS/TS; ts{} solo en TypeScript; html{} se añade a la página
                    let ts_out = self.types;
                    match t.as_str() {
                        "js" => for l in code.lines() { self.line(l); },
                        "ts" if ts_out => for l in code.lines() { self.line(l); },
                        "html" if self.html => { let q = lit_str(code); self.line(&format!("document.body.insertAdjacentHTML('beforeend', {});", q)); }
                        _ => {}
                    }
                }
            }
            Stmt::Expr(e) => { let v = self.ex(e); self.line(&format!("{};", v)); }
            Stmt::If { cond, then, els } => {
                let c = self.ex(cond);
                self.line(&format!("if ({}) {{", c));
                let same = if has_call(cond) { 0 } else { cond.line };
                self.skip_line = same;
                self.block(then);
                self.skip_line = 0;
                if els.is_empty() { self.line("}"); } else { self.line("} else {"); self.skip_line = same; self.block(els); self.skip_line = 0; self.line("}"); }
            }
            Stmt::While { cond, body } => {
                let c = self.ex(cond);
                self.line(&format!("while ({}) {{", c));
                self.block(body);
                self.line("}");
            }
            Stmt::Range { var, from, to, body } => {
                let (a, b) = (self.ex(from), self.ex(to));
                let t = if !self.types { "" } else if self.i53 { ": number" } else { ": bigint" };
                self.uid += 1;
                let end = format!("sb_e{}", self.uid);
                if self.i53 {
                    let from_v = format!("sb_a{}", self.uid);
                    if let Some(fast) = self.unchecked(var, body, &from_v, &end) {
                        let head = format!("for (let {}{} = {}; {} < {}; {}++) {{", id(var), t, from_v, id(var), end, id(var));
                        self.line(&format!("const {}{} = {}, {}{} = {};", from_v, t, a, end, t, b));
                        self.line(&format!("if ({}) {{", fast.guard));
                        self.ind += 1; self.free = Some(fast); self.for_loop(var, body, &head); self.free = None; self.ind -= 1;
                        self.line("} else {");
                        self.ind += 1; self.for_loop(var, body, &head); self.ind -= 1;
                        self.line("}");
                        return;
                    }
                }
                match self.num_loop(var, from, body) {
                    Some(n) => self.line(&format!("for (let {} = {}, {} = Number({}); {} < {}; {}++) {{", id(var), n, end, b, id(var), end, id(var))),
                    None => self.line(&format!("for (let {}{} = {}, {}{} = {}; {} < {}; {}++) {{", id(var), t, a, end, t, b, id(var), end, id(var))),
                }
                self.ind += 1;
                let mut sc = HashMap::new();
                sc.insert(var.clone(), Some(Type::Int));
                self.scopes.push(sc);
                self.stmts(body);
                self.scopes.pop();
                self.ind -= 1;
                self.line("}");
            }
            Stmt::Each { var, iter, body } => {
                let it = self.ex(iter);
                let et = match self.infer(iter) { Some(Type::Arr(t)) => Some(*t), Some(Type::Dict(k, _)) => Some(*k), Some(Type::Str) => Some(Type::Str), Some(Type::Json) if self.i53 => Some(Type::Json), _ => None };
                self.line(&format!("for (let {} of sb_iter({})) {{", id(var), it));
                self.ind += 1;
                let mut sc = HashMap::new();
                sc.insert(var.clone(), et);
                self.scopes.push(sc);
                self.stmts(body);
                self.scopes.pop();
                self.ind -= 1;
                self.line("}");
            }
            Stmt::Try { body, var, handler } => {
                self.line("try {");
                self.block(body);
                self.line("} catch (sb_e) {");
                self.ind += 1;
                self.line("if (!(sb_e instanceof SbError)) throw sb_e;");
                let mut sc = HashMap::new();
                if let Some(v) = var {
                    self.line(&format!("const {} = sb_e.message;", id(v)));
                    sc.insert(v.clone(), Some(Type::Str));
                }
                self.scopes.push(sc);
                self.stmts(handler);
                self.scopes.pop();
                self.ind -= 1;
                self.line("}");
            }
            Stmt::Return(e, _) => match e {
                Some(e) => {
                    let copy = match &e.k { EK::Var(n) => (self.params.contains(n) || (self.lookup(n).is_none() && self.globals.contains_key(n.as_str()))) && !scalar(&self.infer(e)), EK::Field(..) | EK::Index(..) => !scalar(&self.infer(e)), _ => false };
                    let v = self.ex(e);
                    self.line(&if copy { format!("return sb_cp({});", v) } else { format!("return {};", v) });
                }
                None => self.line("return;"),
            },
            Stmt::Break(_) => self.line("break;"),
            Stmt::Continue(_) => self.line("continue;"),
        }
    }
}

/// CSS común de la ventana
const UI_CSS: &str = "html,body{margin:0;padding:0;width:100%;height:100%;overflow:hidden;font-family:system-ui,sans-serif}\
:root{--bg:#121212;--fg:#eee;--sf:#1e1e1e;--pr:#6750A4}[data-theme=light]{--bg:#fafafa;--fg:#222;--sf:#fff;--pr:#6750A4}\
body{background:var(--bg);color:var(--fg)}#spork-console{margin:0;padding:12px;font:14px/1.45 ui-monospace,Consolas,monospace;white-space:pre-wrap;word-break:break-word;height:100%;box-sizing:border-box;overflow:auto;background:#101418;color:#e6e6e6}\
#spk-canvas{touch-action:none;position:absolute;left:0;top:0;z-index:1;display:block}#spk-ui-layer{position:absolute;left:0;top:0;width:100%;height:100%;z-index:10;pointer-events:none}\
.spk-ctrl{position:absolute;pointer-events:auto;box-sizing:border-box}.spk-btn{background:var(--pr);color:#fff;border:0;border-radius:99px;font-weight:600;cursor:pointer;padding:6px 16px;font-size:14px}\
.spk-input{background:var(--sf);color:var(--fg);border:1px solid #888;border-radius:8px;padding:6px 12px;font:inherit;font-size:14px;outline:none}.spk-label{color:var(--fg);font-weight:500;font-size:14px;display:flex;align-items:center;user-select:none}\
select{background:var(--sf);color:var(--fg);border:1px solid #888;border-radius:8px;padding:6px}";

/// Página de la ventana para Android: solo el lienzo y el runtime de la interfaz; el programa corre en Kotlin y le manda órdenes por JS.
pub fn ui_page() -> String {
    format!("<!doctype html>\n<html data-theme=\"dark\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>spork</title>\n<style>{}</style></head>\n<body><canvas id=\"spk-canvas\" width=\"800\" height=\"500\"></canvas><div id=\"spk-ui-layer\"></div>\n<script>\n{}\n</script></body></html>\n",
        UI_CSS, UI_RUNTIME.replace("</script", "<\\/script"))
}

/// recorre el cuerpo de un `for`: false si el contador `v` se usa de una forma que exige que sea BigInt
fn num_stmts(ss: &[Stmt], v: &str, declared: &mut Vec<String>, bases: &mut Vec<Expr>) -> bool {
    ss.iter().all(|s| match s {
        Stmt::Let { name, init, .. } => { declared.push(name.clone()); num_expr(init, v, bases) }
        Stmt::Assign { target, value, .. } => num_expr(target, v, bases) && num_expr(value, v, bases),
        Stmt::Expr(e) => num_expr(e, v, bases),
        Stmt::If { cond, then, els } => num_expr(cond, v, bases) && num_stmts(then, v, declared, bases) && num_stmts(els, v, declared, bases),
        Stmt::While { cond, body } => num_expr(cond, v, bases) && num_stmts(body, v, declared, bases),
        Stmt::Range { var, from, to, body } => { declared.push(var.clone()); num_expr(from, v, bases) && num_expr(to, v, bases) && num_stmts(body, v, declared, bases) }
        Stmt::Each { var, iter, body } => { declared.push(var.clone()); num_expr(iter, v, bases) && num_stmts(body, v, declared, bases) }
        Stmt::Try { body, var, handler } => { declared.extend(var.clone()); num_stmts(body, v, declared, bases) && num_stmts(handler, v, declared, bases) }
        Stmt::Return(e, _) => e.as_ref().map_or(true, |e| num_expr(e, v, bases)),
        Stmt::Break(_) | Stmt::Continue(_) => true,
    })
}

/// variable de la que nace la base de un índice (m[i], p.xs)
fn root(b: &Expr) -> Option<&str> {
    match &b.k { EK::Var(n) => Some(n), EK::Index(a, _) | EK::Field(a, _) => root(a), _ => None }
}

fn num_expr(e: &Expr, v: &str, bases: &mut Vec<Expr>) -> bool {
    let is_var = |x: &Expr| matches!(&x.k, EK::Var(n) if n == v);
    match &e.k {
        EK::Var(n) => n != v,
        EK::Call(n, _) if n == "__native" => false,
        EK::Call(n, a) if n == "float" && a.len() == 1 && is_var(&a[0]) => true,
        EK::Index(b, i) if is_var(i) && root(b).is_some() => { bases.push((**b).clone()); num_expr(b, v, bases) }
        EK::Un(_, a) | EK::Field(a, _) => num_expr(a, v, bases),
        EK::Bin(_, a, b) | EK::Index(a, b) => num_expr(a, v, bases) && num_expr(b, v, bases),
        EK::Call(_, xs) | EK::Arr(xs) | EK::Bind(_, xs) => xs.iter().all(|x| num_expr(x, v, bases)),
        EK::Lit(_, fs) => fs.iter().all(|(_, x)| num_expr(x, v, bases)),
        EK::Dict(ps) => ps.iter().all(|(k, x)| num_expr(k, v, bases) && num_expr(x, v, bases)),
        EK::Int(_) | EK::Float(_) | EK::Str(_) | EK::Bool(_) => true,
    }
}
