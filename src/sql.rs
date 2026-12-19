//! Módulo `sql`: SQLite. Cada base es un archivo (o `:memory:`). Los resultados de `query` vuelven como JSON
//! (un array de objetos) para leerlos con el módulo `json`. Los parámetros (`?`) son textos; SQLite los convierte
//! al tipo de la columna. No está en los destinos TypeScript, JavaScript, HTML ni Kotlin.
use crate::interp::Value;
use std::rc::Rc;

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use rusqlite::{types::ValueRef, Connection};
    use std::collections::HashMap;
    use std::sync::Mutex;

    pub struct Dbs { next: i64, open: HashMap<i64, Connection> }
    static DBS: Mutex<Option<Dbs>> = Mutex::new(None);

    pub fn with<T>(f: impl FnOnce(&mut Dbs) -> Result<T, String>) -> Result<T, String> {
        let mut g = DBS.lock().map_err(|_| "sql: bloqueo envenenado".to_string())?;
        f(g.get_or_insert_with(|| Dbs { next: 1, open: HashMap::new() }))
    }
    pub fn reset() { if let Ok(mut g) = DBS.lock() { *g = None; } }

    pub fn open(path: &str) -> Result<i64, String> {
        let c = if path == ":memory:" { Connection::open_in_memory() } else { Connection::open(path) }.map_err(|e| format!("sql.open: no puedo abrir '{}': {}", path, e))?;
        with(|d| { let n = d.next; d.next += 1; d.open.insert(n, c); Ok(n) })
    }
    pub fn close(id: i64) -> Result<(), String> { with(|d| { d.open.remove(&id); Ok(()) }) }
    fn get<'a>(d: &'a Dbs, id: i64) -> Result<&'a Connection, String> { d.open.get(&id).ok_or_else(|| "sql: la base de datos no está abierta (¿ya hiciste sql.close?)".to_string()) }

    pub fn exec(id: i64, sql: &str, p: &[String]) -> Result<i64, String> {
        with(|d| { let c = get(d, id)?; c.execute(sql, rusqlite::params_from_iter(p.iter())).map(|n| n as i64).map_err(|e| format!("sql: {}", e)) })
    }
    pub fn last_id(id: i64) -> Result<i64, String> { with(|d| Ok(get(d, id)?.last_insert_rowid())) }
    pub fn batch(id: i64, sql: &str) -> Result<(), String> { with(|d| get(d, id)?.execute_batch(sql).map_err(|e| format!("sql: {}", e))) }

    pub fn query(id: i64, sql: &str, p: &[String]) -> Result<String, String> {
        use serde_json::{json, Value};
        with(|d| {
            let c = get(d, id)?;
            let r = (|| -> Result<Value, rusqlite::Error> {
                let mut st = c.prepare(sql)?;
                let cols: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
                let mut rows = st.query(rusqlite::params_from_iter(p.iter()))?;
                let mut out = vec![];
                while let Some(r) = rows.next()? {
                    let mut o = serde_json::Map::new();
                    for (i, n) in cols.iter().enumerate() {
                        o.insert(n.clone(), match r.get_ref(i)? {
                            ValueRef::Null => Value::Null,
                            ValueRef::Integer(x) => json!(x),
                            ValueRef::Real(x) => json!(x),
                            ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
                            ValueRef::Blob(b) => json!(format!("<blob {} bytes>", b.len())),
                        });
                    }
                    out.push(Value::Object(o));
                }
                Ok(Value::Array(out))
            })().map_err(|e| format!("sql: {}", e))?;
            Ok(r.to_string())
        })
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    const NO: &str = "sql no está disponible en WebAssembly";
    pub fn reset() {}
    pub fn open(_: &str) -> Result<i64, String> { Err(NO.into()) }
    pub fn close(_: i64) -> Result<(), String> { Err(NO.into()) }
    pub fn exec(_: i64, _: &str, _: &[String]) -> Result<i64, String> { Err(NO.into()) }
    pub fn last_id(_: i64) -> Result<i64, String> { Err(NO.into()) }
    pub fn batch(_: i64, _: &str) -> Result<(), String> { Err(NO.into()) }
    pub fn query(_: i64, _: &str, _: &[String]) -> Result<String, String> { Err(NO.into()) }
}

pub fn reset() { imp::reset(); }

/// Comando `sql` para las páginas (`__spkui.invoke('sql', {op, …})`): el mismo SQLite, con la respuesta `{v}` o `{err}`.
pub fn page_cmd(a: &serde_json::Value) -> serde_json::Value {
    use serde_json::json;
    let op = a["op"].as_str().unwrap_or("");
    let db = a["db"].as_i64().unwrap_or(-1);
    let sql = a["sql"].as_str().unwrap_or("");
    let p: Vec<String> = a["p"].as_array().map(|x| x.iter().map(|v| v.as_str().map(String::from).unwrap_or_else(|| v.to_string())).collect()).unwrap_or_default();
    let r: Result<serde_json::Value, String> = match op {
        "open" => imp::open(a["ruta"].as_str().unwrap_or("")).map(|n| json!(n)),
        "close" => imp::close(db).map(|_| json!(null)),
        "run" => imp::batch(db, sql).map(|_| json!(null)),
        "exec" => imp::exec(db, sql, &p).map(|n| json!(n)),
        "last_id" => imp::last_id(db).map(|n| json!(n)),
        "query" => imp::query(db, sql, &p).map(|t| json!(t)),
        _ => Err(format!("sql: operación desconocida '{}'", op)),
    };
    match r { Ok(v) => json!({ "v": v }), Err(e) => json!({ "err": e }) }
}

fn params(v: &Value) -> Vec<String> {
    match v { Value::Arr(a) => a.iter().map(|x| match x { Value::Str(s) => s.to_string(), Value::Int(i) => i.to_string(), Value::Float(f) => f.to_string(), Value::Bool(b) => (*b as i32).to_string(), _ => String::new() }).collect(), _ => vec![] }
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    Ok(match (name, a) {
        ("sql.open", [Str(p)]) => Int(imp::open(p)?),
        ("sql.close", [Int(d)]) => { imp::close(*d)?; Unit }
        ("sql.exec", [Int(d), Str(s)]) => Int(imp::exec(*d, s, &[])?),
        ("sql.exec_with", [Int(d), Str(s), p]) => Int(imp::exec(*d, s, &params(p))?),
        ("sql.run", [Int(d), Str(s)]) => { imp::batch(*d, s)?; Unit }
        ("sql.last_id", [Int(d)]) => Int(imp::last_id(*d)?),
        ("sql.query", [Int(d), Str(s)]) => Str(Rc::new(imp::query(*d, s, &[])?)),
        ("sql.query_with", [Int(d), Str(s), p]) => Str(Rc::new(imp::query(*d, s, &params(p))?)),
        _ => return Err("llamada a función nativa no válida".into()),
    })
}
