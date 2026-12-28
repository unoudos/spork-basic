//! Funciones nativas de los módulos de la biblioteca estándar (`lib/*.sb`).
//!
//! Cada módulo las declara con `@native("modulo.nombre") func ...` y el enlazador sustituye las
//! llamadas por el nombre completo (`fs.read`). Esta tabla es la fuente única: el comprobador de tipos
//! saca de aquí los tipos, el intérprete las ejecuta con `call` y el JIT las llama a través de `rt_native`.
use crate::interp::Value;
use std::rc::Rc;

/// (nombre, parámetros, retorno). Códigos de tipo: i = int, f = float, s = string, b = bool,
/// v = void (solo retorno), a = [string] y l = [int] (solo retorno). `n` (solo parámetro) = int o float, se convierte a float.
pub const NATIVES: &[(&str, &str, char)] = &[
    ("hash.sha256", "s", 's'),
    ("hash.md5", "s", 's'),
    ("hash.crc32", "s", 's'),
    ("hash.sha256_archivo", "s", 's'),
    ("hash.md5_archivo", "s", 's'),
    ("hash.crc32_archivo", "s", 's'),
    ("zip.crear", "sa", 'i'),
    ("zip.lista", "s", 'a'),
    ("zip.leer", "ss", 's'),
    ("zip.extraer", "ss", 'i'),
    ("fs.read", "s", 's'),
    ("fs.read_bytes", "sii", 'l'),
    ("fs.write", "ss", 'v'),
    ("fs.write_bytes", "sl", 'v'),
    ("fs.write_png", "siil", 'v'),
    ("fs.append", "ss", 'v'),
    ("fs.exists", "s", 'b'),
    ("fs.is_dir", "s", 'b'),
    ("fs.size", "s", 'i'),
    ("fs.remove", "s", 'v'),
    ("fs.mkdir", "s", 'v'),
    ("fs.lines", "s", 'a'),
    ("fs.list", "s", 'a'),
    ("local_storage.get", "s", 's'),
    ("local_storage.has", "s", 'b'),
    ("local_storage.set", "ss", 'v'),
    ("local_storage.remove", "s", 'v'),
    ("local_storage.clear", "", 'v'),
    ("local_storage.keys", "", 'a'),
    ("session_storage.get", "s", 's'),
    ("session_storage.has", "s", 'b'),
    ("session_storage.set", "ss", 'v'),
    ("session_storage.remove", "s", 'v'),
    ("session_storage.clear", "", 'v'),
    ("session_storage.keys", "", 'a'),
    ("sql.open", "s", 'i'),
    ("sql.close", "i", 'v'),
    ("sql.run", "is", 'v'),
    ("sql.exec", "is", 'i'),
    ("sql.exec_with", "isa", 'i'),
    ("sql.last_id", "i", 'i'),
    ("sql.query", "is", 's'),
    ("sql.query_with", "isa", 's'),
    ("os.gps_start", "", 'b'),
    ("os.gps_next", "", 's'),
    ("os.gps_stop", "", 'v'),
    ("os.vibrate", "i", 'v'),
    ("os.background", "b", 'b'),
    ("os.args", "", 'a'),
    ("os.env", "s", 's'),
    ("os.has_env", "s", 'b'),
    ("os.set_env", "ss", 'v'),
    ("os.platform", "", 's'),
    ("os.cwd", "", 's'),
    ("os.chdir", "s", 'v'),
    ("os.exit", "i", 'v'),
    ("os.run", "s", 'i'),
    ("os.output", "s", 's'),
    ("time.now", "", 'f'),
    ("time.millis", "", 'i'),
    ("time.clock", "", 'f'),
    ("time.sleep", "n", 'v'),
    ("time.local", "n", 'l'),
    ("time.utc", "n", 'l'),
    ("time.format", "ns", 's'),
    ("time.format_utc", "ns", 's'),
    ("time.make", "iiiiii", 'f'),
    ("time.make_utc", "iiiiii", 'f'),
    ("net.get", "s", 's'),
    ("net.get_h", "ss", 's'),
    ("net.post", "sss", 's'),
    ("net.status", "s", 'i'),
    ("net.download", "ss", 'i'),
    ("net.encode", "s", 's'),
    ("net.timeout", "i", 'v'),
    ("json.parse", "s", 'j'),
    ("json.encode", "x", 's'),
    ("json.pretty", "x", 's'),
    ("json.of", "x", 'j'),
    ("json.kind", "j", 's'),
    ("json.len", "j", 'i'),
    ("json.keys", "j", 'a'),
    ("json.items", "j", 'J'),
    ("json.has", "js", 'b'),
    ("json.get", "js", 'j'),
    ("json.to_str", "j", 's'),
    ("json.to_int", "j", 'i'),
    ("json.to_float", "j", 'f'),
    ("json.to_bool", "j", 'b'),
    ("json.set", "jsj", 'j'),
    ("json.push", "jj", 'j'),
    ("json.read", "s", 'j'),
    ("json.write", "sx", 'v'),
    ("text.pad_left", "sis", 's'),
    ("text.pad_right", "sis", 's'),
    ("text.center", "sis", 's'),
    ("text.trim_left", "s", 's'),
    ("text.trim_right", "s", 's'),
    ("text.reverse", "s", 's'),
    ("text.count", "ss", 'i'),
    ("text.index_of", "ssi", 'i'),
    ("text.last_index_of", "ss", 'i'),
    ("text.lines", "s", 'a'),
    ("text.words", "s", 'a'),
    ("text.capitalize", "s", 's'),
    ("text.title", "s", 's'),
    ("text.is_int", "s", 'b'),
    ("text.is_float", "s", 'b'),
    ("text.is_blank", "s", 'b'),
    ("text.is_alpha", "s", 'b'),
    ("text.is_digit", "s", 'b'),
    ("text.left", "si", 's'),
    ("text.right", "si", 's'),
    ("text.strip_prefix", "ss", 's'),
    ("text.strip_suffix", "ss", 's'),
    ("text.replace_first", "sss", 's'),
    ("text.fixed", "fi", 's'),
    ("text.hex", "i", 's'),
    ("text.bin", "i", 's'),
    ("text.from_hex", "s", 'i'),
    ("text.from_bin", "s", 'i'),
    ("text.base64", "s", 's'),
    ("text.from_base64", "s", 's'),
    ("text.format", "sa", 's'),
    ("re.is_match", "ss", 'b'),
    ("re.pos", "ss", 'i'),
    ("re.find", "ss", 's'),
    ("re.groups", "ss", 'a'),
    ("re.find_all", "ss", 'a'),
    ("re.replace", "sss", 's'),
    ("re.replace_first", "sss", 's'),
    ("re.split", "ss", 'a'),
    ("re.escape", "s", 's'),
    ("net.connect", "si", 'i'),
    ("net.listen", "i", 'i'),
    ("net.accept", "i", 'i'),
    ("net.port", "i", 'i'),
    ("net.peer", "i", 's'),
    ("net.send", "is", 'v'),
    ("net.send_bytes", "il", 'v'),
    ("net.recv", "ii", 's'),
    ("net.recv_bytes", "ii", 'l'),
    ("net.recv_line", "i", 's'),
    ("net.eof", "i", 'b'),
    ("net.timeout_conn", "ii", 'v'),
    ("net.close", "i", 'v'),
    ("net.ready", "ii", 'b'),
    ("net.ws_connect", "s", 'i'),
    ("net.ws_send", "is", 'v'),
    ("net.ws_recv", "i", 's'),
    ("net.ws_ready", "ii", 'b'),
    ("net.ws_open", "i", 'b'),
    ("net.ws_close", "i", 'v'),
    ("net.ws_listen", "i", 'i'),
    ("net.ws_accept", "i", 'i'),
    ("net.ws_port", "i", 'i'),
    ("serial.ready", "ii", 'b'),
    ("serial.list", "", 'a'),
    ("serial.open", "si", 'i'),
    ("serial.write", "is", 'v'),
    ("serial.write_bytes", "il", 'v'),
    ("serial.read", "ii", 's'),
    ("serial.read_bytes", "ii", 'l'),
    ("serial.read_line", "i", 's'),
    ("serial.eof", "i", 'b'),
    ("serial.timeout", "ii", 'v'),
    ("serial.close", "i", 'v'),
    ("serial.set_dtr", "ib", 'v'),
    ("serial.set_rts", "ib", 'v'),
    ("serial.available", "i", 'i'),
    ("ui.pixels", "iiiiiiil", 'v'),
    ("mix.load", "s", 'i'),
    ("mix.info", "i", 'l'),
    ("mix.peaks", "i", 'l'),
    ("mix.bpm", "i", 'l'),
    ("mix.set", "iifff", 'v'),
    ("mix.play", "f", 'v'),
    ("mix.pause", "", 'f'),
    ("mix.seek", "f", 'v'),
    ("mix.time", "", 'f'),
    ("mix.playing", "", 'b'),
    ("mix.pick", "ss", 's'),
    ("audio.mic_open", "", 'i'),
    ("audio.mic_rate", "i", 'i'),
    ("audio.mic_available", "i", 'i'),
    ("audio.mic_read", "ii", 'l'),
    ("audio.mic_close", "i", 'v'),
    ("xml.parse", "s", 'j'),
    ("xml.read", "s", 'j'),
    ("xml.encode", "j", 's'),
    ("xml.pretty", "j", 's'),
    ("xml.write", "sj", 'v'),
    ("err.fail", "s", 'v'),
    ("math.sqrt", "n", 'f'),
    ("math.abs", "n", 'f'),
    ("math.sin", "n", 'f'),
    ("math.cos", "n", 'f'),
    ("math.tan", "n", 'f'),
    ("math.asin", "n", 'f'),
    ("math.acos", "n", 'f'),
    ("math.atan", "n", 'f'),
    ("math.sinh", "n", 'f'),
    ("math.cosh", "n", 'f'),
    ("math.tanh", "n", 'f'),
    ("math.exp", "n", 'f'),
    ("math.log", "n", 'f'),
    ("math.log2", "n", 'f'),
    ("math.log10", "n", 'f'),
    ("math.floor", "n", 'f'),
    ("math.ceil", "n", 'f'),
    ("math.round", "n", 'f'),
    ("math.trunc", "n", 'f'),
    ("math.cbrt", "n", 'f'),
    ("math.pow", "nn", 'f'),
    ("math.atan2", "nn", 'f'),
    ("math.min", "nn", 'f'),
    ("math.max", "nn", 'f'),
    ("math.hypot", "nn", 'f'),
];


// ---- math: funciones puras sobre floats, con ABI de C para que el JIT las llame directamente ----
extern "C" fn m1_sqrt(x: f64) -> f64 { x.sqrt() }
extern "C" fn m1_abs(x: f64) -> f64 { x.abs() }
extern "C" fn m1_sin(x: f64) -> f64 { x.sin() }
extern "C" fn m1_cos(x: f64) -> f64 { x.cos() }
extern "C" fn m1_tan(x: f64) -> f64 { x.tan() }
extern "C" fn m1_asin(x: f64) -> f64 { x.asin() }
extern "C" fn m1_acos(x: f64) -> f64 { x.acos() }
extern "C" fn m1_atan(x: f64) -> f64 { x.atan() }
extern "C" fn m1_sinh(x: f64) -> f64 { x.sinh() }
extern "C" fn m1_cosh(x: f64) -> f64 { x.cosh() }
extern "C" fn m1_tanh(x: f64) -> f64 { x.tanh() }
extern "C" fn m1_exp(x: f64) -> f64 { x.exp() }
extern "C" fn m1_log(x: f64) -> f64 { x.ln() }
extern "C" fn m1_log2(x: f64) -> f64 { x.log2() }
extern "C" fn m1_log10(x: f64) -> f64 { x.log10() }
extern "C" fn m1_floor(x: f64) -> f64 { x.floor() }
extern "C" fn m1_ceil(x: f64) -> f64 { x.ceil() }
extern "C" fn m1_round(x: f64) -> f64 { x.round() }
extern "C" fn m1_trunc(x: f64) -> f64 { x.trunc() }
extern "C" fn m1_cbrt(x: f64) -> f64 { x.cbrt() }
extern "C" fn m2_pow(x: f64, y: f64) -> f64 { x.powf(y) }
extern "C" fn m2_atan2(x: f64, y: f64) -> f64 { x.atan2(y) }
extern "C" fn m2_min(x: f64, y: f64) -> f64 { x.min(y) }
extern "C" fn m2_max(x: f64, y: f64) -> f64 { x.max(y) }
extern "C" fn m2_hypot(x: f64, y: f64) -> f64 { x.hypot(y) }

pub type F1 = extern "C" fn(f64) -> f64;
pub type F2 = extern "C" fn(f64, f64) -> f64;

/// Dirección de la función de un argumento (`math.sin`...), si `idx` es una.
pub fn f1(idx: usize) -> Option<F1> {
    if idx >= NATIVES.len() { return None; }
    Some(match NATIVES[idx].0 {
        "math.sqrt" => m1_sqrt,
        "math.abs" => m1_abs,
        "math.sin" => m1_sin,
        "math.cos" => m1_cos,
        "math.tan" => m1_tan,
        "math.asin" => m1_asin,
        "math.acos" => m1_acos,
        "math.atan" => m1_atan,
        "math.sinh" => m1_sinh,
        "math.cosh" => m1_cosh,
        "math.tanh" => m1_tanh,
        "math.exp" => m1_exp,
        "math.log" => m1_log,
        "math.log2" => m1_log2,
        "math.log10" => m1_log10,
        "math.floor" => m1_floor,
        "math.ceil" => m1_ceil,
        "math.round" => m1_round,
        "math.trunc" => m1_trunc,
        "math.cbrt" => m1_cbrt,
        _ => return None,
    })
}

/// Dirección de la función de dos argumentos (`math.pow`...), si `idx` es una.
pub fn f2(idx: usize) -> Option<F2> {
    if idx >= NATIVES.len() { return None; }
    Some(match NATIVES[idx].0 {
        "math.pow" => m2_pow,
        "math.atan2" => m2_atan2,
        "math.min" => m2_min,
        "math.max" => m2_max,
        "math.hypot" => m2_hypot,
        _ => return None,
    })
}

fn num(v: &Value) -> Option<f64> {
    match v { Value::Float(f) => Some(*f), Value::Int(i) => Some(*i as f64), _ => None }
}

// ---- os y time ----

static ARGS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Estado de red/args al valor inicial (antes de cada ejecución); los argumentos los fija `set_args`.
pub fn reset() {
    NET_TIMEOUT.store(30, std::sync::atomic::Ordering::Relaxed);
    crate::ext::reset();
    crate::storage::reset();
    crate::sql::reset();
    crate::io::reset();
    crate::audio::reset();
    #[cfg(feature = "hw")]
    crate::ws::reset();
}

/// Argumentos que el programa recibe tras el nombre del archivo (`os.args()`).
pub fn set_args(a: Vec<String>) { *ARGS.lock().unwrap() = a; }
pub fn args() -> Vec<String> { ARGS.lock().unwrap().clone() }

/// Funciones que escriben o cambian el proceso fuera del programa: hay que vaciar antes la salida pendiente.
pub fn needs_flush(idx: usize) -> bool {
    // lo escrito con print tiene que verse antes de quedarse esperando (servidores, bucles con sleep)
    idx < NATIVES.len() && matches!(NATIVES[idx].0, "os.run" | "os.exit" | "time.sleep"
        | "net.accept" | "net.recv" | "net.recv_line" | "net.recv_bytes" | "net.ws_accept" | "net.ws_recv")
}

fn ints(v: Vec<i64>) -> Value { Value::Arr(Rc::new(v.into_iter().map(Value::Int).collect())) }

fn parts<T: chrono::TimeZone>(d: chrono::DateTime<T>) -> Value {
    use chrono::{Datelike, Timelike};
    ints(vec![d.year() as i64, d.month() as i64, d.day() as i64, d.hour() as i64, d.minute() as i64, d.second() as i64,
        d.weekday().number_from_monday() as i64])
}

fn stamp(t: f64) -> Result<(i64, u32), String> {
    if !t.is_finite() { return Err("fecha no válida".into()); }
    let s = t.floor();
    Ok((s as i64, ((t - s) * 1e9) as u32))
}

static NET_TIMEOUT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(30);

#[cfg(feature = "hw")]
fn net_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(NET_TIMEOUT.load(std::sync::atomic::Ordering::Relaxed)))
        .try_proxy_from_env(true)
        .user_agent("spk/0.1")
        .build()
}

#[cfg(feature = "hw")]
fn net_err(url: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(c, _) => format!("'{}' respondió con error HTTP {}", url, c),
        ureq::Error::Transport(t) => {
            let msg = t.to_string();
            let why = match t.kind() {
                ureq::ErrorKind::Dns => "no encuentro el servidor (¿hay conexión?)".to_string(),
                ureq::ErrorKind::ConnectionFailed => "no puedo conectar".to_string(),
                ureq::ErrorKind::InvalidUrl | ureq::ErrorKind::UnknownScheme => "dirección no válida (usa http:// o https://)".to_string(),
                _ if msg.contains("timed out") || msg.contains("timeout") => "tiempo de espera agotado".to_string(),
                _ => msg,
            };
            format!("no puedo acceder a '{}': {}", url, why)
        }
    }
}

#[cfg(not(feature = "hw"))]
fn call_net(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    Ok(match (name, a) {
        ("net.encode", [Str(s)]) => {
            let mut o = String::new();
            for b in s.bytes() { if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { o.push(b as char) } else { o.push_str(&format!("%{:02X}", b)) } }
            Str(Rc::new(o))
        }
        ("net.timeout", [Int(n)]) => { NET_TIMEOUT.store((*n).max(1) as u64, std::sync::atomic::Ordering::Relaxed); Unit }
        (n, _) if n.starts_with("net.") => return Err(format!("{}: no disponible en esta compilación (WebAssembly)", n)),
        _ => return Err("llamada a función nativa no válida".into()),
    })
}

#[cfg(feature = "hw")]
fn call_net(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    let body_of = |r: ureq::Response| -> Result<String, String> {
        let mut b = Vec::new();
        std::io::Read::read_to_end(&mut r.into_reader(), &mut b).map_err(|e| format!("error leyendo la respuesta: {}", e))?;
        Ok(String::from_utf8_lossy(&b).into_owned())
    };
    Ok(match (name, a) {
        ("net.get", [Str(u)]) => Str(Rc::new(body_of(net_agent().get(u).call().map_err(|e| net_err(u, e))?)?)),
        ("net.get_h", [Str(u), Str(h)]) => {
            let (k, v) = h.split_once(':').ok_or("net.get_h: la cabecera debe ser 'Nombre: valor'")?;
            Str(Rc::new(body_of(net_agent().get(u).set(k.trim(), v.trim()).call().map_err(|e| net_err(u, e))?)?))
        }
        ("net.post", [Str(u), Str(body), Str(ct)]) => {
            let ct = if ct.is_empty() { "text/plain; charset=utf-8" } else { ct.as_str() };
            Str(Rc::new(body_of(net_agent().post(u).set("Content-Type", ct).send_string(body).map_err(|e| net_err(u, e))?)?))
        }
        ("net.status", [Str(u)]) => match net_agent().get(u).call() {
            Ok(r) => Int(r.status() as i64),
            Err(ureq::Error::Status(c, _)) => Int(c as i64),
            Err(e) => return Err(net_err(u, e)),
        },
        ("net.download", [Str(u), Str(p)]) => {
            let r = net_agent().get(u).call().map_err(|e| net_err(u, e))?;
            let mut rd = r.into_reader();
            let mut f = std::fs::File::create(p.as_str()).map_err(|e| io_err("escribir", p, &e))?;
            let n = std::io::copy(&mut rd, &mut f).map_err(|e| format!("error descargando '{}': {}", u, e))?;
            Int(n as i64)
        }
        ("net.encode", [Str(s)]) => {
            let mut o = String::new();
            for b in s.bytes() {
                if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { o.push(b as char) } else { o.push_str(&format!("%{:02X}", b)) }
            }
            Str(Rc::new(o))
        }
        ("net.timeout", [Int(n)]) => { NET_TIMEOUT.store((*n).max(1) as u64, std::sync::atomic::Ordering::Relaxed); Unit }
        _ => return Err("llamada a función nativa no válida".into()),
    })
}

fn call_os_time(name: &str, a: &[Value]) -> Option<Result<Value, String>> {
    use chrono::{Local, TimeZone, Utc};
    use Value::*;
    Some(Ok(match (name, a) {
        // móvil: en el PC no hay GPS, vibración ni segundo plano
        ("os.gps_start", []) | ("os.background", [_]) => Bool(false),
        ("os.gps_next", []) => Str(Rc::new(String::new())),
        ("os.gps_stop", []) | ("os.vibrate", [_]) => Unit,
        ("os.args", []) => strs(ARGS.lock().unwrap().clone()),
        ("os.env", [Str(n)]) => Str(Rc::new(std::env::var(n.as_str()).unwrap_or_default())),
        ("os.has_env", [Str(n)]) => Bool(std::env::var_os(n.as_str()).is_some()),
        ("os.set_env", [Str(n), Str(v)]) => {
            if n.is_empty() || n.contains('=') || n.contains('\0') || v.contains('\0') { return Some(Err("nombre de variable no válido".into())); }
            std::env::set_var(n.as_str(), v.as_str());
            Unit
        }
        ("os.platform", []) => Str(Rc::new(std::env::consts::OS.to_string())),
        ("os.cwd", []) => match std::env::current_dir() {
            Ok(p) => Str(Rc::new(p.to_string_lossy().into_owned())),
            Err(e) => return Some(Err(format!("no puedo leer la carpeta actual: {}", e))),
        },
        ("os.chdir", [Str(p)]) => {
            if let Err(e) = std::env::set_current_dir(p.as_str()) { return Some(Err(io_err("entrar en", p, &e))); }
            Unit
        }
        ("os.exit", [Int(c)]) => std::process::exit(*c as i32),
        ("os.run", [Str(c)]) => match shell(c).status() {
            Ok(s) => Int(s.code().unwrap_or(-1) as i64),
            Err(e) => return Some(Err(format!("no puedo ejecutar '{}': {}", c, e))),
        },
        ("os.output", [Str(c)]) => match shell(c).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::inherit()).output() {
            Ok(o) => Str(Rc::new(String::from_utf8_lossy(&o.stdout).into_owned())),
            Err(e) => return Some(Err(format!("no puedo ejecutar '{}': {}", c, e))),
        },
        ("time.now", []) => Float(Utc::now().timestamp_micros() as f64 / 1e6),
        ("time.millis", []) => Int(Utc::now().timestamp_millis()),
        ("time.clock", []) => {
            static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            Float(T0.get_or_init(std::time::Instant::now).elapsed().as_secs_f64())
        }
        ("time.sleep", [x]) => {
            let Some(s) = num(x) else { return Some(Err("argumento no numérico".into())) };
            if s.is_finite() && s > 0.0 { std::thread::sleep(std::time::Duration::from_secs_f64(s.min(1e7))); }
            Unit
        }
        ("time.local", [x]) | ("time.utc", [x]) => {
            let (s, ns) = match stamp(match num(x) { Some(v) => v, None => return Some(Err("argumento no numérico".into())) }) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let Some(d) = Utc.timestamp_opt(s, ns).single() else { return Some(Err("fecha fuera de rango".into())) };
            if name == "time.utc" { parts(d) } else { parts(d.with_timezone(&Local)) }
        }
        ("time.format", [x, Str(f)]) | ("time.format_utc", [x, Str(f)]) => {
            use std::fmt::Write;
            let (s, ns) = match stamp(match num(x) { Some(v) => v, None => return Some(Err("argumento no numérico".into())) }) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let Some(d) = Utc.timestamp_opt(s, ns).single() else { return Some(Err("fecha fuera de rango".into())) };
            let mut out = String::new();
            let ok = if name == "time.format_utc" { write!(out, "{}", d.format(f.as_str())).is_ok() } else { write!(out, "{}", d.with_timezone(&Local).format(f.as_str())).is_ok() };
            if !ok { return Some(Err(format!("formato de fecha no válido: '{}'", f))); }
            Str(Rc::new(out))
        }
        ("time.make", [Int(y), Int(mo), Int(d), Int(h), Int(mi), Int(s)]) | ("time.make_utc", [Int(y), Int(mo), Int(d), Int(h), Int(mi), Int(s)]) => {
            let ymd = chrono::NaiveDate::from_ymd_opt(*y as i32, *mo as u32, *d as u32);
            let hms = ymd.and_then(|x| x.and_hms_opt(*h as u32, *mi as u32, *s as u32));
            let Some(n) = hms else { return Some(Err("fecha u hora no válida".into())) };
            let t = if name == "time.make_utc" { Some(Utc.from_utc_datetime(&n).timestamp()) } else { Local.from_local_datetime(&n).earliest().map(|d| d.timestamp()) };
            match t { Some(t) => Float(t as f64), None => return Some(Err("esa hora local no existe (cambio de hora)".into())) }
        }
        _ => return None,
    }))
}

fn shell(cmd: &str) -> std::process::Command {
    #[cfg(windows)]
    { let mut c = std::process::Command::new("cmd"); c.arg("/C").arg(cmd); c }
    #[cfg(not(windows))]
    { let mut c = std::process::Command::new("sh"); c.arg("-c").arg(cmd); c }
}

pub fn index(name: &str) -> Option<usize> {
    if !name.contains('.') { return None; }
    if name.starts_with("rs.") { return crate::rs::lookup(&name[3..]).map(|k| NATIVES.len() + k); }
    NATIVES.iter().position(|(n, _, _)| *n == name)
}

pub fn sig(idx: usize) -> (&'static str, char) {
    if idx >= NATIVES.len() { return crate::rs::sig(idx - NATIVES.len()); }
    let (_, p, r) = NATIVES[idx];
    (p, r)
}

fn io_err(what: &str, path: &str, e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    let why = match e.kind() {
        NotFound => "no existe".to_string(),
        PermissionDenied => "permiso denegado".to_string(),
        AlreadyExists => "ya existe".to_string(),
        _ => e.to_string(),
    };
    format!("no puedo {} '{}': {}", what, path, why)
}

fn strs(v: Vec<String>) -> Value {
    Value::Arr(Rc::new(v.into_iter().map(|s| Value::Str(Rc::new(s))).collect()))
}

fn base64(d: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(d.len() / 3 * 4 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char);
        o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

fn crc32(d: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in d {
        c ^= b as u32;
        for _ in 0..8 { c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 }; }
    }
    !c
}

/// PNG RGB de 8 bits sin comprimir (bloques «stored» de deflate): válido en cualquier visor.
fn png_rgb(w: usize, h: usize, rgb: &[u8]) -> Result<Vec<u8>, String> {
    if w == 0 || h == 0 || rgb.len() != w * h * 3 { return Err(format!("fs.write_png: se esperaban {} valores (ancho × alto × 3) y llegaron {}", w * h * 3, rgb.len())); }
    let mut raw = Vec::with_capacity(h * (w * 3 + 1));
    for y in 0..h { raw.push(0); raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]); }
    let mut z = vec![0x78, 0x01];
    let n = raw.len();
    let mut i = 0;
    while i < n {
        let l = (n - i).min(65535);
        z.push(if i + l >= n { 1 } else { 0 });
        z.extend_from_slice(&(l as u16).to_le_bytes());
        z.extend_from_slice(&(!(l as u16)).to_le_bytes());
        z.extend_from_slice(&raw[i..i + l]);
        i += l;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut trozo = |tipo: &[u8; 4], datos: &[u8]| {
        out.extend_from_slice(&(datos.len() as u32).to_be_bytes());
        let mut t = tipo.to_vec(); t.extend_from_slice(datos);
        out.extend_from_slice(&t);
        out.extend_from_slice(&crc32(&t).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes()); ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    trozo(b"IHDR", &ihdr);
    trozo(b"IDAT", &z);
    trozo(b"IEND", &[]);
    Ok(out)
}

fn bytes_clamped(v: &Value) -> Result<Vec<u8>, String> {
    match v {
        Value::Arr(a) => Ok(a.iter().map(|x| match x { Value::Int(i) => (*i).clamp(0, 255) as u8, _ => 0 }).collect()),
        _ => Err("se esperaba un array de enteros".into()),
    }
}

pub fn call(idx: usize, a: &[Value]) -> Result<Value, String> {
    use std::io::Write;
    use Value::*;
    if idx >= NATIVES.len() { return crate::rs::call(idx - NATIVES.len(), a); }
    let name = NATIVES[idx].0;
    if name.starts_with("text.") || name.starts_with("re.") { return crate::ext::call(name, a); }
    if name.starts_with("local_storage.") || name.starts_with("session_storage.") { return crate::storage::call(name, a); }
    if name.starts_with("audio.") { return crate::audio::call(name, a); }
    if name.starts_with("mix.") { return crate::mix::call(name, a); }
    if name.starts_with("hash.") || name.starts_with("zip.") { return crate::extra::call(name, a); }
    if name.starts_with("sql.") { return crate::sql::call(name, a); }
    if name.starts_with("xml.") { return crate::json::call_xml(name, a); }
    if name.starts_with("json.") { return crate::json::call(name, a); }
    if matches!(name, "net.connect" | "net.listen" | "net.accept" | "net.port" | "net.peer" | "net.send" | "net.send_bytes" | "net.recv" | "net.recv_bytes" | "net.recv_line" | "net.eof" | "net.timeout_conn" | "net.close" | "net.ready") || name.starts_with("serial.") { return crate::io::call(name, a); }
    #[cfg(feature = "hw")]
    if name.starts_with("net.ws_") { return crate::ws::call(name, a); }
    if name.starts_with("net.") { return call_net(name, a); }
    if name.starts_with("os.") || name.starts_with("time.") { return call_os_time(name, a).unwrap_or_else(|| Err("llamada a función nativa no válida".into())); }
    Ok(match (name, a) {
        ("ui.pixels", [Int(id), Int(x), Int(y), Int(w), Int(h), Int(k), Int(row), px]) => {
            if *w <= 0 || *h <= 0 || *w > 4096 || *h > 4096 { return Err("ui.pixels: ancho y alto deben estar entre 1 y 4096".into()); }
            let rgb = bytes_clamped(px)?;
            crate::interp::push_draw(format!("['pixels',{},{},{},{},{},{},{},'{}']", id, x, y, w, h, k, row, base64(&rgb)));
            Unit
        }
        ("fs.read", [Str(p)]) => {
            let b = std::fs::read(p.as_str()).map_err(|e| io_err("leer", p, &e))?;
            Str(Rc::new(String::from_utf8_lossy(&b).into_owned()))
        }
        ("fs.read_bytes", [Str(p), Int(from), Int(n)]) => {
            use std::io::{Read, Seek, SeekFrom};
            if *from < 0 || *n < 0 { return Err("fs.read_bytes: inicio y cuantos no pueden ser negativos".into()); }
            let mut f = std::fs::File::open(p.as_str()).map_err(|e| io_err("leer", p, &e))?;
            f.seek(SeekFrom::Start(*from as u64)).map_err(|e| io_err("leer", p, &e))?;
            let mut buf = Vec::new();
            f.take(*n as u64).read_to_end(&mut buf).map_err(|e| io_err("leer", p, &e))?;
            ints(buf.into_iter().map(|b| b as i64).collect())
        }
        ("fs.write_bytes", [Str(p), v]) => {
            std::fs::write(p.as_str(), bytes_clamped(v)?).map_err(|e| io_err("escribir", p, &e))?;
            Unit
        }
        ("fs.write_png", [Str(p), Int(w), Int(h), v]) => {
            let d = png_rgb((*w).max(0) as usize, (*h).max(0) as usize, &bytes_clamped(v)?)?;
            std::fs::write(p.as_str(), d).map_err(|e| io_err("escribir", p, &e))?;
            Unit
        }
        ("fs.write", [Str(p), Str(t)]) => {
            std::fs::write(p.as_str(), t.as_bytes()).map_err(|e| io_err("escribir", p, &e))?;
            Unit
        }
        ("fs.append", [Str(p), Str(t)]) => {
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p.as_str()).map_err(|e| io_err("escribir", p, &e))?;
            f.write_all(t.as_bytes()).map_err(|e| io_err("escribir", p, &e))?;
            Unit
        }
        ("fs.exists", [Str(p)]) => Bool(std::path::Path::new(p.as_str()).exists()),
        ("fs.is_dir", [Str(p)]) => Bool(std::path::Path::new(p.as_str()).is_dir()),
        ("fs.size", [Str(p)]) => Int(std::fs::metadata(p.as_str()).map_err(|e| io_err("leer", p, &e))?.len() as i64),
        ("fs.remove", [Str(p)]) => {
            let path = std::path::Path::new(p.as_str());
            let r = if path.is_dir() { std::fs::remove_dir(path) } else { std::fs::remove_file(path) };
            r.map_err(|e| io_err("borrar", p, &e))?;
            Unit
        }
        ("fs.mkdir", [Str(p)]) => {
            std::fs::create_dir_all(p.as_str()).map_err(|e| io_err("crear la carpeta", p, &e))?;
            Unit
        }
        ("fs.lines", [Str(p)]) => {
            let b = std::fs::read(p.as_str()).map_err(|e| io_err("leer", p, &e))?;
            strs(String::from_utf8_lossy(&b).lines().map(|l| l.to_string()).collect())
        }
        ("fs.list", [Str(p)]) => {
            let rd = std::fs::read_dir(p.as_str()).map_err(|e| io_err("listar", p, &e))?;
            let mut v: Vec<String> = rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            v.sort();
            strs(v)
        }
        (_, [x]) if f1(idx).is_some() => Float(f1(idx).unwrap()(num(x).ok_or("argumento no numérico")?)),
        (_, [x, y]) if f2(idx).is_some() => Float(f2(idx).unwrap()(num(x).ok_or("argumento no numérico")?, num(y).ok_or("argumento no numérico")?)),
        ("err.fail", [Str(m)]) => return Err(m.to_string()),
        _ => return Err("llamada a función nativa no válida".into()),
    })
}
