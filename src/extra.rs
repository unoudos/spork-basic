//! `hash` (SHA-256, MD5, CRC32) y `zip`: funciones nativas de `lib/datos/hash.sb` y `lib/datos/zip.sb`.
use crate::interp::Value;
use std::rc::Rc;

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{:02x}", x)).collect() }

/// Relleno común de SHA-256 y MD5: un 1, ceros y la longitud en bits (64 bits).
fn pad(d: &[u8], big: bool) -> Vec<u8> {
    let mut m = d.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 { m.push(0); }
    let bits = (d.len() as u64).wrapping_mul(8);
    m.extend_from_slice(&if big { bits.to_be_bytes() } else { bits.to_le_bytes() });
    m
}

fn sha256(d: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    for block in pad(d, true).chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]); }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let [a, b, c, dd, e, f, g, hh] = v;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = hh.wrapping_add(s1).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            v = [t1.wrapping_add(t2), a, b, c, dd.wrapping_add(t1), e, f, g];
        }
        for i in 0..8 { h[i] = h[i].wrapping_add(v[i]); }
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

fn md5(d: &[u8]) -> String {
    const S: [u32; 16] = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21];
    let mut h: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
    for block in pad(d, false).chunks_exact(64) {
        let [mut a, mut b, mut c, mut e] = h;
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & e), i),
                1 => ((e & b) | (!e & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ e, (3 * i + 5) % 16),
                _ => (c ^ (b | !e), (7 * i) % 16),
            };
            let m = u32::from_le_bytes([block[4 * g], block[4 * g + 1], block[4 * g + 2], block[4 * g + 3]]);
            let k = ((((i + 1) as f64).sin().abs()) * 4294967296.0) as u32;
            let t = a.wrapping_add(f).wrapping_add(k).wrapping_add(m).rotate_left(S[(i / 16) * 4 + i % 4]);
            a = e;
            e = c;
            c = b;
            b = b.wrapping_add(t);
        }
        h = [h[0].wrapping_add(a), h[1].wrapping_add(b), h[2].wrapping_add(c), h[3].wrapping_add(e)];
    }
    h.iter().map(|x| hex(&x.to_le_bytes())).collect()
}

fn crc32(d: &[u8]) -> String {
    let mut c = 0xffff_ffffu32;
    for &b in d {
        c ^= b as u32;
        for _ in 0..8 { c = if c & 1 == 1 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 }; }
    }
    format!("{:08x}", !c)
}

fn text(s: String) -> Value { Value::Str(Rc::new(s)) }

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    let read = |p: &str| std::fs::read(p).map_err(|e| format!("no puedo leer '{}': {}", p, e));
    Ok(match (name, a) {
        ("hash.sha256", [Str(s)]) => text(sha256(s.as_bytes())),
        ("hash.md5", [Str(s)]) => text(md5(s.as_bytes())),
        ("hash.crc32", [Str(s)]) => text(crc32(s.as_bytes())),
        ("hash.sha256_archivo", [Str(p)]) => text(sha256(&read(p)?)),
        ("hash.md5_archivo", [Str(p)]) => text(md5(&read(p)?)),
        ("hash.crc32_archivo", [Str(p)]) => text(crc32(&read(p)?)),
        _ if name.starts_with("zip.") => return zips::call(name, a),
        _ => return Err("llamada a función nativa no válida".into()),
    })
}

#[cfg(target_arch = "wasm32")]
mod zips {
    pub fn call(_: &str, _: &[crate::interp::Value]) -> Result<crate::interp::Value, String> { Err("zip no está disponible en WebAssembly".into()) }
}

#[cfg(not(target_arch = "wasm32"))]
mod zips {
    use crate::interp::Value;
    use std::fs::File;
    use std::io::{Read, Write};
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use zip::write::SimpleFileOptions;

    fn err<E: std::fmt::Display>(what: &str, p: &Path, e: E) -> String { format!("zip: no puedo {} '{}': {}", what, p.display(), e) }

    fn open(p: &str) -> Result<zip::ZipArchive<File>, String> {
        let f = File::open(p).map_err(|e| err("abrir", Path::new(p), e))?;
        zip::ZipArchive::new(f).map_err(|e| err("leer", Path::new(p), e))
    }

    /// Fecha de modificación en hora local, como la guarda el formato zip (desde 1980, de 2 en 2 segundos).
    fn stamp(p: &Path) -> Option<zip::DateTime> {
        use chrono::{Datelike, Timelike};
        let t: chrono::DateTime<chrono::Local> = std::fs::metadata(p).ok()?.modified().ok()?.into();
        zip::DateTime::from_date_and_time(u16::try_from(t.year()).ok()?, t.month() as u8, t.day() as u8, t.hour() as u8, t.minute() as u8, t.second() as u8).ok()
    }

    fn system_time(d: zip::DateTime) -> Option<std::time::SystemTime> {
        use chrono::TimeZone;
        chrono::Local.with_ymd_and_hms(d.year() as i32, d.month() as u32, d.day() as u32, d.hour() as u32, d.minute() as u32, d.second() as u32).earliest().map(Into::into)
    }

    /// (ruta en disco, nombre dentro del zip); las carpetas entran enteras.
    fn walk(path: &Path, name: String, out: &mut Vec<(PathBuf, String)>) -> Result<(), String> {
        let meta = std::fs::metadata(path).map_err(|e| err("leer", path, e))?;
        if !meta.is_dir() { out.push((path.to_path_buf(), name)); return Ok(()); }
        let mut kids: Vec<_> = std::fs::read_dir(path).map_err(|e| err("listar", path, e))?.filter_map(|e| e.ok()).collect();
        kids.sort_by_key(|e| e.file_name());
        for k in kids {
            // los enlaces a carpetas no se siguen: podrían formar un bucle
            if k.file_type().is_ok_and(|t| t.is_symlink()) && k.path().is_dir() { continue; }
            let n = k.file_name().to_string_lossy().into_owned();
            walk(&k.path(), if name.is_empty() { n } else { format!("{}/{}", name, n) }, out)?;
        }
        Ok(())
    }

    fn create(dest: &str, sources: &[Value]) -> Result<i64, String> {
        let mut files = Vec::new();
        for s in sources {
            let Value::Str(s) = s else { return Err("zip.crear: la lista debe ser de rutas".into()) };
            let p = Path::new(s.as_str());
            let real = p.canonicalize().map_err(|e| err("leer", p, e))?;
            let name = real.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            walk(p, name, &mut files)?;
        }
        let d = Path::new(dest);
        // si el .zip queda dentro de lo que se comprime, no se mete a sí mismo
        if let Ok(own) = d.canonicalize() { files.retain(|(p, _)| p.canonicalize().map_or(true, |p| p != own)); }
        let mut z = zip::ZipWriter::new(File::create(d).map_err(|e| err("crear", d, e))?);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(true);
        for (path, name) in &files {
            let opts = match stamp(path) { Some(t) => opts.last_modified_time(t), None => opts };
            z.start_file(name.as_str(), opts).map_err(|e| err("añadir", path, e))?;
            let mut f = File::open(path).map_err(|e| err("leer", path, e))?;
            std::io::copy(&mut f, &mut z).map_err(|e| err("añadir", path, e))?;
        }
        z.finish().map_err(|e| err("cerrar", d, e))?.flush().map_err(|e| err("cerrar", d, e))?;
        Ok(files.len() as i64)
    }

    fn extract(src: &str, dir: &str) -> Result<i64, String> {
        let mut z = open(src)?;
        let base = Path::new(dir);
        std::fs::create_dir_all(base).map_err(|e| err("crear", base, e))?;
        let mut n = 0;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|e| err("leer", Path::new(src), e))?;
            // nombres como `../x` o `/etc/x` se rechazan: nada se escribe fuera de la carpeta
            let Some(rel) = f.enclosed_name() else { return Err(format!("zip: nombre no seguro dentro del archivo: '{}'", f.name())) };
            let out = base.join(rel);
            if f.is_dir() { std::fs::create_dir_all(&out).map_err(|e| err("crear", &out, e))?; continue; }
            if let Some(p) = out.parent() { std::fs::create_dir_all(p).map_err(|e| err("crear", p, e))?; }
            let mut o = File::create(&out).map_err(|e| err("crear", &out, e))?;
            std::io::copy(&mut f, &mut o).map_err(|e| err("escribir", &out, e))?;
            // recupera la fecha del archivo; si el sistema no deja, se queda con la de ahora
            if let Some(t) = f.last_modified().and_then(system_time) { let _ = o.set_modified(t); }
            n += 1;
        }
        Ok(n)
    }

    pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
        use Value::*;
        Ok(match (name, a) {
            ("zip.crear", [Str(d), Arr(s)]) => Int(create(d, s)?),
            ("zip.extraer", [Str(s), Str(d)]) => Int(extract(s, d)?),
            ("zip.lista", [Str(s)]) => {
                let mut z = open(s)?;
                let mut v = Vec::new();
                for i in 0..z.len() {
                    let f = z.by_index(i).map_err(|e| err("leer", Path::new(s.as_str()), e))?;
                    if !f.is_dir() { v.push(Str(Rc::new(f.name().to_string()))); }
                }
                Arr(Rc::new(v))
            }
            ("zip.leer", [Str(s), Str(n)]) => {
                let mut z = open(s)?;
                let mut f = z.by_name(n).map_err(|e| err("encontrar", Path::new(n.as_str()), e))?;
                let mut b = Vec::new();
                f.read_to_end(&mut b).map_err(|e| err("leer", Path::new(n.as_str()), e))?;
                Str(Rc::new(String::from_utf8_lossy(&b).into_owned()))
            }
            _ => return Err("llamada a función nativa no válida".into()),
        })
    }
}
