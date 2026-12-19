//! Opciones de publicación de las páginas web (`#@html`, `#@htv`, `#@htx` y `spk html`). Todas son opcionales:
//! sin ellas la salida es la de siempre.
//!
//! - `single`: un solo archivo; las imágenes y sonidos de `assets/`, `img/`, `sound/` y `snd/` van dentro en base64.
//! - `pwa`: añade `manifest.webmanifest`, `sw.js` (funciona sin conexión), un icono y `index.html`.
//! - `serve`: sirve la carpeta de la página en un servidor local (`spk serve` hace lo mismo desde la línea de órdenes).
//! - `theme=#rrggbb`, `port=N`, `host=H`, `open`: color de la PWA, puerto, dirección y abrir el navegador.
use std::path::{Path, PathBuf};

#[derive(Clone, Default)]
pub struct Opts { pub single: bool, pub pwa: bool, pub serve: bool, pub open: bool, pub theme: String, pub port: u16, pub host: String }

impl Opts {
    /// Lee las palabras sueltas (de la directiva `#@html …` o de la línea de órdenes, con o sin `--`).
    pub fn parse(words: &[String]) -> Opts {
        let mut o = Opts { theme: "#1e1e2e".into(), port: 8080, host: "127.0.0.1".into(), ..Default::default() };
        let mut it = words.iter().map(|w| w.trim_start_matches("--")).peekable();
        while let Some(w) = it.next() {
            match w {
                "single" => o.single = true,
                "pwa" => o.pwa = true,
                "serve" => o.serve = true,
                "open" => o.open = true,
                "port" => { if let Some(v) = it.peek().and_then(|v| v.parse().ok()) { o.port = v; it.next(); } }
                "host" => { if let Some(v) = it.peek() { o.host = v.to_string(); it.next(); } }
                "theme" => { if let Some(v) = it.peek() { o.theme = v.to_string(); it.next(); } }
                _ => {
                    if let Some(v) = w.strip_prefix("port=") { if let Ok(p) = v.parse() { o.port = p; } }
                    else if let Some(v) = w.strip_prefix("host=") { o.host = v.to_string(); }
                    else if let Some(v) = w.strip_prefix("theme=") { o.theme = v.to_string(); }
                }
            }
        }
        if !o.theme.starts_with('#') { o.theme = format!("#{}", o.theme); }
        o
    }
}

fn mime(p: &str) -> &'static str {
    match p.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "html" | "htm" | "htv" | "htx" => "text/html; charset=utf-8", "js" | "mjs" => "text/javascript; charset=utf-8", "css" => "text/css; charset=utf-8",
        "json" => "application/json", "webmanifest" => "application/manifest+json", "svg" => "image/svg+xml", "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp", "ico" => "image/x-icon", "bmp" => "image/bmp",
        "mp3" => "audio/mpeg", "wav" => "audio/wav", "ogg" => "audio/ogg", "flac" => "audio/flac", "m4a" => "audio/mp4",
        "mp4" => "video/mp4", "webm" => "video/webm", "wasm" => "application/wasm", "txt" | "md" | "sb" => "text/plain; charset=utf-8",
        "woff2" => "font/woff2", "woff" => "font/woff", "ttf" => "font/ttf", "xml" => "application/xml", "csv" => "text/csv; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut v: Vec<_> = rd.filter_map(|e| e.ok()).collect();
    v.sort_by_key(|e| e.file_name());
    for e in v {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with('.') { continue; }
        let p = e.path();
        if p.is_dir() { walk(&p, base, out); }
        else if let Ok(r) = p.strip_prefix(base) { out.push((r.to_string_lossy().replace('\\', "/"), p)); }
    }
}

/// Un solo archivo: mete los assets del programa en la página como `SB_ASSETS` (data: URL en base64).
pub fn embed_assets(html: String, src_dir: &Path) -> String {
    let mut files = vec![];
    for sub in ["assets", "img", "sound", "snd"] {
        let d = src_dir.join(sub);
        if d.is_dir() { walk(&d, src_dir, &mut files); }
    }
    if files.is_empty() { return html; }
    let mut m = serde_json::Map::new();
    let mut total = 0usize;
    for (rel, p) in &files {
        let Ok(b) = std::fs::read(p) else { continue };
        total += b.len();
        m.insert(rel.clone(), serde_json::Value::String(format!("data:{};base64,{}", mime(rel).split(';').next().unwrap_or(""), crate::ext::b64enc(&b))));
    }
    eprintln!("Archivo único: {} assets incrustados ({:.1} MB en base64)", m.len(), total as f64 * 4.0 / 3.0 / 1_048_576.0);
    let tag = format!("<script>var SB_ASSETS={};</script>\n", serde_json::Value::Object(m).to_string().replace("</", "<\\/"));
    match html.find("<script") { Some(i) => format!("{}{}{}", &html[..i], tag, &html[i..]), None => html + &tag }
}

/// PWA: enlaza el manifiesto y registra el service worker en la página.
pub fn pwa_patch(html: String, o: &Opts, has_png: bool) -> String {
    let icon = if has_png { "<link rel=\"icon\" href=\"assets/icon-192.png\"><link rel=\"apple-touch-icon\" href=\"assets/icon-192.png\">" } else { "<link rel=\"icon\" href=\"icon.svg\" type=\"image/svg+xml\">" };
    let head = format!("<link rel=\"manifest\" href=\"manifest.webmanifest\"><meta name=\"theme-color\" content=\"{}\">{}", o.theme, icon);
    let reg = "<script>if('serviceWorker' in navigator&&location.protocol!=='file:')navigator.serviceWorker.register('sw.js').catch(function(){});</script>";
    let html = html.replacen("</head>", &format!("{}</head>", head), 1);
    html.replacen("</body>", &format!("{}</body>", reg), 1)
}

pub fn has_icon_png(src_dir: &Path) -> bool { src_dir.join("assets/icon-192.png").is_file() && src_dir.join("assets/icon-512.png").is_file() }

/// PWA: escribe `manifest.webmanifest`, `sw.js`, el icono y `index.html` (copia de la página) en la carpeta de la página.
pub fn pwa_write(page: &Path, title: &str, o: &Opts, src_dir: &Path) -> Result<(), String> {
    let dir = page.parent().ok_or("sin carpeta")?;
    let w = |n: &str, t: &str| std::fs::write(dir.join(n), t).map_err(|e| format!("no puedo escribir {}: {}", dir.join(n).display(), e));
    let png = has_icon_png(src_dir);
    if png {
        for n in ["icon-192.png", "icon-512.png"] {
            std::fs::create_dir_all(dir.join("assets")).map_err(|e| e.to_string())?;
            std::fs::copy(src_dir.join("assets").join(n), dir.join("assets").join(n)).map_err(|e| e.to_string())?;
        }
    } else {
        let l = title.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or("S".into());
        w("icon.svg", &format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 512 512\"><rect width=\"512\" height=\"512\" rx=\"96\" fill=\"{}\"/><text x=\"256\" y=\"350\" font-size=\"300\" font-family=\"sans-serif\" font-weight=\"700\" text-anchor=\"middle\" fill=\"#fff\">{}</text></svg>\n", o.theme, l.replace('&', "&amp;").replace('<', "&lt;")))?;
    }
    let icons = if png { serde_json::json!([{"src":"assets/icon-192.png","sizes":"192x192","type":"image/png"},{"src":"assets/icon-512.png","sizes":"512x512","type":"image/png","purpose":"any maskable"}]) }
        else { serde_json::json!([{"src":"icon.svg","sizes":"any","type":"image/svg+xml","purpose":"any"}]) };
    let man = serde_json::json!({"name": title, "short_name": title.chars().take(12).collect::<String>(), "start_url": "./", "scope": "./", "display": "standalone", "background_color": o.theme, "theme_color": o.theme, "icons": icons});
    w("manifest.webmanifest", &serde_json::to_string_pretty(&man).unwrap_or_default())?;
    let pn = page.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    if pn != "index.html" { std::fs::copy(page, dir.join("index.html")).map_err(|e| format!("no puedo crear index.html: {}", e))?; }
    // service worker: precarga todos los archivos de la carpeta; la versión cambia cuando cambia algo
    let mut files = vec![]; walk(dir, dir, &mut files);
    let mut h: u64 = 0xcbf29ce484222325;
    let mut list = vec!["./".to_string()];
    for (rel, p) in &files {
        if rel == "sw.js" { continue; }
        list.push(format!("./{}", rel));
        for b in rel.bytes().chain(std::fs::read(p).unwrap_or_default()) { h = (h ^ b as u64).wrapping_mul(0x100000001b3); }
    }
    let sw = format!("// Service worker generado por spk (`pwa`): guarda la app para que funcione sin conexión.\nconst CACHE = 'spk-{:x}';\nconst FILES = {};\n\
self.addEventListener('install', e => {{ e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES)).then(() => self.skipWaiting())); }});\n\
self.addEventListener('activate', e => {{ e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== CACHE).map(k => caches.delete(k)))).then(() => self.clients.claim())); }});\n\
self.addEventListener('fetch', e => {{\n  if (e.request.method !== 'GET') return;\n  e.respondWith(caches.match(e.request, {{ ignoreSearch: true }}).then(r => r || fetch(e.request).then(res => {{\n    if (res.ok && new URL(e.request.url).origin === location.origin) {{ const c = res.clone(); caches.open(CACHE).then(x => x.put(e.request, c)); }}\n    return res;\n  }}).catch(() => caches.match('./index.html'))));\n}});\n",
        h, serde_json::to_string(&list).unwrap_or_default());
    w("sw.js", &sw)?;
    println!("PWA: manifest.webmanifest, sw.js y {} en {}", if png { "iconos PNG" } else { "icon.svg" }, dir.display());
    Ok(())
}

// ---- servidor web estático ----

fn pct(s: &str) -> String {
    let b = s.as_bytes(); let mut o = Vec::with_capacity(b.len()); let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() { if let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(v); i += 3; continue; } }
        o.push(b[i]); i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

fn handle(mut s: std::net::TcpStream, root: &Path) {
    use std::io::{Read, Write};
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let mut buf = vec![0u8; 16384]; let mut n = 0;
    loop {
        match s.read(&mut buf[n..]) { Ok(0) | Err(_) => break, Ok(k) => { n += k; if buf[..n].windows(4).any(|w| w == b"\r\n\r\n") || n == buf.len() { break; } } }
    }
    let req = String::from_utf8_lossy(&buf[..n]).into_owned();
    let mut lines = req.lines();
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let (method, target) = (first.next().unwrap_or(""), first.next().unwrap_or("/"));
    let range = lines.find_map(|l| l.to_lowercase().strip_prefix("range: bytes=").map(|r| r.trim().to_string()));
    let send = |s: &mut std::net::TcpStream, code: &str, ct: &str, extra: &str, body: &[u8], head: bool| {
        let h = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nAccept-Ranges: bytes\r\nConnection: close\r\n{}\r\n", code, ct, body.len(), extra);
        let _ = s.write_all(h.as_bytes()); if !head { let _ = s.write_all(body); }
    };
    if method != "GET" && method != "HEAD" { send(&mut s, "405 Method Not Allowed", "text/plain", "", b"405", false); return; }
    let head = method == "HEAD";
    let path = pct(target.split(['?', '#']).next().unwrap_or("/"));
    let mut rel: PathBuf = PathBuf::new();
    for part in path.split('/') { if part.is_empty() || part == "." { continue; } if part == ".." || part.contains('\\') || part.contains(':') { send(&mut s, "403 Forbidden", "text/plain", "", b"403", head); return; } rel.push(part); }
    let mut full = root.join(&rel);
    if full.is_dir() {
        let idx = full.join("index.html");
        if idx.is_file() { full = idx; } else {
            let first_html = std::fs::read_dir(&full).ok().and_then(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).find(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("html") | Some("htm"))));
            match first_html { Some(p) => full = p, None => { send(&mut s, "404 Not Found", "text/plain", "", b"404", head); return; } }
        }
    }
    match std::fs::read(&full) {
        Ok(b) => {
            let ct = mime(&full.to_string_lossy());
            if let Some(r) = range {
                let (a, z) = r.split_once('-').unwrap_or((&r, ""));
                let len = b.len(); let a: usize = a.parse().unwrap_or(0); let z: usize = z.parse().unwrap_or(len.saturating_sub(1)).min(len.saturating_sub(1));
                if a <= z && a < len { send(&mut s, "206 Partial Content", ct, &format!("Content-Range: bytes {}-{}/{}\r\n", a, z, len), &b[a..=z], head); return; }
            }
            send(&mut s, "200 OK", ct, "", &b, head);
        }
        Err(_) => send(&mut s, "404 Not Found", "text/plain; charset=utf-8", "", format!("404: {}", path).as_bytes(), head),
    }
}

/// Sirve `dir` por HTTP hasta que se cierre el programa (Ctrl+C). Si el puerto está ocupado prueba con los siguientes.
pub fn serve(dir: &Path, o: &Opts) -> ! {
    let mut port = o.port; let mut tries = 0;
    let l = loop {
        match std::net::TcpListener::bind((o.host.as_str(), port)) {
            Ok(l) => break l,
            Err(e) => { tries += 1; if tries > 20 { eprintln!("No puedo abrir el puerto {}: {}", o.port, e); std::process::exit(1); } port += 1; }
        }
    };
    let shown = if o.host == "0.0.0.0" || o.host == "127.0.0.1" { "localhost".to_string() } else { o.host.clone() };
    let url = format!("http://{}:{}/", shown, port);
    println!("Sirviendo {} en {}  (Ctrl+C para parar)", dir.display(), url);
    if o.host == "0.0.0.0" { println!("Visible en tu red: usa la IP de este equipo en lugar de localhost."); }
    if o.open {
        #[cfg(windows)] { let _ = std::process::Command::new("cmd").args(["/C", "start", "", &url]).spawn(); }
        #[cfg(target_os = "macos")] { let _ = std::process::Command::new("open").arg(&url).spawn(); }
        #[cfg(all(unix, not(target_os = "macos")))] { let _ = std::process::Command::new("xdg-open").arg(&url).spawn(); }
    }
    let root = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    for c in l.incoming().flatten() { let r = root.clone(); std::thread::spawn(move || handle(c, &r)); }
    std::process::exit(0)
}
