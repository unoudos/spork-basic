//! Puente del JIT hacia las funciones incorporadas de ventana, dibujo, UI, sonido, teclado/ratón,
//! `random` e `input`. Ejecutan exactamente el mismo código que el intérprete (`interp::host_builtin`),
//! así que el estado (cola de dibujo, botones, teclas...) es compartido y el comportamiento idéntico.
use super::strs::{fail, make, text};
use crate::interp::{builtin_of, host_builtin, Bi, Value};
use std::io::{BufRead, Write};
use std::rc::Rc;

/// (nombre, parámetros, retorno). Códigos: i = int, s = string, b = bool, v = void.
const SIGS: &[(&str, &str, char)] = &[
    ("window", "sii", 'v'),
    ("draw_clear", "s", 'v'),
    ("draw_text", "iiss", 'v'),
    ("draw_circle", "iiis", 'v'),
    ("draw_rect", "iiiis", 'v'),
    ("draw_line", "iiiis", 'v'),
    ("draw_shape", "iiiiissi", 'v'),
    ("draw_text_size", "iisis", 'v'),
    ("draw_text_center", "isis", 'v'),
    ("ui_font", "s", 'v'),
    ("draw_stack", "i", 'v'),
    ("draw_stack_text", "sis", 'v'),
    ("draw_stack_image", "sii", 'v'),
    ("draw_stack_space", "i", 'v'),
    ("draw_stack_ui", "i", 'v'),
    ("draw_stack_end", "", 'v'),
    ("draw_image", "sii", 'v'),
    ("draw_image_size", "siiii", 'v'),
    ("draw_sprite", "siiiiiiii", 'v'),
    ("draw_sprite_ex", "siiiiiiiiii", 'v'),
    ("play_tone", "ii", 'v'),
    ("ui_button", "iiiis", 'i'),
    ("ui_textbox", "iiii", 'i'),
    ("ui_textarea", "iiii", 'i'),
    ("ui_label", "iiiis", 'i'),
    ("ui_box", "iii", 'i'),
    ("ui_end", "", 'v'),
    ("ui_web", "ssii", 'v'),
    ("ui_js", "s", 'v'),
    ("ui_media", "siiii", 'v'),
    ("ui_web_next", "", 's'),
    ("ui_checkbox", "iiiis", 'i'),
    ("ui_select", "iiiis", 'i'),
    ("ui_slider", "iiiiiii", 'i'),
    ("ui_set_text", "is", 'v'),
    ("ui_get_text", "i", 's'),
    ("ui_set", "iss", 'v'),
    ("ui_theme", "s", 'v'),
    ("ui_clicked", "i", 'b'),
    ("ui_checked", "i", 'b'),
    ("ui_value", "i", 'i'),
    ("play_sound", "s", 'v'),
    ("play_sound_loop", "s", 'v'),
    ("play_sound_loop_volume", "si", 'v'),
    ("stop_sound", "", 'v'),
    ("key_down", "s", 'b'),
    ("mouse_x", "", 'i'),
    ("mouse_y", "", 'i'),
    ("wait", "i", 'v'),
    ("random", "i", 'i'),
];

pub fn sig(name: &str) -> Option<(&'static str, char)> {
    SIGS.iter().find(|(n, _, _)| *n == name).map(|(_, p, r)| (*p, *r))
}

/// Identificador estable (vive hasta el final del proceso) de la función incorporada `name`.
pub fn bi_ptr(name: &str) -> Option<i64> {
    let b = builtin_of(name)?;
    Some(Box::leak(Box::new(b)) as *const Bi as i64)
}

/// `args`: `n` palabras de 8 bytes (int, o puntero a string si el bit k de `kinds` está activo).
pub extern "C" fn rt_gui(bi: i64, args: *const i64, kinds: i64, n: i64, line: i64) -> i64 {
    let b = unsafe { *(bi as *const Bi) };
    if matches!(b, Bi::Wait) { super::flush(); }
    let mut vs = Vec::with_capacity(n as usize);
    for k in 0..n {
        let w = unsafe { *args.add(k as usize) };
        vs.push(if (kinds >> k) & 1 == 1 { Value::Str(Rc::new(text(w).to_string())) } else { Value::Int(w) });
    }
    match host_builtin(b, &vs) {
        Some(Ok(Value::Int(i))) => i,
        Some(Ok(Value::Bool(x))) => x as i64,
        Some(Ok(Value::Str(s))) => make(&s),
        Some(Ok(_)) => 0,
        Some(Err(m)) => fail(line, &m),
        None => fail(line, "llamada a función incorporada no válida"),
    }
}

/// `input()` / `input(prompt)`: `prompt` es un puntero a string o 0.
pub extern "C" fn rt_input(prompt: i64) -> i64 {
    super::flush();
    if prompt != 0 {
        print!("{}", text(prompt));
    }
    let _ = std::io::stdout().flush();
    let mut l = String::new();
    if let Err(e) = std::io::stdin().lock().read_line(&mut l) {
        let _: i64 = fail(0, &e.to_string());
    }
    make(l.trim_end_matches(&['\r', '\n'][..]))
}

/// Llamada a una función nativa de módulo (`crate::native`). Los argumentos van en palabras de 8 bytes;
/// `kinds` lleva 2 bits por argumento: 0 = int, 1 = string, 2 = float. El resultado vuelve como palabra:
/// int/bool tal cual, float como bits, string/array como puntero.
pub extern "C" fn rt_native(idx: i64, args: *const i64, kinds: i64, n: i64, line: i64) -> i64 {
    let mut vs = Vec::with_capacity(n as usize);
    for k in 0..n {
        let w = unsafe { *args.add(k as usize) };
        vs.push(match (kinds >> (2 * k)) & 3 {
            1 => match super::strs::json_ref(w) {
                Some(j) => Value::Json(j.clone()),
                None if crate::native::sig(idx as usize).0.chars().nth(k as usize) == Some('j') => Value::Json(Rc::new(crate::json::JV::Null)),
                None => Value::Str(Rc::new(text(w).to_string())),
            },
            2 => Value::Float(f64::from_bits(w as u64)),
            3 => unsafe {
                // array: de strings si el parámetro nativo es 'a', de ints si es 'l'
                let h = &*(w as *const super::Hdr);
                let data = h.data as *const i64;
                let strs = crate::native::sig(idx as usize).0.chars().nth(k as usize) == Some('a');
                Value::Arr(Rc::new((0..h.len as usize).map(|i| {
                    let x = *data.add(i);
                    if strs { Value::Str(Rc::new(text(x).to_string())) } else { Value::Int(x) }
                }).collect()))
            },
            _ => Value::Int(w),
        });
    }
    if crate::native::needs_flush(idx as usize) { super::flush(); }
    match crate::native::call(idx as usize, &vs) {
        Ok(Value::Int(i)) => i,
        Ok(Value::Bool(b)) => b as i64,
        Ok(Value::Float(f)) => f.to_bits() as i64,
        Ok(Value::Str(s)) => make(&s),
        Ok(Value::Json(j)) => super::strs::box_json(j),
        Ok(Value::Arr(items)) => unsafe {
            let h = super::rt_arr_new(items.len() as i64, 1);
            let data = (*h).data as *mut i64;
            for (k, it) in items.iter().enumerate() {
                match it { Value::Str(s) => *data.add(k) = make(s), Value::Int(i) => *data.add(k) = *i, Value::Json(j) => *data.add(k) = super::strs::box_json(j.clone()), _ => {} }
            }
            h as i64
        },
        Ok(_) => 0,
        Err(m) => fail(line, &m),
    }
}
