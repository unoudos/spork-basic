//! Ventana y dibujo para los programas que genera `spk rs`: es el mismo código de `spk` (interp.rs, spkui),
//! compilado como biblioteca. Lo usa `rs/ui/Cargo.toml`; `spk` no lo compila.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
mod ast;
mod checker;
mod sugar;
mod vector;
mod gui;
mod interp;
mod lexer;
mod media;
mod capture;
mod hof;
mod generics;
mod modules;
mod native;
mod rs;
mod json;
mod ext;
mod extra;
mod storage;
mod sql;
mod web_opts;
mod emit_kt;
mod emit_rs;
mod emit_ts;
mod ring;
#[cfg(not(target_arch = "wasm32"))]
mod wasm;
#[cfg(not(target_arch = "wasm32"))]
mod wsk;
#[cfg(target_arch = "wasm32")]
mod wsk {
    // sin paquetes .wsk en WebAssembly
    use std::path::{Path, PathBuf};
    pub fn spk_page(_: &str, _: &str) -> String { String::new() }
    pub fn extract(_: &[u8], _: Option<&Path>) -> Result<PathBuf, String> { Err("no disponible en wasm".into()) }
    pub fn entry(_: &Path) -> Option<PathBuf> { None }
}
mod io;
mod audio;
mod mix;
#[cfg(feature = "hw")]
mod ws;
mod xml;
mod parser;
mod forms;
use interp::Value;
use std::process::exit;
use std::sync::mpsc;
use std::time::Duration;

/// argumento de una función de ventana o de biblioteca (`mix`, micrófono, `net`, `sql`…)
pub enum A<'a> { I(i64), S(&'a str), B(bool), F(f64), L(&'a [i64]), T(&'a [String]) }

fn values(a: &[A]) -> Vec<Value> {
    a.iter().map(|x| match x {
        A::I(n) => Value::Int(*n), A::S(s) => Value::Str(std::rc::Rc::new(s.to_string())), A::B(b) => Value::Bool(*b),
        A::F(f) => Value::Float(*f), A::L(l) => Value::Arr(std::rc::Rc::new(l.iter().map(|n| Value::Int(*n)).collect())),
        A::T(t) => Value::Arr(std::rc::Rc::new(t.iter().map(|s| Value::Str(std::rc::Rc::new(s.clone()))).collect())),
    }).collect()
}

/// funciones nativas (`mix`, micrófono, `ui.pixels`, `net`, `sql`, `storage`, `fs.write_png`): el mismo código que en `spk run`
fn native_call(name: &str, a: &[A]) -> Value {
    let Some(k) = native::index(name) else { panic!("la función '{}' no existe", name) };
    match native::call(k, &values(a)) { Ok(v) => v, Err(e) => panic!("{}", e) }
}
pub fn nv(name: &str, a: &[A]) { native_call(name, a); }
pub fn ni(name: &str, a: &[A]) -> i64 { match native_call(name, a) { Value::Int(n) => n, _ => 0 } }
pub fn nf(name: &str, a: &[A]) -> f64 { match native_call(name, a) { Value::Float(n) => n, _ => 0.0 } }
pub fn nb(name: &str, a: &[A]) -> bool { matches!(native_call(name, a), Value::Bool(true)) }
pub fn ns(name: &str, a: &[A]) -> String { match native_call(name, a) { Value::Str(s) => s.to_string(), _ => String::new() } }
pub fn nl(name: &str, a: &[A]) -> Vec<i64> {
    match native_call(name, a) { Value::Arr(v) => v.iter().map(|x| match x { Value::Int(n) => *n, _ => 0 }).collect(), _ => Vec::new() }
}
pub fn nt(name: &str, a: &[A]) -> Vec<String> {
    match native_call(name, a) { Value::Arr(v) => v.iter().map(|x| match x { Value::Str(s) => s.to_string(), _ => String::new() }).collect(), _ => Vec::new() }
}

fn call(name: &str, a: &[A]) -> Value {
    let args = values(a);
    match interp::builtin_of(name).and_then(|b| interp::host_builtin(b, &args)) {
        Some(Ok(v)) => v,
        Some(Err(e)) => panic!("{}", e),
        None => panic!("la función '{}' no está disponible en la ventana", name),
    }
}
pub fn v(name: &str, a: &[A]) { call(name, a); }
pub fn i(name: &str, a: &[A]) -> i64 { match call(name, a) { Value::Int(n) => n, _ => 0 } }
pub fn b(name: &str, a: &[A]) -> bool { matches!(call(name, a), Value::Bool(true)) }
pub fn s(name: &str, a: &[A]) -> String { match call(name, a) { Value::Str(s) => s.to_string(), _ => String::new() } }

/// El programa va en otro hilo y la ventana en el principal, igual que en `spk run`.
/// `source` es el `.sb` original: las imágenes y sonidos se buscan junto a él (o junto al ejecutable).
pub fn run(source: &str, program: fn()) {
    let source = if std::path::Path::new(source).is_file() { source.to_string() }
        else { std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default() };
    interp::set_asset_base(&source);
    let (tx, rx) = mpsc::channel::<interp::WinReq>();
    interp::init_win(tx);
    let h = std::thread::Builder::new().stack_size(256 * 1024 * 1024).spawn(program).expect("no puedo crear el hilo");

    gui::command("key", |a| { interp::on_key(a); Ok(gui::json!({})) });
    gui::command("mouse", |a| { interp::on_mouse(a); Ok(gui::json!({})) });
    gui::command("web_msg", |a| { interp::on_web_msg(a); Ok(gui::json!({})) });
    gui::command("ui_ready", |_| { interp::on_ui_ready(); Ok(gui::json!({})) });
    gui::command("ui_click", |a| { interp::on_ui_click(a); Ok(gui::json!({})) });
    gui::command("ui_input", |a| { interp::on_ui_input(a); Ok(gui::json!({})) });

    loop {
        match rx.try_recv() {
            Ok(req) => {
                let opts = gui::Options {
                    title: req.title.clone(), width: req.w as u32, height: req.h as u32,
                    devtools: std::env::var_os("SPK_DEVTOOLS").is_some(), base_dir: None,
                    icon: gui::app_icon(interp::asset_base()), ..Default::default()
                };
                let fport = interp::start_frame_server();
                let window = if std::env::var_os("SPK_VENTANA_ANTIGUA").is_some() { interp::WINDOW_HTML_OLD } else { interp::WINDOW_HTML };
                let html = req.html.as_deref().unwrap_or(window)
                    .replace("__FRAME_PORT__", &fport.to_string())
                    .replace("__WIN_W__", &req.w.max(0).to_string()).replace("__WIN_H__", &req.h.max(0).to_string());
                let r = gui::run_html(&html, &opts);
                if let Err(e) = &r { eprintln!("Error abriendo la ventana: {}", e); }
                exit(if r.is_ok() { 0 } else { 1 });
            }
            Err(mpsc::TryRecvError::Empty) => {
                if h.is_finished() { break; }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(mpsc::TryRecvError::Disconnected) => break,
        }
    }
    if h.join().is_err() { exit(101) }
}
