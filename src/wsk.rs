//! Compatibilidad con Spork: `.spk` (se ejecuta con sporkw.js dentro de la ventana), `.wsk` (ZIP con app.htv + assets/)
//! y los `.exe` autónomos. En Windows el .wsk va dentro del .exe como recurso (RCDATA `SPKWSK`); en los demás sistemas,
//! pegado al final (`[stub][dll][wsk][u64 dll_len][u64 wsk_len]["SPKPACK1"]`), formato que se sigue leyendo en todos.
//! `spk pack app.{sb,spk,html} [-o salida.wsk|salida.exe] [--exe]` crea los dos últimos; `spk unpack app.wsk [carpeta]` los abre.
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const SPORKW: &str = include_str!("../ts/old/sporkw.js");
const MAGIC: &[u8; 8] = b"SPKPACK1";
const RES_EXT: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "svg", "ico", "wav", "mp3", "ogg", "json", "css", "js", "txt", "csv", "html", "htm", "htv", "htx", "spk", "ttf", "woff", "woff2"];

/// Página que ejecuta un `.spk` del Spork antiguo con el compilador de navegador (sporkw.js). El código se lee del archivo
/// (`<script type="text/spork" src>`), así los `import` de otros .spk y los recursos salen de la carpeta del programa.
/// El compilador de navegador (sporkw.js) no admite una línea que empiece por `|` como continuación de la anterior
/// (`datos\n  | filter …`); el completo sí. Se juntan esas líneas (quitando el comentario final de la anterior, que se comería el `|`).
fn join_pipes(src: &str) -> String {
    fn strip_comment(l: &str) -> &str {
        let (mut q, mut esc) = (None::<char>, false);
        for (i, c) in l.char_indices() {
            if esc { esc = false; continue; }
            match q {
                Some(d) => { if c == '\\' { esc = true } else if c == d { q = None } }
                None => { if c == '"' || c == '\'' { q = Some(c) } else if c == '#' { return l[..i].trim_end(); } }
            }
        }
        l
    }
    let mut out: Vec<String> = Vec::new();
    for l in src.lines() {
        let t = l.trim_start();
        if t.starts_with('|') && !t.starts_with("||") && !out.is_empty() {
            let prev = out.pop().unwrap();
            let prev = strip_comment(&prev).trim_end().to_string();
            out.push(format!("{} {}", prev, t));
        } else { out.push(l.to_string()); }
    }
    out.join("\n")
}

pub fn spk_page(file_name: &str, src: &str) -> String {
    let title = src.lines().find_map(|l| l.trim_start().strip_prefix("# @title").map(|t| t.trim().trim_matches('"').to_string()))
        .unwrap_or_else(|| Path::new(file_name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
    let fixed = join_pipes(src);
    let inline = fixed != src.lines().collect::<Vec<_>>().join("\n") && !fixed.contains("</script");
    let visual = src.lines().any(|l| l.trim_start().starts_with("window "));
    let body = if visual { "<div id=\"app\"></div>" } else { "<div id=\"app\"><pre id=\"spork-console\"></pre></div>" };
    let css = "html,body{margin:0;height:100%;background:#111}#spork-console{position:fixed;inset:0;box-sizing:border-box;margin:0;padding:12px 16px;overflow:auto;background:#111;color:#e6e6e6;font:14px/1.45 Consolas,monospace;white-space:pre-wrap}";
    format!("<!DOCTYPE html>\n<html lang=\"es\"><head><meta charset=\"UTF-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\"><title>{}</title>\n{}</head><body>\n{}\n<script>{}</script>\n{}\n</body></html>\n",
        title.replace('&', "&amp;").replace('<', "&lt;"),
        if visual { String::new() } else { format!("<style>{}</style>", css) },
        body, SPORKW.replace("</script", "<\\/script"),
        if inline { format!("<script type=\"text/spork\">{}</script>", fixed) } else { format!("<script type=\"text/spork\" src=\"{}\"></script>", file_name) })
}

fn fnv(b: &[u8]) -> u64 { let mut h = 0xcbf29ce484222325u64; for &x in b { h ^= x as u64; h = h.wrapping_mul(0x100000001b3); } h }

/// El .wsk guardado como recurso del .exe (RCDATA `SPKWSK`): leerlo, escribirlo y nada más, con las funciones de kernel32.
#[cfg(windows)]
mod res {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    type Handle = *mut c_void;
    const RT_RCDATA: *const u16 = 10 as *const u16;

    #[link(name = "kernel32")]
    extern "system" {
        fn FindResourceW(module: Handle, name: *const u16, kind: *const u16) -> Handle;
        fn LoadResource(module: Handle, res: Handle) -> Handle;
        fn LockResource(data: Handle) -> *const u8;
        fn SizeofResource(module: Handle, res: Handle) -> u32;
        fn BeginUpdateResourceW(file: *const u16, delete_existing: i32) -> Handle;
        fn UpdateResourceW(update: Handle, kind: *const u16, name: *const u16, lang: u16, data: *const c_void, len: u32) -> i32;
        fn EndUpdateResourceW(update: Handle, discard: i32) -> i32;
    }

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> { s.encode_wide().chain(Some(0)).collect() }

    /// El .wsk que lleva este ejecutable, si lo lleva.
    pub fn read() -> Option<Vec<u8>> {
        let name = wide("SPKWSK".as_ref());
        // SAFETY: el módulo nulo es el propio .exe; el puntero del recurso vale mientras viva el proceso y se copia enseguida.
        unsafe {
            let r = FindResourceW(std::ptr::null_mut(), name.as_ptr(), RT_RCDATA);
            if r.is_null() { return None; }
            let len = SizeofResource(std::ptr::null_mut(), r) as usize;
            let data = LoadResource(std::ptr::null_mut(), r);
            if len == 0 || data.is_null() { return None; }
            let p = LockResource(data);
            if p.is_null() { return None; }
            Some(std::slice::from_raw_parts(p, len).to_vec())
        }
    }

    /// Añade (o sustituye) el .wsk como recurso de `exe`; el icono y los demás recursos se conservan.
    pub fn write(exe: &Path, zip: &[u8]) -> Result<(), String> {
        let file = wide(exe.as_os_str());
        let name = wide("SPKWSK".as_ref());
        let len = u32::try_from(zip.len()).map_err(|_| "el .wsk es demasiado grande para un .exe".to_string())?;
        let mut last = String::new();
        // el antivirus suele abrir el .exe recién escrito y bloquearlo un momento: se reintenta
        for _ in 0..10 {
            // SAFETY: cadenas terminadas en cero y `zip` vivo durante las tres llamadas.
            unsafe {
                let h = BeginUpdateResourceW(file.as_ptr(), 0);
                if !h.is_null() {
                    if UpdateResourceW(h, RT_RCDATA, name.as_ptr(), 0, zip.as_ptr().cast(), len) == 0 {
                        let e = std::io::Error::last_os_error();
                        EndUpdateResourceW(h, 1);
                        return Err(format!("no puedo guardar el .wsk en el .exe: {}", e));
                    }
                    if EndUpdateResourceW(h, 0) != 0 { return Ok(()); }
                }
            }
            last = std::io::Error::last_os_error().to_string();
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        Err(format!("no puedo guardar el .wsk en el .exe: {}", last))
    }
}

/// Si este ejecutable lleva una app dentro (creado con `spk pack --exe` o con `spork pack --exe`), devuelve su .wsk.
pub fn read_self_pack() -> Option<Vec<u8>> {
    #[cfg(windows)]
    if let Some(z) = res::read() { return Some(z); }
    let mut f = std::fs::File::open(std::env::current_exe().ok()?).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 24 { return None; }
    f.seek(SeekFrom::Start(len - 24)).ok()?;
    let mut t = [0u8; 24];
    f.read_exact(&mut t).ok()?;
    if &t[16..24] != MAGIC { return None; }
    let wsk = u64::from_le_bytes(t[8..16].try_into().ok()?);
    if wsk == 0 || wsk + 24 > len { return None; }
    f.seek(SeekFrom::Start(len - 24 - wsk)).ok()?;
    let mut z = vec![0u8; wsk as usize];
    f.read_exact(&mut z).ok()?;
    Some(z)
}

/// Descomprime el ZIP en `dir` (o, sin `dir`, en una carpeta temporal fija para ese contenido) y devuelve la carpeta.
pub fn extract(zip: &[u8], dir: Option<&Path>) -> Result<PathBuf, String> {
    let out = match dir { Some(d) => d.to_path_buf(), None => std::env::temp_dir().join(format!("spk-wsk-{:016x}", fnv(zip))) };
    let mark = out.join(".spk_ok");
    if dir.is_none() && mark.exists() { return Ok(out); }
    let mut ar = zip::ZipArchive::new(Cursor::new(zip)).map_err(|e| format!("no es un .wsk válido: {}", e))?;
    for i in 0..ar.len() {
        let mut f = ar.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = f.enclosed_name() else { continue };
        let p = out.join(rel);
        if f.is_dir() { std::fs::create_dir_all(&p).map_err(|e| e.to_string())?; continue; }
        if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let mut b = Vec::new();
        f.read_to_end(&mut b).map_err(|e| e.to_string())?;
        std::fs::write(&p, b).map_err(|e| format!("{}: {}", p.display(), e))?;
    }
    let _ = std::fs::write(&mark, b"ok");
    Ok(out)
}

/// Archivo de entrada de una app extraída.
pub fn entry(dir: &Path) -> Option<PathBuf> {
    ["app.htv", "app.htx", "app.html", "index.html"].iter().map(|n| dir.join(n)).find(|p| p.exists())
}

/// Programa `.sb` suelto en la raíz de una app extraída (un .wsk sin página: `navidad.sb` + `assets/`).
pub fn sb_entry(dir: &Path) -> Option<PathBuf> {
    // `spk pack` deja en spk_main.txt el nombre del programa principal: los módulos importados van al lado y no deben confundirse con él
    if let Ok(n) = std::fs::read_to_string(dir.join("spk_main.txt")) {
        let p = dir.join(n.trim());
        if !n.trim().is_empty() && p.is_file() { return Some(p); }
    }
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("sb")).unwrap_or(false)).collect();
    v.sort();
    v.into_iter().next()
}

fn add_dir(files: &mut Vec<(String, Vec<u8>)>, root: &Path, rel: &str) {
    let Ok(rd) = std::fs::read_dir(root.join(rel)) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let r = if rel.is_empty() { name.clone() } else { format!("{}/{}", rel, name) };
        let p = e.path();
        if p.is_dir() { if rel.is_empty() && name != "assets" && name != "pkg" { continue; } add_dir(files, root, &r); }
        else if rel.starts_with("assets") || rel.starts_with("pkg") || (rel.is_empty() && Path::new(&name).extension().and_then(|x| x.to_str()).map(|x| RES_EXT.contains(&x.to_lowercase().as_str())).unwrap_or(false)) {
            if let Ok(b) = std::fs::read(&p) { if !files.iter().any(|(n, _)| *n == r) { files.push((r, b)); } }
        }
    }
}

/// ZIP de una app: `app.htv` (la página) + `assets/` y recursos sueltos (imágenes, sonidos, .json…) de las carpetas dadas.
pub fn build_zip(page: &str, dirs: &[PathBuf], skip: &[String]) -> Result<Vec<u8>, String> {
    let mut files: Vec<(String, Vec<u8>)> = vec![("app.htv".to_string(), page.as_bytes().to_vec())];
    for d in dirs { add_dir(&mut files, d, ""); }
    files.retain(|(n, _)| n == "app.htv" || !skip.contains(n));
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (n, b) in &files { w.start_file(n.as_str(), o).map_err(|e| e.to_string())?; w.write_all(b).map_err(|e| e.to_string())?; }
    Ok(w.finish().map_err(|e| e.to_string())?.into_inner())
}

/// Módulos `import "x"` de un programa: su `.sb` y, si existen, la DLL (.so/.dylib) y el .json que spk dejó al lado
/// (así el módulo con `rs { }` o `c { }` no necesita cargo ni compilador en el otro equipo). Sigue los imports de los módulos.
fn add_imports(files: &mut Vec<(String, Vec<u8>)>, root: &Path, code: &str, seen: &mut Vec<String>) {
    for line in code.lines() {
        let Some(r) = line.trim_start().strip_prefix("import") else { continue };
        let r = r.trim_start();
        if !r.starts_with('"') { continue; }
        let Some(e) = r[1..].find('"') else { continue };
        let mut rel = r[1..1 + e].replace('\\', "/");
        if rel.is_empty() || rel.starts_with('/') || rel.contains("..") || rel.contains(':') { continue; }
        if !rel.to_lowercase().ends_with(".sb") { rel.push_str(".sb"); }
        if seen.contains(&rel) { continue; }
        seen.push(rel.clone());
        let Ok(src) = std::fs::read_to_string(root.join(&rel)) else { continue };
        if !files.iter().any(|(n, _)| *n == rel) { files.push((rel.clone(), src.clone().into_bytes())); }
        let stem = rel[..rel.len() - 3].to_string();
        for f in ["dll", "so", "dylib", "json"].iter().map(|x| format!("{}.{}", stem, x))
            .chain(["dll", "so", "dylib"].iter().map(|x| format!("{}_c.{}", stem, x))) {
            if let Ok(b) = std::fs::read(root.join(&f)) { if !files.iter().any(|(n, _)| *n == f) { files.push((f, b)); } }
        }
        add_imports(files, root, &src, seen);
    }
}

/// ZIP de un programa `.sb` normal (sin `#@html`): el propio `.sb` + `assets/` y los recursos sueltos. `spk` lo ejecuta al abrirlo.
pub fn build_zip_sb(name: &str, code: &[u8], dirs: &[PathBuf]) -> Result<Vec<u8>, String> {
    let mut files: Vec<(String, Vec<u8>)> = vec![(name.to_string(), code.to_vec()), ("spk_main.txt".to_string(), name.as_bytes().to_vec())];
    for d in dirs { add_dir(&mut files, d, ""); }
    if let Some(d) = dirs.first() { add_imports(&mut files, d, &String::from_utf8_lossy(code), &mut Vec::new()); }
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (n, b) in &files { w.start_file(n.as_str(), o).map_err(|e| e.to_string())?; w.write_all(b).map_err(|e| e.to_string())?; }
    Ok(w.finish().map_err(|e| e.to_string())?.into_inner())
}

/// `.exe` autónomo: este mismo ejecutable con el .wsk dentro (recurso en Windows, pegado al final en los demás).
pub fn write_exe(zip: &[u8], out: &Path) -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut b = std::fs::read(&me).map_err(|e| e.to_string())?;
    // si este ejecutable ya es una app empaquetada, se parte del stub original
    if b.len() > 24 && &b[b.len() - 8..] == MAGIC {
        let dll = u64::from_le_bytes(b[b.len() - 24..b.len() - 16].try_into().unwrap()) as usize;
        let wsk = u64::from_le_bytes(b[b.len() - 16..b.len() - 8].try_into().unwrap()) as usize;
        let n = b.len() - 24 - wsk - dll;
        b.truncate(n);
    }
    // el .exe generado es una app con ventana: se marca como subsistema GUI de Windows (2) y no abre la consola de atrás
    if b.len() > 0x40 && &b[..2] == b"MZ" {
        let pe = u32::from_le_bytes(b[0x3C..0x40].try_into().unwrap()) as usize;
        if pe + 0x5E < b.len() && &b[pe..pe + 4] == b"PE\0\0" { b[pe + 0x5C] = 2; b[pe + 0x5D] = 0; }
    }
    #[cfg(windows)]
    {
        std::fs::write(out, b).map_err(|e| format!("{}: {}", out.display(), e))?;
        // si falla, no se deja un .exe a medias (sin app dentro)
        res::write(out, zip).inspect_err(|_| { let _ = std::fs::remove_file(out); })
    }
    #[cfg(not(windows))]
    {
        b.extend_from_slice(zip);
        b.extend_from_slice(&0u64.to_le_bytes());
        b.extend_from_slice(&(zip.len() as u64).to_le_bytes());
        b.extend_from_slice(MAGIC);
        std::fs::write(out, b).map_err(|e| format!("{}: {}", out.display(), e))
    }
}
