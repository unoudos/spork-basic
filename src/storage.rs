//! `local_storage` y `session_storage`: pares clave/valor de texto, como en el navegador.
//! - `local_storage` se guarda en `spork_local_storage.json` (carpeta actual) y sobrevive entre ejecuciones.
//! - `session_storage` vive solo mientras corre el programa.
//! En una página web (`#@html`, `#@htv`) son el `localStorage` y el `sessionStorage` reales del navegador.
use crate::interp::Value;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Mutex;

const FILE: &str = "spork_local_storage.json";
static LOCAL: Mutex<Option<BTreeMap<String, String>>> = Mutex::new(None);
static SESSION: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

fn load() -> BTreeMap<String, String> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(t) = std::fs::read_to_string(FILE) {
        if let Ok(serde_json::Value::Object(o)) = serde_json::from_str(&t) {
            return o.into_iter().filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string()))).collect();
        }
    }
    BTreeMap::new()
}

fn save(m: &BTreeMap<String, String>) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let o: serde_json::Map<String, serde_json::Value> = m.iter().map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone()))).collect();
        std::fs::write(FILE, serde_json::to_string_pretty(&serde_json::Value::Object(o)).unwrap_or_default()).map_err(|e| format!("local_storage: no puedo guardar {}: {}", FILE, e))?;
    }
    #[cfg(target_arch = "wasm32")]
    let _ = m;
    Ok(())
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    let (kind, op) = name.split_once('.').unwrap_or(("", name));
    let local = kind == "local_storage";
    let mut g = LOCAL.lock().unwrap();
    let mut s = SESSION.lock().unwrap();
    let m: &mut BTreeMap<String, String> = if local { g.get_or_insert_with(load) } else { &mut s };
    Ok(match (op, a) {
        ("get", [Str(k)]) => Str(Rc::new(m.get(k.as_str()).cloned().unwrap_or_default())),
        ("has", [Str(k)]) => Bool(m.contains_key(k.as_str())),
        ("set", [Str(k), Str(v)]) => { m.insert(k.to_string(), v.to_string()); if local { save(m)?; } Unit }
        ("remove", [Str(k)]) => { if m.remove(k.as_str()).is_some() && local { save(m)?; } Unit }
        ("clear", []) => { m.clear(); if local { save(m)?; } Unit }
        ("keys", []) => Arr(Rc::new(m.keys().map(|k| Str(Rc::new(k.clone()))).collect())),
        _ => return Err("llamada a función nativa no válida".into()),
    })
}

/// vuelve al estado inicial (antes de cada ejecución): la sesión se vacía y el local se vuelve a leer del archivo
pub fn reset() {
    *LOCAL.lock().unwrap() = None;
    SESSION.lock().unwrap().clear();
}
