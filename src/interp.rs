use crate::ast::*;
use std::collections::HashMap;
use std::io::{BufRead, BufWriter, Stdout, Write};
use std::rc::Rc;
use std::collections::HashSet;
use std::sync::mpsc;
use std::sync::{LazyLock, Mutex, OnceLock};
use std::sync::atomic::{AtomicU64, AtomicBool, Ordering};

type R<T> = Result<T, String>;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum DKey { I(i64), S(Rc<String>) }

fn dkey(v: &Value) -> Option<DKey> {
    match v { Value::Int(i) => Some(DKey::I(*i)), Value::Str(s) => Some(DKey::S(s.clone())), _ => None }
}

/// Diccionario ordenado por inserción: entradas en un vector (con huecos al borrar) + índice hash.
#[derive(Clone, Default, Debug)]
pub struct DictV { ents: Vec<Option<(Value, Value)>>, idx: std::collections::HashMap<DKey, usize> }

impl PartialEq for DictV {
    fn eq(&self, o: &Self) -> bool { self.len() == o.len() && self.iter().zip(o.iter()).all(|(a, b)| a == b) }
}

impl DictV {
    fn len(&self) -> usize { self.idx.len() }
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Value, &Value)> { self.ents.iter().flatten().map(|(k, v)| (k, v)) }
    fn find(&self, k: &Value) -> Option<&Value> { self.idx.get(&dkey(k)?).and_then(|&i| self.ents[i].as_ref()).map(|e| &e.1) }
    /// valor de la clave; si no existe la crea (con un hueco que el llamador rellena)
    fn slot(&mut self, k: Value) -> Result<&mut Value, String> {
        let dk = dkey(&k).ok_or("la clave debe ser string o int")?;
        let i = match self.idx.get(&dk) {
            Some(&i) => i,
            None => { self.ents.push(Some((k, Value::Unit))); self.idx.insert(dk, self.ents.len() - 1); self.ents.len() - 1 }
        };
        Ok(&mut self.ents[i].as_mut().unwrap().1)
    }
    fn remove(&mut self, k: &Value) {
        let Some(dk) = dkey(k) else { return };
        if let Some(i) = self.idx.remove(&dk) {
            self.ents[i] = None;
            // compacta cuando más de la mitad son huecos
            if self.ents.len() > 32 && self.ents.len() > 2 * self.idx.len() {
                self.ents.retain(|e| e.is_some());
                for (j, e) in self.ents.iter().enumerate() {
                    if let Some((k, _)) = e { if let Some(dk) = dkey(k) { self.idx.insert(dk, j); } }
                }
            }
        }
    }
    fn keys(&self) -> Vec<Value> { self.iter().map(|(k, _)| k.clone()).collect() }
    fn vals(&self) -> Vec<Value> { self.iter().map(|(_, v)| v.clone()).collect() }
}

/// quita el prefijo "línea N: " / "línea N de x.sb: " de un mensaje de error
fn strip_line(e: &str) -> &str {
    if e.starts_with("línea ") { if let Some(p) = e.find(": ") { return &e[p + 2..]; } }
    e
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64), Float(f64), Bool(bool), Str(Rc<String>),
    Arr(Rc<Vec<Value>>), Struct(usize, Rc<Vec<Value>>), Unit,
    /// diccionario: conserva el orden de inserción
    Dict(Rc<DictV>),
    /// valor JSON (árbol inmutable compartido)
    Json(Rc<crate::json::JV>),
    /// función como valor: índice en `Prog::funcs`
    Func(usize),
    /// función anónima con sus capturas ya copiadas (van delante de los argumentos)
    Closure(usize, Rc<Vec<Value>>),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum BOp { Add, Sub, Mul, Div, Rem, Lt, Gt, Le, Ge, Eq, Ne }
#[derive(Clone, Copy)]
enum UOp { Neg, Not }
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Bi { UiTheme, UiFont, DrawTextCenter, Stack, StackText, StackImage, StackSpace, StackUi, StackEnd, Print, Len, Int, Float, Str, Sqrt, Abs, Push, Input, Random,
    Window, DrawClear, DrawText, DrawCircle, DrawRect, DrawLine, DrawShape,
    KeyDown, MouseX, MouseY, Wait,
    UiButton, UiTextbox, UiTextarea, UiLabel, UiSetText, UiGetText, UiSet, UiClicked,
    UiCheckbox, UiSelect, UiSlider, UiChecked, UiValue,
    DrawImage, DrawImageSize, DrawSprite, DrawSpriteEx, PlayTone, PlaySound, PlaySoundLoop, PlaySoundLoopVolume, StopSound, DrawTextSize, UiBox, UiEnd, UiWeb, UiJs, UiWebNext, UiMedia, Native,
    Substr, Upper, Lower, Trim, Find, Contains, StartsWith, EndsWith, Replace, Split, Join, Repeat, Chr, Ord,
    Has, Keys, Values, Remove, Get }

enum Ex {
    Const(Value), Local(usize),
    Un(UOp, Box<Ex>), Bin(BOp, Box<Ex>, Box<Ex>, u32),
    And(Box<Ex>, Box<Ex>), Or(Box<Ex>, Box<Ex>),
    Call(usize, Vec<Ex>), Builtin(Bi, Vec<Ex>, u32), Native(usize, Vec<Ex>, u32),
    /// llamada a través de una variable de tipo función (slot, argumentos)
    CallV(usize, Vec<Ex>, u32),
    /// crea una función anónima: id y valores capturados
    Bind(usize, Vec<Ex>),
    FieldL(usize, u32), Field(Box<Ex>, u32),
    IndexL(usize, Box<Ex>, u32), Index(Box<Ex>, Box<Ex>, u32),
    Arr(Vec<Ex>), Lit(usize, Vec<Ex>), Dict(Vec<(Ex, Ex, u32)>),
    /// argumento `ref` que es `w.campo` o `w[k]`: lugar (hueco, camino) y expresión que lo lee
    RefPath(usize, Vec<PA>, Box<Ex>),
}

enum PA { F(u32), I(Ex, u32) }

enum St {
    Set(usize, Ex), SetPath(usize, Vec<PA>, Ex), PushL(usize, Ex), RemoveL(usize, Ex), Eval(Ex),
    If(Ex, Vec<St>, Vec<St>), While(Ex, Vec<St>),
    Range(usize, Ex, Ex, Vec<St>), Each(usize, Ex, Vec<St>),
    Ret(Option<Ex>), Break, Continue,
    Try(Vec<St>, Option<usize>, Vec<St>),
}

struct Func { nslots: usize, body: Vec<St>, memo: bool, refs: Vec<usize> }
struct SDef { name: String, fields: Vec<u32> }
pub struct Prog { funcs: Vec<Func>, structs: Vec<SDef>, names: Vec<String>, main: Option<usize>, top: Vec<St>, top_slots: usize, global_slots: usize,
    /// variables del nivel superior y su hueco (para el modo interactivo, ver interp/repl.rs)
    vars: Vec<(String, usize)> }

fn rs(s: &str) -> Rc<String> { Rc::new(s.to_string()) }

fn bop(op: &str) -> BOp {
    match op {
        "+" => BOp::Add, "-" => BOp::Sub, "*" => BOp::Mul, "/" => BOp::Div, "%" => BOp::Rem,
        "<" => BOp::Lt, ">" => BOp::Gt, "<=" => BOp::Le, ">=" => BOp::Ge, "==" => BOp::Eq, _ => BOp::Ne,
    }
}

pub(crate) fn builtin_of(n: &str) -> Option<Bi> {
    Some(match n {
        "has" => Bi::Has, "keys" => Bi::Keys, "values" => Bi::Values, "remove" => Bi::Remove, "get" => Bi::Get,
        "print" => Bi::Print, "len" => Bi::Len, "int" => Bi::Int, "float" => Bi::Float, "str" => Bi::Str,
        "sqrt" => Bi::Sqrt, "abs" => Bi::Abs, "push" => Bi::Push, "input" => Bi::Input, "random" => Bi::Random,
        "window" => Bi::Window, "draw_clear" => Bi::DrawClear, "draw_text" => Bi::DrawText,
        "draw_circle" => Bi::DrawCircle, "draw_rect" => Bi::DrawRect, "draw_line" => Bi::DrawLine, "draw_shape" => Bi::DrawShape,
        "key_down" => Bi::KeyDown, "mouse_x" => Bi::MouseX, "mouse_y" => Bi::MouseY,
        "wait" => Bi::Wait,
        "ui_button" => Bi::UiButton, "ui_textbox" => Bi::UiTextbox,
        "ui_textarea" => Bi::UiTextarea, "ui_label" => Bi::UiLabel,
        "ui_set_text" => Bi::UiSetText, "ui_get_text" => Bi::UiGetText, "ui_set" => Bi::UiSet,
        "ui_clicked" => Bi::UiClicked, "ui_theme" => Bi::UiTheme,
        "ui_checkbox" => Bi::UiCheckbox, "ui_select" => Bi::UiSelect,
        "ui_slider" => Bi::UiSlider, "ui_checked" => Bi::UiChecked,
                "ui_value" => Bi::UiValue,
        "draw_image" => Bi::DrawImage,
        "draw_image_size" => Bi::DrawImageSize,
        "draw_sprite" => Bi::DrawSprite,
        "draw_sprite_ex" => Bi::DrawSpriteEx,
        "play_tone" => Bi::PlayTone,
        "play_sound" => Bi::PlaySound,
        "play_sound_loop" => Bi::PlaySoundLoop,
        "play_sound_loop_volume" => Bi::PlaySoundLoopVolume,
        "stop_sound" => Bi::StopSound,
        "draw_text_size" => Bi::DrawTextSize, "draw_text_center" => Bi::DrawTextCenter, "ui_font" => Bi::UiFont, "draw_stack" => Bi::Stack, "draw_stack_text" => Bi::StackText, "draw_stack_image" => Bi::StackImage,
        "draw_stack_space" => Bi::StackSpace, "draw_stack_ui" => Bi::StackUi, "draw_stack_end" => Bi::StackEnd,
        "ui_box" => Bi::UiBox, "ui_end" => Bi::UiEnd,
        "ui_web" => Bi::UiWeb, "ui_js" => Bi::UiJs, "ui_web_next" => Bi::UiWebNext, "ui_media" => Bi::UiMedia, "__native" => Bi::Native,
        "substr" => Bi::Substr, "upper" => Bi::Upper, "lower" => Bi::Lower, "trim" => Bi::Trim,
        "find" => Bi::Find, "contains" => Bi::Contains, "starts_with" => Bi::StartsWith,
        "ends_with" => Bi::EndsWith, "replace" => Bi::Replace, "split" => Bi::Split,
        "join" => Bi::Join, "repeat" => Bi::Repeat, "chr" => Bi::Chr, "ord" => Bi::Ord,
        _ => return None,
    })
}


// ---------- Ventana, gráficos y Controles con sincronización robusta ----------

#[derive(Clone)]
/// `html`: página propia (ui.web); None = el lienzo con widgets de siempre
pub struct WinReq { pub title: String, pub w: i64, pub h: i64, pub html: Option<String> }

#[derive(Clone)]
struct UiDef { id: i64, tag: String, x: i64, y: i64, w: i64, h: i64, text: String, parent: i64 }
/// contenedores abiertos (ui_box ... ui_end): los widgets nuevos van dentro del último
static LAYOUT: Mutex<Vec<i64>> = Mutex::new(Vec::new());
/// mensajes que la página de `ui.web` envía con `spork.send(nombre, datos)` (JSON `{"n":..,"d":..}`)
static WEB_MSGS: Mutex<std::collections::VecDeque<String>> = Mutex::new(std::collections::VecDeque::new());

pub fn on_web_msg(data: &serde_json::Value) {
    let n = data["n"].as_str().unwrap_or("");
    let d: serde_json::Value = data["d"].as_str().and_then(|s| serde_json::from_str(s).ok()).unwrap_or(serde_json::Value::Null);
    let mut q = WEB_MSGS.lock().unwrap();
    if q.len() < 10000 { q.push_back(serde_json::json!({"n": n, "d": d}).to_string()); }
}

/// Lee la página HTML de `ui.web` (ruta tal cual o junto al programa) y le añade `spork.send`.
/// Página `.html` normal: se sirve tal cual desde su carpeta (módulos ES, imports relativos, `fetch` de archivos…),
/// sin incrustar nada; solo se añade `window.spork.send`.
pub fn web_page_raw(path: &str) -> Result<String, String> {
    let html = std::fs::read_to_string(path).map_err(|e| format!("no puedo leer '{}': {}", path, if e.kind() == std::io::ErrorKind::NotFound { "no existe".to_string() } else { e.to_string() }))?;
    Ok(inject_helper(html))
}

/// Añade `window.spork.send(nombre, datos)` (la página llama al programa) al principio del `<head>`.
pub fn inject_helper(html: String) -> String {
    let helper = "<script>window.spork={send:function(n,d){try{__spkui.invoke('web_msg',{n:String(n),d:JSON.stringify(d===undefined?null:d)})}catch(e){}}};</script>";
    let low = html.to_lowercase();
    match low.find("<head>") {
        Some(i) => format!("{}{}{}", &html[..i + 6], helper, &html[i + 6..]),
        None => format!("{}{}", helper, html),
    }
}

/// Cabecera de un .htv ("clave: valor" por línea, hasta una línea en blanco; la primera línea no empieza por `<`):
/// devuelve ([(clave, valor)], cuerpo). Sin cabecera: ([], texto tal cual).
pub fn htv_split(text: &str) -> (Vec<(String, String)>, String) {
    let t = text.replace("\r\n", "\n");
    let first = t.lines().next().unwrap_or("").trim();
    if first.starts_with('<') || !first.contains(':') { return (vec![], text.to_string()); }
    if let Some(i) = t.find("\n\n") {
        let head = &t[..i];
        if head.contains('<') { return (vec![], text.to_string()); }
        let kv = head.lines().filter_map(|l| l.split_once(':').map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_string()))).collect();
        return (kv, t[i + 2..].to_string());
    }
    (vec![], text.to_string())
}

pub fn web_page(path: &str) -> Result<String, String> {
    let mut p = std::path::PathBuf::from(path);
    if !p.exists() {
        if let Some(b) = ASSET_BASE.get() { let q = std::path::Path::new(b).join(path); if q.exists() { p = q; } }
    }
    let html = std::fs::read_to_string(&p).map_err(|e| format!("ui.web: no puedo leer '{}': {}", path, if e.kind() == std::io::ErrorKind::NotFound { "no existe".to_string() } else { e.to_string() }))?;
    let html = htv_split(&html).1;
    let page_dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    // .html/.htm: la página se sirve tal cual desde su carpeta (módulos ES, fetch, imágenes con rutas relativas); solo .htv/.htx incrustan sus recursos
    let lp = path.to_lowercase();
    let html = if lp.ends_with(".html") || lp.ends_with(".htm") { html } else { inline_local_assets(&html, &page_dir) };
    let helper = "<script>window.spork={send:function(n,d){try{__spkui.invoke('web_msg',{n:String(n),d:JSON.stringify(d===undefined?null:d)})}catch(e){}}};</script>";
    let low = html.to_lowercase();
    Ok(match low.find("<head>") {
        Some(i) => format!("{}{}{}", &html[..i + 6], helper, &html[i + 6..]),
        None => format!("{}{}", helper, html),
    })
}

/// Busca un recurso local (ui.js, spork.min.css...) junto a la página, junto al programa,
/// en `libs/assets` o `libs` junto al ejecutable (y en `spork/libs/assets` por compatibilidad).
fn find_asset(name: &str, page_dir: &std::path::Path) -> Option<String> {
    if name.contains("://") || name.starts_with("data:") || name.starts_with("//") { return None; }
    let name = name.split(['?', '#']).next().unwrap_or(name);
    let mut dirs: Vec<std::path::PathBuf> = vec![page_dir.to_path_buf()];
    if let Some(b) = ASSET_BASE.get() { dirs.push(std::path::PathBuf::from(b)); }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            for sub in ["libs/assets", "libs", "assets", "../libs/assets", "../libs"] { dirs.push(d.join(sub)); }
        }
    }
    for d in dirs {
        if let Ok(t) = std::fs::read_to_string(d.join(name)) { return Some(t); }
    }
    None
}

/// Sustituye `<script src="x.js"></script>` y `<link rel="stylesheet" href="x.css">` locales por su contenido,
/// porque la página se sirve incrustada y las rutas relativas no se resolverían.
fn inline_local_assets(html: &str, page_dir: &std::path::Path) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let low = rest.to_lowercase();
        let is = low.find("<script");
        let il = low.find("<link");
        let (i, is_script) = match (is, il) {
            (Some(a), Some(b)) => if a <= b { (a, true) } else { (b, false) },
            (Some(a), None) => (a, true),
            (None, Some(b)) => (b, false),
            (None, None) => { out.push_str(rest); break; }
        };
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let end = match tail.find('>') { Some(e) => e + 1, None => { out.push_str(tail); break; } };
        let tag = &tail[..end];
        let attr = |a: &str| -> Option<String> {
            let tl = tag.to_lowercase();
            let k = tl.find(&format!("{}=", a))?;
            let v = &tag[k + a.len() + 1..];
            let q = v.chars().next()?;
            if q == '"' || q == '\'' { let r = &v[1..]; Some(r[..r.find(q)?].to_string()) }
            else { Some(v.split(|c: char| c.is_whitespace() || c == '>').next()?.to_string()) }
        };
        if is_script {
            if let Some(src) = attr("src") {
                if let Some(code) = find_asset(&src, page_dir) {
                    // salta hasta </script>
                    let after = &tail[end..];
                    if let Some(c) = after.to_lowercase().find("</script>") {
                        out.push_str("<script>");
                        out.push_str(&code.replace("</script", "<\\/script"));
                        out.push_str("</script>");
                        rest = &after[c + 9..];
                        continue;
                    }
                }
            }
        } else if tag.to_lowercase().contains("stylesheet") {
            if let Some(href) = attr("href") {
                if let Some(css) = find_asset(&href, page_dir) {
                    out.push_str("<style>"); out.push_str(&css.replace("</style", "<\\/style")); out.push_str("</style>");
                    rest = &tail[end..];
                    continue;
                }
            }
        }
        out.push_str(tag);
        rest = &tail[end..];
    }
    out
}

static WIN_TX: Mutex<Option<mpsc::Sender<WinReq>>> = Mutex::new(None);
static KEYS: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static MOUSE: LazyLock<Mutex<(i64, i64)>> = LazyLock::new(|| Mutex::new((0, 0)));
static CLICKED_BUTTONS: LazyLock<Mutex<HashSet<i64>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static TEXT_INPUTS: LazyLock<Mutex<std::collections::HashMap<i64, String>>> = LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));
static UI_DEFS: LazyLock<Mutex<Vec<UiDef>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static WEB_READY: AtomicBool = AtomicBool::new(false);
static THEME: LazyLock<Mutex<String>> = LazyLock::new(|| Mutex::new(String::new()));
static NEXT_UI_ID: AtomicU64 = AtomicU64::new(1);
static DRAW_QUEUE: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));
/// Añade una orden de dibujo (la usan las funciones nativas, p. ej. `ui.pixels`).
pub fn push_draw(cmd: String) { DRAW_QUEUE.lock().unwrap().push(cmd); }
/// Tipo de letra de `ui.font` (vacío = monoespaciada). Viaja con cada texto, para que no se pierda entre fotogramas.
static FONT: LazyLock<Mutex<String>> = LazyLock::new(|| Mutex::new(String::new()));
fn font_js() -> String { js_clean(&FONT.lock().unwrap()) }

pub fn init_win(tx: mpsc::Sender<WinReq>) { *WIN_TX.lock().unwrap() = Some(tx); }

/// Deja el estado de ventana/UI como al arrancar el proceso (teclas, ratón, widgets, tema, cola de dibujo).
/// Se llama antes de cada ejecución de un programa. El servidor de fotogramas (puerto y carpeta de recursos)
/// se mantiene: sirve igual a una ventana nueva.
pub fn reset_ui() {
    KEYS.lock().unwrap().clear();
    *MOUSE.lock().unwrap() = (0, 0);
    CLICKED_BUTTONS.lock().unwrap().clear();
    TEXT_INPUTS.lock().unwrap().clear();
    UI_DEFS.lock().unwrap().clear();
    WEB_READY.store(false, Ordering::SeqCst);
    THEME.lock().unwrap().clear();
    NEXT_UI_ID.store(1, Ordering::Relaxed);
    DRAW_QUEUE.lock().unwrap().clear();
    LATE_UI.lock().unwrap().clear();
    LAYOUT.lock().unwrap().clear();
    WEB_MSGS.lock().unwrap().clear();
    SSE_LAST.lock().unwrap().clear();
    SSE_CLIENTS.lock().unwrap().clear();
}

pub fn win_sender() -> mpsc::Sender<WinReq> {
    WIN_TX.lock().unwrap().clone().expect("win_sender llamado antes de iniciar el programa")
}

/// Página de `spk run`: el mismo motor de ventana que HTML y Kotlin (ts/ui_web.js).
pub const WINDOW_HTML: &str = concat!(include_str!("../ts/win_head.html"), include_str!("../ts/ui_web.js"), include_str!("../ts/win_spk.js"));

/// La página anterior, por si algo falla con la nueva: `set SPK_VENTANA_ANTIGUA=1`.
pub const WINDOW_HTML_OLD: &str = r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <link rel="stylesheet" href="/spork.min.css">
  <style>
    html, body {
      margin: 0; padding: 0; width: 100%; height: 100%; overflow: hidden;
      background: var(--sz-bg) !important; color: #eee; font-family: system-ui, sans-serif;
    }
    #spk-canvas { position: absolute; left: 0; top: 0; z-index: 1; display: block; }
    #spk-ui-layer { position: absolute; left: 0; top: 0; width: 100%; height: 100%; z-index: 10; pointer-events: none; }
    .spk-ctrl { position: absolute; pointer-events: auto; box-sizing: border-box; }
    button.spk-ctrl {
      background: #6750A4; color: #fff; border: none; border-radius: 99px;
      font-weight: 600; cursor: pointer; padding: 6px 16px; font-size: 14px;
      box-shadow: 0 2px 8px rgba(103,80,164,0.3); transition: opacity 0.15s;
    }
    button.spk-ctrl:hover { opacity: 0.9; }
    button.spk-ctrl:active { transform: scale(0.98); }
    input.spk-ctrl, textarea.spk-ctrl {
      background: #1e1e1e; color: #eee; border: 1px solid #444; border-radius: 8px;
      padding: 6px 12px; font-size: 14px; outline: none; font-family: inherit;
    }
    input.spk-ctrl:focus, textarea.spk-ctrl:focus { border-color: #6750A4; box-shadow: 0 0 0 2px rgba(103,80,164,0.25); }
    .spk-label { color: #ddd; font-weight: 500; font-size: 14px; display: flex; align-items: center; user-select: none; }
      html, body { background: var(--sz-bg, #121212) !important; color: var(--sz-on-surface, #eee) !important; }
    input.spk-ctrl, textarea.spk-ctrl, select.sz-select {
      background: var(--sz-surface, #1e1e1e) !important; color: var(--sz-on-surface, #eee) !important;
      border-color: color-mix(in srgb, var(--sz-on-surface, #eee) 25%, transparent) !important;
    }
    button.spk-ctrl:not(.sz-btn-outlined) { background: var(--sz-primary, #6750A4) !important; color: var(--sz-on-primary, #fff) !important; }
    button.spk-ctrl.sz-btn-outlined { background: transparent !important; color: var(--sz-on-surface, #eee) !important; border: 1px solid color-mix(in srgb, var(--sz-on-surface, #eee) 30%, transparent) !important; border-radius: 6px !important; }
    button.spk-ctrl.sz-btn-outlined:hover { background: color-mix(in srgb, var(--sz-on-surface, #eee) 10%, transparent) !important; opacity: 1; }
    .spk-label { color: var(--sz-on-surface, #ddd) !important; }
  </style>
</head>
<body class="sz-dark">
  <canvas id="spk-canvas" width="800" height="500"></canvas>
  <div id="spk-ui-layer"></div>

  <script src="/spork.min.js"></script>
  <script src="/ui.js"></script>
  <script>
    const cv = document.getElementById('spk-canvas');
    const ctx = cv.getContext('2d');
    const ui = document.getElementById('spk-ui-layer');
const IMG_CACHE = new Map();

function getImg(url) {
  let img = IMG_CACHE.get(url);
  if (!img) {
    img = new Image();
    img.src = url;
    IMG_CACHE.set(url, img);
  }
  return img;
}

    // La página tiene el tamaño de ui.window y, al estirar la ventana, todo crece sin deformarse (K) y se centra;
    // el lienzo usa RES veces más píxeles para que no se vea borroso. Con col/row/grid (diseño automático) o sin
    // tamaño, la página ocupa la ventana y se adapta sola, como siempre
    const WIN_W = __WIN_W__, WIN_H = __WIN_H__;
    let K = 1, OX = 0, OY = 0, RES = 1;
    let CENTER = false, SCENE = [], BG = null, CX = 0, CY = 0, DIRTY = false, LASTKEY = '';
    const fluid = () => !(WIN_W > 0 && WIN_H > 0) || !!ui.querySelector(':scope > [id^="box_"]');
    const VW = () => fluid() ? Math.max(1, innerWidth) : WIN_W, VH = () => fluid() ? Math.max(1, innerHeight) : WIN_H;
    function placeUi() { ui.style.transform = (K !== 1 ? 'scale(' + K + ') ' : '') + 'translate(' + CX + 'px,' + CY + 'px)'; }
    function resizeCanvas() {
      const f = fluid(), w = VW(), h = VH();
      K = f ? 1 : Math.min(innerWidth / w, innerHeight / h) || 1;
      OX = f ? 0 : Math.max(0, (innerWidth - w * K) / 2); OY = f ? 0 : Math.max(0, (innerHeight - h * K) / 2);
      const res = f ? 1 : Math.max(1, Math.min(4, Math.floor(Math.sqrt(16e6 / (w * h))), Math.ceil(K * (window.devicePixelRatio || 1) - 0.01)));
      for (const e of [cv, ui]) { e.style.left = OX + 'px'; e.style.top = OY + 'px'; e.style.width = w + 'px'; e.style.height = h + 'px'; e.style.transformOrigin = '0 0'; }
      cv.style.transform = K !== 1 ? 'scale(' + K + ')' : '';
      placeUi();
      if (cv.width === w * res && cv.height === h * res) return;
      const old = document.createElement('canvas');
      old.width = cv.width; old.height = cv.height;
      old.getContext('2d').drawImage(cv, 0, 0);
      const ow = old.width / RES, oh = old.height / RES;
      cv.width = w * res; cv.height = h * res; RES = res;
      ctx.setTransform(res, 0, 0, res, 0, 0);
      if (!f && BG && window.__drawNow) {   // se repinta lo dibujado desde el último clear
        DIRTY = true;
        if (!CENTER) { ctx.fillStyle = BG; ctx.fillRect(0, 0, w, h); window.__drawNow(SCENE); }
      } else ctx.drawImage(old, 0, 0, ow, oh);
    }
    resizeCanvas();
    addEventListener('resize', resizeCanvas);

    function sendCmd(name, data) {
      if (window.__spkui && typeof window.__spkui.invoke === 'function') {
        __spkui.invoke(name, data);
      } else if (typeof window.spkui_emit === 'function') {
        spkui_emit(name, data);
      }
    }
        // familia para el canvas: la de ui.font y, si no existe, la monoespaciada
        const fontOf = (size, name) => size + 'px ' + (name ? '"' + name + '", ' : '') + 'monospace';
        // columna automática (ui.stack): se apuntan los elementos y al cerrar se miden y se centran
        let STACK = null;
        function layoutStack() {
          const gap = STACK.gap, maxW = Math.max(40, VW() - 16), rows = [];
          for (const m of STACK.items) {
            if (m[0] === 'stacktext') {
              ctx.font = fontOf(m[2], m[4]);
              // si no cabe, se parte por palabras
              const lines = [''];
              for (const word of String(m[1]).split(' ')) {
                const cur = lines[lines.length - 1], next = cur ? cur + ' ' + word : word;
                if (cur && ctx.measureText(next).width > maxW) lines.push(word); else lines[lines.length - 1] = next;
              }
              const lh = Math.round(m[2] * 1.3);
              rows.push({ h: lh * lines.length, draw: y => { ctx.fillStyle = m[3]; ctx.font = fontOf(m[2], m[4]); lines.forEach((l, i) => ctx.fillText(l, Math.round((VW() - ctx.measureText(l).width) / 2 - CX), y + i * lh + m[2] - CY)); } });
            } else if (m[0] === 'stackimage') {
              let row = rows[rows.length - 1];
              if (!row || !row.imgs || row.w + gap + m[2] > maxW) { row = { h: 0, w: -gap, imgs: [] }; rows.push(row); }
              row.imgs.push(m); row.w += gap + m[2]; row.h = Math.max(row.h, m[3]);
            } else if (m[0] === 'stackspace') {
              rows.push({ h: m[1], space: true, draw: () => {} });
            } else if (m[0] === 'stackui') {
              const el = document.getElementById('ctrl_' + m[1]);
              if (!el) continue;
              const box = el.parentElement && el.parentElement.tagName === 'LABEL' ? el.parentElement : el;
              box.dataset.stack = '1';
              rows.push({ h: box.offsetHeight, draw: y => {
                box.style.position = 'absolute';
                box.style.left = Math.round((VW() - box.offsetWidth) / 2 - CX) + 'px';
                box.style.top = Math.round(y - CY) + 'px';
              } });
            }
          }
          const total = rows.reduce((s, r) => s + r.h, 0) + gap * Math.max(0, rows.length - 1);
          let y = Math.max(0, Math.round((VH() - total) / 2));
          for (const r of rows) {
            if (r.imgs) {
              let x = Math.round((VW() - r.w) / 2 - CX);
              for (const m of r.imgs) {
                const img = __img(m[1]), px = x, py = y + Math.round((r.h - m[3]) / 2) - CY;
                const d = () => { if (img.naturalWidth) ctx.drawImage(img, px, py, m[2], m[3]); };
                if (img.complete) d(); else img.addEventListener('load', d, { once: true });
                x += m[2] + gap;
              }
            } else r.draw(y);
            y += r.h + gap;
          }
          STACK = null;
        }
        window.__drawNow = function(cmds) {
      for (let i = 0; i < cmds.length; i++) {
        const m = cmds[i];
        try {
          if (STACK && m[0] !== 'stackend' && m[0] !== 'clear') { if (m[0].startsWith('stack')) STACK.items.push(m); }
          switch (m[0]) {
          case 'stack': STACK = { gap: m[1], items: [] }; break;
          case 'stackend': if (STACK) layoutStack(); break;
          case 'clear':
            STACK = null;
            ctx.fillStyle = m[1];
            ctx.fillRect(0, 0, cv.width, cv.height);
            break;
          case 'rect':
            ctx.fillStyle = m[5];
            ctx.fillRect(m[1], m[2], m[3], m[4]);
            break;
          case 'circle':
            ctx.fillStyle = m[4];
            ctx.beginPath();
            ctx.arc(m[1], m[2], m[3], 0, 6.2832);
            ctx.fill();
            break;
          case 'line':
            ctx.strokeStyle = m[5];
            ctx.beginPath();
            ctx.moveTo(m[1], m[2]);
            ctx.lineTo(m[3], m[4]);
            ctx.stroke();
            break;
                    case 'text':
            ctx.fillStyle = m[4];
            ctx.font = fontOf(16, m[5]);
            ctx.fillText(m[3], m[1], m[2]);
            break;
          case 'textsize':
            ctx.fillStyle = m[5];
            ctx.font = fontOf(m[4], m[6]);
            ctx.fillText(m[3], m[1], m[2]);
            break;
          case 'textcenter':
            ctx.fillStyle = m[4];
            ctx.font = fontOf(m[3], m[5]);
            // centrado en la ventana, aunque `center` haya desplazado el resto
            ctx.fillText(m[2], Math.round((VW() - ctx.measureText(m[2]).width) / 2 - CX), m[1]);
            break;
          case 'image': {
            const img = __img(m[1]);
            if (img.complete) { if (img.naturalWidth) ctx.drawImage(img, m[2], m[3]); } else img.addEventListener('load', () => ctx.drawImage(img, m[2], m[3]), { once: true });
            break;
          }
          case 'imagesize': {
            const img = __img(m[1]);
            if (img.complete) { if (img.naturalWidth) ctx.drawImage(img, m[2], m[3], m[4], m[5]); } else img.addEventListener('load', () => ctx.drawImage(img, m[2], m[3], m[4], m[5]), { once: true });
            break;
          }
          case 'spriteex': {
            const img = __img(m[1]), d = () => { if (!img.naturalWidth) return; ctx.save(); ctx.translate(+m[6] + m[8] / 2, +m[7] + m[9] / 2); ctx.rotate(m[10] * Math.PI / 180); ctx.scale(m[11] & 1 ? -1 : 1, m[11] & 2 ? -1 : 1); ctx.drawImage(img, m[2], m[3], m[4], m[5], -m[8] / 2, -m[9] / 2, +m[8], +m[9]); ctx.restore(); };
            if (img.complete) d(); else img.addEventListener('load', d, { once: true });
            break;
          }
          case 'sprite': {
            const img = __img(m[1]), d = () => { if (img.naturalWidth) ctx.drawImage(img, m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9]); };
            if (img.complete) d(); else img.addEventListener('load', d, { once: true });
            break;
          }
        } } catch (e) { console.error(e); }
      }
    };

    // contenedores de diseño: row / col / grid (el primero ocupa la ventana; los demás van dentro de su padre)
    window.__uiBox = function(id, tag, text, parent) {
      const p = (text || '8|1').split('|');
      const el = document.createElement('div');
      el.id = 'box_' + id;
      el.style.cssText = 'box-sizing:border-box;pointer-events:none;min-width:0;min-height:0;gap:' + p[0] + 'px;';
      if (tag === 'grid') {
        el.style.display = 'grid';
        el.style.gridTemplateColumns = 'repeat(' + p[1] + ', minmax(0, 1fr))';
        el.style.alignItems = 'center';
      } else {
        el.style.display = 'flex';
        el.style.flexDirection = tag === 'col' ? 'column' : 'row';
        el.style.alignItems = tag === 'col' ? 'stretch' : 'center';
      }
      if (parent) {
        document.getElementById('box_' + parent).appendChild(el);
      } else {
        el.style.position = 'absolute'; el.style.left = '0'; el.style.top = '0';
        el.style.width = '100%'; el.style.height = '100%'; el.style.padding = '8px';
        ui.appendChild(el);
        resizeCanvas();   // diseño automático: la página pasa a adaptarse a la ventana
      }
    };
    // coloca un control dentro de su contenedor (tamaño automático si w/h = 0)
    window.__uiPlace = function(el, x, y, w, h, parent, grow) {
      if (!parent) {
        el.style.left = x + 'px'; el.style.top = y + 'px';
        el.style.width = w + 'px'; el.style.height = h + 'px';
        return;
      }
      el.style.position = 'relative';
      el.style.width = w > 0 ? w + 'px' : '';
      el.style.height = h > 0 ? h + 'px' : '';
      if (grow && !(w > 0)) { el.style.flex = '1 1 auto'; el.style.minWidth = '0'; }
    };
    window.__uiAdd = function(id, tag, x, y, w, h, text, parent) {
      parent = parent || 0;
      if (tag === 'row' || tag === 'col' || tag === 'grid') return window.__uiBox(id, tag, text, parent);
      if (tag === 'checkbox' || tag === 'select' || tag === 'slider') {
        return window.__uiAddRich(id, tag, x, y, w, h, text, parent);
      }
      let el = document.getElementById('ctrl_' + id);
      if (!el) {
        if (tag === 'button') {
          el = document.createElement('button');
          el.className = 'sz-btn sz-btn-filled spk-ctrl';
          el.onclick = () => sendCmd('ui_click', { id: id });
        } else if (tag === 'input') {
          el = document.createElement('input');
          el.className = 'sz-input spk-ctrl';
          el.oninput = () => sendCmd('ui_input', { id: id, text: el.value });
        } else if (tag === 'textarea') {
          el = document.createElement('textarea');
          el.className = 'sz-textarea spk-ctrl';
          el.oninput = () => sendCmd('ui_input', { id: id, text: el.value });
        } else if (tag === 'label') {
          el = document.createElement('div');
          el.className = 'spk-label spk-ctrl';
        }
        el.id = 'ctrl_' + id;
        (parent ? document.getElementById('box_' + parent) : ui).appendChild(el);
      }
      window.__uiPlace(el, x, y, w, h, parent, tag === 'input' || tag === 'textarea');
      if (tag === 'input' || tag === 'textarea') el.value = text || '';
      else el.innerText = text || '';
    };

        window.__uiAddRich = function(id, tag, x, y, w, h, text, parent) {
      parent = parent || 0;
      let wrap = document.getElementById('wrap_' + id);
      if (!wrap) {
        wrap = document.createElement('label');
        wrap.id = 'wrap_' + id;
        wrap.className = 'spk-label spk-ctrl';
        wrap.style.gap = '8px';
        let el;
        if (tag === 'checkbox') {
          el = document.createElement('input'); el.type = 'checkbox';
          const sp = document.createElement('span'); sp.textContent = text;
          wrap.appendChild(el); wrap.appendChild(sp);
          el.onchange = () => sendCmd('ui_input', { id: id, text: el.checked ? '1' : '0' });
        } else if (tag === 'select') {
          el = document.createElement('select'); el.className = 'sz-select';
          el.style.cssText = 'width:100%;background:#1e1e1e;color:#eee;border:1px solid #444;border-radius:8px;padding:6px';
          text.split('|').forEach(o => {
            const op = document.createElement('option'); op.value = o; op.textContent = o; el.appendChild(op);
          });
          wrap.appendChild(el);
          el.onchange = () => sendCmd('ui_input', { id: id, text: el.value });
        } else {
          const p = text.split('|');
          el = document.createElement('input'); el.type = 'range';
          el.min = p[0]; el.max = p[1]; el.value = p[2]; el.style.width = '100%';
          wrap.appendChild(el);
          el.oninput = () => sendCmd('ui_input', { id: id, text: String(el.value) });
        }
        el.id = 'ctrl_' + id;
        (parent ? document.getElementById('box_' + parent) : ui).appendChild(wrap);
      }
      window.__uiPlace(wrap, x, y, w, h, parent, tag !== 'checkbox');
    };
        // `window(...) center`: se guarda lo dibujado desde el último `clear`, se mide junto con los controles
    // y se desplaza todo en bloque al centro de la ventana (también las coordenadas del ratón)
    window.__setCenter = function() { CENTER = true; DIRTY = true; };
    function record(cmds) {
      for (const m of cmds) {
        if (m[0] === 'clear') {
          // el color de ui.clear cubre también el margen que sobra al estirar
          if (!fluid()) for (const e of [document.documentElement, document.body]) e.style.setProperty('background', m[1], 'important');
          SCENE = []; BG = m[1];
        } else { SCENE.push(m); if (SCENE.length > 5000) SCENE.shift(); }
      }
    }
    function bounds() {
      let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
      const add = (x, y, w, h) => { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + w); y1 = Math.max(y1, y + h); };
      for (const m of SCENE) switch (m[0]) {
        case 'rect': add(m[1], m[2], m[3], m[4]); break;
        case 'circle': add(m[1] - m[3], m[2] - m[3], 2 * m[3], 2 * m[3]); break;
        case 'line': add(Math.min(m[1], m[3]), Math.min(m[2], m[4]), Math.abs(m[3] - m[1]), Math.abs(m[4] - m[2])); break;
        case 'text': case 'textsize': {
          const size = m[0] === 'text' ? 16 : m[4];
          ctx.font = fontOf(size, m[0] === 'text' ? m[5] : m[6]);
          add(m[1], m[2] - size, ctx.measureText(m[3]).width, size * 1.25); break;
        }
        // ya va centrado a lo ancho: solo cuenta su altura
        case 'textcenter': { y0 = Math.min(y0, m[1] - m[3]); y1 = Math.max(y1, m[1] + m[3] / 4); break; }
        case 'image': { const i = __img(m[1]); if (i.naturalWidth) add(m[2], m[3], i.naturalWidth, i.naturalHeight); break; }
        case 'imagesize': add(m[2], m[3], m[4], m[5]); break;
        case 'sprite': case 'spriteex': add(+m[6], +m[7], +m[8], +m[9]); break;
      }
      for (const e of ui.querySelectorAll(':scope > .spk-ctrl')) if (e.offsetWidth && !e.dataset.stack) add(e.offsetLeft, e.offsetTop, e.offsetWidth, e.offsetHeight);
      if (y1 < y0) return null;
      if (x1 < x0) { x0 = 0; x1 = VW(); }
      return [x0, y0, x1 - x0, y1 - y0];
    }
    function renderCentered() {
      // con ui.row/col/grid manda el diseño automático
      const b = ui.querySelector(':scope > [id^="box_"]') ? null : bounds();
      // si el bloque no cabe, no se mueve
      const shift = (lo, size, room) => size <= room ? Math.round((room - size) / 2 - lo) : 0;
      const dx = b ? shift(b[0], b[2], VW()) : 0, dy = b ? shift(b[1], b[3], VH()) : 0;
      const key = dx + ',' + dy + ',' + VW() + ',' + VH();
      if (!DIRTY && key === LASTKEY) return;
      DIRTY = false; LASTKEY = key; CX = dx; CY = dy;
      ctx.setTransform(RES, 0, 0, RES, 0, 0);
      if (BG) { ctx.fillStyle = BG; ctx.fillRect(0, 0, cv.width, cv.height); } else ctx.clearRect(0, 0, cv.width, cv.height);
      ctx.setTransform(RES, 0, 0, RES, dx * RES, dy * RES);
      window.__drawNow(SCENE);
      ctx.setTransform(RES, 0, 0, RES, 0, 0);
      placeUi();
    }

    window.__setFont = function(name) {
      let st = document.getElementById('spk-font');
      if (!st) { st = document.createElement('style'); st.id = 'spk-font'; document.head.appendChild(st); }
      const css = name ? '#spk-ui-layer .spk-ctrl, #spk-ui-layer .spk-label { font-family: "' + name + '", system-ui, sans-serif !important; }' : '';
      if (st.textContent !== css) st.textContent = css;
      DIRTY = true;
    };

    window.__setTheme = function(name) {
      try { if (window.Ui && typeof Ui.theme === 'function') Ui.theme(name === 'light' ? 'light' : 'dark'); } catch (e) { console.error(e); }
      const cls = (name === 'light') ? 'sz-light' : 'sz-dark';
      for (const e of [document.documentElement, document.body]) {
        e.classList.remove('sz-dark', 'sz-light');
        e.classList.add(cls);
        e.setAttribute('data-theme', name === 'light' ? 'light' : 'dark');
      }
    };
    window.__setAccent = function(n) {
      for (const h of [document.documentElement, document.body]) { h.style.removeProperty('--sz-primary'); if (n && n !== 'estandar') h.setAttribute('data-accent', n); else h.removeAttribute('data-accent'); }
    };
    document.documentElement.classList.add('sz-dark');
    window.__uiSet = function(id, prop, v) {
      const el = document.getElementById('ctrl_' + id);
      if (!el) return;
      const box = el.parentElement && el.parentElement.tagName === 'LABEL' ? el.parentElement : el;
      const on = v === 'true' || v === '1' || v === 'True';
      switch (String(prop).toLowerCase()) {
        case 'enabled': el.disabled = !on; el.style.opacity = on ? '' : '0.5'; el.style.pointerEvents = on ? '' : 'none'; break;
        case 'visible': box.style.display = on ? '' : 'none'; break;
        case 'left': box.style.left = v + 'px'; break;
        case 'top': box.style.top = v + 'px'; break;
        case 'width': box.style.width = v + 'px'; break;
        case 'height': box.style.height = v + 'px'; break;
        case 'backcolor': box.style.setProperty('background', v, 'important'); break;
        case 'forecolor': box.style.setProperty('color', v, 'important'); break;
        case 'fontsize': box.style.fontSize = v + 'px'; break; case 'bold': box.style.fontWeight = on ? '700' : ''; break; case 'group': el.name = 'spk-g-' + v; break; case 'kind': if (v === 'radio') { el.type = 'radio'; el.name = el.name && el.name !== 'spk-radios' ? el.name : 'spk-radios'; if (!el.__rd) { el.__rd = 1; el.addEventListener('change', () => { if (!el.checked) return; document.querySelectorAll('input[type=radio]').forEach(o => { if (o.name !== el.name) return; if (o !== el) { o.checked = false; o.dispatchEvent(new Event('change')); } }); }); } } else if (v === 'switch') { if (!document.getElementById('spk-sw-css')) { const st = document.createElement('style'); st.id = 'spk-sw-css'; st.textContent = '.spk-switch{appearance:none;-webkit-appearance:none;width:40px!important;height:22px!important;border-radius:11px;background:#8a8f98;position:relative;cursor:pointer;transition:background .15s;flex:none}.spk-switch:checked{background:#6750a4}.spk-switch::after{content:"";position:absolute;top:2px;left:2px;width:18px;height:18px;border-radius:50%;background:#fff;transition:left .15s}.spk-switch:checked::after{left:20px}'; document.head.appendChild(st); } el.classList.add('spk-switch'); } else if (v === 'number') el.type = 'number'; else if (v === 'password') { el.type = 'password'; el.autocomplete = 'off'; } break; 
        case 'align': box.style.justifyContent = v; box.style.textAlign = v; break;
        case 'value': el.value = v; break;
        case 'checked': el.checked = on; break;
      }
    };
    window.__uiSetText = function(id, text) {
      const el = document.getElementById('ctrl_' + id);
      if (!el) return;
      if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.tagName === 'SELECT') el.value = text;
      else el.innerText = text;
    };

        window.__playTone = function(hz, ms) {
      try {
        const AC = window.AudioContext || window.webkitAudioContext; window.__ac = window.__ac || new AC();
        const o = window.__ac.createOscillator(), g = window.__ac.createGain();
        o.type = 'square'; o.frequency.value = hz; g.gain.value = 0.08; o.connect(g); g.connect(window.__ac.destination);
        o.start(); o.stop(window.__ac.currentTime + Math.max(1, ms) / 1000);
      } catch (e) { console.error(e); }
    };

        window.__playSound = function(path) {
      try {
        const a = new Audio(path);
        a.play();
      } catch (e) { console.error(e); }
    };

        window.__loopAudio = null;

        window.__playSoundLoop = function(path) {
      try {
        if (window.__loopAudio) { window.__loopAudio.pause(); }
        const a = new Audio(path);
        a.loop = true;
        a.volume = 1;
        a.play();
        window.__loopAudio = a;
      } catch (e) { console.error(e); }
    };

        window.__playSoundLoopVolume = function(path, vol) {
      try {
        if (window.__loopAudio) { window.__loopAudio.pause(); }
        const a = new Audio(path);
        a.loop = true;
        a.volume = vol;
        a.play();
        window.__loopAudio = a;
      } catch (e) { console.error(e); }
    };

        window.__stopSound = function() {
      try {
        if (window.__loopAudio) {
          window.__loopAudio.pause();
          window.__loopAudio = null;
        }
      } catch (e) { console.error(e); }
    };

    const __imgs = new Map(); const __img = u => { let i = __imgs.get(u); if (!i) { i = new Image(); i.addEventListener('load', () => { DIRTY = true; }); i.src = u; __imgs.set(u, i); } return i; };
    const KEYMAP = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', ' ': 'space' };
    window.addEventListener('keydown', e => {
      if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA')) return;
      if (e.repeat) return;
      const k = KEYMAP[e.key] || e.key.toLowerCase();
      sendCmd('key', { key: k, down: 1 });
      if (e.key.startsWith('Arrow') || e.key === ' ') e.preventDefault();
    }, true);

    window.addEventListener('keyup', e => {
      if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA')) return;
      const k = KEYMAP[e.key] || e.key.toLowerCase();
      sendCmd('key', { key: k, down: 0 });
    }, true);

    const at = e => ({ x: Math.round((e.clientX - OX) / K - CX), y: Math.round((e.clientY - OY) / K - CY) });
    window.addEventListener('mousemove', e => {
      const n = performance.now(); if (!window.__mt || n - window.__mt > 50) { window.__mt = n; sendCmd('mouse', at(e)); }
    }, true);

    // ratón y táctil: la tecla `mouse` está pulsada mientras haya un dedo o un botón apretado
    window.addEventListener('pointerdown', e => {
      if (e.target && e.target.closest && e.target.closest('.spk-ctrl')) return;
      sendCmd('mouse', at(e)); sendCmd('key', { key: 'mouse', down: 1 });
    }, true);
    window.addEventListener('pointermove', e => { if (e.pointerType !== 'mouse') sendCmd('mouse', at(e)); }, true);
    const mouseUp = () => sendCmd('key', { key: 'mouse', down: 0 });
    window.addEventListener('pointerup', mouseUp, true); window.addEventListener('pointercancel', mouseUp, true);

    // Notificar a Rust que la ventana y el DOM están listos para recibir los controles

    (function () {
      let pending = null;
      function frame() {
        if (pending !== null) {
          const p = pending; pending = null;
          try { const cmds = eval('[' + p + ']'); record(cmds); if (CENTER) DIRTY = true; else window.__drawNow(cmds); } catch (e) { console.error(e); }
        }
        if (CENTER) { try { renderCentered(); } catch (e) { console.error(e); } }
        requestAnimationFrame(frame);
      }
      requestAnimationFrame(frame);
      const es = new EventSource('http://127.0.0.1:__FRAME_PORT__/');
      es.onmessage = function (ev) {
        const d = ev.data;
        pending = (pending !== null && d.indexOf("['clear'") !== 0) ? pending + ',' + d : d;
      };
    })();

    function notifyReady() {
      sendCmd('ui_ready', {});
    }
    if (document.readyState === 'complete' || document.readyState === 'interactive') {
      notifyReady();
    } else {
      document.addEventListener('DOMContentLoaded', notifyReady);
    }
  </script>
</body>
</html>"#;

pub fn on_key(data: &serde_json::Value) {
    let key = data["key"].as_str().unwrap_or("").to_string();
    let down = data["down"].as_i64().unwrap_or(0) != 0;
    let mut k = KEYS.lock().unwrap();
    if down { k.insert(key); } else { k.remove(&key); }
}

pub fn on_mouse(data: &serde_json::Value) {
    *MOUSE.lock().unwrap() = (data["x"].as_i64().unwrap_or(0), data["y"].as_i64().unwrap_or(0));
}

pub fn on_ui_click(data: &serde_json::Value) {
    if let Some(id) = data["id"].as_i64() {
        CLICKED_BUTTONS.lock().unwrap().insert(id);
    }
}

pub fn on_ui_input(data: &serde_json::Value) {
    if let (Some(id), Some(t)) = (data["id"].as_i64(), data["text"].as_str()) {
        TEXT_INPUTS.lock().unwrap().insert(id, t.to_string());
    }
}

/// Cambios hechos antes de que la ventana respondiera: se repiten cuando ya están los controles.
static LATE_UI: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));

fn eval_ui(script: String) {
    if !WEB_READY.load(Ordering::SeqCst) { LATE_UI.lock().unwrap().push(script.clone()); }
    let _ = crate::gui::eval(&script);
}

/// `value` (slider, combo) y `checked` (casilla) cambian también lo que el programa lee.
fn set_ui_state(id: i64, prop: &str, v: &str) {
    let new = match prop {
        "checked" => (if matches!(v, "true" | "True" | "1") { "1" } else { "0" }).to_string(),
        "value" => {
            // un slider no sale de su rango, igual que en pantalla
            let range = UI_DEFS.lock().unwrap().iter().find(|d| d.id == id && d.tag == "slider").map(|d| d.text.clone());
            let limit = |r: &str| { let mut p = r.split('|').map(|x| x.parse::<i64>().ok()); Some((p.next()??, p.next()??)) };
            match (range.as_deref().and_then(limit), v.trim().parse::<i64>()) {
                (Some((lo, hi)), Ok(n)) if lo <= hi => n.clamp(lo, hi).to_string(),
                _ => v.to_string(),
            }
        }
        _ => return,
    };
    TEXT_INPUTS.lock().unwrap().insert(id, new);
}

pub fn on_ui_ready() {
    WEB_READY.store(true, Ordering::SeqCst);
    {
        let th = THEME.lock().unwrap().clone();
        if !th.is_empty() { let _ = crate::gui::eval(&format!("__setTheme('{}')", th)); }
    }
    // Vuelca todos los controles que Spork-Basic creó antes de que el WebView respondiera
    let defs = UI_DEFS.lock().unwrap().clone();
    for d in defs {
        let script = format!("__uiAdd({},'{}',{},{},{},{},'{}',{})", d.id, d.tag, d.x, d.y, d.w, d.h, js_clean(&d.text), d.parent);
        let _ = crate::gui::eval(&script);
    }
    for script in std::mem::take(&mut *LATE_UI.lock().unwrap()) { let _ = crate::gui::eval(&script); }
}

fn js_clean(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'").replace('\n', "\\n").replace('\r', "").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}

fn create_ui_element(tag: &str, x: i64, y: i64, w: i64, h: i64, text: &str) -> i64 {
    let id = NEXT_UI_ID.fetch_add(1, Ordering::Relaxed) as i64;
     let init = match tag {
        "checkbox" => "0".to_string(),
        "select" => text.split('|').next().unwrap_or("").to_string(),
        "slider" => text.split('|').nth(2).unwrap_or("0").to_string(),
        "input" | "textarea" => text.to_string(),
        _ => String::new(),
    };
    if matches!(tag, "input" | "textarea" | "checkbox" | "select" | "slider") {
        TEXT_INPUTS.lock().unwrap().insert(id, init);
    }
    // Registrar en la lista de definiciones
    let parent = LAYOUT.lock().unwrap().last().copied().unwrap_or(0);
    UI_DEFS.lock().unwrap().push(UiDef {
        id, tag: tag.to_string(), x, y, w, h, text: text.to_string(), parent
    });

    // Si la web ya está lista, inyectar directamente; si no, on_ui_ready lo volcará
    if WEB_READY.load(Ordering::SeqCst) {
        let script = format!("__uiAdd({},'{}',{},{},{},{},'{}',{})", id, tag, x, y, w, h, js_clean(text), parent);
        let _ = crate::gui::eval(&script);
    }
    id
}

static SSE_CLIENTS: LazyLock<Mutex<Vec<std::net::TcpStream>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static SSE_LAST: LazyLock<Mutex<String>> = LazyLock::new(|| Mutex::new(String::new()));

static FRAME_PORT: OnceLock<u16> = OnceLock::new();
static ASSET_BASE: OnceLock<String> = OnceLock::new();

pub fn asset_base() -> Option<String> { ASSET_BASE.get().cloned() }

pub fn set_asset_base(path: &str) {
    let dir = std::path::Path::new(path)
        .parent()
        .unwrap_or(std::path::Path::new("."));
    let _ = ASSET_BASE.set(dir.to_string_lossy().to_string());
}

fn asset_url(path: &str) -> String {
    let rel = path.replace('\\', "/");
    let rel = rel.strip_prefix("./").unwrap_or(&rel);
    let rel = rel.trim_start_matches("assets/");
    let port = FRAME_PORT.get().copied().unwrap_or(0);
    format!("http://127.0.0.1:{}/assets/{}", port, rel)
}

/// Busca el archivo que se quiere abrir: tal cual, junto al programa o en su carpeta `assets/`.
pub(crate) fn media_file(ruta: &str) -> Result<std::path::PathBuf, String> {
    if !crate::media::es_medio(ruta) { return Err(format!("ui.open: '{}' no es una foto, una canción ni un vídeo que sepa abrir", ruta)); }
    let base = std::path::PathBuf::from(ASSET_BASE.get().map(|x| x.as_str()).unwrap_or(""));
    [std::path::PathBuf::from(ruta), base.join(ruta), base.join("assets").join(ruta)].into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| format!("ui.open: no existe '{}'", ruta))
}

pub fn start_frame_server() -> u16 {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("servidor de fotogramas");
    let port = l.local_addr().unwrap().port();
    let _ = FRAME_PORT.set(port);

    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let _ = s.set_nodelay(true);
            let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(500)));

            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let req = String::from_utf8_lossy(&buf).to_string();
            let path = req.split_whitespace().nth(1).unwrap_or("").to_string();

            // fotos, música y vídeos abiertos con ui.open / ui.media
            if let Some(n) = path.strip_prefix("/media/") {
                match n.split('/').next().and_then(|n| n.parse().ok()).and_then(crate::media::archivo) {
                    Some(file) => { std::thread::spawn(move || crate::media::enviar(&mut s, &req, &file)); }
                    None => { let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); }
                }
                continue;
            }

            if let Some(rel) = path.strip_prefix("/assets/") {
                let rel = rel.split('?').next().unwrap_or("");

                if rel.contains("..") || rel.contains('\\') {
                    let _ = s.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                }

                let base = ASSET_BASE.get().map(|x| x.as_str()).unwrap_or(".");
                let mut file = std::path::Path::new(base).join("assets").join(rel);
                if !file.is_file() {
                    // junto al programa, o en las subcarpetas habituales: assets/img, img, assets/sound, sound
                    for alt in [std::path::Path::new(base).join(rel), std::path::Path::new(base).join("assets").join("img").join(rel), std::path::Path::new(base).join("img").join(rel), std::path::Path::new(base).join("assets").join("sound").join(rel), std::path::Path::new(base).join("sound").join(rel), std::path::Path::new(base).join("assets").join("snd").join(rel)] {
                        if alt.is_file() { file = alt; break; }
                    }
                }

                // en su propio hilo: un vídeo tarda y el programa sigue pintando
                std::thread::spawn(move || crate::media::enviar(&mut s, &req, &file));

                continue;
            }

            let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\nConnection: keep-alive\r\n\r\n: ok\n\n";
            if s.write_all(head.as_bytes()).is_err() { continue; }

            let last = SSE_LAST.lock().unwrap().clone();
            if !last.is_empty() {
                let _ = s.write_all(format!("data: {}\n\n", last).as_bytes());
            }

            let _ = s.set_write_timeout(Some(std::time::Duration::from_millis(20)));
            SSE_CLIENTS.lock().unwrap().push(s);
        }
    });

    port
}
fn sse_broadcast(batch: &str) {
    use std::io::Write;
    *SSE_LAST.lock().unwrap() = batch.to_string();
    let msg = format!("data: {}\n\n", batch);
    let mut c = SSE_CLIENTS.lock().unwrap();
    c.retain_mut(|s| s.write_all(msg.as_bytes()).is_ok());
}
fn flush_draws() {
    let mut q = DRAW_QUEUE.lock().unwrap();
    if q.is_empty() { return; }
        let batch = q.join(",");
    q.clear();
    sse_broadcast(&batch);
    
}

pub(crate) fn pace(ms: i64) {
    use std::time::{Duration, Instant};
    static NEXT: LazyLock<Mutex<Option<Instant>>> = LazyLock::new(|| Mutex::new(None));
    let step = Duration::from_millis(ms.max(0) as u64);
    let now = Instant::now();
    let prev = *NEXT.lock().unwrap();
    let target = match prev {
        Some(t) if now < t + step * 4 => t + step,
        _ => now + step,
    };
    if target > now {
        let w = target - now;
        if w > Duration::from_millis(2) { std::thread::sleep(w - Duration::from_millis(2)); }
        while Instant::now() < target { std::hint::spin_loop(); }
    }
    *NEXT.lock().unwrap() = Some(target);
}

fn rng_next(n: i64) -> i64 {
    static RNG: AtomicU64 = AtomicU64::new(0);
    let mut x = RNG.load(Ordering::Relaxed);
    if x == 0 {
        x = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64 | 1;
    }
    x ^= x << 13; x ^= x >> 7; x ^= x << 17;
    RNG.store(x, Ordering::Relaxed);
    (x % n.max(1) as u64) as i64
}
struct Lower {
    fids: HashMap<String, usize>,
    frefs: HashMap<usize, Vec<usize>>,
    sids: HashMap<String, usize>,
    nid: HashMap<String, u32>,
    names: Vec<String>,
    structs: Vec<SDef>,
    scopes: Vec<(HashMap<String, usize>, usize)>,
    globals: HashMap<String, usize>,
    gcount: usize,
    next: usize,
    max: usize,
}

impl Lower {
    fn name(&mut self, n: &str) -> u32 {
        if let Some(i) = self.nid.get(n) { return *i; }
        let i = self.names.len() as u32;
        self.names.push(n.to_string());
        self.nid.insert(n.to_string(), i);
        i
    }
    fn push(&mut self) { self.scopes.push((HashMap::new(), self.next)); }
    fn pop(&mut self) { if let Some((_, n)) = self.scopes.pop() { self.next = n; } }
    fn declare(&mut self, n: &str) -> usize {
        let s = self.next;
        self.next += 1;
        if self.next > self.max { self.max = self.next; }
        if let Some(sc) = self.scopes.last_mut() { sc.0.insert(n.to_string(), s); }
        s
    }
        fn find(&self, n: &str) -> R<usize> {
        for (m, _) in self.scopes.iter().rev() { if let Some(s) = m.get(n) { return Ok(*s); } }
        if let Some(s) = self.globals.get(n) { return Ok(*s); }
        Err(format!("variable '{}' no existe", n))
    }

    fn stmts(&mut self, b: &[Stmt]) -> R<Vec<St>> {
        let mut v = Vec::with_capacity(b.len());
        for s in b { v.push(self.stmt(s)?); }
        Ok(v)
    }
    fn block(&mut self, b: &[Stmt]) -> R<Vec<St>> {
        self.push();
        let r = self.stmts(b);
        self.pop();
        r
    }

    fn path(&mut self, e: &Expr) -> R<(usize, Vec<PA>)> {
        match &e.k {
            EK::Var(n) => Ok((self.find(n)?, vec![])),
            EK::Field(b, f) => { let (s, mut p) = self.path(b)?; p.push(PA::F(self.name(f))); Ok((s, p)) }
            EK::Index(b, i) => { let (s, mut p) = self.path(b)?; let ie = self.ex(i)?; p.push(PA::I(ie, e.line as u32)); Ok((s, p)) }
            _ => Err("destino de asignación no válido".into()),
        }
    }

    fn stmt(&mut self, s: &Stmt) -> R<St> {
        Ok(match s {
                        Stmt::Let { name, init, global, .. } => {
                let e = self.ex(init)?;
                if *global {
                    let sl = *self.globals.get(name).ok_or_else(|| format!("global '{}' no existe", name))?;
                    St::Set(sl, e)
                } else {
                    let sl = self.declare(name);
                    St::Set(sl, e)
                }
            }
            Stmt::Assign { target, op, value, line } => {
                if op == "=" {
                    if let (EK::Var(t), EK::Call(f, args)) = (&target.k, &value.k) {
                        if f == "push" && args.len() == 2 {
                            if let EK::Var(a) = &args[0].k {
                                if a == t {
                                    let sl = self.find(t)?;
                                    let x = self.ex(&args[1])?;
                                    return Ok(St::PushL(sl, x));
                                }
                            }
                        }
                    }
                }
                if op == "=" {
                    if let (EK::Var(t), EK::Call(f, args)) = (&target.k, &value.k) {
                        if f == "remove" && args.len() == 2 && !self.fids.contains_key("remove") {
                            if let EK::Var(a) = &args[0].k {
                                if a == t {
                                    let sl = self.find(t)?;
                                    let k = self.ex(&args[1])?;
                                    return Ok(St::RemoveL(sl, k));
                                }
                            }
                        }
                    }
                }
                let mut v = self.ex(value)?;
                if op != "=" {
                    let cur = self.ex(target)?;
                    v = Ex::Bin(bop(op.trim_end_matches('=')), Box::new(cur), Box::new(v), *line as u32);
                }
                let (sl, p) = self.path(target)?;
                if p.is_empty() { St::Set(sl, v) } else { St::SetPath(sl, p, v) }
            }
            Stmt::Expr(e) => St::Eval(self.ex(e)?),
            Stmt::If { cond, then, els } => {
                let c = self.ex(cond)?;
                let t = self.block(then)?;
                let f = self.block(els)?;
                St::If(c, t, f)
            }
            Stmt::While { cond, body } => { let c = self.ex(cond)?; St::While(c, self.block(body)?) }
            Stmt::Range { var, from, to, body } => {
                let a = self.ex(from)?;
                let b = self.ex(to)?;
                self.push();
                let sl = self.declare(var);
                let bd = self.stmts(body);
                self.pop();
                St::Range(sl, a, b, bd?)
            }
            Stmt::Each { var, iter, body } => {
                let it = self.ex(iter)?;
                self.push();
                let sl = self.declare(var);
                let bd = self.stmts(body);
                self.pop();
                St::Each(sl, it, bd?)
            }
            Stmt::Try { body, var, handler } => {
                let b = self.block(body)?;
                self.push();
                let sl = var.as_ref().map(|v| self.declare(v));
                let h = self.stmts(handler);
                self.pop();
                St::Try(b, sl, h?)
            }
            Stmt::Return(e, _) => St::Ret(match e { Some(e) => Some(self.ex(e)?), None => None }),
            Stmt::Break(_) => St::Break,
            Stmt::Continue(_) => St::Continue,
        })
    }

    fn ex(&mut self, e: &Expr) -> R<Ex> {
        let line = e.line as u32;
        Ok(match &e.k {
            EK::Int(i) => Ex::Const(Value::Int(*i)),
            EK::Float(f) => Ex::Const(Value::Float(*f)),
            EK::Str(s) => Ex::Const(Value::Str(rs(s.as_str()))),
            EK::Bool(b) => Ex::Const(Value::Bool(*b)),
            EK::Var(n) => match self.find(n) {
                Ok(s) => Ex::Local(s),
                Err(e) => match self.fids.get(n) { Some(id) => Ex::Const(Value::Func(*id)), None => return Err(e) },
            },
            EK::Un(op, a) => Ex::Un(if op == "-" { UOp::Neg } else { UOp::Not }, Box::new(self.ex(a)?)),
            EK::Bin(op, a, b) => {
                let l = Box::new(self.ex(a)?);
                let r = Box::new(self.ex(b)?);
                match op.as_str() {
                    "&&" => Ex::And(l, r),
                    "||" => Ex::Or(l, r),
                    _ => Ex::Bin(bop(op), l, r, line),
                }
            }
            EK::Call(name, args) => {
                let mut xs = Vec::with_capacity(args.len());
                for a in args { xs.push(self.ex(a)?); }
                if let Some(b) = builtin_of(name).filter(|b| !(matches!(b, Bi::Has | Bi::Keys | Bi::Values | Bi::Remove | Bi::Get) && self.fids.contains_key(name))) { Ex::Builtin(b, xs, line) }
                else if let Some(n) = crate::native::index(name) { Ex::Native(n, xs, line) }
                else if let Ok(s) = self.find(name) { Ex::CallV(s, xs, line) }
                else {
                    let id = *self.fids.get(name).ok_or_else(|| format!("función '{}' no existe", name))?;
                    if let Some(ri) = self.frefs.get(&id).cloned() {
                        for i in ri {
                            if i < args.len() && matches!(args[i].k, EK::Field(..) | EK::Index(..)) {
                                let (sl, path) = self.path(&args[i])?;
                                let rd = std::mem::replace(&mut xs[i], Ex::Const(Value::Unit));
                                xs[i] = Ex::RefPath(sl, path, Box::new(rd));
                            }
                        }
                    }
                    Ex::Call(id, xs)
                }
            }
            EK::Bind(n, caps) => {
                let id = *self.fids.get(n).ok_or_else(|| format!("función '{}' no existe", n))?;
                let mut xs = Vec::with_capacity(caps.len());
                for a in caps { xs.push(self.ex(a)?); }
                Ex::Bind(id, xs)
            }
            EK::Field(b, f) => {
                let fid = self.name(f);
                match self.ex(b)? { Ex::Local(s) => Ex::FieldL(s, fid), o => Ex::Field(Box::new(o), fid) }
            }
            EK::Index(b, i) => {
                let be = self.ex(b)?;
                let ie = self.ex(i)?;
                match be { Ex::Local(s) => Ex::IndexL(s, Box::new(ie), line), o => Ex::Index(Box::new(o), Box::new(ie), line) }
            }
            EK::Arr(xs) => {
                let mut v = Vec::with_capacity(xs.len());
                for x in xs { v.push(self.ex(x)?); }
                Ex::Arr(v)
            }
            EK::Dict(ps) => {
                let mut v = Vec::with_capacity(ps.len());
                for (k, x) in ps { v.push((self.ex(k)?, self.ex(x)?, k.line as u32)); }
                Ex::Dict(v)
            }
            EK::Lit(name, fields) => {
                let sid = *self.sids.get(name).ok_or_else(|| format!("struct '{}' no existe", name))?;
                let order = self.structs[sid].fields.clone();
                let mut out = Vec::with_capacity(order.len());
                for fid in order {
                    let mut found = None;
                    for (fname, fe) in fields { if self.name(fname) == fid { found = Some(fe); break; } }
                    let fe = found.ok_or_else(|| "falta un campo".to_string())?;
                    out.push(self.ex(fe)?);
                }
                Ex::Lit(sid, out)
            }
        })
    }
}

fn lower(p: &Program) -> R<Prog> {
    let mut l = Lower {
        fids: HashMap::new(), frefs: HashMap::new(), sids: HashMap::new(), nid: HashMap::new(), names: vec![],
        structs: vec![], scopes: vec![], globals: HashMap::new(), gcount: 0, next: 0, max: 0,
    };
    for (i, s) in p.structs.iter().enumerate() { l.sids.insert(s.name.clone(), i); }
    for s in &p.structs {
        let fields: Vec<u32> = s.fields.iter().map(|f| l.name(&f.0)).collect();
        l.structs.push(SDef { name: s.name.clone(), fields });
    }
    for (i, f) in p.funcs.iter().enumerate() {
        l.fids.insert(f.name.clone(), i);
        if !f.refs.is_empty() { l.frefs.insert(i, f.params.iter().enumerate().filter(|(_, (n, _))| f.refs.contains(n)).map(|(i, _)| i).collect()); }
    }
    for s in &p.stmts {
        if let Stmt::Let { name, global: true, .. } = s {
            let sl = l.gcount;
            l.gcount += 1;
            l.globals.insert(name.clone(), usize::MAX - sl);
        }
    }
    let mut funcs = Vec::new();
    for f in &p.funcs {
        l.scopes.clear(); l.next = 0; l.max = 0;
        l.push();
        for (n, _) in &f.params { l.declare(n); }
        let body = l.stmts(&f.body)?;
        l.pop();
        let refs: Vec<usize> = f.params.iter().enumerate().filter(|(_, (n, _))| f.refs.contains(n)).map(|(i, _)| i).collect();
        funcs.push(Func { nslots: l.max, body, memo: f.memo, refs });
    }
    l.scopes.clear(); l.next = 0; l.max = 0;
    l.push();
    let top = l.stmts(&p.stmts)?;
    let top_slots = l.max;
    let mut vars: Vec<(String, usize)> = l.globals.iter().map(|(n, s)| (n.clone(), *s)).collect();
    if let Some((m, _)) = l.scopes.first() { vars.extend(m.iter().map(|(n, s)| (n.clone(), *s))); }
    let main = l.fids.get("main").copied();
    Ok(Prog { funcs, structs: l.structs, names: l.names, main, top, top_slots, global_slots: l.gcount, vars })
}

fn fmt_f(f: f64) -> String {
    if !f.is_finite() { return format!("{}", f); }
    let r: f64 = format!("{:.14e}", f).parse().unwrap_or(f);
    if r == r.trunc() && r.abs() < 1e15 { format!("{:.1}", r) } else { format!("{}", r) }
}

fn show_key(k: &Value) -> String {
    match k { Value::Str(s) => format!("\"{}\"", s), Value::Int(i) => i.to_string(), _ => "?".into() }
}

fn show(p: &Prog, v: &Value, top: bool) -> String {
    match v {
        Value::Int(i) => i.to_string(),
        Value::Float(f) => fmt_f(*f),
        Value::Bool(b) => b.to_string(),
        Value::Str(s) => if top { s.to_string() } else { format!("\"{}\"", s) },
        Value::Arr(a) => format!("[{}]", a.iter().map(|x| show(p, x, false)).collect::<Vec<_>>().join(", ")),
        Value::Struct(sid, fs) => {
            let d = &p.structs[*sid];
            let parts: Vec<String> = d.fields.iter().zip(fs.iter())
                .map(|(f, x)| format!("{}: {}", p.names[*f as usize], show(p, x, false))).collect();
            format!("{} {{ {} }}", d.name, parts.join(", "))
        }
        Value::Json(j) => crate::json::text(j, false),
        Value::Dict(d) => format!("{{{}}}", d.iter().map(|(k, x)| format!("{}: {}", show(p, k, false), show(p, x, false))).collect::<Vec<_>>().join(", ")),
        Value::Unit => String::new(),
        Value::Func(_) | Value::Closure(..) => "<fn>".to_string(),
    }
}

/// Camino rápido para int/float sin error posible; `None` = usar `binop` (strings, errores, desbordamiento).
#[inline(always)]
fn fast_bin(op: BOp, l: &Value, r: &Value) -> Option<Value> {
    use BOp::*;
    use Value::*;
    match (l, r) {
        (Int(a), Int(b)) => Some(match op {
            Add => Int(a.checked_add(*b)?),
            Sub => Int(a.checked_sub(*b)?),
            Mul => Int(a.checked_mul(*b)?),
            Div if *b != 0 && *b != -1 => Int(a / b),
            Rem if *b != 0 && *b != -1 => Int(a % b),
            Div | Rem => return None,
            Lt => Bool(a < b), Gt => Bool(a > b), Le => Bool(a <= b), Ge => Bool(a >= b),
            Eq => Bool(a == b), Ne => Bool(a != b),
        }),
        (Float(a), Float(b)) => Some(match op {
            Add => Float(a + b), Sub => Float(a - b), Mul => Float(a * b), Div => Float(a / b),
            Lt => Bool(a < b), Gt => Bool(a > b), Le => Bool(a <= b), Ge => Bool(a >= b),
            Eq => Bool(a == b), Ne => Bool(a != b),
            Rem => return None,
        }),
        _ => None,
    }
}

fn binop(op: BOp, l: &Value, r: &Value) -> Result<Value, String> {
    use BOp::*;
    use Value::*;
    match (l, r) {
        (Int(a), Int(b)) => Ok(match op {
            Add => Int(a.checked_add(*b).ok_or("desbordamiento de int")?),
            Sub => Int(a.checked_sub(*b).ok_or("desbordamiento de int")?),
            Mul => Int(a.checked_mul(*b).ok_or("desbordamiento de int")?),
            Div => { if *b == 0 { return Err("división por cero".into()); } Int(a.checked_div(*b).ok_or("desbordamiento de int")?) }
            Rem => { if *b == 0 { return Err("división por cero".into()); } Int(a.checked_rem(*b).ok_or("desbordamiento de int")?) }
            Lt => Bool(a < b), Gt => Bool(a > b), Le => Bool(a <= b), Ge => Bool(a >= b),
            Eq => Bool(a == b), Ne => Bool(a != b),
        }),
        (Float(a), Float(b)) => Ok(match op {
            Add => Float(a + b), Sub => Float(a - b), Mul => Float(a * b), Div => Float(a / b),
            Lt => Bool(a < b), Gt => Bool(a > b), Le => Bool(a <= b), Ge => Bool(a >= b),
            Eq => Bool(a == b), Ne => Bool(a != b),
            Rem => return Err("'%' solo vale para int".into()),
        }),
        (Str(a), Str(b)) => Ok(match op {
            Add => Str(Rc::from(format!("{}{}", a, b))),
            Lt => Bool(a < b), Gt => Bool(a > b), Le => Bool(a <= b), Ge => Bool(a >= b),
            Eq => Bool(a == b), Ne => Bool(a != b),
            _ => return Err("operador no válido para string".into()),
        }),
        _ => match op {
            Eq => Ok(Bool(l == r)),
            Ne => Ok(Bool(l != r)),
            _ => Err("operandos no válidos".into()),
        },
    }
}

fn field_of(p: &Prog, v: &Value, fid: u32) -> R<Value> {
    match v {
        Value::Struct(sid, fs) => {
            let pos = p.structs[*sid].fields.iter().position(|x| *x == fid).ok_or("campo no existe")?;
            Ok(fs[pos].clone())
        }
        _ => Err("no es un struct".into()),
    }
}

enum Flow { Normal, Break, Continue, Return(Value) }

/// Funciones incorporadas que no dependen del estado de la VM (random, ventana, dibujo, UI, sonido, teclado y ratón).
/// Devuelve `None` si `b` no es de este grupo. Las usan el intérprete y el JIT.
pub(crate) fn host_builtin(b: Bi, a: &[Value]) -> Option<R<Value>> {
    if ISPK.load(Ordering::SeqCst) {
        if let Some(r) = ispk_hook(b) { return Some(r); }
    }
    use Value::*;
    Some(Ok(match (b, a) {
            (Bi::Random, [Int(n)]) => Int(rng_next(*n)),
            (Bi::Window, [Str(t), Int(w), Int(h)]) if ISPK.load(Ordering::SeqCst) => {
                WIN_CLOSED.store(false, Ordering::SeqCst);
                open_window(t, *w, *h);
                Unit
            }
            (Bi::Window, [Str(t), Int(w), Int(h)]) => {
                WIN_OPEN.store(true, Ordering::SeqCst);
                let _ = win_sender().send(WinReq { title: t.to_string(), w: *w, h: *h, html: None });
                // Esperar activamente hasta que el WebView cargue el HTML (o máximo 500ms)
                for _ in 0..25 {
                    if WEB_READY.load(Ordering::SeqCst) { break; }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Unit
            }
            (Bi::DrawClear, [Str(c)]) => {
                let mut q = DRAW_QUEUE.lock().unwrap();
                q.clear();
                q.push(format!("['clear','{}']", js_clean(c)));
                Unit
            }
            (Bi::DrawText, [Int(x), Int(y), Str(t), Str(c)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['text',{},{},'{}','{}','{}']", x, y, js_clean(t), js_clean(c), font_js()));
                Unit
            }
            (Bi::DrawCircle, [Int(x), Int(y), Int(r), Str(c)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['circle',{},{},{},'{}']", x, y, r, js_clean(c)));
                Unit
            }
            (Bi::DrawRect, [Int(x), Int(y), Int(w), Int(h), Str(c)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['rect',{},{},{},{},'{}']", x, y, w, h, js_clean(c)));
                Unit
            }
            (Bi::DrawShape, [Int(t), Int(x), Int(y), Int(w), Int(h), Str(f), Str(s), Int(g)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['shape',{},{},{},{},{},'{}','{}',{}]", t, x, y, w, h, js_clean(f), js_clean(s), g));
                Unit
            }
            (Bi::DrawLine, [Int(x1), Int(y1), Int(x2), Int(y2), Str(c)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['line',{},{},{},{},'{}']", x1, y1, x2, y2, js_clean(c)));
                Unit
            }
            (Bi::UiButton, [Int(x), Int(y), Int(w), Int(h), Str(t)]) => {
                Int(create_ui_element("button", *x, *y, *w, *h, t))
            }
            (Bi::UiTextbox, [Int(x), Int(y), Int(w), Int(h)]) => {
                Int(create_ui_element("input", *x, *y, *w, *h, ""))
            }
            (Bi::UiTextarea, [Int(x), Int(y), Int(w), Int(h)]) => {
                Int(create_ui_element("textarea", *x, *y, *w, *h, ""))
            }
            (Bi::UiWeb, [Str(path), Str(t), Int(w), Int(h)]) => {
                let html = match web_page(path) { Ok(h) => h, Err(e) => return Some(Err(e)) };
                let _ = win_sender().send(WinReq { title: t.to_string(), w: *w, h: *h, html: Some(html) });
                Unit
            }
            // código nativo de otro destino: solo `js{}` tiene sentido aquí (se ejecuta en la ventana); el resto se ignora
            (Bi::Native, [Str(t), Str(code)]) => {
                if t.as_str() == "js" { let _ = crate::gui::eval(code); }
                Unit
            }
            (Bi::UiJs, [Str(code)]) => {
                let _ = crate::gui::eval(code);
                Unit
            }
            (Bi::UiWebNext, []) => Str(Rc::new(WEB_MSGS.lock().unwrap().pop_front().unwrap_or_default())),
            (Bi::UiBox, [Int(kind), Int(gap), Int(cols)]) => {
                let tag = match kind { 0 => "row", 1 => "col", _ => "grid" };
                let id = create_ui_element(tag, 0, 0, 0, 0, &format!("{}|{}", (*gap).max(0), (*cols).max(1)));
                LAYOUT.lock().unwrap().push(id);
                Int(id)
            }
            (Bi::UiEnd, []) => {
                if LAYOUT.lock().unwrap().pop().is_none() { return Some(Err("ui.end(): no hay ningún contenedor abierto".into())); }
                Unit
            }
            (Bi::UiLabel, [Int(x), Int(y), Int(w), Int(h), Str(t)]) => {
                Int(create_ui_element("label", *x, *y, *w, *h, t))
            }
            (Bi::UiSetText, [Int(id), Str(t)]) => {
                TEXT_INPUTS.lock().unwrap().insert(*id, t.to_string());
                eval_ui(format!("__uiSetText({},'{}')", id, js_clean(t)));
                Unit
            }
            (Bi::UiSet, [Int(id), Str(prop), Str(v)]) => {
                set_ui_state(*id, prop, v);
                eval_ui(format!("__uiSet({},'{}','{}')", id, js_clean(prop), js_clean(v)));
                Unit
            }
            (Bi::UiGetText, [Int(id)]) => {
                let text = TEXT_INPUTS.lock().unwrap().get(id).cloned().unwrap_or_default();
                Str(rs(text.as_str()))
            }
                        (Bi::UiTheme, [Str(n)]) if &**n == "center" => { eval_ui("__setCenter()".to_string()); Unit }
                        // color de acento por nombre (spork.css): verde, azul, ambar, azulado; "estandar" lo quita
                        (Bi::UiTheme, [Str(n)]) if matches!(n.as_str(), "verde" | "azul" | "ambar" | "azulado" | "estandar") => { eval_ui(format!("__setAccent('{}')", n)); Unit }
                        (Bi::UiTheme, [Str(n)]) if n.starts_with("primary:") => {
                            // color de acento de los botones (--sz-primary): "primary:#4caf50"
                            let c: String = n[8..].chars().filter(|c| c.is_ascii_alphanumeric() || "#(),. %-".contains(*c)).collect();
                            eval_ui(format!("document.documentElement.style.setProperty('--sz-primary','{}')", c));
                            Unit
                        }
                        (Bi::UiTheme, [Str(n)]) if &**n == "svg" => { eval_ui("__setSvg()".to_string()); Unit }
                        (Bi::UiTheme, [Str(n)]) if n.starts_with("bg:") || n.starts_with("image:") => {
                            let (k, v) = n.split_once(':').unwrap_or(("", ""));
                            let js = |s: &str| format!("\"{}\"", s.replace('\\', "/").replace('"', "\\\""));
                            eval_ui(format!("__setBg({}, {})", if k == "bg" { js(v) } else { js("") }, if k == "image" { js(v) } else { js("") }));
                            Unit
                        }
                        (Bi::UiTheme, [Str(n)]) => {
                let name = if &**n == "light" { "light" } else { "dark" };
                *THEME.lock().unwrap() = name.to_string();
                let _ = crate::gui::eval(&format!("__setTheme('{}')", name));
                Unit
            }
            (Bi::UiClicked, [Int(id)]) => {
                let was_clicked = CLICKED_BUTTONS.lock().unwrap().remove(id);
                Bool(was_clicked)
            }
            (Bi::UiCheckbox, [Int(x), Int(y), Int(w), Int(h), Str(t)]) => {
                Int(create_ui_element("checkbox", *x, *y, *w, *h, t))
            }
            (Bi::UiSelect, [Int(x), Int(y), Int(w), Int(h), Str(o)]) => {
                Int(create_ui_element("select", *x, *y, *w, *h, o))
            }
            (Bi::UiSlider, [Int(x), Int(y), Int(w), Int(h), Int(mn), Int(mx), Int(v)]) => {
                let t = format!("{}|{}|{}", mn, mx, v);
                Int(create_ui_element("slider", *x, *y, *w, *h, &t))
            }
            (Bi::UiChecked, [Int(id)]) => {
                Bool(TEXT_INPUTS.lock().unwrap().get(id).map(|s| s == "1").unwrap_or(false))
            }
            (Bi::UiValue, [Int(id)]) => {
                Int(TEXT_INPUTS.lock().unwrap().get(id).and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(0))
            }
                        (Bi::DrawImage, [Str(p), Int(x), Int(y)]) => {
                let url = asset_url(&p.to_string());
                DRAW_QUEUE.lock().unwrap().push(format!("['image','{}',{},{}]", js_clean(&url), x, y));
                Unit
            }
            (Bi::DrawSprite, [Str(p), Int(sx), Int(sy), Int(sw), Int(sh), Int(x), Int(y), Int(w), Int(h)]) => {
                let url = asset_url(&p.to_string());
                DRAW_QUEUE.lock().unwrap().push(format!("['sprite','{}',{},{},{},{},{},{},{},{}]", js_clean(&url), sx, sy, sw, sh, x, y, w, h));
                Unit
            }
            (Bi::DrawSpriteEx, [Str(p), Int(sx), Int(sy), Int(sw), Int(sh), Int(x), Int(y), Int(w), Int(h), Int(a), Int(f)]) => {
                let url = asset_url(&p.to_string());
                DRAW_QUEUE.lock().unwrap().push(format!("['spriteex','{}',{},{},{},{},{},{},{},{},{},{}]", js_clean(&url), sx, sy, sw, sh, x, y, w, h, a, f));
                Unit
            }
            (Bi::PlayTone, [Int(hz), Int(ms)]) => {
                let _ = crate::gui::eval(&format!("__playTone({},{})", hz, ms));
                Unit
            }
            (Bi::DrawImageSize, [Str(p), Int(x), Int(y), Int(w), Int(h)]) => {
                let url = asset_url(&p.to_string());
                DRAW_QUEUE.lock().unwrap().push(format!("['imagesize','{}',{},{},{},{}]", js_clean(&url), x, y, w, h));
                Unit
            }
            (Bi::PlaySound, [Str(p)]) => {
                let url = asset_url(&p.to_string());
                let _ = crate::gui::eval(&format!("__playSound('{}')", js_clean(&url)));
                Unit
            }
            (Bi::PlaySoundLoop, [Str(p)]) => {
                let url = asset_url(&p.to_string());
                let _ = crate::gui::eval(&format!("__playSoundLoop('{}')", js_clean(&url)));
                Unit
            }
            (Bi::PlaySoundLoopVolume, [Str(p), Int(v)]) => {
                let url = asset_url(&p.to_string());
                let vol = (*v).clamp(0, 100) as f64 / 100.0;
                let _ = crate::gui::eval(&format!("__playSoundLoopVolume('{}', {})", js_clean(&url), vol));
                Unit
            }
            (Bi::UiMedia, [Str(p), Int(x), Int(y), Int(w), Int(h)]) => {
                if p.is_empty() { eval_ui("sbui.media('')".into()); return Some(Ok(Unit)); }
                let file = match media_file(p) { Ok(f) => f, Err(e) => return Some(Err(e)) };
                let name = file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let n = crate::media::registrar(file);
                open_window(&name, 900, 600);   // si ya hay ventana, no hace nada
                eval_ui(format!("__media({},'{}',{},{},{},{})", n, js_clean(&name), x, y, w, h));
                Unit
            }
            (Bi::StopSound, []) => {
                let _ = crate::gui::eval("__stopSound()");
                Unit
            }
            (Bi::DrawTextCenter, [Int(y), Str(t), Int(s), Str(c)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['textcenter',{},'{}',{},'{}','{}']", y, js_clean(t), s, js_clean(c), font_js()));
                Unit
            }
            (Bi::Stack, [Int(g)]) => { DRAW_QUEUE.lock().unwrap().push(format!("['stack',{}]", g)); Unit }
            (Bi::StackText, [Str(t), Int(s), Str(c)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['stacktext','{}',{},'{}','{}']", js_clean(t), s, js_clean(c), font_js()));
                Unit
            }
            (Bi::StackImage, [Str(p), Int(w), Int(h)]) => { DRAW_QUEUE.lock().unwrap().push(format!("['stackimage','{}',{},{}]", js_clean(p), w, h)); Unit }
            (Bi::StackSpace, [Int(h)]) => { DRAW_QUEUE.lock().unwrap().push(format!("['stackspace',{}]", h)); Unit }
            (Bi::StackUi, [Int(id)]) => { DRAW_QUEUE.lock().unwrap().push(format!("['stackui',{}]", id)); Unit }
            (Bi::StackEnd, []) => { DRAW_QUEUE.lock().unwrap().push("['stackend']".to_string()); Unit }
            (Bi::UiFont, [Str(n)]) => {
                // sin comillas ni signos que rompan el CSS
                let name: String = n.chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).collect();
                *FONT.lock().unwrap() = name.clone();
                eval_ui(format!("__setFont('{}')", name));
                Unit
            }
            (Bi::DrawTextSize, [Int(x), Int(y), Str(t), Int(s), Str(c)]) => {
                DRAW_QUEUE.lock().unwrap().push(format!("['textsize',{},{},'{}',{},'{}','{}']", x, y, js_clean(t), s, js_clean(c), font_js()));
                Unit
            }
            (Bi::KeyDown, [Str(k)]) => Bool(KEYS.lock().unwrap().contains(&k.to_string())),
            (Bi::MouseX, []) => Int(MOUSE.lock().unwrap().0),
            (Bi::MouseY, []) => Int(MOUSE.lock().unwrap().1),
            (Bi::Wait, [Int(ms)]) => {
                flush_draws();
                pace(*ms);
                Unit
            }
        _ => return None,
    }))
}

// ---- ventana de `ispk`: se abre sola al usar algo que la necesita y se puede cerrar sin salir ----
pub static ISPK: AtomicBool = AtomicBool::new(false);
static WIN_OPEN: AtomicBool = AtomicBool::new(false);
/// la ventana se ha cerrado durante la entrada en curso
static WIN_CLOSED: AtomicBool = AtomicBool::new(false);

/// Espera a que la página esté cargada y conectada: lo dibujado antes se perdería.
fn wait_window() {
    for _ in 0..400 {
        if WEB_READY.load(Ordering::SeqCst) && !SSE_CLIENTS.lock().unwrap().is_empty() { break; }
        if WIN_CLOSED.load(Ordering::SeqCst) { break; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn open_window(title: &str, w: i64, h: i64) {
    if WIN_OPEN.swap(true, Ordering::SeqCst) { return; }
    let _ = win_sender().send(WinReq { title: title.to_string(), w, h, html: None });
    wait_window();
}

fn ispk_hook(b: Bi) -> Option<R<Value>> {
    use Bi::*;
    match b {
        // bucles de animación: si se cierra la ventana, se cortan
        Wait if WIN_CLOSED.load(Ordering::SeqCst) => Some(Err("se ha cerrado la ventana".into())),
        DrawClear | DrawText | DrawTextSize | DrawTextCenter | DrawCircle | DrawRect | DrawLine | DrawShape
        | DrawImage | DrawImageSize | DrawSprite | DrawSpriteEx | Stack | StackText | StackImage | StackSpace | StackUi | StackEnd
        | UiTheme | UiFont | UiButton | UiTextbox | UiTextarea | UiLabel | UiCheckbox | UiSelect | UiSlider | UiBox | UiJs
        | PlayTone | PlaySound | PlaySoundLoop | PlaySoundLoopVolume => { open_window("ispk", 640, 480); None }
        _ => None,
    }
}

/// El hilo principal avisa de que la ventana se ha cerrado: se olvida lo que había en ella.
pub fn window_closed() {
    WIN_CLOSED.store(true, Ordering::SeqCst);
    WIN_OPEN.store(false, Ordering::SeqCst);
    WEB_READY.store(false, Ordering::SeqCst);
    KEYS.lock().unwrap().clear();
    CLICKED_BUTTONS.lock().unwrap().clear();
    TEXT_INPUTS.lock().unwrap().clear();
    UI_DEFS.lock().unwrap().clear();
    DRAW_QUEUE.lock().unwrap().clear();
    LATE_UI.lock().unwrap().clear();
    LAYOUT.lock().unwrap().clear();
    SSE_LAST.lock().unwrap().clear();
    SSE_CLIENTS.lock().unwrap().clear();
    THEME.lock().unwrap().clear();
}

struct Vm { p: Rc<Prog>, stack: Vec<Value>, base: usize, depth: usize, out: BufWriter<Stdout>, memo: HashMap<(usize, Vec<i64>), i64>, ref_out: Vec<Value> }

pub mod repl;

pub fn run(prog: &Program) -> R<()> {
    let p = Rc::new(lower(prog)?);
    crate::json::set_structs(p.structs.iter().map(|d| (d.name.clone(), d.fields.iter().map(|f| p.names[*f as usize].to_string()).collect())).collect());
    let mut vm = Vm { p: p.clone(), stack: vec![Value::Unit; p.global_slots + p.top_slots], base: p.global_slots, depth: 0, out: BufWriter::new(std::io::stdout()), memo: HashMap::new(), ref_out: Vec::new() };
    let r = vm.start(&p);
    let _ = vm.out.flush();
    r
}

impl Vm {
    fn start(&mut self, p: &Rc<Prog>) -> R<()> {
        self.block(&p.top)?;
        if let Some(m) = p.main { self.call(m, 0)?; }
        Ok(())
    }

    fn call(&mut self, id: usize, nargs: usize) -> R<Value> {
        let p = self.p.clone();
        let f = &p.funcs[id];
        if self.depth > 20000 { return Err("recursión demasiado profunda".into()); }
        let nb = self.stack.len() - nargs;
        // @memo (funciones con parámetros int que devuelven int): caché por valores exactos
        let mut mkey: Option<Vec<i64>> = None;
        if f.memo {
            let ks: Option<Vec<i64>> = self.stack[nb..nb + nargs].iter()
                .map(|v| if let Value::Int(i) = v { Some(*i) } else { None }).collect();
            if let Some(ks) = ks {
                if let Some(hit) = self.memo.get(&(id, ks.clone())) {
                    let hit = *hit;
                    self.stack.truncate(nb);
                    return Ok(Value::Int(hit));
                }
                mkey = Some(ks);
            }
        }
        self.stack.resize(nb + f.nslots.max(nargs), Value::Unit);
        let saved = self.base;
        self.base = nb;
        self.depth += 1;
        let r = self.block(&f.body);
        self.depth -= 1;
        self.base = saved;
        if !f.refs.is_empty() { self.ref_out = f.refs.iter().map(|&i| self.stack[nb + i].clone()).collect(); }
        self.stack.truncate(nb);
        let v = match r? { Flow::Return(v) => v, _ => Value::Unit };
        if let (Some(ks), Value::Int(i)) = (mkey, &v) { self.memo.insert((id, ks), *i); }
        Ok(v)
    }

    fn block(&mut self, b: &[St]) -> R<Flow> {
        for s in b {
            match self.exec(s)? { Flow::Normal => {} f => return Ok(f) }
        }
        Ok(Flow::Normal)
    }

    #[inline]
    fn slot(&self, s: usize) -> usize {
        if s > usize::MAX / 2 { usize::MAX - s } else { self.base + s }
    }

    #[inline(never)]
    fn set_path(&mut self, sl: usize, path: &[PA], e: &Ex) -> R<()> {
                let v = self.eval(e)?;
                let mut ks = [0i64; 8];
                let mut isstr = [false; 8];
                let mut sk: Vec<Value> = Vec::new();
                let mut nk = 0usize;
                for pa in path {
                    if let PA::I(ie, line) = pa {
                        if nk == ks.len() { return Err("acceso demasiado profundo".into()); }
                        match self.eval(ie)? {
                            Value::Int(k) => { ks[nk] = k; nk += 1; }
                            s @ Value::Str(_) => { ks[nk] = sk.len() as i64; isstr[nk] = true; sk.push(s); nk += 1; }
                            _ => return Err(format!("{}: índice no válido", crate::modules::at(*line as usize))),
                        }
                    }
                }
                let p = self.p.clone();
                let idx = self.slot(sl);
                let mut cur: &mut Value = &mut self.stack[idx];
                let mut ki = 0;
                for pa in path {
                    cur = match (cur, pa) {
                        (Value::Struct(sid, fs), PA::F(fid)) => {
                            let pos = p.structs[*sid].fields.iter().position(|x| x == fid).ok_or("campo no existe")?;
                            &mut Rc::make_mut(fs)[pos]
                        }
                        (Value::Dict(d), PA::I(_, line)) => {
                            let key = if isstr[ki] { sk[ks[ki] as usize].clone() } else { Value::Int(ks[ki]) };
                            ki += 1;
                            Rc::make_mut(d).slot(key).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m))?
                        }
                        (Value::Arr(a), PA::I(_, line)) => {
                            if isstr[ki] { return Err(format!("{}: índice no válido", crate::modules::at(*line as usize))); }
                            let k = ks[ki];
                            ki += 1;
                            let vv = Rc::make_mut(a);
                            if k < 0 || k as usize >= vv.len() {
                                return Err(format!("{}: índice {} fuera de rango (len {})", crate::modules::at(*line as usize), k, vv.len()));
                            }
                            &mut vv[k as usize]
                        }
                        _ => return Err("acceso no válido".into()),
                    };
                }
                *cur = v;
        Ok(())
    }

    #[inline(never)]
    fn each(&mut self, sl: usize, it: &Ex, body: &[St]) -> R<Flow> {
                let seq = match self.eval(it)? {
                    Value::Str(s) => Some(Rc::new(s.chars().map(|c| Value::Str(Rc::from(c.to_string()))).collect::<Vec<_>>())),
                    Value::Arr(a) => Some(a),
                    Value::Dict(d) => Some(Rc::new(d.keys())),
                    Value::Json(j) => match &*j {
                        crate::json::JV::Arr(v) => Some(Rc::new(v.iter().map(|x| Value::Json(x.clone())).collect())),
                        crate::json::JV::Obj(o) => Some(Rc::new(o.iter().map(|(_, x)| Value::Json(x.clone())).collect())),
                        _ => return Err("for: el json no es un array ni un object".into()),
                    },
                    _ => None,
                };
                if let Some(items) = seq {
                    let idx = self.slot(sl);
                    for x in items.iter() {
                        self.stack[idx] = x.clone();
                        match self.block(body)? {
                            Flow::Break => break,
                            Flow::Continue => continue,
                            Flow::Return(v) => return Ok(Flow::Return(v)),
                            _ => {}
                        }
                    }
                }
        Ok(Flow::Normal)
    }

    fn exec(&mut self, s: &St) -> R<Flow> {
        match s {
            St::Set(sl, e) => {
                // s = s + x sobre un local string: se añade en el sitio (O(1) amortizado si nadie más lo comparte)
                if let Ex::Bin(BOp::Add, a, b, _) = e {
                    if let Ex::Local(x) = &**a {
                        if x == sl && *sl <= usize::MAX / 2 {
                            let i = self.slot(*sl);
                            if matches!(self.stack[i], Value::Str(_)) {
                                let r = self.eval(b)?;
                                return match (&mut self.stack[i], &r) {
                                    (Value::Str(cur), Value::Str(add)) => { Rc::make_mut(cur).push_str(add); Ok(Flow::Normal) }
                                    _ => Err("operandos no válidos".into()),
                                };
                            }
                        }
                    }
                }
                let v = self.eval(e)?; let i = self.slot(*sl); self.stack[i] = v;
            }
            St::PushL(sl, e) => {
                let v = self.eval(e)?;
                let i = self.slot(*sl);
                match &mut self.stack[i] {
                    Value::Arr(rc) => Rc::make_mut(rc).push(v),
                    _ => return Err("push: no es un array".into()),
                }
            }
            St::SetPath(sl, path, e) => { self.set_path(*sl, path, e)?; }
            St::Eval(e) => { self.eval(e)?; }
            St::If(c, t, f) => {
                let b = matches!(self.eval(c)?, Value::Bool(true));
                return if b { self.block(t) } else { self.block(f) };
            }
            St::While(c, body) => {
                while matches!(self.eval(c)?, Value::Bool(true)) {
                    match self.block(body)? {
                        Flow::Break => break,
                        Flow::Continue => continue,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
            }
            St::Range(sl, from, to, body) => {
                let (lo, hi) = match (self.eval(from)?, self.eval(to)?) {
                    (Value::Int(a), Value::Int(b)) => (a, b),
                    _ => return Err("rango no válido".into()),
                };
                let idx = self.slot(*sl);
                for i in lo..hi {
                    self.stack[idx] = Value::Int(i);
                    match self.block(body)? {
                        Flow::Break => break,
                        Flow::Continue => continue,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
            }
            St::Each(sl, it, body) => {
                match self.each(*sl, it, body)? { Flow::Normal => {} f => return Ok(f) }
            }
            St::Ret(e) => {
                let v = match e { Some(e) => self.eval(e)?, None => Value::Unit };
                return Ok(Flow::Return(v));
            }
            St::RemoveL(sl, ke) => {
                let k = self.eval(ke)?;
                let i = self.slot(*sl);
                match &mut self.stack[i] {
                    Value::Dict(d) => Rc::make_mut(d).remove(&k),
                    _ => return Err("remove: no es un diccionario".into()),
                }
            }
            St::Try(body, sl, handler) => {
                let (len, base, depth) = (self.stack.len(), self.base, self.depth);
                match self.block(body) {
                    Ok(f) => return Ok(f),
                    Err(e) => {
                        self.stack.truncate(len);
                        self.base = base;
                        self.depth = depth;
                        if let Some(sl) = sl {
                            let i = self.slot(*sl);
                            self.stack[i] = Value::Str(Rc::new(strip_line(&e).to_string()));
                        }
                        return self.block(handler);
                    }
                }
            }
            St::Break => return Ok(Flow::Break),
            St::Continue => return Ok(Flow::Continue),
        }
        Ok(Flow::Normal)
    }

    fn builtin(&mut self, b: Bi, a: &[Value]) -> R<Value> {
        // en un programa con ventana lo escrito con print sale en cada wait, no al terminar
        if matches!(b, Bi::Wait) { let _ = self.out.flush(); }
        if let Some(r) = host_builtin(b, a) { return r; }
        use Value::*;
        Ok(match (b, a) {
            (Bi::Print, _) => {
                let s = a.iter().map(|v| show(&self.p, v, true)).collect::<Vec<_>>().join(" ");
                writeln!(self.out, "{}", s).map_err(|e| e.to_string())?;
                Unit
            }
            (Bi::Len, [Arr(v)]) => Int(v.len() as i64),
            (Bi::Len, [Dict(d)]) => Int(d.len() as i64),
            (Bi::Len, [Json(_)]) => return crate::json::call("json.len", a),
            (Bi::Has, [Dict(d), k]) => Bool(d.find(k).is_some()),
            (Bi::Keys, [Dict(d)]) => Arr(Rc::new(d.keys())),
            (Bi::Values, [Dict(d)]) => Arr(Rc::new(d.vals())),
            (Bi::Remove, [Dict(d), k]) => { let mut d2 = d.clone(); Rc::make_mut(&mut d2).remove(k); Dict(d2) }
            (Bi::Get, [Dict(d), k, def]) => d.find(k).cloned().unwrap_or_else(|| def.clone()),
            (Bi::Len, [Str(s)]) => Int(s.chars().count() as i64),
            (Bi::Substr, [Str(s), Int(st), Int(n)]) => {
                let st = (*st).max(0) as usize;
                let n = (*n).max(0) as usize;
                Str(Rc::from(s.chars().skip(st).take(n).collect::<String>()))
            }
            (Bi::Upper, [Str(s)]) => Str(Rc::from(s.to_uppercase())),
            (Bi::Lower, [Str(s)]) => Str(Rc::from(s.to_lowercase())),
            (Bi::Trim, [Str(s)]) => Str(rs(s.trim())),
            (Bi::Find, [Str(s), Str(sub)]) => Int(match s.find(&**sub) {
                Some(off) => s[..off].chars().count() as i64,
                None => -1,
            }),
            (Bi::Contains, [Str(s), Str(sub)]) => Bool(s.contains(&**sub)),
            (Bi::StartsWith, [Str(s), Str(p)]) => Bool(s.starts_with(&**p)),
            (Bi::EndsWith, [Str(s), Str(p)]) => Bool(s.ends_with(&**p)),
            (Bi::Replace, [Str(s), Str(from), Str(to)]) => {
                if from.is_empty() { Str(s.clone()) } else { Str(Rc::from(s.replace(&**from, &**to))) }
            }
            (Bi::Split, [Str(s), Str(sep)]) => {
                let parts: Vec<Value> = if sep.is_empty() {
                    s.chars().map(|c| Str(Rc::from(c.to_string()))).collect()
                } else {
                    s.split(&**sep).map(|p| Str(rs(p))).collect()
                };
                Arr(Rc::new(parts))
            }
            (Bi::Join, [Arr(v), Str(sep)]) => {
                let mut parts: Vec<&str> = Vec::with_capacity(v.len());
                for x in v.iter() {
                    match x { Str(p) => parts.push(p), _ => return Err("join necesita un array de strings".into()) }
                }
                Str(Rc::from(parts.join(&**sep)))
            }
            (Bi::Repeat, [Str(s), Int(n)]) => {
                if *n < 0 { return Err("repeat: el número de veces no puede ser negativo".into()); }
                if (s.len() as i64).saturating_mul(*n) > 1_000_000_000 { return Err("repeat: resultado demasiado grande".into()); }
                Str(Rc::from(s.repeat(*n as usize)))
            }
            (Bi::Chr, [Int(n)]) => match u32::try_from(*n).ok().and_then(char::from_u32) {
                Some(c) => Str(Rc::from(c.to_string())),
                None => return Err(format!("chr: {} no es un carácter Unicode válido", n)),
            },
            (Bi::Ord, [Str(s)]) => match s.chars().next() {
                Some(c) => Int(c as i64),
                None => return Err("ord: el string está vacío".into()),
            },
            (Bi::Int, [Int(i)]) => Int(*i),
            (Bi::Int, [Float(f)]) => Int(*f as i64),
            (Bi::Int, [Bool(x)]) => Int(*x as i64),
            (Bi::Int, [Str(s)]) => Int(s.trim().parse().map_err(|_| format!("'{}' no es un int", s))?),
            (Bi::Float, [Int(i)]) => Float(*i as f64),
            (Bi::Float, [Float(f)]) => Float(*f),
            (Bi::Float, [Bool(x)]) => Float(*x as i64 as f64),
            (Bi::Float, [Str(s)]) => Float(s.trim().parse().map_err(|_| format!("'{}' no es un float", s))?),
            (Bi::Str, [v]) => Str(Rc::from(show(&self.p, v, true))),
            (Bi::Sqrt, [Float(f)]) => Float(f.sqrt()),
            (Bi::Abs, [Int(i)]) => Int(i.abs()),
            (Bi::Abs, [Float(f)]) => Float(f.abs()),
            (Bi::Push, [Arr(v), x]) => { let mut n = (**v).clone(); n.push(x.clone()); Arr(Rc::new(n)) }
            (Bi::Input, _) => {
                if let Some(Str(p)) = a.first() { let _ = write!(self.out, "{}", p); }
                let _ = self.out.flush();
                let mut l = String::new();
                std::io::stdin().lock().read_line(&mut l).map_err(|e| e.to_string())?;
                Str(rs(l.trim_end_matches(&['\r', '\n'][..])))
            }
            _ => return Err("llamada a función incorporada no válida".into()),
        })
    }

    /// Referencia directa al valor de una constante o variable local (sin evaluar ni clonar).
    #[inline(always)]
    fn peek<'a>(&'a self, e: &'a Ex) -> Option<&'a Value> {
        match e {
            Ex::Const(v) => Some(v),
            Ex::Local(s) => Some(&self.stack[self.slot(*s)]),
            _ => None,
        }
    }

    fn eval(&mut self, e: &Ex) -> R<Value> {
        Ok(match e {
            Ex::Const(v) => v.clone(),
            Ex::Local(s) => self.stack[self.slot(*s)].clone(),
            Ex::Bin(op, a, b, line) => {
                // operandos locales/constantes: se comparan por referencia, sin clonar ni soltar valores
                if let (Some(l), Some(r)) = (self.peek(a), self.peek(b)) {
                    if let Some(v) = fast_bin(*op, l, r) { return Ok(v); }
                    return binop(*op, l, r).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m));
                }
                let l = self.eval(a)?;
                if let Some(r) = self.peek(b) {
                    if let Some(v) = fast_bin(*op, &l, r) { return Ok(v); }
                    return binop(*op, &l, r).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m));
                }
                let r = self.eval(b)?;
                if let Some(v) = fast_bin(*op, &l, &r) { return Ok(v); }
                binop(*op, &l, &r).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m))?
            }
            Ex::And(a, b) => match self.eval(a)? { Value::Bool(false) => Value::Bool(false), _ => self.eval(b)? },
            Ex::Or(a, b) => match self.eval(a)? { Value::Bool(true) => Value::Bool(true), _ => self.eval(b)? },
            Ex::Call(id, args) => {
                let p = self.p.clone();
                let rf = &p.funcs[*id].refs;
                // los `ref` sacan el valor de su sitio: los demás argumentos se calculan antes, o `f(v, len(v))`
                // leería `v` ya vacío
                let mut before: Vec<Value> = Vec::new();
                if !rf.is_empty() {
                    for (i, a) in args.iter().enumerate() {
                        if !rf.contains(&i) { before.push(self.eval(a)?); }
                    }
                }
                let mut before = before.into_iter();
                for (i, a) in args.iter().enumerate() {
                    let v = match a {
                        // parámetro ref: el array pasa al llamado (sin copiarlo) y vuelve al terminar
                        Ex::Local(s) if rf.contains(&i) => {
                            let sl = self.slot(*s);
                            if *s > usize::MAX / 2 { self.stack[sl].clone() } else { std::mem::replace(&mut self.stack[sl], Value::Unit) }
                        }
                        Ex::RefPath(s, path, rd) if rf.contains(&i) => {
                            // se saca el array de su sitio (sin copiarlo) y vuelve al terminar
                            let v = self.eval(rd)?;
                            self.set_path(*s, path, &Ex::Const(Value::Unit))?;
                            v
                        }
                        _ => match before.next() { Some(v) => v, None => self.eval(a)? },
                    };
                    self.stack.push(v);
                }
                let r = self.call(*id, args.len());
                if !rf.is_empty() {
                    let outs = std::mem::take(&mut self.ref_out);
                    for (v, &i) in outs.into_iter().zip(rf.iter()) {
                        match &args[i] {
                            Ex::Local(s) => { let sl = self.slot(*s); self.stack[sl] = v; }
                            Ex::RefPath(s, path, _) => { self.set_path(*s, path, &Ex::Const(v))?; }
                            _ => {}
                        }
                    }
                }
                r?
            }
            Ex::IndexL(s, i, line) => {
                let k = self.eval(i)?;
                match (&self.stack[self.slot(*s)], k) {
                    (Value::Dict(d), k) => match d.find(&k) {
                        Some(v) => v.clone(),
                        None => return Err(format!("{}: la clave {} no existe en el diccionario", crate::modules::at(*line as usize), show_key(&k))),
                    },
                    (Value::Json(j), k) => crate::json::index(j, &k).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m))?,
                    (Value::Arr(a), Value::Int(k)) => {
                        if k < 0 || k as usize >= a.len() { return Err(format!("{}: índice {} fuera de rango (len {})", crate::modules::at(*line as usize), k, a.len())); }
                        a[k as usize].clone()
                    }
                    (Value::Str(s), Value::Int(k)) => {
                        match if k < 0 { None } else { s.chars().nth(k as usize) } {
                            Some(c) => Value::Str(Rc::from(c.to_string())),
                            None => return Err(format!("{}: índice {} fuera de rango (len {})", crate::modules::at(*line as usize), k, s.chars().count())),
                        }
                    }
                    _ => return Err(format!("{}: índice no válido", crate::modules::at(*line as usize))),
                }
            }
            _ => return self.eval_slow(e),
        })
    }

    #[inline(never)]
    fn eval_slow(&mut self, e: &Ex) -> R<Value> {
        Ok(match e {
            Ex::RefPath(_, _, rd) => self.eval(rd)?,
            Ex::Un(op, a) => match (op, self.eval(a)?) {
                (UOp::Neg, Value::Int(i)) => Value::Int(i.checked_neg().ok_or("desbordamiento de int")?),
                (UOp::Neg, Value::Float(f)) => Value::Float(-f),
                (UOp::Not, Value::Bool(b)) => Value::Bool(!b),
                _ => return Err("operador unario no válido".into()),
            },
            Ex::Builtin(b, args, line) => {
                let r = if args.len() == 1 {
                    let v = self.eval(&args[0])?;
                    self.builtin(*b, &[v])
                } else {
                    let mut vs = Vec::with_capacity(args.len());
                    for a in args { vs.push(self.eval(a)?); }
                    self.builtin(*b, &vs)
                };
                r.map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m))?
            }
            Ex::FieldL(s, fid) => field_of(&self.p, &self.stack[self.slot(*s)], *fid)?,
            Ex::Field(b, fid) => { let v = self.eval(b)?; field_of(&self.p, &v, *fid)? }
            Ex::IndexL(..) => unreachable!(),
            Ex::Index(b, i, line) => {
                let bv = self.eval(b)?;
                let k = self.eval(i)?;
                match (bv, k) {
                    (Value::Json(j), k) => crate::json::index(&j, &k).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m))?,
                    (Value::Dict(d), k) => match d.find(&k) {
                        Some(v) => v.clone(),
                        None => return Err(format!("{}: la clave {} no existe en el diccionario", crate::modules::at(*line as usize), show_key(&k))),
                    },
                    (Value::Arr(a), Value::Int(k)) => {
                        if k < 0 || k as usize >= a.len() { return Err(format!("{}: índice {} fuera de rango (len {})", crate::modules::at(*line as usize), k, a.len())); }
                        a[k as usize].clone()
                    }
                    (Value::Str(s), Value::Int(k)) => {
                        match if k < 0 { None } else { s.chars().nth(k as usize) } {
                            Some(c) => Value::Str(Rc::from(c.to_string())),
                            None => return Err(format!("{}: índice {} fuera de rango (len {})", crate::modules::at(*line as usize), k, s.chars().count())),
                        }
                    }
                    _ => return Err(format!("{}: índice no válido", crate::modules::at(*line as usize))),
                }
            }
            Ex::Arr(xs) => {
                let mut v = Vec::with_capacity(xs.len());
                for x in xs { v.push(self.eval(x)?); }
                Value::Arr(Rc::new(v))
            }
            Ex::Dict(ps) => {
                let mut d = DictV::default();
                for (k, x, line) in ps {
                    let kv = self.eval(k)?;
                    let xv = self.eval(x)?;
                    *d.slot(kv).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m))? = xv;
                }
                Value::Dict(Rc::new(d))
            }
            Ex::CallV(s, args, line) => {
                let fv = self.stack[self.slot(*s)].clone();
                let (id, env) = match fv {
                    Value::Func(id) => (id, None),
                    Value::Closure(id, env) => (id, Some(env)),
                    _ => return Err(format!("{}: no es una función", crate::modules::at(*line as usize))),
                };
                let mut n = args.len();
                if let Some(env) = env {
                    n += env.len();
                    for v in env.iter() { self.stack.push(v.clone()); }
                }
                for a in args {
                    let v = self.eval(a)?;
                    self.stack.push(v);
                }
                self.call(id, n)?
            }
            Ex::Bind(id, caps) => {
                let mut vs = Vec::with_capacity(caps.len());
                for a in caps { vs.push(self.eval(a)?); }
                Value::Closure(*id, Rc::new(vs))
            }
            Ex::Native(idx, args, line) => {
                let mut vs = Vec::with_capacity(args.len());
                for a in args { vs.push(self.eval(a)?); }
                if crate::native::needs_flush(*idx) { let _ = self.out.flush(); }
                crate::native::call(*idx, &vs).map_err(|m| format!("{}: {}", crate::modules::at(*line as usize), m))?
            }
            Ex::Const(_) | Ex::Local(_) | Ex::Bin(..) | Ex::And(..) | Ex::Or(..) | Ex::Call(..) => unreachable!(),
            Ex::Lit(sid, xs) => {
                let mut v = Vec::with_capacity(xs.len());
                for x in xs { v.push(self.eval(x)?); }
                Value::Struct(*sid, Rc::new(v))
            }
        })
    }
}










#[cfg(test)]
mod web_assets_tests {
    use super::*;
    #[test]
    fn inline_assets() {
        let d = std::env::temp_dir().join("sb_inline_test");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("ui.js"), "var U=1;</script>").unwrap();
        std::fs::write(d.join("a.css"), "body{margin:0}").unwrap();
        let h = "<head><link rel=\"stylesheet\" href=\"a.css\"><script src=\"ui.js\"></script><script src=\"https://x/y.js\"></script></head><script>var z=1</script>";
        let o = inline_local_assets(h, &d);
        assert!(o.contains("<style>body{margin:0}</style>"));
        assert!(o.contains("<script>var U=1;<\\/script></script>"));
        assert!(o.contains("src=\"https://x/y.js\""));
        assert!(o.contains("<script>var z=1</script>"));
    }
}
