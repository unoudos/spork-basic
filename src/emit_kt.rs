//! Emisor de Kotlin: traduce el programa ya enlazado, comprobado y podado (el mismo AST que ejecutan el
//! intérprete y el JIT) a un único archivo `.kt` con su runtime (`kt/runtime.kt`).
//! Semántica de valores: los arrays, diccionarios y structs se copian al asignarlos desde un lugar (`sb_cp`),
//! igual que en el intérprete; los errores son excepciones `SbError` que `try/catch` captura.
use crate::ast::*;
use std::collections::{HashMap, HashSet};

const RUNTIME: &str = include_str!("../kt/runtime.kt");

/// funciones nativas que tienen versión en `kt/runtime.kt` (`nat_<módulo>_<nombre>`)
/// páginas propias: solo en Android con WebView
const WEB: [&str; 4] = ["ui_web", "ui_js", "ui_web_next", "ui_web_serve"];
/// `ui.web` en la JVM de escritorio: abre el archivo en el navegador del sistema y termina (como en node)
const ABRE_WEB: &str = r#"
fun sb_abre_web(p: String) {
    var a = p
    if (!p.startsWith("http://") && !p.startsWith("https://")) {
        val f = java.io.File(p).absoluteFile
        if (!f.exists()) throw SbError("ui.web: no existe '$p'")
        a = f.path
    }
    val so = System.getProperty("os.name").lowercase()
    val cmd = if (so.startsWith("windows")) "explorer.exe" else if (so.startsWith("mac")) "open" else "xdg-open"
    try { ProcessBuilder(cmd, a).start().waitFor(); sb_print("Abierto en el navegador: $a") }
    catch (e: java.io.IOException) { sb_print("Abre en el navegador: $a") }
    sb_exit(0L)
}
"#;
const UI_SERVER: &str = include_str!("../kt/ui_server.kt");
const UI_ANDROID: &str = include_str!("../kt/ui_android.kt");
const UI_DESKTOP: &str = include_str!("../kt/ui_desktop.kt");
const UI_NATIVE: &str = include_str!("../kt/ui_native.kt");

fn b64_enc(d: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char); o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' }); o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

const KT_NATIVES: &[&str] = &[
    "err.fail",
    "math.sqrt", "math.abs", "math.sin", "math.cos", "math.tan", "math.asin", "math.acos", "math.atan", "math.sinh", "math.cosh",
    "math.tanh", "math.exp", "math.log", "math.log2", "math.log10", "math.floor", "math.ceil", "math.round", "math.trunc",
    "math.cbrt", "math.pow", "math.atan2", "math.min", "math.max", "math.hypot",
    "text.pad_left", "text.pad_right", "text.center", "text.trim_left", "text.trim_right", "text.reverse", "text.count",
    "text.index_of", "text.last_index_of", "text.lines", "text.words", "text.capitalize", "text.title", "text.is_int",
    "text.is_float", "text.is_blank", "text.is_alpha", "text.is_digit", "text.left", "text.right", "text.strip_prefix",
    "text.strip_suffix", "text.replace_first", "text.fixed", "text.hex", "text.bin", "text.from_hex", "text.from_bin", "text.format",
    "os.gps_start", "os.gps_next", "os.gps_stop", "os.vibrate", "os.background", "os.platform", "os.cwd", "os.env", "os.has_env", "os.exit", "os.args",
    "time.millis", "time.now", "time.clock", "time.sleep", "time.local", "time.utc", "time.format", "time.format_utc", "time.make", "time.make_utc",
    "re.is_match", "re.pos", "re.find", "re.groups", "re.find_all", "re.replace", "re.replace_first", "re.split", "re.escape",
    "json.parse", "json.encode", "json.pretty", "json.of", "json.kind", "json.len", "json.keys", "json.items", "json.has", "json.get", "json.to_str", "json.to_int", "json.to_float", "json.to_bool", "json.set", "json.push", "json.read", "json.write", "xml.parse", "xml.read", "xml.encode", "xml.pretty", "xml.write",
    "net.get", "net.get_h", "net.post", "net.status", "net.download", "net.timeout", "net.connect", "net.listen", "net.accept", "net.port", "net.peer", "net.send", "net.send_bytes", "net.recv", "net.recv_bytes", "net.recv_line", "net.eof", "net.timeout_conn", "net.close", "net.ready",
    "text.base64", "text.from_base64", "net.encode", "os.set_env", "os.run", "os.output", "os.chdir",
    "fs.read", "fs.write", "fs.append", "fs.exists", "fs.is_dir", "fs.size", "fs.remove", "fs.mkdir", "fs.lines", "fs.list", "fs.read_bytes", "fs.write_bytes", "fs.write_png",
];

const KEYWORDS: &[&str] = &[
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in", "interface", "is", "null", "object",
    "package", "return", "super", "this", "throw", "true", "try", "typealias", "typeof", "val", "var", "when", "while",
];

fn id(n: &str) -> String {
    let mut s = String::new();
    for c in n.chars() {
        match c {
            '.' => s.push_str("__"),
            '$' => s.push('_'),
            c if c.is_alphanumeric() || c == '_' => s.push(c),
            _ => s.push('_'),
        }
    }
    if n == "main" { return "sb_main".into(); }
    if KEYWORDS.contains(&s.as_str()) { format!("`{}`", s) } else { s }
}

fn lit_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"), '"' => o.push_str("\\\""), '$' => o.push_str("\\$"),
            '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

struct Em<'a> {
    ui: bool,
    web_ok: bool,
    pc: bool,
    structs: HashMap<&'a str, &'a StructDef>,
    funcs: HashMap<&'a str, &'a FuncDef>,
    globals: HashMap<&'a str, Type>,
    out: String,
    ind: usize,
    errs: Vec<String>,
    /// variables visibles (con su tipo si se conoce) y cuáles son parámetros
    scopes: Vec<HashMap<String, Option<Type>>>,
    params: HashSet<String>,
    uid: usize,
    linenames: std::collections::BTreeMap<usize, String>,
    /// de los `kt{}`: sus `import` y los bloques que solo declaran (`fun`, `class`…), que van fuera de las funciones
    imports: Vec<String>,
    tops: Vec<String>,
}

/// ¿el bloque `kt{}` solo declara funciones, clases o tipos? Se miran las líneas sin sangría.
fn kt_decls(code: &[&str]) -> bool {
    let code: Vec<&str> = code.iter().copied().filter(|l| !l.trim().is_empty()).collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let base = code.iter().skip(1).map(|l| indent(l)).min().unwrap_or(0);
    let mut decl = false;
    for (i, l) in code.iter().enumerate() {
        if i > 0 && indent(l) > base { continue; }
        let t = l.trim_start();
        if t.starts_with(['}', ')', '{', '@']) || t.starts_with("//") || t.starts_with("/*") || t.starts_with('*') { continue; }
        let word: String = t.chars().take_while(|c| c.is_alphanumeric()).collect();
        if !matches!(word.as_str(), "fun" | "class" | "object" | "interface" | "data" | "sealed" | "enum" | "annotation" | "typealias" | "abstract" | "open" | "private" | "internal" | "public" | "suspend" | "inline" | "operator" | "infix" | "tailrec" | "external" | "const" | "value") { return false; }
        decl = true;
    }
    decl
}

fn is_place(e: &Expr) -> bool { matches!(e.k, EK::Var(_) | EK::Field(..) | EK::Index(..)) }
fn scalar(t: &Option<Type>) -> bool { matches!(t, Some(Type::Int | Type::Float | Type::Bool | Type::Str | Type::Void | Type::Func(..))) }

pub fn emit(p: &Program) -> Result<String, String> { emit_for(p, false) }

/// `android`: sin `main` de JVM; el punto de entrada es `sbMain(args)` para llamarlo desde una Activity o un servicio
pub fn emit_for(p: &Program, android: bool) -> Result<String, String> {
    let (mut code, _, imports) = emit_cut(p, android, false, false)?;
    // los `import` van antes que cualquier declaración: detrás de la primera línea
    let at = code.find('\n').map_or(0, |i| i + 1);
    code.insert_str(at, &imports);
    Ok(code)
}

/// El mismo código en dos archivos: (`SbRuntime.kt`, el programa)
pub fn emit_split(p: &Program, android: bool) -> Result<(String, String), String> { split(p, android, false, false) }

/// Android con la ventana en Jetpack Compose (`#@kt-and compose`): las funciones `sbui_*` no van en el runtime,
/// sino en `kt/ui_compose.kt`, que se escribe aparte como `SbUi.kt`
pub fn emit_split_compose(p: &Program) -> Result<(String, String), String> { split(p, true, true, false) }

/// Kotlin/Native sin JVM (`#@kt-native`): (`SbUi.kt` con la capa ui.* y la página, el programa). El runtime y el binding de spkui
/// son archivos aparte (kt/runtime_native.kt, kt/native/*), no van en la primera parte.
pub fn emit_split_native(p: &Program) -> Result<(String, String), String> {
    let (ui, program) = split(p, false, false, true)?;
    // sin ventana solo queda el comentario de cabecera: no hay que escribir SbUi.kt ni el binding de spkui
    Ok((if ui.lines().count() <= 1 { String::new() } else { ui }, program))
}

fn split(p: &Program, android: bool, compose: bool, native: bool) -> Result<(String, String), String> {
    let (code, cut, imports) = emit_cut(p, android, compose, native)?;
    let program = format!("// Generado por `spk kt`. No lo edites a mano. El runtime está en SbRuntime.kt.\nimport kotlin.math.*\n{}{}", imports, &code[cut..]);
    Ok((code[..cut].to_string(), program))
}

/// todo el código, la posición donde acaba el runtime y empieza el programa, y los `import` de los `kt{}`
fn emit_cut(p: &Program, android: bool, compose: bool, native: bool) -> Result<(String, usize, String), String> {
    let mut em = Em {
        structs: p.structs.iter().map(|s| (s.name.as_str(), s)).collect(),
        funcs: p.funcs.iter().map(|f| (f.name.as_str(), f)).collect(),
        globals: HashMap::new(),
        out: String::new(), ind: 0, errs: vec![], scopes: vec![], params: HashSet::new(), uid: 0, linenames: Default::default(), imports: vec![], tops: vec![], ui: false, web_ok: android && !compose, pc: !android && !compose && !native,
    };
    let abre_navegador;
    {
        // ventana: en Android la crea la Activity (WebView); en JVM de escritorio, spkui a través de `spk __window`
        let mut fs: Vec<Stmt> = p.stmts.clone();
        for f in &p.funcs { fs.extend(f.body.iter().cloned()); }
        let (mut gui, mut waits) = (false, false);
        crate::hof::for_exprs(&mut fs, &mut |e| if let EK::Call(n, _) = &e.k { if n == "wait" { waits = true; } else if crate::emit_ts::GUI_BUILTINS.contains(&n.as_str()) { gui = true; } });
        let mut web = false;
        crate::hof::for_exprs(&mut fs, &mut |e| if let EK::Call(n, _) = &e.k { if WEB.contains(&n.as_str()) { web = true; } });
        abre_navegador = web && !android && !compose && !native;
        em.ui = gui || (android && (waits || web));   // en escritorio `wait` solo cuenta si hay ventana
    }
    for s in &p.stmts {
        if let Stmt::Let { name, ty: Some(t), global: true, .. } = s { em.globals.insert(name.as_str(), t.clone()); }
    }
    em.out.push_str("// Generado por `spk kt`. No lo edites a mano.\n");
    if !native { em.out.push_str(RUNTIME); }
    if em.ui && native { em.out.push_str(UI_NATIVE); }
    if em.ui && !compose {
        if !native { em.out.push_str(UI_ANDROID); }
        if android {
            let mut fs: Vec<Stmt> = p.stmts.clone();
            for f in &p.funcs { fs.extend(f.body.iter().cloned()); }
            let mut sirve = false;
            crate::hof::for_exprs(&mut fs, &mut |e| if let EK::Call(n, _) = &e.k { if n == "ui_web_serve" { sirve = true; } });
            if sirve { em.out.push_str(UI_SERVER); }
        }
        if !android && !native { em.out.push_str(UI_DESKTOP); }
        let b64 = b64_enc(crate::emit_ts::ui_page().as_bytes());
        em.out.push_str("fun sb_page_b64(): String = listOf(\n");
        for ch in b64.as_bytes().chunks(8000) { em.out.push_str(&format!("    \"{}\",\n", std::str::from_utf8(ch).unwrap())); }
        em.out.push_str(").joinToString(\"\")\n");
    }
    if abre_navegador { em.out.push_str(ABRE_WEB); }
    let cut = em.out.len();
    em.out.push_str("\n// ---- programa ----\n");
    let tops_at = em.out.len();
    for s in &p.structs { em.strukt(s); }
    for s in &p.stmts {
        if let Stmt::Let { name, ty, global: true, line, .. } = s {
            match ty {
                Some(t) => {
                    let k = em.kt_ty(t);
                    if matches!(t, Type::Struct(_) | Type::Func(..) | Type::Any | Type::Err | Type::Json) { em.line(&format!("lateinit var {}: {}", id(name), k)); }
                    else { let d = em.default_of(t); em.line(&format!("var {}: {} = {}", id(name), k, d)); }
                }
                None => em.errs.push(format!("línea {}: no se puede deducir el tipo de la global '{}'", line, name)),
            }
        }
    }
    for f in &p.funcs { em.func(f); }
    em.line("fun sb_top() {");
    em.ind += 1;
    em.scopes.push(HashMap::new());
    em.stmts(&p.stmts);
    em.scopes.pop();
    em.ind -= 1;
    em.line("}");
    let ln: Vec<(usize, String)> = em.linenames.iter().map(|(k, v)| (*k, v.clone())).collect();
    em.line("val sb_lineNames_init = run {");
    for (k, v) in ln { em.line(&format!("    sb_lineNames[{}] = {}", k, lit_str(&v))); }
    em.line("}");
    em.line(if android && !native { "fun sbMain(args: Array<String> = arrayOf()) {" } else { "fun main(args: Array<String>) {" });
    em.line("    sb_args.addAll(args)");
    let body = if em.funcs.contains_key("main") { "sb_top(); sb_main()" } else { "sb_top()" };
    if em.ui && native { em.line(&format!("    SbNativeHost.launch {{ sb_run {{ {} }} }}", body)); }
    else { em.line(&format!("    sb_run {{ {} }}", body)); }
    if em.ui && !android && !native { em.line("    SbHost.waitClose()"); }
    em.line("}");
    let tops: String = em.tops.iter().map(|b| format!("{}\n", b)).collect();
    em.out.insert_str(tops_at, &tops);
    let imports: String = em.imports.iter().map(|l| format!("{}\n", l)).collect();
    if em.errs.is_empty() { Ok((em.out, cut, imports)) } else { Err(em.errs.join("\n")) }
}

impl<'a> Em<'a> {
    fn line(&mut self, s: &str) {
        for _ in 0..self.ind { self.out.push_str("    "); }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn kt_ty(&mut self, t: &Type) -> String {
        match t {
            Type::Int => "Long".into(), Type::Float => "Double".into(), Type::Str => "String".into(), Type::Bool => "Boolean".into(),
            Type::Void => "Unit".into(), Type::Any | Type::Err => "Any?".into(),
            Type::Arr(e) => format!("MutableList<{}>", self.kt_ty(e)),
            Type::Dict(k, v) => format!("MutableMap<{}, {}>", self.kt_ty(k), self.kt_ty(v)),
            Type::Struct(n) => id(n),
            Type::Json => "SbJ".into(),
            Type::Func(ps, r) => {
                let a: Vec<String> = ps.iter().map(|x| self.kt_ty(x)).collect();
                format!("({}) -> {}", a.join(", "), self.kt_ty(r))
            }
        }
    }

    fn default_of(&mut self, t: &Type) -> String {
        match t {
            Type::Int => "0L".into(), Type::Float => "0.0".into(), Type::Str => "\"\"".into(), Type::Bool => "false".into(),
            Type::Arr(e) if **e == Type::Float => "SbDA()".into(), Type::Arr(e) if **e == Type::Int => "SbLA()".into(),
            Type::Arr(_) => "mutableListOf()".into(), Type::Dict(..) => "sb_dict()".into(),
            _ => "sb_unsupported(\"global sin inicializar\")".into(),
        }
    }

    fn strukt(&mut self, s: &StructDef) {
        let params: Vec<String> = s.fields.iter().map(|(n, t)| { let k = self.kt_ty(t); format!("var {}: {}", id(n), k) }).collect();
        self.line(&format!("class {}({}) : SbStruct {{", id(&s.name), params.join(", ")));
        let show: Vec<String> = s.fields.iter().map(|(n, _)| format!("\"{}: \" + sb_show({})", n, id(n))).collect();
        let body = if show.is_empty() { "\"\"".to_string() } else { show.join(" + \", \" + ") };
        self.line(&format!("    override fun sbShow(): String = \"{} {{ \" + {} + \" }}\"", s.name, body));
        let ff: Vec<String> = s.fields.iter().map(|(n, _)| format!("\"{}\" to {}", n, id(n))).collect();
        self.line(&format!("    override fun sbFields(): List<Pair<String, Any?>> = listOf({})", ff.join(", ")));
        let cp: Vec<String> = s.fields.iter().map(|(n, t)| if scalar(&Some(t.clone())) { id(n) } else { format!("sb_cp({})", id(n)) }).collect();
        self.line(&format!("    override fun sbCopy(): SbStruct = {}({})", id(&s.name), cp.join(", ")));
        let eq: Vec<String> = s.fields.iter().map(|(n, _)| format!("{} == other.{}", id(n), id(n))).collect();
        self.line(&format!("    override fun equals(other: Any?): Boolean = other is {}{}", id(&s.name), if eq.is_empty() { String::new() } else { format!(" && {}", eq.join(" && ")) }));
        let hs: Vec<String> = s.fields.iter().map(|(n, _)| id(n)).collect();
        self.line(&format!("    override fun hashCode(): Int = listOf<Any?>({}).hashCode()", hs.join(", ")));
        self.line("}");
    }

    fn func(&mut self, f: &FuncDef) {
        let ps: Vec<String> = f.params.iter().map(|(n, t)| { let k = self.kt_ty(t); format!("{}: {}", id(n), k) }).collect();
        let ret = if f.ret == Type::Void { String::new() } else { format!(": {}", self.kt_ty(&f.ret)) };
        let name = id(&f.name);
        let impl_name = if f.memo { format!("{}__impl", name) } else { name.clone() };
        if f.memo {
            let kt: Vec<String> = f.params.iter().map(|_| "Long".to_string()).collect();
            let args: Vec<String> = f.params.iter().map(|(n, _)| id(n)).collect();
            self.line(&format!("val {}__memo = HashMap<List<Long>, Long>()", name));
            self.line(&format!("fun {}({}){} {{", name, ps.join(", "), ret));
            self.line(&format!("    val sb_k = listOf<Long>({}); {}__memo[sb_k]?.let {{ return it }}", args.join(", "), name));
            self.line(&format!("    val r = {}({}); {}__memo[sb_k] = r; return r", impl_name, args.join(", "), name));
            self.line("}");
            let _ = kt;
        }
        self.line(&format!("fun {}({}){} {{", impl_name, ps.join(", "), ret));
        self.ind += 1;
        let mut sc = HashMap::new();
        self.params.clear();
        for (n, t) in &f.params { sc.insert(n.clone(), Some(t.clone())); self.params.insert(n.clone()); }
        self.scopes.push(sc);
        self.stmts(&f.body);
        self.scopes.pop();
        if f.ret != Type::Void { self.line("throw SbError(\"la función no devuelve ningún valor\")"); }
        self.params.clear();
        self.ind -= 1;
        self.line("}");
    }

    fn lookup(&self, n: &str) -> Option<&Option<Type>> {
        for s in self.scopes.iter().rev() { if let Some(t) = s.get(n) { return Some(t); } }
        None
    }
    fn declare(&mut self, n: &str, t: Option<Type>) { if let Some(s) = self.scopes.last_mut() { s.insert(n.to_string(), t); } }

    // ---- tipos aproximados (solo para saber si hace falta copiar) ----
    fn infer(&self, e: &Expr) -> Option<Type> {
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
                Some(Type::Arr(t)) => Some(*t), Some(Type::Dict(_, v)) => Some(*v), Some(Type::Str) => Some(Type::Str), _ => None,
            },
            _ => None,
        }
    }

    /// valor que se va a guardar en algún sitio: si viene de un lugar y es agregado, se copia
    fn owned(&mut self, e: &Expr) -> String {
        let s = self.ex(e);
        if is_place(e) && !scalar(&self.infer(e)) {
            if let Some(Type::Struct(n)) = self.infer(e) { format!("({}.sbCopy() as {})", s, id(&n)) } else { format!("sb_cp({})", s) }
        } else { s }
    }

    fn ex(&mut self, e: &Expr) -> String {
        match &e.k {
            EK::Int(i) => if *i == i64::MIN { "Long.MIN_VALUE".into() } else { format!("{}L", i) },
            EK::Float(f) => { let s = format!("{:?}", f); if f.is_finite() { s } else if f.is_nan() { "Double.NaN".into() } else if *f > 0.0 { "Double.POSITIVE_INFINITY".into() } else { "Double.NEGATIVE_INFINITY".into() } }
            EK::Str(s) => lit_str(s),
            EK::Bool(b) => b.to_string(),
            EK::Var(n) => {
                if self.lookup(n).is_none() && !self.globals.contains_key(n.as_str()) && self.funcs.contains_key(n.as_str()) { format!("::{}", id(n)) } else { id(n) }
            }
            EK::Un(op, a) => { let a = self.ex(a); if op == "-" { format!("sb_neg({})", a) } else { format!("(!{})", a) } }
            EK::Bin(op, a, b) => {
                let (x, y) = (self.ex(a), self.ex(b));
                let f = match op.as_str() { "+" => "sb_add", "-" => "sb_sub", "*" => "sb_mul", "/" => "sb_div", "%" => "sb_rem", _ => "" };
                if !f.is_empty() { format!("{}({}, {})", f, x, y) } else { format!("({} {} {})", x, op, y) }
            }
            EK::Call(n, args) => self.call(n, args),
            EK::Field(b, f) => format!("{}.{}", self.ex(b), id(f)),
            EK::Index(b, i) => format!("sb_idx({}, {})", self.ex(b), self.ex(i)),
            EK::Arr(xs) => {
                let v: Vec<String> = xs.iter().map(|x| self.owned(x)).collect();
                match xs.first().and_then(|x| self.infer(x)) {
                    Some(Type::Float) => format!("sb_dl({})", v.join(", ")),
                    Some(Type::Int) => format!("sb_ll({})", v.join(", ")),
                    Some(t @ (Type::Func(..) | Type::Arr(_))) => { let k = self.kt_ty(&t); format!("mutableListOf<{}>({})", k, v.join(", ")) }
                    _ => format!("mutableListOf({})", v.join(", ")),
                }
            }
            EK::Dict(ps) => {
                let v: Vec<String> = ps.iter().map(|(k, x)| { let (a, b) = (self.owned(k), self.owned(x)); format!("{} to {}", a, b) }).collect();
                format!("sb_dict({})", v.join(", "))
            }
            EK::Lit(n, fs) => {
                let v: Vec<String> = fs.iter().map(|(f, x)| { let o = self.owned(x); format!("{} = {}", id(f), o) }).collect();
                format!("{}({})", id(n), v.join(", "))
            }
            EK::Bind(n, caps) => {
                let Some(f) = self.funcs.get(n.as_str()).copied() else { self.errs.push(format!("línea {}: lambda '{}' no encontrada", e.line, n)); return "null".into(); };
                self.uid += 1;
                let u = self.uid;
                let mut pre = String::new();
                let mut names: Vec<String> = vec![];
                for (i, c) in caps.iter().enumerate() {
                    let v = self.owned(c);
                    pre.push_str(&format!("val c{}_{} = {}; ", u, i, v));
                    names.push(format!("c{}_{}", u, i));
                }
                let rest: Vec<(String, Type)> = f.params.iter().skip(caps.len()).cloned().collect();
                let decl: Vec<String> = rest.iter().map(|(p, t)| { let k = self.kt_ty(t); format!("{}: {}", id(p), k) }).collect();
                let mut call = names.clone();
                call.extend(rest.iter().map(|(p, _)| id(p)));
                { let rt = self.kt_ty(&f.ret); format!("run {{ {}fun({}): {} = {}({}) }}", pre, decl.join(", "), rt, id(n), call.join(", ")) }
            }
        }
    }

    fn args(&mut self, a: &[Expr]) -> Vec<String> { a.iter().map(|x| self.ex(x)).collect() }

    fn call(&mut self, n: &str, a: &[Expr]) -> String {
        if self.lookup(n).is_some() || self.globals.contains_key(n) { let v = self.args(a); return format!("{}({})", id(n), v.join(", ")); }
        if self.funcs.contains_key(n) { let v = self.args(a); return format!("{}({})", id(n), v.join(", ")); }
        let v = self.args(a);
        match n {
            "print" => format!("sb_print({})", v.join(", ")),
            "len" | "int" | "float" | "str" | "sqrt" | "abs" | "random" | "input" | "substr" | "upper" | "lower" | "trim" | "find"
            | "contains" | "starts_with" | "ends_with" | "replace" | "split" | "join" | "repeat" | "chr" | "ord"
            | "has" | "keys" | "values" | "remove" | "get" => format!("sb_{}({})", n, v.join(", ")),
            "push" => { let x = self.owned(&a[1]); format!("sb_push({}, {})", v[0], x) }
            _ if self.ui && (crate::emit_ts::GUI_BUILTINS.contains(&n) || n == "wait") => format!("sbui_{}({})", n, v.join(", ")),
            // JVM de escritorio: no hay ventana propia, la página se abre en el navegador
            "ui_web" if !self.web_ok && self.pc => format!("sb_abre_web({})", v.first().cloned().unwrap_or_default()),
            _ if WEB.contains(&n) => {
                if !self.web_ok {
                    let m = "ui.web, ui.js, ui.web_next y ui.web_serve solo están en Kotlin con `#@kt-and` (WebView); ni en `#@kt` ni con `compose`".to_string();
                    if !self.errs.contains(&m) { self.errs.push(m); }
                }
                format!("sbui_{}({})", n, v.join(", "))
            }
            _ if crate::native::index(n).is_some() => {
                if KT_NATIVES.contains(&n) {
                    let (params, _) = crate::native::sig(crate::native::index(n).unwrap());
                    let conv: Vec<String> = v.iter().zip(params.chars()).map(|(x, c)| if c == 'n' { format!("sb_n({})", x) } else { x.clone() }).collect();
                    format!("nat_{}({})", n.replace('.', "_"), conv.join(", "))
                } else { format!("sb_unsupported({})", lit_str(n)) }
            }
            _ => format!("sb_unsupported({})", lit_str(n)),
        }
    }

    fn target_read(&mut self, t: &Expr) -> String { self.ex(t) }

    fn assign(&mut self, target: &Expr, val: String) {
        match &target.k {
            EK::Index(b, i) => { let (b, i) = (self.ex(b), self.ex(i)); self.line(&format!("sb_set({}, {}, {})", b, i, val)); }
            _ => { let t = self.ex(target); self.line(&format!("{} = {}", t, val)); }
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
        if let Some(l) = ln { if l > 0 { if l >= 1_000_000 { self.linenames.insert(l, crate::modules::at(l)); } self.line(&format!("sb_line = {}", l)); } }
        match s {
            Stmt::Let { name, ty, mutable, global, init, .. } => {
                let mut v = self.owned(init);
                // `var [float] x = []` / `[int]`: arrays primitivos (SbDA/SbLA) en vez de listas con elementos en caja
                if matches!(&init.k, EK::Arr(xs) if xs.is_empty()) {
                    match ty { Some(Type::Arr(e)) if **e == Type::Float => v = "SbDA()".into(), Some(Type::Arr(e)) if **e == Type::Int => v = "SbLA()".into(), _ => {} }
                }
                if *global { self.line(&format!("{} = {}", id(name), v)); return; }
                let t = match ty { Some(t) => Some(t.clone()), None => self.infer(init) };
                let ann = match ty { Some(t) => { let k = self.kt_ty(t); format!(": {}", k) }
                    // sin tipo declarado, Kotlin deduciría SbDA/SbLA y luego no admitiría otra MutableList: lo fijamos
                    None => match &t { Some(t @ Type::Arr(e)) if matches!(**e, Type::Float | Type::Int) => { let k = self.kt_ty(t); format!(": {}", k) } _ => String::new() } };
                self.line(&format!("{} {}{} = {}", if *mutable { "var" } else { "val" }, id(name), ann, v));
                self.declare(name, t);
            }
            Stmt::Assign { target, op, value, .. } => {
                if op == "=" {
                    // a = push(a, x)  ->  a.add(x);   d = remove(d, k)  ->  d.remove(k)
                    if let (EK::Var(tn), EK::Call(f, args)) = (&target.k, &value.k) {
                        if let Some(EK::Var(an)) = args.first().map(|x| &x.k) {
                            if an == tn && self.lookup(f).is_none() && !self.funcs.contains_key(f.as_str()) {
                                if f == "push" && args.len() == 2 { let x = self.owned(&args[1]); self.line(&format!("sb_app({}, {})", id(tn), x)); return; }
                                if f == "remove" && args.len() == 2 { let k = self.ex(&args[1]); self.line(&format!("{}.remove({})", id(tn), k)); return; }
                            }
                        }
                    }
                    let v = self.owned(value);
                    self.assign(target, v);
                } else {
                    let f = match op.as_str() { "+=" => "sb_add", "-=" => "sb_sub", "*=" => "sb_mul", "/=" => "sb_div", _ => "sb_rem" };
                    let cur = self.target_read(target);
                    let v = self.ex(value);
                    self.assign(target, format!("{}({}, {})", f, cur, v));
                }
            }
            Stmt::Expr(Expr { k: EK::Call(n, a), .. }) if n == "__native" => {
                if let [Expr { k: EK::Str(t), .. }, Expr { k: EK::Str(code), .. }] = a.as_slice() {
                    if t != "kt" { return; }
                    let (imports, rest): (Vec<&str>, Vec<&str>) = code.lines().partition(|l| l.trim_start().starts_with("import "));
                    for l in imports {
                        let l = l.trim().trim_end_matches(';').to_string();
                        if l != "import kotlin.math.*" && !self.imports.contains(&l) { self.imports.push(l); }
                    }
                    if kt_decls(&rest) {
                        let b = rest.join("\n");
                        if !self.tops.contains(&b) { self.tops.push(b); }
                    } else {
                        for l in rest { self.line(l); }
                    }
                }
            }
            Stmt::Expr(e) => { let v = self.ex(e); self.line(&v); }
            Stmt::If { cond, then, els } => {
                let c = self.ex(cond);
                self.line(&format!("if ({}) {{", c));
                self.block(then);
                if els.is_empty() { self.line("}"); } else { self.line("} else {"); self.block(els); self.line("}"); }
            }
            Stmt::While { cond, body } => {
                let c = self.ex(cond);
                self.line(&format!("while ({}) {{", c));
                self.block(body);
                self.line("}");
            }
            Stmt::Range { var, from, to, body } => {
                let (a, b) = (self.ex(from), self.ex(to));
                self.line(&format!("for ({} in ({}) until ({})) {{", id(var), a, b));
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
                let et = match self.infer(iter) { Some(Type::Arr(t)) => Some(*t), Some(Type::Dict(k, _)) => Some(*k), Some(Type::Str) => Some(Type::Str), _ => None };
                let itf = match self.infer(iter) { Some(Type::Arr(t)) if *t == Type::Float => "sb_iterd", Some(Type::Arr(t)) if *t == Type::Int => "sb_iterl", _ => "sb_iter" };
                self.line(&format!("for ({} in {}({})) {{", id(var), itf, it));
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
                self.line("} catch (sb_e: SbError) {");
                self.ind += 1;
                let mut sc = HashMap::new();
                if let Some(v) = var {
                    self.line(&format!("val {} = sb_e.message ?: \"\"", id(v)));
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
                    self.line(&if copy { format!("return sb_cp({})", v) } else { format!("return {}", v) });
                }
                None => self.line("return"),
            },
            Stmt::Break(_) => self.line("break"),
            Stmt::Continue(_) => self.line("continue"),
        }
    }
}
