//! API en C. Las cadenas son UTF-8 terminadas en 0; los ids, enteros de 64 bits. Ver `include/spkui_fltk.h`.
use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::Arc;

pub type EventCb = unsafe extern "C" fn(id: i64, event: *const c_char, value: *const c_char, user: *mut c_void);

unsafe fn s<'a>(p: *const c_char) -> std::borrow::Cow<'a, str> {
    if p.is_null() { "".into() } else { CStr::from_ptr(p).to_string_lossy() }
}
fn c(v: &str) -> CString { CString::new(v.replace('\0', "")).unwrap_or_default() }

#[no_mangle] pub extern "C" fn spkui_fltk_version() -> *const c_char { concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast() }

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_label(x: i32, y: i32, w: i32, h: i32, text: *const c_char) -> i64 { crate::label(x.into(), y.into(), w.into(), h.into(), &s(text)) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_button(x: i32, y: i32, w: i32, h: i32, text: *const c_char) -> i64 { crate::button(x.into(), y.into(), w.into(), h.into(), &s(text)) }
#[no_mangle] pub extern "C" fn spkui_fltk_textbox(x: i32, y: i32, w: i32, h: i32) -> i64 { crate::textbox(x.into(), y.into(), w.into(), h.into()) }
#[no_mangle] pub extern "C" fn spkui_fltk_textarea(x: i32, y: i32, w: i32, h: i32) -> i64 { crate::textarea(x.into(), y.into(), w.into(), h.into()) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_checkbox(x: i32, y: i32, w: i32, h: i32, text: *const c_char) -> i64 { crate::checkbox(x.into(), y.into(), w.into(), h.into(), &s(text)) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_combo(x: i32, y: i32, w: i32, h: i32, options: *const c_char) -> i64 { crate::combo(x.into(), y.into(), w.into(), h.into(), &s(options)) }
#[no_mangle] pub extern "C" fn spkui_fltk_slider(x: i32, y: i32, w: i32, h: i32, min: i32, max: i32, value: i32) -> i64 { crate::slider(x.into(), y.into(), w.into(), h.into(), min.into(), max.into(), value.into()) }

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_window(title: *const c_char, w: i32, h: i32) -> i64 { crate::window(&s(title), w.into(), h.into()) }
#[no_mangle] pub extern "C" fn spkui_fltk_use_window(id: i64) { crate::use_window(id) }

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_set(id: i64, prop: *const c_char, value: *const c_char) { crate::set(id, &s(prop), &s(value)) }

/// La frase que la licencia de FLTK pide mostrar (en "Acerca de" o en la documentación).
#[no_mangle] pub extern "C" fn spkui_fltk_credits() -> *const c_char {
    static TEXT: std::sync::OnceLock<CString> = std::sync::OnceLock::new();
    TEXT.get_or_init(|| c(crate::CREDITS)).as_ptr()
}

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_listbox(x: i32, y: i32, w: i32, h: i32, items: *const c_char) -> i64 { crate::listbox(x.into(), y.into(), w.into(), h.into(), &s(items)) }

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_message(title: *const c_char, text: *const c_char) { crate::message(&s(title), &s(text)) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_confirm(title: *const c_char, text: *const c_char) -> i32 { crate::confirm(&s(title), &s(text)).into() }
/// Devuelven la longitud de la ruta en bytes (0 = cancelado) y la copian en `buf`; con 4096 bytes sobra.
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_open_file(title: *const c_char, filters: *const c_char, buf: *mut c_char, cap: i32) -> i32 {
    copy(&crate::open_file(&s(title), &s(filters)).unwrap_or_default(), buf, cap)
}
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_save_file(title: *const c_char, filters: *const c_char, name: *const c_char, buf: *mut c_char, cap: i32) -> i32 {
    copy(&crate::save_file(&s(title), &s(filters), &s(name)).unwrap_or_default(), buf, cap)
}

/// Copia el valor del control en `buf` (como mucho `cap - 1` bytes y un 0) y devuelve su longitud completa en bytes.
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_get(id: i64, buf: *mut c_char, cap: i32) -> i32 { copy(&crate::get(id), buf, cap) }

unsafe fn copy(v: &str, buf: *mut c_char, cap: i32) -> i32 {
    if !buf.is_null() && cap > 0 {
        let mut n = v.len().min(cap as usize - 1);
        while !v.is_char_boundary(n) { n -= 1; }   // no partir un carácter UTF-8
        std::ptr::copy_nonoverlapping(v.as_ptr(), buf.cast::<u8>(), n);
        *buf.add(n) = 0;
    }
    v.len() as i32
}

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_theme(name: *const c_char) { crate::theme(&s(name)) }

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_set_event_callback(cb: Option<EventCb>, user: *mut c_void) {
    let user = user as usize;
    crate::on_event(cb.map(|f| Arc::new(move |id: i64, event: &str, value: &str| {
        let (e, v) = (c(event), c(value));
        unsafe { f(id, e.as_ptr(), v.as_ptr(), user as *mut c_void) }
    }) as crate::Handler));
}

#[no_mangle] pub extern "C" fn spkui_fltk_timer(id: i64, ms: i32) { crate::timer(id, ms.max(0) as u64) }

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_clear(color: *const c_char) { crate::clear(&s(color)) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_rect(x: i32, y: i32, w: i32, h: i32, color: *const c_char) { crate::rect(x.into(), y.into(), w.into(), h.into(), &s(color)) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_circle(x: i32, y: i32, r: i32, color: *const c_char) { crate::circle(x.into(), y.into(), r.into(), &s(color)) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_line(x: i32, y: i32, x2: i32, y2: i32, color: *const c_char) { crate::line(x.into(), y.into(), x2.into(), y2.into(), &s(color)) }
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_text(x: i32, y: i32, text: *const c_char, size: i32, color: *const c_char) { crate::text(x.into(), y.into(), &s(text), size.into(), &s(color)) }
/// `sw`/`sh` <= 0: imagen entera. `w`/`h` <= 0: tamaño original (o el del recorte).
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_image(path: *const c_char, sx: i32, sy: i32, sw: i32, sh: i32, x: i32, y: i32, w: i32, h: i32, angle: i32, flip: i32) {
    let src = (sw > 0 && sh > 0).then(|| [sx, sy, sw, sh]);
    let size = (w > 0 && h > 0).then(|| [w, h]);
    crate::image(&s(path), src, [x, y], size, angle, flip.into())
}
#[no_mangle] pub extern "C" fn spkui_fltk_present() { crate::present() }

#[no_mangle] pub unsafe extern "C" fn spkui_fltk_key_down(key: *const c_char) -> i32 { crate::key_down(&s(key)).into() }
#[no_mangle] pub extern "C" fn spkui_fltk_mouse_x() -> i32 { crate::mouse().0 as i32 }
#[no_mangle] pub extern "C" fn spkui_fltk_mouse_y() -> i32 { crate::mouse().1 as i32 }

/// Abre la ventana y no vuelve hasta que se cierra (hilo principal). 0 = bien, -1 = error. `base_dir` puede ser NULL.
#[no_mangle] pub unsafe extern "C" fn spkui_fltk_run(title: *const c_char, width: i32, height: i32, base_dir: *const c_char) -> i32 {
    let base = (!base_dir.is_null()).then(|| std::path::PathBuf::from(s(base_dir).into_owned()));
    match crate::run(&s(title), width.into(), height.into(), base) {
        Ok(()) => 0,
        Err(e) => { eprintln!("spkui_fltk: {}", e); -1 }
    }
}
#[no_mangle] pub extern "C" fn spkui_fltk_close() { crate::close() }
