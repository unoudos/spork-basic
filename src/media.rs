//! Fotos, música y vídeo en la ventana: qué extensiones se reconocen y cómo se sirven por HTTP local.
//! Se atiende `Range`, que el reproductor necesita para saltar dentro de un vídeo o una canción.
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Archivos que el programa ha abierto: solo estos se sirven en `/media/<n>`.
static ABIERTOS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn ext(p: &Path) -> String { p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase() }

fn tipo(p: &Path) -> Option<&'static str> {
    Some(match ext(p).as_str() {
        "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp",
        "bmp" => "image/bmp", "svg" => "image/svg+xml",
        "mp3" => "audio/mpeg", "wav" => "audio/wav", "ogg" | "opus" => "audio/ogg", "m4a" => "audio/mp4",
        "aac" => "audio/aac", "flac" => "audio/flac",
        "mp4" | "m4v" => "video/mp4", "webm" => "video/webm", "ogv" => "video/ogg", "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        _ => return None,
    })
}

/// ¿Es una foto, una canción o un vídeo que se puede abrir en la ventana?
pub fn es_medio(ruta: &str) -> bool { tipo(Path::new(ruta)).is_some() }

/// Apunta el archivo y devuelve su número.
pub fn registrar(p: PathBuf) -> usize {
    let mut v = ABIERTOS.lock().unwrap();
    if let Some(i) = v.iter().position(|x| *x == p) { return i; }
    v.push(p);
    v.len() - 1
}

pub fn archivo(n: usize) -> Option<PathBuf> { ABIERTOS.lock().unwrap().get(n).cloned() }

/// `bytes=a-b`, `bytes=a-` o `bytes=-n` -> (primero, último), dentro de `0..len`.
fn rango(req: &str, len: u64) -> Option<(u64, u64)> {
    let l = req.lines().find(|l| l.to_ascii_lowercase().starts_with("range:"))?;
    let (a, b) = l.split_once('=')?.1.trim().split_once('-')?;
    if len == 0 { return None; }
    let (ini, fin) = if a.is_empty() {
        (len.saturating_sub(b.parse().ok()?), len - 1)
    } else {
        (a.parse().ok()?, if b.is_empty() { len - 1 } else { b.parse::<u64>().ok()?.min(len - 1) })
    };
    (ini <= fin && ini < len).then_some((ini, fin))
}

/// Contesta con el archivo (entero o el trozo pedido), leyéndolo poco a poco.
pub fn enviar(s: &mut TcpStream, req: &str, file: &Path) {
    let abierto = std::fs::File::open(file).and_then(|f| f.metadata().map(|m| (f, m)));
    let Some((mut f, len)) = abierto.ok().filter(|(_, m)| m.is_file()).map(|(f, m)| (f, m.len())) else {
        let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let (estado, ini, n, extra) = match rango(req, len) {
        Some((a, b)) => ("206 Partial Content", a, b - a + 1, format!("Content-Range: bytes {}-{}/{}\r\n", a, b, len)),
        None => ("200 OK", 0, len, String::new()),
    };
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{}Accept-Ranges: bytes\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        estado, tipo(file).unwrap_or("application/octet-stream"), n, extra
    );
    if s.write_all(head.as_bytes()).is_err() || f.seek(SeekFrom::Start(ini)).is_err() { return; }
    let _ = std::io::copy(&mut f.take(n), s);
}

#[cfg(test)]
mod tests {
    #[test]
    fn rangos() {
        let r = |v: &str| super::rango(&format!("GET / HTTP/1.1\r\nRange: {}\r\n", v), 100);
        assert_eq!(r("bytes=0-"), Some((0, 99)));
        assert_eq!(r("bytes=10-19"), Some((10, 19)));
        assert_eq!(r("bytes=-5"), Some((95, 99)));
        assert_eq!(r("bytes=90-500"), Some((90, 99)));
        assert_eq!(r("bytes=200-"), None);
    }
}
