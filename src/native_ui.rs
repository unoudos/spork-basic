//! Ventana nativa EXPERIMENTAL sin WebView: `spk run --fltk programa.sb` (o `SPK_NATIVE=1`).
//! La ventana está en la librería `spkui_fltk`; aquí solo se
//! traducen las funciones de spk (`window`, `ui_*`, `draw_*`, teclado, ratón y `wait`) a ella.
//! Sonido: solo WAV (`audio.rs`). No hay `ui_web`/`ui_js` ni contenedores `ui_box`.
use crate::interp::{Bi, Value};
use spkui_fltk as ui;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);
pub fn enable() { ACTIVE.store(true, Ordering::SeqCst); }
pub fn active() -> bool { ACTIVE.load(Ordering::Relaxed) }

/// dibujo: FLTK toma enteros
mod gfx {
    pub use spkui_fltk::{circle, line, rect, text};
    pub fn image(p: &str, src: Option<[i64; 4]>, dst: [i64; 2], size: Option<[i64; 2]>, angle: i64, flip: i64) {
        spkui_fltk::image(p, src.map(|a| a.map(|v| v as i32)), dst.map(|v| v as i32), size.map(|a| a.map(|v| v as i32)), angle as i32, flip);
    }
}

fn warn_sound() {
    static SEEN: AtomicBool = AtomicBool::new(false);
    if !SEEN.swap(true, Ordering::Relaxed) { eprintln!("Aviso (--fltk): todavía no hay sonido"); }
}

fn suena(ruta: &str, repite: bool, volumen: f32) {
    let r = crate::interp::media_file(ruta).and_then(|f| crate::audio::play_wav(&f, repite, volumen));
    if let Err(e) = r { eprintln!("Aviso (--fltk): {}", e); }
}

/// `ui.pixels` en la ventana nativa
pub fn pixels(id: i64, x: i64, y: i64, w: i64, h: i64, k: i64, row: i64, rgb: &[u8]) {
    ui::pixels(id, x, y, w, h, k, row, rgb);
}

/// Las funciones gráficas de la ventana FLTK. `None`: no es de ventana y la resuelve el intérprete como siempre.
pub fn builtin(b: Bi, a: &[Value]) -> Option<Result<Value, String>> {
    use Value::*;
    let text = |s: String| Str(Rc::new(s));
    Some(Ok(match (b, a) {
        (Bi::Window, [Str(t), Int(w), Int(h)]) => {
            let _ = crate::interp::win_sender().send(crate::interp::WinReq { title: t.to_string(), w: *w, h: *h, html: None });
            Unit
        }
        (Bi::DrawClear, [Str(c)]) => { ui::clear(c); Unit }
        (Bi::DrawRect, [Int(x), Int(y), Int(w), Int(h), Str(c)]) => { gfx::rect(*x, *y, *w, *h, c); Unit }
        (Bi::DrawCircle, [Int(x), Int(y), Int(r), Str(c)]) => { gfx::circle(*x, *y, *r, c); Unit }
        (Bi::UiMedia, _) => {
            static SEEN: AtomicBool = AtomicBool::new(false);
            if !SEEN.swap(true, Ordering::Relaxed) { eprintln!("Aviso (--fltk): todavía no abre fotos, música ni vídeos"); }
            Unit
        }
        // figuras con estilo
        (Bi::DrawShape, [Int(t), Int(x), Int(y), Int(w), Int(h), Str(f), Str(s), Int(g)]) => {
            ui::shape(*t, *x, *y, *w, *h, f, s, *g);
            Unit
        }
        (Bi::DrawLine, [Int(x), Int(y), Int(x2), Int(y2), Str(c)]) => { gfx::line(*x, *y, *x2, *y2, c); Unit }
        (Bi::DrawText, [Int(x), Int(y), Str(t), Str(c)]) => { gfx::text(*x, *y, t, 16, c); Unit }
        (Bi::DrawTextSize, [Int(x), Int(y), Str(t), Int(n), Str(c)]) => { gfx::text(*x, *y, t, *n, c); Unit }
        (Bi::DrawTextCenter, [Int(y), Str(t), Int(n), Str(c)]) => { gfx::text(8, *y, t, *n, c); Unit }
        (Bi::Stack, _) | (Bi::StackText, _) | (Bi::StackImage, _) | (Bi::StackSpace, _) | (Bi::StackUi, _) | (Bi::StackEnd, _) => {
            static SEEN: AtomicBool = AtomicBool::new(false);
            if !SEEN.swap(true, Ordering::Relaxed) { eprintln!("Aviso (--fltk): ui.stack todavía no funciona"); }
            Unit
        }
        (Bi::UiFont, [Str(_)]) => {
            static SEEN: AtomicBool = AtomicBool::new(false);
            if !SEEN.swap(true, Ordering::Relaxed) { eprintln!("Aviso (--fltk): ui.font y ui.text_center todavía no funcionan del todo"); }
            Unit
        }
        (Bi::DrawImage, [Str(p), Int(x), Int(y)]) => { gfx::image(p, None, [*x, *y], None, 0, 0); Unit }
        (Bi::DrawImageSize, [Str(p), Int(x), Int(y), Int(w), Int(h)]) => { gfx::image(p, None, [*x, *y], Some([*w, *h]), 0, 0); Unit }
        (Bi::DrawSprite, [Str(p), Int(sx), Int(sy), Int(sw), Int(sh), Int(x), Int(y), Int(w), Int(h)]) => {
            gfx::image(p, Some([*sx, *sy, *sw, *sh]), [*x, *y], Some([*w, *h]), 0, 0); Unit
        }
        (Bi::DrawSpriteEx, [Str(p), Int(sx), Int(sy), Int(sw), Int(sh), Int(x), Int(y), Int(w), Int(h), Int(ang), Int(flip)]) => {
            gfx::image(p, Some([*sx, *sy, *sw, *sh]), [*x, *y], Some([*w, *h]), *ang, *flip); Unit
        }
        (Bi::UiButton, [Int(x), Int(y), Int(w), Int(h), Str(t)]) => Int(ui::button(*x, *y, *w, *h, t)),
        (Bi::UiLabel, [Int(x), Int(y), Int(w), Int(h), Str(t)]) => Int(ui::label(*x, *y, *w, *h, t)),
        (Bi::UiTextbox, [Int(x), Int(y), Int(w), Int(h)]) => Int(ui::textbox(*x, *y, *w, *h)),
        (Bi::UiTextarea, [Int(x), Int(y), Int(w), Int(h)]) => Int(ui::textarea(*x, *y, *w, *h)),
        (Bi::UiCheckbox, [Int(x), Int(y), Int(w), Int(h), Str(t)]) => Int(ui::checkbox(*x, *y, *w, *h, t)),
        (Bi::UiSelect, [Int(x), Int(y), Int(w), Int(h), Str(o)]) => Int(ui::combo(*x, *y, *w, *h, o)),
        (Bi::UiSlider, [Int(x), Int(y), Int(w), Int(h), Int(mn), Int(mx), Int(v)]) => Int(ui::slider(*x, *y, *w, *h, *mn, *mx, *v)),
        (Bi::UiSetText, [Int(id), Str(t)]) => { ui::set(*id, "text", t); Unit }
        (Bi::UiGetText, [Int(id)]) => text(ui::get(*id)),
        (Bi::UiSet, [Int(id), Str(p), Str(v)]) => { ui::set(*id, p, v); Unit }
        (Bi::UiChecked, [Int(id)]) => Bool(ui::get(*id) == "1"),
        (Bi::UiValue, [Int(id)]) => Int(ui::get(*id).trim().parse().unwrap_or(0)),
        (Bi::UiClicked, [Int(id)]) => Bool(ui::take_click(*id)),
        (Bi::UiTheme, [Str(n)]) if &**n == "center" => { eprintln!("Aviso (--fltk): window(...) center todavía no está; se ve sin centrar"); Unit }
        (Bi::UiTheme, [Str(n)]) if &**n == "svg" => Unit,
        (Bi::UiTheme, [Str(n)]) if matches!(n.as_str(), "verde" | "azul" | "ambar" | "azulado" | "estandar") => { eprintln!("Aviso (--fltk): los colores de acento todavía no están; se ve con el estándar"); Unit }
        (Bi::UiTheme, [Str(n)]) if n.starts_with("bg:") || n.starts_with("image:") => { eprintln!("Aviso (--fltk): el fondo de la ventana (back/image) todavía no está; se ve con el del tema"); Unit }
        (Bi::UiTheme, [Str(n)]) => { ui::theme(n); Unit }
        (Bi::KeyDown, [Str(k)]) => Bool(ui::key_down(k)),
        (Bi::MouseX, []) => Int(ui::mouse().0),
        (Bi::MouseY, []) => Int(ui::mouse().1),
        (Bi::Wait, [Int(ms)]) => { ui::present(); crate::interp::pace(*ms); Unit }
        (Bi::PlayTone, [Int(hz), Int(ms)]) => { if let Err(e) = crate::audio::tone(*hz as f64, *ms as f64) { eprintln!("Aviso (--fltk): {}", e); } Unit }
        (Bi::PlaySound, [Str(p)]) => { suena(p, false, 1.0); Unit }
        (Bi::PlaySoundLoop, [Str(p)]) => { suena(p, true, 1.0); Unit }
        (Bi::PlaySoundLoopVolume, [Str(p), Int(v)]) => { suena(p, true, (*v as f32 / 100.0).clamp(0.0, 1.0)); Unit }
        (Bi::StopSound, []) => { crate::audio::stop(); Unit }
        (Bi::PlayTone | Bi::PlaySound | Bi::PlaySoundLoop | Bi::PlaySoundLoopVolume | Bi::StopSound, _) => { warn_sound(); Unit }
        (Bi::UiWeb | Bi::UiJs | Bi::UiWebNext | Bi::UiBox | Bi::UiEnd, _) => {
            return Some(Err("con --fltk no hay ui_web, ui_js ni contenedores (ui_box): ejecútalo sin --fltk".into()));
        }
        _ => return None,
    }))
}

/// Abre la ventana (en el hilo principal) y no vuelve hasta que se cierra.
pub fn run(title: &str, w: i64, h: i64) -> Result<(), String> {
    let base = crate::interp::asset_base().map(std::path::PathBuf::from);
    ui::run(title, w, h, base)
}
