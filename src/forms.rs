//! Modo formulario (estilo VB6 / Delphi): se escriben solo los eventos y `spk` pone la ventana, los controles y el bucle.
//!
//!   window "Mi app" 390 350          (o `form`)
//!   textbox                          (sin nombre se llama como su tipo: textbox, textbox2…)
//!   fn button.click { textbox = "hola" }
//!
//!   label  Label1  "Hola"   145 40
//!   button Button1 "Pulsar" 120 155
//!   timer  Timer1  1000 off
//!
//!   func Button1_Click() { Label1.Caption = "Pulsado"  Timer1.Enabled = true }
//!   func Timer1_Timer()  { Label1.Caption = "Hola"     Timer1.Enabled = false }
//!
//! El formulario también puede venir de `assets/<programa>.ui.json` (el del diseñador de Spork Studio).
//! Todo se traduce a código normal antes de comprobar tipos, así que vale para intérprete, JIT y emisores.
use crate::ast::*;

/// Milisegundos de cada vuelta del bucle de eventos (resolución de los timers).
const TICK: i64 = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind { Label, Button, Textbox, Textarea, Checkbox, Combo, Slider, Timer }

#[derive(Debug, Clone)]
pub struct Control {
    pub kind: Kind,
    pub name: String,
    pub text: String,
    /// posición y tamaño; `None` = automático (apilado)
    pub pos: Option<(i64, i64)>,
    pub size: Option<(i64, i64)>,
    pub range: (i64, i64, i64),
    pub interval: i64,
    pub enabled: bool,
    pub line: usize,
    /// hueco extra (`space N`) que se deja debajo de este control al apilar
    pub gap_after: i64,
    /// variante del tipo base: "h1" | "h2" (etiqueta grande), "radio" | "switch" (casilla), "number" (cuadro de texto numérico), "password" (contraseña con asteriscos); "" = normal
    pub variant: &'static str,
    /// grupo del radio (`radio R1 "A" group 2`); "" = grupo único del formulario
    pub group: String,
    /// colores propios: `back "#336699"` (fondo) y `color "#fff"` (texto); "" = los del tema
    pub back: String,
    pub fore: String,
}

impl Control {
    pub fn new(kind: Kind, name: String, line: usize) -> Self {
        Control { kind, name, text: String::new(), pos: None, size: None, range: (0, 100, 0), interval: 1000, enabled: true, line, gap_after: 0, variant: "", group: String::new(), back: String::new(), fore: String::new() }
    }
}

#[derive(Debug, Clone)]
pub struct Form { pub title: String, pub size: Option<(i64, i64)>, pub dark: bool, pub center: bool, pub svg: bool, pub controls: Vec<Control>, pub back: String, pub image: String, pub accent: String }

pub fn kind_of(word: &str) -> Option<Kind> {
    Some(match word {
        "label" => Kind::Label, "button" => Kind::Button, "textbox" | "edit" => Kind::Textbox,
        "textarea" | "memo" => Kind::Textarea, "checkbox" | "check" => Kind::Checkbox,
        "combo" | "select" => Kind::Combo, "slider" => Kind::Slider, "timer" => Kind::Timer,
        _ => return None,
    })
}

/// Palabras de control con variante: `h1 T "Título"`, `radio R1 "Opción"`, `switch S1 "Activar"`, `number N1`.
pub fn word_kind(word: &str) -> Option<(Kind, &'static str)> {
    Some(match word {
        "h1" => (Kind::Label, "h1"), "h2" => (Kind::Label, "h2"),
        "radio" => (Kind::Checkbox, "radio"), "switch" => (Kind::Checkbox, "switch"),
        "number" => (Kind::Textbox, "number"), "password" | "pass" => (Kind::Textbox, "password"),
        w => (kind_of(w)?, ""),
    })
}

fn default_size_v(k: Kind, variant: &str) -> (i64, i64) {
    match variant { "h1" => (320, 44), "h2" => (280, 36), "switch" => (200, 28), _ => default_size(k) }
}

fn default_size(k: Kind) -> (i64, i64) {
    match k {
        Kind::Label => (160, 24), Kind::Button => (112, 36), Kind::Textbox => (200, 30), Kind::Textarea => (300, 90),
        Kind::Checkbox => (160, 24), Kind::Combo => (160, 30), Kind::Slider => (200, 24), Kind::Timer => (0, 0),
    }
}

/// `assets/<programa>.ui.json` (o junto al programa).
pub fn sidecar(path: &str) -> Option<std::path::PathBuf> {
    let p = std::path::Path::new(path);
    let stem = p.file_stem()?.to_string_lossy().to_string();
    let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let name = format!("{}.ui.json", stem);
    [dir.join("assets").join(&name), dir.join(&name)].into_iter().find(|f| f.is_file())
}

/// Lee el `.ui.json` del diseñador (`entries` con `k` = "form" | "ctl"). `at`, `ind` y `hash` no se usan.
pub fn from_json(text: &str) -> Result<Form, String> {
    use serde_json::Value as J;
    let j: J = serde_json::from_str(text).map_err(|e| format!("no es JSON válido: {}", e))?;
    let entries = j["entries"].as_array().ok_or("falta la lista 'entries'")?;
    let int = |v: &J| v.as_f64().map(|f| f.round() as i64).or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()).map(|f| f.round() as i64));
    let txt = |v: &J| match v { J::String(s) => s.clone(), J::Null => String::new(), x => x.to_string() };
    let f = entries.iter().find(|e| e["k"] == "form").map(|e| &e["v"]).ok_or("falta el formulario ('k': 'form')")?;
    let free = f["layout"].as_str().map_or(true, |s| s == "free");
    let mut form = Form {
        title: txt(&f["title"]),
        size: Some((int(&f["w"]).unwrap_or(390), int(&f["h"]).unwrap_or(350))),
        dark: int(&f["dark"]).unwrap_or(0) != 0 || f["dark"] == true,
        center: int(&f["center"]).unwrap_or(0) != 0 || f["center"] == true,
        svg: int(&f["svg"]).unwrap_or(0) != 0 || f["svg"] == true,
        controls: vec![],
        back: String::new(), image: String::new(),
        accent: txt(&f["accent"]),
    };
    for e in entries.iter().filter(|e| e["k"] == "ctl") {
        let v = &e["v"];
        let t = v["t"].as_str().unwrap_or("");
        let p = &v["p"];
        let kind = match t {
            "button" => Kind::Button,
            "label" | "h1" | "h2" | "h3" | "p" | "link" | "badge" | "chip" | "alert" | "frame" => Kind::Label,
            "input" | "number" | "password" | "date" | "color" => Kind::Textbox,
            "textarea" => Kind::Textarea,
            "check" | "switch" | "radio" => Kind::Checkbox,
            "select" | "list" => Kind::Combo,
            "range" => Kind::Slider,
            "timer" => Kind::Timer,
            _ => { eprintln!("Aviso: el control '{}' del .ui.json aún no tiene equivalente en spk y se omite", t); continue; }
        };
        // en un radio, "name" es el nombre del grupo, no el del control
        let mut name: String = txt(if p["name"].is_string() && t != "radio" { &p["name"] } else { &v["id"] }).chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) { name = format!("_{}", name); }
        while form.controls.iter().any(|c| c.name == name) { name.push('_'); }
        let mut c = Control::new(kind, name, 0);
        c.variant = match t { "h1" => "h1", "h2" => "h2", "radio" => "radio", "switch" => "switch", "number" => "number", "password" => "password", _ => "" };
        c.text = txt(&p["text"]);
        if kind == Kind::Combo {
            c.text = match &p["options"] { J::Array(a) => a.iter().map(txt).collect::<Vec<_>>().join("|"), o => txt(o).split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("|") };
        }
        if kind == Kind::Checkbox && matches!(txt(&p["checked"]).as_str(), "1" | "true") { c.range.2 = 1; }   // marcada de entrada
        if kind == Kind::Slider { c.range = (int(&p["min"]).unwrap_or(0), int(&p["max"]).unwrap_or(100), int(&p["value"]).unwrap_or(0)); }
        if kind == Kind::Timer { c.interval = int(&p["interval"]).unwrap_or(1000); c.enabled = !(p["enabled"] == false || p["enabled"] == "false" || p["enabled"] == "0"); }
        let (w, h) = (int(&v["w"]).unwrap_or(120), int(&v["h"]).unwrap_or(32));
        c.size = Some((w, h));
        // diseño "flow": apilado, como hace Studio
        if free { c.pos = Some((int(&v["x"]).unwrap_or(0), int(&v["y"]).unwrap_or(0))); }
        form.controls.push(c);
    }
    Ok(form)
}

fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c { '\\' => o.push_str("\\\\"), '"' => o.push_str("\\\""), '\n' => o.push_str("\\n"), '\t' => o.push_str("\\t"), '\r' => {}, '#' => o.push_str("\\#"), c => o.push(c) }
    }
    o.push('"');
    o
}

/// Busca el manejador `Control_Evento` (VB6) o `ControlEvento` (Delphi).
fn handler(p: &Program, name: &str, events: &[&str]) -> Option<String> {
    events.iter().flat_map(|e| [format!("{}_{}", name, e), format!("{}{}", name, e)])
        .find(|n| p.funcs.iter().any(|f| f.name == *n && f.native.is_none()))
}

/// Posición y tamaño (x, y, ancho, alto) de cada control y tamaño de la ventana.
/// Con `center` el conjunto se centra: los controles sin posición, uno a uno; los colocados a mano, como un bloque.
fn layout(form: &Form) -> (Vec<(i64, i64, i64, i64)>, i64, i64) {
    let (mut next_y, mut bottom) = (16, 0);
    let mut at: Vec<(i64, i64, i64, i64)> = form.controls.iter().map(|c| {
        if c.kind == Kind::Timer { return (0, 0, 0, 0); }
        let (w, h) = c.size.unwrap_or_else(|| {
            let (dw, dh) = default_size_v(c.kind, c.variant);
            // casillas, radios e interruptores: el ancho se ajusta al texto para que no se parta en dos líneas
            if c.kind == Kind::Checkbox { (dw.max(44 + 8 * c.text.chars().count() as i64), dh) } else { (dw, dh) }
        });
        let (x, y) = c.pos.unwrap_or((16, next_y));
        next_y = y + h + 8 + c.gap_after;
        bottom = bottom.max(y + h);
        (x, y, w, h)
    }).collect();
    let (ww, wh) = form.size.unwrap_or((400, (bottom + 16).max(300)));
    if !form.center { return (at, ww, wh); }
    let seen: Vec<usize> = (0..at.len()).filter(|&i| form.controls[i].kind != Kind::Timer).collect();
    // cuánto mover un bloque de `lo` a `hi` para centrarlo en `room` (si no cabe, no se mueve)
    let shift = |lo: Option<i64>, hi: Option<i64>, room: i64| match (lo, hi) { (Some(a), Some(b)) if b - a <= room => (room - (b - a)) / 2 - a, _ => 0 };
    let dy = shift(seen.iter().map(|&i| at[i].1).min(), seen.iter().map(|&i| at[i].1 + at[i].3).max(), wh);
    let placed: Vec<usize> = seen.iter().copied().filter(|&i| form.controls[i].pos.is_some()).collect();
    let dx = shift(placed.iter().map(|&i| at[i].0).min(), placed.iter().map(|&i| at[i].0 + at[i].2).max(), ww);
    for &i in &seen {
        let c = &form.controls[i];
        if c.pos.is_some() { at[i].0 += dx; } else {
            if c.kind == Kind::Label && c.size.is_none() { at[i].2 = at[i].2.max(ww - 32); }
            at[i].0 = (ww - at[i].2).max(0) / 2;
        }
        at[i].1 += dy;
    }
    (at, ww, wh)
}

/// Código sb que pone la ventana, los controles y el bucle de eventos.
fn generate(p: &Program, form: &Form) -> Result<String, String> {
    let mut seen = std::collections::HashSet::new();
    for c in &form.controls {
        if !seen.insert(c.name.as_str()) { return Err(format!("línea {}: el control '{}' está repetido", c.line, c.name)); }
    }
    // un evento mal escrito (`Buton1_Click`) no debe quedar sin hacer nada en silencio
    for f in &p.funcs {
        if let Some((ctl, ev)) = f.name.rsplit_once('_') {
            let events: &[Kind] = match ev {
                "Click" => &[Kind::Button, Kind::Checkbox],
                "Change" => &[Kind::Textbox, Kind::Textarea, Kind::Checkbox, Kind::Combo, Kind::Slider],
                "Timer" => &[Kind::Timer],
                _ => continue,
            };
            match form.controls.iter().find(|c| c.name == ctl) {
                None => return Err(format!("línea {}: '{}' es un evento, pero no hay ningún control '{}'", f.line, f.name, ctl)),
                Some(c) if !events.contains(&c.kind) => return Err(format!("línea {}: el control '{}' no tiene el evento {}", f.line, ctl, ev)),
                _ => {}
            }
        }
    }
    let (mut globals, mut build, mut events) = (String::new(), String::new(), String::new());
    let (at, w, h) = layout(form);
    for (i, c) in form.controls.iter().enumerate() {
        let n = &c.name;
        if c.kind == Kind::Timer {
            globals += &format!("global var int {n}__ms = {}\nglobal var bool {n}__on = {}\nglobal var int {n}__t = 0\n", c.interval, c.enabled);
            if let Some(h) = handler(p, n, &["Timer"]) {
                events += &format!("        if {n}__on && {n}__ms > 0 {{\n            {n}__t += {TICK}\n            if {n}__t >= {n}__ms {{ {n}__t = 0  {h}() }}\n        }} else {{ {n}__t = 0 }}\n");
            }
            continue;
        }
        let (x, y, cw, ch) = at[i];
        let g = format!("{x}, {y}, {cw}, {ch}");
        let t = quote(&c.text);
        let call = match c.kind {
            Kind::Label => format!("ui_label({g}, {t})"),
            Kind::Button => format!("ui_button({g}, {t})"),
            Kind::Textbox => format!("ui_textbox({g})"),
            Kind::Textarea => format!("ui_textarea({g})"),
            Kind::Checkbox => format!("ui_checkbox({g}, {t})"),
            Kind::Combo => format!("ui_select({g}, {t})"),
            Kind::Slider => format!("ui_slider({g}, {}, {}, {})", c.range.0, c.range.1, c.range.2),
            Kind::Timer => unreachable!(),
        };
        globals += &format!("global var int {n} = 0\n");
        build += &format!("    {n} = {call}\n");
        // también en etiquetas y botones, para poder leer su texto desde el principio
        if matches!(c.kind, Kind::Label | Kind::Button | Kind::Textbox | Kind::Textarea) && !c.text.is_empty() { build += &format!("    ui_set_text({n}, {t})\n"); }
        match c.variant {
            "h1" => build += &format!("    ui_set({n}, \"fontsize\", \"32\")\n    ui_set({n}, \"bold\", \"true\")\n"),
            "h2" => build += &format!("    ui_set({n}, \"fontsize\", \"24\")\n    ui_set({n}, \"bold\", \"true\")\n"),
            "radio" | "switch" | "number" | "password" => {
                build += &format!("    ui_set({n}, \"kind\", \"{}\")\n", c.variant);
                if c.variant == "radio" && !c.group.is_empty() { build += &format!("    ui_set({n}, \"group\", \"{}\")\n", c.group.replace('"', "")); }
            }
            _ => {}
        }
        if !c.back.is_empty() { build += &format!("    ui_set({n}, \"backcolor\", {})\n", quote(&c.back)); }
        if !c.fore.is_empty() { build += &format!("    ui_set({n}, \"forecolor\", {})\n", quote(&c.fore)); }
        if c.kind == Kind::Checkbox && c.range.2 == 1 { build += &format!("    ui_set({n}, \"checked\", \"true\")\n"); }
        // centrado: el texto de etiquetas y casillas sin posición también va al centro
        if form.center && c.pos.is_none() && matches!(c.kind, Kind::Label | Kind::Checkbox) { build += &format!("    ui_set({n}, \"align\", \"center\")\n"); }
        // eventos: el botón por su clic; el resto, comparando con el valor anterior
        if c.kind == Kind::Button {
            if let Some(hd) = handler(p, n, &["Click"]) { events += &format!("        if ui_clicked({n}) {{ {hd}() }}\n"); }
            continue;
        }
        let (read, ty, init, evs): (&str, &str, &str, &[&str]) = match c.kind {
            Kind::Textbox | Kind::Textarea | Kind::Combo => ("ui_get_text", "string", "\"\"", &["Change"]),
            Kind::Slider => ("ui_value", "int", "0", &["Change"]),
            Kind::Checkbox => ("ui_checked", "bool", "false", &["Click", "Change"]),
            _ => continue,
        };
        if let Some(hd) = handler(p, n, evs) {
            globals += &format!("global var {ty} {n}__prev = {init}\n");
            build += &format!("    {n}__prev = {read}({n})\n");
            events += &format!("        let {n}__now = {read}({n})\n        if {n}__now != {n}__prev {{ {n}__prev = {n}__now  {hd}() }}\n");
        }
    }
    let load = ["Form_Load", "FormCreate", "Form_Create"].iter().find(|n| p.funcs.iter().any(|f| f.name == **n));
    let load = load.map(|n| format!("    {n}()\n")).unwrap_or_default();
    Ok(format!(
        "{globals}\nfunc main() {{\n    window({}, {w}, {h})\n    ui_theme({})\n{svg}{build}{load}    while true {{\n{events}        wait({TICK})\n    }}\n}}\n",
        quote(&form.title), if form.dark { "\"dark\"" } else { "\"light\"" },
        svg = format!("{}{}{}{}", if form.accent.is_empty() { String::new() } else { format!("    ui_theme({})\n", quote(&form.accent)) },
            if form.svg { "    ui_theme(\"svg\")\n" } else { "" },
            if form.back.is_empty() { String::new() } else { format!("    ui_theme({})\n", quote(&format!("bg:{}", form.back))) },
            if form.image.is_empty() { String::new() } else { format!("    ui_theme({})\n", quote(&format!("image:{}", form.image))) })
    ))
}

/// `Timer1.Enabled` y `Timer1.Interval` son variables: el timer no es un control de la ventana.
fn timer_var(e: &Expr, timers: &[String]) -> Option<String> {
    if let EK::Field(b, f) = &e.k {
        if let EK::Var(n) = &b.k {
            if timers.contains(n) {
                return match f.as_str() { "Enabled" => Some(format!("{}__on", n)), "Interval" => Some(format!("{}__ms", n)), _ => None };
            }
        }
    }
    None
}

fn fix_stmts(stmts: &mut [Stmt], timers: &[String]) {
    for s in stmts.iter_mut() {
        // el parser convierte `X.Enabled = v` en ui_set(X, "enabled", str(v)): para un timer vuelve a ser una asignación
        if let Stmt::Expr(e) = s {
            if let EK::Call(f, a) = &e.k {
                if f == "ui_set" && a.len() == 3 {
                    if let (EK::Var(n), EK::Str(prop), EK::Call(g, v)) = (&a[0].k, &a[1].k, &a[2].k) {
                        if timers.contains(n) && prop == "enabled" && g == "str" && v.len() == 1 {
                            let (name, value, line) = (format!("{}__on", n), v[0].clone(), e.line);
                            *s = Stmt::Assign { target: Expr { k: EK::Var(name), line }, op: "=".into(), value, line };
                        }
                    }
                }
            }
        }
        match s {
            Stmt::If { then, els, .. } => { fix_stmts(then, timers); fix_stmts(els, timers); }
            Stmt::While { body, .. } | Stmt::Range { body, .. } | Stmt::Each { body, .. } => fix_stmts(body, timers),
            Stmt::Try { body, handler, .. } => { fix_stmts(body, timers); fix_stmts(handler, timers); }
            _ => {}
        }
    }
    crate::hof::for_exprs(stmts, &mut |e: &mut Expr| { if let Some(v) = timer_var(e, timers) { e.k = EK::Var(v); } });
}

/// Dentro de un formulario el nombre de un control es su valor: `caja = "hola"`, `if casilla { }`.
struct Ctl<'a> { kinds: &'a std::collections::HashMap<String, Kind> }

impl Ctl<'_> {
    fn call(name: &str, args: Vec<Expr>, line: usize) -> Expr { Expr { k: EK::Call(name.to_string(), args), line } }

    fn read(kind: Kind, ctl: Expr) -> Expr {
        let f = match kind { Kind::Slider => "ui_value", Kind::Checkbox => "ui_checked", _ => "ui_get_text" };
        let line = ctl.line;
        Self::call(f, vec![ctl], line)
    }

    /// `control` o `control.propiedad` (sin distinguir mayúsculas), si el control es de este formulario.
    fn control(&self, e: &Expr) -> Option<(Kind, Expr, Option<String>)> {
        match &e.k {
            EK::Var(n) => self.kinds.get(n).map(|k| (*k, e.clone(), None)),
            EK::Field(b, p) => match &b.k {
                EK::Var(n) => self.kinds.get(n).map(|k| (*k, (**b).clone(), Some(p.to_lowercase()))),
                _ => None,
            },
            _ => None,
        }
    }

    fn expr(&self, e: &mut Expr) {
        if let Some((kind, ctl, prop)) = self.control(e) {
            match prop.as_deref() {
                None => *e = Self::read(kind, ctl),
                Some("text") | Some("caption") => *e = Self::call("ui_get_text", vec![ctl], e.line),
                Some("value") => *e = Self::call(if kind == Kind::Combo { "ui_get_text" } else { "ui_value" }, vec![ctl], e.line),
                Some("checked") => *e = Self::call("ui_checked", vec![ctl], e.line),
                _ => {}
            }
            return;
        }
        match &mut e.k {
            // el primer argumento de ui_*() es el propio control, no su valor
            EK::Call(f, a) if f.starts_with("ui_") || f.starts_with("ui.") => {
                for (i, x) in a.iter_mut().enumerate() {
                    if i == 0 && matches!(&x.k, EK::Var(n) if self.kinds.contains_key(n)) { continue; }
                    self.expr(x);
                }
            }
            EK::Call(_, a) | EK::Arr(a) | EK::Bind(_, a) => for x in a.iter_mut() { self.expr(x); },
            EK::Un(_, a) | EK::Field(a, _) => self.expr(a),
            EK::Bin(_, a, b) | EK::Index(a, b) => { self.expr(a); self.expr(b); }
            EK::Lit(_, fs) => for (_, x) in fs.iter_mut() { self.expr(x); },
            EK::Dict(ps) => for (k, v) in ps.iter_mut() { self.expr(k); self.expr(v); },
            _ => {}
        }
    }

    fn assign(&self, target: &Expr, op: &str, value: &Expr, line: usize) -> Result<Option<Stmt>, String> {
        let Some((kind, ctl, prop)) = self.control(target) else { return Ok(None) };
        let name = match &ctl.k { EK::Var(n) => n.clone(), _ => String::new() };
        let value = value.clone();
        match prop.as_deref() {
            Some(p @ ("enabled" | "visible" | "left" | "top" | "width" | "height" | "backcolor" | "forecolor" | "fontsize" | "align")) if op == "=" => {
                let v = Self::call("str", vec![value], line);
                Ok(Some(Stmt::Expr(Self::call("ui_set", vec![ctl, Expr { k: EK::Str(p.to_string()), line }, v], line))))
            }
            p @ (None | Some("value" | "checked")) if matches!(kind, Kind::Slider | Kind::Checkbox) && !(kind == Kind::Slider && p == Some("checked")) => {
                if kind == Kind::Checkbox && op != "=" { return Err(format!("línea {}: a '{}' solo se le puede poner true o false", line, name)); }
                let v = if op == "=" { value } else {
                    let old = Self::call("ui_value", vec![ctl.clone()], line);
                    Expr { k: EK::Bin(op[..1].to_string(), Box::new(old), Box::new(value)), line }
                };
                let prop = if kind == Kind::Slider { "value" } else { "checked" };
                let v = Self::call("str", vec![v], line);
                Ok(Some(Stmt::Expr(Self::call("ui_set", vec![ctl, Expr { k: EK::Str(prop.to_string()), line }, v], line))))
            }
            None | Some("text" | "caption" | "value") if kind == Kind::Combo && op == "=" => {
                let v = Self::call("str", vec![value], line);
                Ok(Some(Stmt::Expr(Self::call("ui_set", vec![ctl, Expr { k: EK::Str("value".to_string()), line }, v], line))))
            }
            None | Some("text" | "caption") if !matches!(kind, Kind::Slider | Kind::Checkbox | Kind::Combo) => {
                let v = if op == "=" { Self::call("str", vec![value], line) } else {
                    let old = Self::call("ui_get_text", vec![ctl.clone()], line);
                    Expr { k: EK::Bin(op[..1].to_string(), Box::new(old), Box::new(value)), line }
                };
                Ok(Some(Stmt::Expr(Self::call("ui_set_text", vec![ctl, v], line))))
            }
            _ => Err(format!("línea {}: no se puede asignar a esa propiedad de '{}'", line, name)),
        }
    }

    fn stmts(&self, ss: &mut [Stmt]) -> Result<(), String> {
        for s in ss.iter_mut() {
            let mut new = None;
            match s {
                Stmt::Let { init, .. } => self.expr(init),
                Stmt::Assign { target, op, value, line } => {
                    self.expr(value);
                    new = self.assign(target, op, value, *line)?;
                    if new.is_none() { self.expr(target); }
                }
                Stmt::Expr(e) => self.expr(e),
                Stmt::If { cond, then, els } => { self.expr(cond); self.stmts(then)?; self.stmts(els)?; }
                Stmt::While { cond, body } => { self.expr(cond); self.stmts(body)?; }
                Stmt::Range { from, to, body, .. } => { self.expr(from); self.expr(to); self.stmts(body)?; }
                Stmt::Each { iter, body, .. } => { self.expr(iter); self.stmts(body)?; }
                Stmt::Try { body, handler, .. } => { self.stmts(body)?; self.stmts(handler)?; }
                Stmt::Return(Some(e), _) => self.expr(e),
                _ => {}
            }
            if let Some(n) = new { *s = n; }
        }
        Ok(())
    }
}

/// Nombres declarados dentro de un bloque: tapan al control que se llame igual.
fn declared(ss: &[Stmt], out: &mut Vec<String>) {
    for s in ss {
        match s {
            Stmt::Let { name, .. } => out.push(name.clone()),
            Stmt::If { then, els, .. } => { declared(then, out); declared(els, out); }
            Stmt::While { body, .. } => declared(body, out),
            Stmt::Range { var, body, .. } | Stmt::Each { var, body, .. } => { out.push(var.clone()); declared(body, out); }
            Stmt::Try { body, var, handler } => { out.extend(var.clone()); declared(body, out); declared(handler, out); }
            _ => {}
        }
    }
}

/// Añade al programa el código del formulario.
pub fn expand(p: &mut Program, form: &Form) -> Result<(), String> {
    if let Some(f) = p.funcs.iter().find(|f| f.name == "main") {
        return Err(format!("línea {}: con 'form' no se escribe 'main': usa Form_Load y los eventos", f.line));
    }
    let timers: Vec<String> = form.controls.iter().filter(|c| c.kind == Kind::Timer).map(|c| c.name.clone()).collect();
    if !timers.is_empty() {
        for f in p.funcs.iter_mut() { fix_stmts(&mut f.body, &timers); }
        fix_stmts(&mut p.stmts, &timers);
    }
    // el nombre de un control vale por su texto o valor
    let kinds: std::collections::HashMap<String, Kind> = form.controls.iter().filter(|c| c.kind != Kind::Timer).map(|c| (c.name.clone(), c.kind)).collect();
    for f in p.funcs.iter_mut() {
        let mut local: Vec<String> = f.params.iter().map(|(n, _)| n.clone()).collect();
        declared(&f.body, &mut local);
        let mut k = kinds.clone();
        for n in &local { k.remove(n); }
        Ctl { kinds: &k }.stmts(&mut f.body)?;
    }
    Ctl { kinds: &kinds }.stmts(&mut p.stmts)?;
    let src = generate(p, form)?;
    let toks = crate::lexer::lex(&src).map_err(|e| format!("formulario: {}", e))?;
    let mut gen = crate::parser::Parser::new(toks).program().map_err(|e| format!("formulario: {}", e))?;
    // código suelto, como en SmallBasic: las variables son de todo el programa y lo demás (dibujar, poner textos)
    // se ejecuta con la ventana ya creada, antes de Form_Load
    let mut init = vec![];
    let user = std::mem::replace(&mut p.stmts, gen.stmts);
    for mut s in user {
        if let Stmt::Let { global, .. } = &mut s { *global = true; p.stmts.push(s); } else { init.push(s); }
    }
    if let Some(main) = gen.funcs.iter_mut().find(|f| f.name == "main") {
        let load = p.funcs.iter().any(|f| ["Form_Load", "FormCreate", "Form_Create"].contains(&f.name.as_str()));
        let at = main.body.len() - 1 - usize::from(load);   // delante de la llamada a Form_Load y del bucle
        main.body.splice(at..at, init);
    }
    p.funcs.extend(gen.funcs);
    Ok(())
}
