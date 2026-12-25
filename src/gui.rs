//! Capa de ventana. Con la feature `gui` (por defecto) usa spkui (WebView).
//! Sin ella (`--no-default-features --features jit`) el lenguaje funciona igual
//! en consola y no hace falta GTK/WebKitGTK en Linux; solo `window()` falla.

#[cfg(feature = "gui")]
pub use spkui::{command, eval, json, Options};

/// Como `spkui::run_html`; si la página define `__spkuiDrop`, pide a spkui las rutas de los archivos soltados.
#[cfg(feature = "gui")]
pub fn run_html(html: &str, opts: &Options) -> Result<(), spkui::Error> {
    if html.contains("window.__spkuiDrop") { std::env::set_var("SPKUI_DROP_PATHS", "1"); } else { std::env::remove_var("SPKUI_DROP_PATHS"); }
    spkui::run_html(html, opts)
}

#[cfg(not(feature = "gui"))]
pub use serde_json::json;

#[cfg(not(feature = "gui"))]
#[derive(Default)]
#[allow(dead_code)]
pub struct Options { pub title: String, pub width: u32, pub height: u32, pub base_dir: Option<std::path::PathBuf>, pub devtools: bool, pub icon: Option<std::path::PathBuf> }

#[cfg(not(feature = "gui"))]
pub fn command<F>(_name: &str, _f: F)
where F: Fn(&serde_json::Value) -> Result<serde_json::Value, String> + 'static {}

#[cfg(not(feature = "gui"))]
pub fn eval(_script: &str) -> Result<(), String> { Ok(()) }

#[cfg(not(feature = "gui"))]
pub fn run_html(_html: &str, _opts: &Options) -> Result<(), String> {
    Err("esta compilación no incluye ventana (feature 'gui')".into())
}

/// Icono de la ventana: `icon.ico` / `icon.png` junto al programa o en su carpeta `assets/`. Sin él, spkui pone el suyo.
pub fn app_icon(dir: Option<String>) -> Option<std::path::PathBuf> {
    let dir = std::path::PathBuf::from(match dir { Some(d) if !d.is_empty() => d, _ => ".".to_string() });
    ["icon.ico", "icon.png", "assets/icon.ico", "assets/icon.png"].iter().map(|n| dir.join(n)).find(|p| p.is_file())
}
