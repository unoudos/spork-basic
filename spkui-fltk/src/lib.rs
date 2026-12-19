//! spkui_fltk: ventana nativa con FLTK (sin WebView), con la misma API que spkui_egui. EXPERIMENTAL.
//!
//! El programa solo toca un "modelo" (controles, dibujos, ventanas) protegido con un candado, así que
//! puede hacerlo desde cualquier hilo. El hilo que llama a `run` es el único que usa FLTK: copia los
//! cambios del modelo a los widgets y entrega los eventos. Sin cambios ni eventos, no gasta CPU.
//!
//! spkui_fltk is based in part on the work of the FLTK project (https://www.fltk.org).

mod ffi;
mod view;

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Texto que la licencia de FLTK pide que muestren los programas que lo usan.
pub const CREDITS: &str = "spkui_fltk is based in part on the work of the FLTK project (https://www.fltk.org). \
This software is based in part on the work of the Independent JPEG Group.";

/// tope de órdenes de dibujo guardadas (un programa que pinta sin `clear` no crece sin fin)
const MAX_DRAWS: usize = 20_000;

/// rojo, verde, azul, alfa
pub(crate) type Rgb = (u8, u8, u8, u8);

const LEFT: u8 = 1;
const TOP: u8 = 2;
const RIGHT: u8 = 4;
const BOTTOM: u8 = 8;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind { Label, Button, Input, TextArea, Checkbox, Combo, List, Slider }

#[derive(Clone)]
pub(crate) struct Ctl {
    id: i64, win: i64, kind: Kind, x: i32, y: i32, w: i32, h: i32,
    /// texto de etiqueta, botón o casilla; opciones del combo y de la lista, separadas por `|`
    text: String,
    /// lo que lee el programa
    state: String,
    min: i64, max: i64,
    enabled: bool, visible: bool, center: bool, anchor: u8,
    back: Option<Rgb>, fore: Option<Rgb>, font: Option<i32>,
    /// hay que volver a copiarlo al widget
    dirty: bool,
}

impl Ctl {
    /// Posición y tamaño según lo que ha crecido la ventana (`dx`, `dy`) y los anclajes.
    fn place(&self, dx: i32, dy: i32) -> (i32, i32, i32, i32) {
        let axis = |pos: i32, size: i32, grow: i32, near: bool, far: bool| match (near, far) {
            (true, true) => (pos, (size + grow).max(0)),
            (true, false) => (pos, size),
            (false, true) => (pos + grow, size),
            (false, false) => (pos + grow / 2, size),
        };
        let a = self.anchor;
        let (x, w) = axis(self.x, self.w, dx, a & LEFT != 0, a & RIGHT != 0);
        let (y, h) = axis(self.y, self.h, dy, a & TOP != 0, a & BOTTOM != 0);
        (x, y, w, h)
    }
    fn items(&self) -> Vec<&str> { if self.text.is_empty() { Vec::new() } else { self.text.split('|').collect() } }
}

/// "left top right bottom" (separados por espacios o comas); "all" = los cuatro.
fn anchors(v: &str) -> u8 {
    v.to_ascii_lowercase().split([' ', ',', '|', '+']).map(|w| match w {
        "left" => LEFT, "top" => TOP, "right" => RIGHT, "bottom" => BOTTOM, "all" => LEFT | TOP | RIGHT | BOTTOM, _ => 0,
    }).fold(0, |a, b| a | b)
}

#[derive(Clone)]
pub(crate) enum Draw {
    Rect(i32, i32, i32, i32, Rgb),
    Circle(i32, i32, i32, Rgb),
    Line(i32, i32, i32, i32, Rgb),
    /// 0 rectángulo, 1 elipse (x, y = centro), 2 línea (hasta w, h); relleno, borde y grosor
    Shape(i64, i32, i32, i32, i32, Option<Rgb>, Option<Rgb>, i32),
    Text(i32, i32, String, i32, Rgb),
    /// archivo, recorte, destino, tamaño, ángulo en grados, volteo (1 = x, 2 = y)
    Image(String, Option<[i32; 4]>, [i32; 2], Option<[i32; 2]>, i32, i64),
    /// buffer de píxeles (`pixels`): id, posición y ampliación
    Pixels(i64, i32, i32, i32),
}

#[derive(Default)]
pub(crate) struct Win {
    /// 0 = la principal (la que abre `run`)
    id: i64, title: String, w: i32, h: i32, open: bool,
    canvas: Vec<Draw>, frame: Vec<Draw>,
    background: Option<Rgb>, next_background: Option<Rgb>,
    mouse: (i64, i64),
    /// tamaño que tiene ahora en pantalla
    size: (i32, i32),
    /// hay que volver a copiar título y visibilidad, o repintar los dibujos
    dirty: bool, redraw: bool,
}

pub(crate) struct Scene {
    ctls: Vec<Ctl>,
    /// siempre está al menos la principal, en la posición 0
    wins: Vec<Win>,
    current: i64,
    light: bool,
    theme_dirty: bool,
    next_id: i64,
    clicked: HashSet<i64>,
    keys: HashSet<String>,
    events: VecDeque<(i64, &'static str, String)>,
    /// diálogos pedidos desde otros hilos
    asked: VecDeque<(Dialog, Sender<Option<String>>)>,
    quit: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            ctls: Vec::new(), wins: vec![Win { open: true, dirty: true, ..Win::default() }], current: 0,
            light: false, theme_dirty: false, next_id: 0, clicked: HashSet::new(), keys: HashSet::new(),
            events: VecDeque::new(), asked: VecDeque::new(), quit: false,
        }
    }
}

impl Scene {
    fn index(&self, id: i64) -> Option<usize> { self.wins.iter().position(|w| w.id == id) }
    fn ctl(&mut self, id: i64) -> Option<&mut Ctl> { self.ctls.iter_mut().find(|c| c.id == id) }
    fn cur(&mut self) -> &mut Win {
        let i = self.index(self.current).unwrap_or(0);
        &mut self.wins[i]
    }
}

/// (id, evento, valor): "load" (id 0), "click", "change", "close" (id de la ventana) o "timer" (id del timer)
pub type Handler = Arc<dyn Fn(i64, &str, &str) + Send + Sync>;

struct Timer { id: i64, every: Duration, next: Instant }

static SCENE: LazyLock<Mutex<Scene>> = LazyLock::new(|| Mutex::new(Scene::default()));
/// buffers RGB de `pixels`: id -> (ancho, alto, bytes, versión)
pub(crate) static PIXELS: LazyLock<Mutex<HashMap<i64, (i32, i32, Vec<u8>, u64)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static HANDLER: LazyLock<Mutex<Option<Handler>>> = LazyLock::new(|| Mutex::new(None));
static TIMERS: LazyLock<Mutex<Vec<Timer>>> = LazyLock::new(|| Mutex::new(Vec::new()));
static RUNNING: AtomicBool = AtomicBool::new(false);
static USED: AtomicBool = AtomicBool::new(false);

pub(crate) fn scene() -> MutexGuard<'static, Scene> { SCENE.lock().unwrap_or_else(|e| e.into_inner()) }
fn timers() -> MutexGuard<'static, Vec<Timer>> { TIMERS.lock().unwrap_or_else(|e| e.into_inner()) }
/// despierta al hilo de la ventana para que copie los cambios
fn wake() { if RUNNING.load(Ordering::SeqCst) { fltk::app::awake(); } }

pub(crate) fn warn_once(msg: &str) {
    static SEEN: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
    if SEEN.lock().unwrap_or_else(|e| e.into_inner()).insert(msg.to_string()) { eprintln!("spkui_fltk: {}", msg); }
}

/// Color como lo escribe un programa: `red`, `#f00`, `#ff0000`, `#ff000080`, `rgb()` o `rgba()`.
fn color(s: &str) -> Option<Rgb> {
    let s = s.trim().to_ascii_lowercase();
    if let Some(h) = s.strip_prefix('#') {
        if !h.is_ascii() { return None; }
        let full: String = if h.len() < 6 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
        let v = |i: usize| u8::from_str_radix(full.get(i..i + 2)?, 16).ok();
        return Some((v(0)?, v(2)?, v(4)?, if full.len() == 8 { v(6)? } else { 255 }));
    }
    if let Some(args) = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb(")) {
        let n: Vec<f32> = args.trim_end_matches(')').split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if n.len() < 3 { return None; }
        let a = n.get(3).map_or(255.0, |a| a * 255.0);
        return Some((n[0] as u8, n[1] as u8, n[2] as u8, a as u8));
    }
    let (r, g, b) = match s.as_str() {
        "black" => (0, 0, 0), "white" => (255, 255, 255), "red" => (255, 0, 0), "green" => (0, 128, 0), "lime" => (0, 255, 0),
        "blue" => (0, 0, 255), "yellow" => (255, 255, 0), "orange" => (255, 165, 0), "purple" => (128, 0, 128),
        "pink" => (255, 192, 203), "cyan" | "aqua" => (0, 255, 255), "magenta" | "fuchsia" => (255, 0, 255),
        "gray" | "grey" => (128, 128, 128), "silver" => (192, 192, 192), "darkgray" | "darkgrey" => (169, 169, 169),
        "lightgray" | "lightgrey" => (211, 211, 211), "brown" => (165, 42, 42), "navy" => (0, 0, 128), "teal" => (0, 128, 128),
        "maroon" => (128, 0, 0), "olive" => (128, 128, 0), "gold" => (255, 215, 0), "violet" => (238, 130, 238),
        "darkgreen" => (0, 100, 0), "darkblue" => (0, 0, 139), "darkred" => (139, 0, 0), "skyblue" => (135, 206, 235),
        "transparent" => return Some((0, 0, 0, 0)),
        _ => return None,
    };
    Some((r, g, b, 255))
}

fn add(kind: Kind, x: i64, y: i64, w: i64, h: i64, text: &str, state: String, min: i64, max: i64) -> i64 {
    let mut s = scene();
    s.next_id += 1;
    let id = s.next_id;
    let win = s.current;
    s.ctls.push(Ctl {
        id, win, kind, x: x as i32, y: y as i32, w: w as i32, h: h as i32, text: text.to_string(), state, min, max,
        enabled: true, visible: true, center: false, anchor: LEFT | TOP, back: None, fore: None, font: None, dirty: true,
    });
    drop(s);
    wake();
    id
}

pub fn label(x: i64, y: i64, w: i64, h: i64, text: &str) -> i64 { add(Kind::Label, x, y, w, h, text, text.to_string(), 0, 0) }
pub fn button(x: i64, y: i64, w: i64, h: i64, text: &str) -> i64 { add(Kind::Button, x, y, w, h, text, text.to_string(), 0, 0) }
pub fn textbox(x: i64, y: i64, w: i64, h: i64) -> i64 { add(Kind::Input, x, y, w, h, "", String::new(), 0, 0) }
pub fn textarea(x: i64, y: i64, w: i64, h: i64) -> i64 { add(Kind::TextArea, x, y, w, h, "", String::new(), 0, 0) }
pub fn checkbox(x: i64, y: i64, w: i64, h: i64, text: &str) -> i64 { add(Kind::Checkbox, x, y, w, h, text, "0".into(), 0, 0) }
/// `options` separadas por `|`
pub fn combo(x: i64, y: i64, w: i64, h: i64, options: &str) -> i64 {
    add(Kind::Combo, x, y, w, h, options, options.split('|').next().unwrap_or("").to_string(), 0, 0)
}
/// Lista con una opción seleccionable; `items` separados por `|`. `get` da la elegida ("" si ninguna).
pub fn listbox(x: i64, y: i64, w: i64, h: i64, items: &str) -> i64 { add(Kind::List, x, y, w, h, items, String::new(), 0, 0) }
pub fn slider(x: i64, y: i64, w: i64, h: i64, min: i64, max: i64, value: i64) -> i64 {
    add(Kind::Slider, x, y, w, h, "", value.clamp(min, max.max(min)).to_string(), min, max.max(min))
}

/// Crea otra ventana y la deja como actual. Se abre con `run` (o al momento, si ya está en marcha).
pub fn window(title: &str, w: i64, h: i64) -> i64 {
    let mut s = scene();
    s.next_id += 1;
    let id = s.next_id;
    s.wins.push(Win { id, title: title.to_string(), w: w as i32, h: h as i32, open: true, dirty: true, ..Win::default() });
    s.current = id;
    drop(s);
    wake();
    id
}

/// Elige la ventana a la que van los controles, los dibujos y el ratón (0 = la principal).
pub fn use_window(id: i64) {
    let mut s = scene();
    if s.index(id).is_some() { s.current = id; }
}

/// Propiedades: text, value, checked, enabled, visible, left, top, width, height, backcolor, forecolor,
/// fontsize, align ("center"), anchor ("left top right bottom") e items (combo y lista, separados por `|`).
/// En una ventana: "visible" y "text" (el título).
pub fn set(id: i64, prop: &str, v: &str) {
    let on = matches!(v, "true" | "True" | "1");
    let num = v.trim().parse::<f32>().ok().map(|n| n as i32);
    let prop = prop.to_ascii_lowercase();
    {
        let mut s = scene();
        if let Some(i) = s.index(id) {
            let w = &mut s.wins[i];
            match prop.as_str() {
                // la principal no se puede ocultar: se cierra con `close`
                "visible" if w.id != 0 => w.open = on,
                "text" => w.title = v.to_string(),
                _ => return,
            }
            w.dirty = true;
        } else {
            let Some(c) = s.ctl(id) else { return };
            match prop.as_str() {
                "text" => {
                    c.state = v.to_string();
                    if matches!(c.kind, Kind::Label | Kind::Button) { c.text = v.to_string(); }
                }
                "enabled" => c.enabled = on,
                "visible" => c.visible = on,
                "left" => c.x = num.unwrap_or(c.x),
                "top" => c.y = num.unwrap_or(c.y),
                "width" => c.w = num.unwrap_or(c.w),
                "height" => c.h = num.unwrap_or(c.h),
                "backcolor" => c.back = color(v),
                "forecolor" => c.fore = color(v),
                "fontsize" => c.font = num,
                "align" => c.center = v == "center",
                "anchor" => c.anchor = anchors(v),
                "items" if matches!(c.kind, Kind::Combo | Kind::List) => {
                    c.text = v.to_string();
                    if !c.text.split('|').any(|i| i == c.state) {
                        c.state = if c.kind == Kind::Combo { v.split('|').next().unwrap_or("").to_string() } else { String::new() };
                    }
                }
                "checked" => c.state = if on { "1" } else { "0" }.to_string(),
                "value" => c.state = match (c.kind, v.trim().parse::<i64>()) {
                    (Kind::Slider, Ok(n)) => n.clamp(c.min, c.max).to_string(),
                    _ => v.to_string(),
                },
                _ => return,
            }
            c.dirty = true;
        }
    }
    wake();
}

/// Lo que vale ahora el control: texto escrito, opción elegida, "1"/"0" en la casilla o número del slider.
/// En una ventana: "1" si está abierta.
pub fn get(id: i64) -> String {
    let s = scene();
    if let Some(i) = s.index(id) { return if s.wins[i].open { "1" } else { "0" }.to_string(); }
    s.ctls.iter().find(|c| c.id == id).map(|c| c.state.clone()).unwrap_or_default()
}

/// ¿Se ha pulsado el botón desde la última vez que se preguntó? (para programas que no usan eventos)
pub fn take_click(id: i64) -> bool { scene().clicked.remove(&id) }

/// "light" o "dark"
pub fn theme(name: &str) {
    let mut s = scene();
    s.light = name == "light";
    s.theme_dirty = true;
    drop(s);
    wake();
}

fn draw(d: Draw) {
    let mut s = scene();
    let w = s.cur();
    if w.frame.len() >= MAX_DRAWS { w.frame.remove(0); }
    w.frame.push(d);
}
fn ink(c: &str) -> Rgb { color(c).unwrap_or((0, 0, 0, 255)) }
pub fn clear(c: &str) {
    let mut s = scene();
    let w = s.cur();
    w.frame.clear();
    w.next_background = Some(ink(c));
}
pub fn rect(x: i64, y: i64, w: i64, h: i64, c: &str) { draw(Draw::Rect(x as i32, y as i32, w as i32, h as i32, ink(c))); }
pub fn circle(x: i64, y: i64, r: i64, c: &str) { draw(Draw::Circle(x as i32, y as i32, r as i32, ink(c))); }
pub fn line(x: i64, y: i64, x2: i64, y2: i64, c: &str) { draw(Draw::Line(x as i32, y as i32, x2 as i32, y2 as i32, ink(c))); }
/// Figura con estilo (`draw`, `ui.fill`…): un color vacío es "sin relleno" o "sin borde".
#[allow(clippy::too_many_arguments)]
pub fn shape(kind: i64, x: i64, y: i64, w: i64, h: i64, fill: &str, stroke: &str, weight: i64) {
    let color = |c: &str| (!c.is_empty()).then(|| ink(c));
    draw(Draw::Shape(kind, x as i32, y as i32, w as i32, h as i32, color(fill), color(stroke), weight as i32));
}
/// `y` es la línea base del texto, como en el lienzo web
pub fn text(x: i64, y: i64, t: &str, size: i64, c: &str) { draw(Draw::Text(x as i32, y as i32, t.to_string(), size as i32, ink(c))); }
/// Imagen entera o un recorte (`src` en píxeles del original), en `dst`, con tamaño, giro en grados y volteo (1 = x, 2 = y).
pub fn image(path: &str, src: Option<[i32; 4]>, dst: [i32; 2], size: Option<[i32; 2]>, angle: i32, flip: i64) {
    draw(Draw::Image(path.to_string(), src, dst, size, angle, flip));
}

/// Buffer de píxeles RGB de `w`×`h` que se conserva entre llamadas: `rgb` trae una o varias filas seguidas desde la fila `row`
/// (3 bytes por píxel). Se dibuja en (x, y) ampliado `k` veces, sin suavizar.
#[allow(clippy::too_many_arguments)]
pub fn pixels(id: i64, x: i64, y: i64, w: i64, h: i64, k: i64, row: i64, rgb: &[u8]) {
    if w <= 0 || h <= 0 || w > 4096 || h > 4096 { return; }
    {
        let mut m = PIXELS.lock().unwrap_or_else(|e| e.into_inner());
        let b = m.entry(id).or_insert_with(|| (0, 0, Vec::new(), 0));
        if b.0 != w as i32 || b.1 != h as i32 { *b = (w as i32, h as i32, vec![0u8; (w * h * 3) as usize], 0); }
        let ini = (row.max(0) * w * 3) as usize;
        let n = rgb.len().min(b.2.len().saturating_sub(ini));
        b.2[ini..ini + n].copy_from_slice(&rgb[..n]);
        b.3 += 1;
    }
    let d = Draw::Pixels(id, x as i32, y as i32, k.max(1) as i32);
    let mut s = scene();
    let win = s.cur();
    // varias llamadas seguidas al mismo buffer pintan una sola vez
    let (kk, xx, yy) = (k.max(1) as i32, x as i32, y as i32);
    if matches!(win.frame.last(), Some(Draw::Pixels(i2, x2, y2, k2)) if *i2 == id && *x2 == xx && *y2 == yy && *k2 == kk) { return; }
    if win.frame.len() >= MAX_DRAWS { win.frame.remove(0); }
    win.frame.push(d);
}

/// Lo dibujado desde la última llamada pasa a verse (encima de lo anterior, salvo que haya habido `clear`).
pub fn present() {
    let mut s = scene();
    let mut changed = false;
    for w in &mut s.wins {
        if w.next_background.is_none() && w.frame.is_empty() { continue; }
        if let Some(bg) = w.next_background.take() { w.background = Some(bg); w.canvas.clear(); }
        let frame = std::mem::take(&mut w.frame);
        for d in &frame { if let Draw::Pixels(id, ..) = d { w.canvas.retain(|o| !matches!(o, Draw::Pixels(i2, ..) if i2 == id)); } }
        w.canvas.extend(frame);
        let extra = w.canvas.len().saturating_sub(MAX_DRAWS);
        w.canvas.drain(..extra);
        w.redraw = true;
        changed = true;
    }
    drop(s);
    if changed { wake(); }
}

/// "left", "right", "up", "down", "space", "a"…, "shift", "control", "alt" y "mouse"
pub fn key_down(k: &str) -> bool { scene().keys.contains(k) }
pub fn mouse() -> (i64, i64) { scene().cur().mouse }

pub fn on_event(h: Option<Handler>) { *HANDLER.lock().unwrap_or_else(|e| e.into_inner()) = h; }

fn emit(id: i64, event: &str, value: &str) {
    // sin candados cogidos mientras corre la función del programa: puede crear y cambiar controles
    let h = HANDLER.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(h) = h { h(id, event, value); }
}

/// Avisa con el evento "timer" cada `ms` milisegundos (con el id dado). `ms` = 0 lo quita.
pub fn timer(id: i64, ms: u64) {
    let mut t = timers();
    t.retain(|x| x.id != id);
    if ms > 0 { let every = Duration::from_millis(ms); t.push(Timer { id, every, next: Instant::now() + every }); }
    drop(t);
    wake();
}

pub fn close() {
    scene().quit = true;
    wake();
}

pub(crate) enum Dialog { Message(String, String), Confirm(String, String), Open(String, String), Save(String, String, String) }

/// Los diálogos solo se pueden abrir en el hilo de la ventana: desde otro, se le piden y se espera.
fn dialog(d: Dialog) -> Option<String> {
    if RUNNING.load(Ordering::SeqCst) && !view::on_ui_thread() {
        let (tx, rx) = channel();
        scene().asked.push_back((d, tx));
        wake();
        return rx.recv().ok().flatten();
    }
    view::show_dialog(d)
}

/// Cuadro de mensaje. No vuelve hasta que se cierra.
pub fn message(title: &str, text: &str) { dialog(Dialog::Message(title.into(), text.into())); }
/// Pregunta de sí o no.
pub fn confirm(title: &str, text: &str) -> bool { dialog(Dialog::Confirm(title.into(), text.into())).is_some() }
/// Elegir un archivo que ya existe. `filters`: `Texto|txt,md|Todos|*`. `None` si se cancela.
pub fn open_file(title: &str, filters: &str) -> Option<String> { dialog(Dialog::Open(title.into(), filters.into())) }
/// Elegir dónde guardar; `name` es el nombre propuesto. `None` si se cancela.
pub fn save_file(title: &str, filters: &str, name: &str) -> Option<String> { dialog(Dialog::Save(title.into(), filters.into(), name.into())) }

/// Abre la ventana en el hilo que llama y no vuelve hasta que se cierra. `base_dir`: carpeta de las imágenes.
pub fn run(title: &str, width: i64, height: i64, base_dir: Option<PathBuf>) -> Result<(), String> {
    if USED.swap(true, Ordering::SeqCst) { return Err("run solo se puede llamar una vez".into()); }
    {
        let mut s = scene();
        let main = &mut s.wins[0];
        main.title = title.to_string();
        main.w = width as i32;
        main.h = height as i32;
    }
    let base = base_dir.filter(|b| !b.as_os_str().is_empty()).unwrap_or_else(|| ".".into());
    view::run(base)
}
