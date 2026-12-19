//! Decodificador SSTV en Rust: el mismo algoritmo que example/sstv/dsp.sb, para comparar.
//!   nativo:  rustc -C opt-level=3 -C codegen-units=1 -C panic=abort --edition 2021 sstv.rs
//!   wasm:    rustc -C opt-level=3 -C codegen-units=1 -C panic=abort --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib sstv.rs
//! Uso nativo: sstv audio.f64 [filas.bin]   (audio: muestras f64 a 48000 Hz)
//! No incluye el modo manual ni los textos de registro.
#![allow(dead_code)]

const SIN: f64 = -1000000000.0;
const DOS_PI: f64 = 6.283185307179586;
const WP: f64 = 0.004;
const TOLP: f64 = 0.005;
const RING: usize = 524288;
const MASK: usize = RING - 1;

#[derive(Clone, Copy)]
pub struct Modo { vis: usize, w: usize, h: usize, tipo: u8, sync: f64, scan: f64, linea: f64, off: [f64; 4], first: f64, fin: f64, ini: f64 }

fn modos() -> Vec<Modo> {
    let mut v = Vec::new();
    let rgb = |vis, t: f64, scott: bool| {
        let (sync, pre) = if scott { (0.009, 0.0015) } else { (0.004862, 0.000572) };
        let sep = pre;
        let g = sync + pre;
        let b = g + t + sep;
        let r = b + t + sep;
        let (mut off, mut linea, mut first) = ([r, g, b, 0.0], sync + pre + 3.0 * t + 3.0 * sep, 0.0);
        if scott {
            off = [sync + pre, 0.0 - (2.0 * t + sep), 0.0 - t, 0.0];
            linea = sync + pre + 3.0 * t + 2.0 * sep;
            first = 2.0 * t + 2.0 * sep;
        }
        Modo { vis, w: 320, h: 256, tipo: 0, sync, scan: t, linea, off, first, fin: off[0].max(off[1].max(off[2])) + t, ini: 0.0f64.min(off[0].min(off[1].min(off[2]))) }
    };
    let pd = |vis, w, h, t: f64| {
        let (sync, pre) = (0.02, 0.00208);
        let o = sync + pre;
        Modo { vis, w, h, tipo: 1, sync, scan: t, linea: sync + pre + 4.0 * t, off: [o, o + t, o + 2.0 * t, o + 3.0 * t], first: 0.0, fin: o + 4.0 * t, ini: 0.0 }
    };
    v.push(rgb(44, 0.146432, false));
    v.push(rgb(40, 0.073216, false));
    v.push(rgb(60, 0.13824, true));
    v.push(rgb(56, 0.088064, true));
    v.push(rgb(76, 0.3456, true));
    v.push(Modo { vis: 8, w: 320, h: 240, tipo: 2, sync: 0.009, scan: 0.088, linea: 0.15, off: [0.012, 0.0, 0.0, 0.0], first: 0.0, fin: 0.15, ini: 0.0 });
    v.push(pd(93, 320, 256, 0.09152));
    v.push(pd(99, 320, 256, 0.17024));
    v.push(pd(95, 640, 496, 0.1216));
    v.push(pd(98, 512, 400, 0.195584));
    v.push(pd(96, 640, 496, 0.18304));
    v.push(pd(97, 640, 496, 0.24448));
    v.push(pd(94, 800, 616, 0.2288));
    v
}

pub struct Fm {
    fs: f64, fsd: f64, d: usize, l: usize, cr: f64, ci: f64, pr: f64, pi: f64,
    b1r: Vec<f64>, b1i: Vec<f64>, b2r: Vec<f64>, b2i: Vec<f64>, k: usize,
    s1r: f64, s1i: f64, s2r: f64, s2i: f64, zr0: f64, zi0: f64, ar: f64, ai: f64, ac: usize,
    base: usize, n: usize, re: Box<[f64]>, im: Box<[f64]>, zr: Box<[f64]>, zi: Box<[f64]>,
}

impl Fm {
    fn new(fs: f64) -> Fm {
        let d = ((fs / 24000.0).round() as usize).max(1);
        let l = ((fs / 3200.0).round() as usize).max(3);
        let w0 = DOS_PI * 1900.0 / fs;
        let ring = || vec![0.0; RING].into_boxed_slice();
        let v = || vec![0.0; l];
        Fm { fs, fsd: fs / d as f64, d, l, cr: w0.cos(), ci: 0.0 - w0.sin(), pr: 1.0, pi: 0.0, b1r: v(), b1i: v(), b2r: v(), b2i: v(), k: 0,
             s1r: 0.0, s1i: 0.0, s2r: 0.0, s2i: 0.0, zr0: 0.0, zi0: 0.0, ar: 0.0, ai: 0.0, ac: 0, base: 0, n: 0, re: ring(), im: ring(), zr: ring(), zi: ring() }
    }

    pub fn push(&mut self, x: &[f64]) {
        let (cr, ci, lon, d) = (self.cr, self.ci, self.l, self.d);
        let (mut pr, mut pi, mut k, mut s1r, mut s1i, mut s2r, mut s2i, mut ar, mut ai, mut zr0, mut zi0, mut ac) =
            (self.pr, self.pi, self.k, self.s1r, self.s1i, self.s2r, self.s2i, self.ar, self.ai, self.zr0, self.zi0, self.ac);
        let mut w = self.n & MASK;
        for &v in x {
            let mr = v * pr;
            let mi = v * pi;
            let nr = pr * cr - pi * ci;
            pi = pr * ci + pi * cr;
            pr = nr;
            s1r += mr - self.b1r[k]; self.b1r[k] = mr; s1i += mi - self.b1i[k]; self.b1i[k] = mi;
            s2r += s1r - self.b2r[k]; self.b2r[k] = s1r; s2i += s1i - self.b2i[k]; self.b2i[k] = s1i;
            k += 1;
            if k == lon { k = 0 }
            ar += s2r * zr0 + s2i * zi0;
            ai += s2i * zr0 - s2r * zi0;
            zr0 = s2r;
            zi0 = s2i;
            ac += 1;
            if ac == d {
                self.re[w & MASK] = ar; self.im[w & MASK] = ai; self.zr[w & MASK] = s2r; self.zi[w & MASK] = s2i;
                w = (w + 1) & MASK;
                self.n += 1;
                ar = 0.0; ai = 0.0; ac = 0;
            }
        }
        let m = (pr * pr + pi * pi).sqrt();
        self.pr = pr / m; self.pi = pi / m; self.k = k;
        self.s1r = s1r; self.s1i = s1i; self.s2r = s2r; self.s2i = s2i; self.ar = ar; self.ai = ai; self.zr0 = zr0; self.zi0 = zi0; self.ac = ac;
    }

    fn drop_before(&mut self, idx: f64) {
        let d = idx.floor() as i64 - self.base as i64;
        if d < 60000 { return }
        self.base = self.n.min(self.base + d as usize);
    }

    fn now(&self) -> f64 { self.n as f64 / self.fsd }

    fn rango(&self, i0: f64, i1: f64) -> Option<(usize, usize)> {
        let a = i0.round() as i64 - self.base as i64;
        let mut b = i1.round() as i64 - self.base as i64;
        if b <= a { b = a + 1 }
        if a < 0 || b > (self.n - self.base) as i64 { return None }
        Some((a as usize, b as usize))
    }

    fn frec(&self, t0: f64, t1: f64) -> f64 {
        let Some((a, b)) = self.rango(t0 * self.fsd, t1 * self.fsd) else { return SIN };
        let (mut sr, mut si) = (0.0, 0.0);
        for i in a..b { let k = (self.base + i) & MASK; sr += self.re[k]; si += self.im[k]; }
        if sr == 0.0 && si == 0.0 { return SIN }
        1900.0 + si.atan2(sr) * self.fs / DOS_PI
    }

    fn rho(&self, t0: f64, t1: f64) -> f64 {
        let Some((a, b)) = self.rango(t0 * self.fsd, t1 * self.fsd) else { return SIN };
        let kk = DOS_PI * 700.0 / self.fsd;
        let (mut sr, mut si, mut pw) = (0.0, 0.0, 0.0);
        let mut c = (kk * (self.base + a) as f64).cos();
        let mut sn = (kk * (self.base + a) as f64).sin();
        let (dc, ds) = (kk.cos(), kk.sin());
        for i in a..b {
            let k = (self.base + i) & MASK;
            let xr = self.zr[k];
            let xi = self.zi[k];
            sr += xr * c - xi * sn;
            si += xr * sn + xi * c;
            pw += xr * xr + xi * xi;
            let nc = c * dc - sn * ds;
            sn = c * ds + sn * dc;
            c = nc;
        }
        if pw == 0.0 { return SIN }
        (sr * sr + si * si) / ((b - a) as f64 * pw)
    }
}

#[derive(Clone, Copy)]
struct Pulso { t: f64, ancho: f64 }

#[derive(PartialEq)]
enum Estado { Buscar, Imagen }

pub struct Dec {
    modos: Vec<Modo>, orden: Vec<usize>, pub fm: Fm, estado: Estado, modo: usize, scan_t: f64, esperado: f64, fila: usize, fallos: u32, tol: f64,
    r36y: Vec<f64>, r36cr: Vec<f64>, pulsos: Vec<Pulso>, r_ini: f64, r_fin: f64, pulso_t: f64, ult_aviso: f64,
    /// filas decodificadas: número de fila y sus píxeles RGB
    pub filas: Vec<(usize, Vec<u8>)>,
    pub completas: u32,
}

fn val(f: f64) -> f64 { 0.0f64.max(255.0f64.min((f - 1500.0) / 800.0 * 255.0)) }
fn byte(v: f64) -> u8 { 0.0f64.max(255.0f64.min(v)).round() as u8 }
fn ycc(y: &[f64], cr: &[f64], cb: &[f64], w: usize) -> Vec<u8> {
    let mut px = Vec::with_capacity(w * 3);
    for x in 0..w {
        let c1 = if cr.is_empty() { 0.0 } else { cr[(cr.len() - 1).min(x * cr.len() / w)] - 128.0 };
        let c2 = if cb.is_empty() { 0.0 } else { cb[(cb.len() - 1).min(x * cb.len() / w)] - 128.0 };
        px.push(byte(y[x] + 1.402 * c1));
        px.push(byte(y[x] - 0.344136 * c2 - 0.714136 * c1));
        px.push(byte(y[x] + 1.772 * c2));
    }
    px
}

impl Dec {
    pub fn new(fs: f64) -> Dec {
        let m = modos();
        let mut orden: Vec<usize> = (0..m.len()).collect();
        orden.sort_by(|&a, &b| m[a].linea.total_cmp(&m[b].linea));
        Dec { modos: m, orden, fm: Fm::new(fs), estado: Estado::Buscar, modo: 0, scan_t: 0.0, esperado: 0.0, fila: 0, fallos: 0, tol: 0.02,
              r36y: vec![], r36cr: vec![], pulsos: vec![], r_ini: -1.0, r_fin: -1.0, pulso_t: 0.0, ult_aviso: -10.0, filas: vec![], completas: 0 }
    }

    fn canal(&self, t0: f64, t: f64, w: usize) -> Vec<f64> {
        let paso = t / w as f64;
        (0..w).map(|j| val(self.fm.frec(t0 + j as f64 * paso, t0 + (j + 1) as f64 * paso))).collect()
    }

    fn emite(&mut self, y: i64, px: Vec<u8>) {
        if y >= 0 && (y as usize) < self.modos[self.modo].h { self.filas.push((y as usize, px)); }
    }

    fn busca_sync(&self, esp: f64, tol: f64, sync_t: f64) -> f64 {
        let ws = 0.0024f64.max(0.008f64.min(0.5 * sync_t));
        let (mut ini, mut fin, mut m_ini, mut m_fin, mut m_len) = (SIN, SIN, SIN, SIN, -1.0);
        let mut a = esp - tol - 0.3 * ws;
        let a1 = esp + tol + sync_t - 0.7 * ws;
        while a <= a1 {
            if self.fm.rho(a, a + ws) > 0.25 {
                if ini == SIN { ini = a }
                fin = a;
            } else {
                if ini != SIN && fin - ini > m_len { m_len = fin - ini; m_ini = ini; m_fin = fin; }
                ini = SIN;
            }
            a += 0.0002;
        }
        if ini != SIN && fin - ini > m_len { m_len = fin - ini; m_ini = ini; m_fin = fin; }
        if m_ini == SIN || m_len < 0.55 * sync_t { return SIN }
        m_fin + 0.5 * ws - sync_t
    }

    fn empieza(&mut self, m: usize, t0: f64, tol: f64) {
        self.modo = m; self.esperado = t0; self.fila = 0; self.fallos = 0; self.tol = tol;
        self.r36y.clear(); self.r36cr.clear(); self.pulsos.clear(); self.r_ini = -1.0;
        self.estado = Estado::Imagen;
    }

    fn rastrea_pulsos(&mut self) {
        let now = self.fm.now();
        if self.pulso_t < now - 6.0 { self.pulso_t = now - 6.0 }
        let mut a = self.pulso_t;
        while a + WP <= now - 0.03 {
            if self.fm.rho(a, a + WP) > 0.25 {
                if self.r_ini < 0.0 { self.r_ini = a }
                self.r_fin = a;
            } else if self.r_ini >= 0.0 {
                let ancho = self.r_fin - self.r_ini;
                if ancho >= 0.0035 && ancho <= 0.03 { self.pulsos.push(Pulso { t: self.r_fin + 0.5 * WP, ancho }) }
                self.r_ini = -1.0;
            }
            a += 0.0005;
        }
        self.pulso_t = a;
        if self.pulsos.len() > 80 { let n = self.pulsos.len() - 80; self.pulsos.drain(..n); }
    }

    fn busca_pulso(&self, t: f64, st: f64) -> Option<usize> {
        for i in (0..self.pulsos.len()).rev() {
            let p = self.pulsos[i];
            if p.t < t - TOLP { break }
            if (p.t - t).abs() <= TOLP && (p.ancho - st).abs() <= 0.35 * st + 0.0006 { return Some(i) }
        }
        None
    }

    fn cadencia(&mut self) -> bool {
        let n = self.pulsos.len() as i64;
        let mut i = n - 1;
        while i >= 3 && i >= n - 12 {
            let p3 = self.pulsos[i as usize];
            for k in 0..self.orden.len() {
                let m = self.orden[k];
                let (sync, linea) = (self.modos[m].sync, self.modos[m].linea);
                if (p3.ancho - sync).abs() > 0.35 * sync + 0.0006 { continue }
                let Some(p2) = self.busca_pulso(p3.t - linea, sync) else { continue };
                let Some(p1) = self.busca_pulso(self.pulsos[p2].t - linea, sync) else { continue };
                let Some(p0) = self.busca_pulso(self.pulsos[p1].t - linea, sync) else { continue };
                let t0 = self.pulsos[p0].t - sync;
                self.scan_t = t0 + 0.01;
                self.empieza(m, t0, 0.004);
                return true;
            }
            i -= 1;
        }
        false
    }

    fn paso_buscar(&mut self) -> bool {
        self.rastrea_pulsos();
        while self.scan_t + 0.32 <= self.fm.now() {
            let p = self.scan_t;
            self.scan_t += 0.004;
            if !(self.fm.rho(p + 0.010, p + 0.020) > 0.35) { continue }
            let fl = self.fm.frec(p - 0.15, p - 0.012);
            if !(fl > 1830.0 && fl < 1970.0) { continue }
            let mut s = p;
            let mut a = p - 0.02;
            while a <= p + 0.03 {
                if self.fm.rho(a, a + 0.004) > 0.25 { s = a + 0.002; break }
                a += 0.0005;
            }
            let (mut bits, mut peso, mut unos, mut ok) = (0usize, 1usize, 0usize, true);
            for k in 0..8 {
                let fb = self.fm.frec(s + 0.03 * (k + 1) as f64 + 0.006, s + 0.03 * (k + 2) as f64 - 0.006);
                if fb < 1020.0 || fb > 1380.0 { ok = false; break }
                let bit = if fb < 1200.0 { 1 } else { 0 };
                if k < 7 { bits += bit * peso; peso *= 2; }
                unos += bit;
            }
            if !ok || unos % 2 != 0 {
                if s - self.ult_aviso > 1.0 { self.ult_aviso = s }
                continue;
            }
            if !(self.fm.rho(s + 0.276, s + 0.294) > 0.35) { continue }
            let Some(m) = self.modos.iter().position(|x| x.vis == bits) else { self.scan_t = s + 0.3; continue };
            self.scan_t = s + 0.3;
            let first = self.modos[m].first;
            self.empieza(m, s + 0.3 + first, 0.03);
            return true;
        }
        if self.cadencia() { return true }
        let idx = (self.scan_t.min(self.fm.now()) - 4.0) * self.fm.fsd;
        self.fm.drop_before(idx);
        false
    }

    fn decodifica(&mut self, ts: f64) {
        let m = self.modos[self.modo];
        let w = m.w;
        if m.tipo == 0 {
            let r = self.canal(ts + m.off[0], m.scan, w);
            let g = self.canal(ts + m.off[1], m.scan, w);
            let b = self.canal(ts + m.off[2], m.scan, w);
            let mut px = Vec::with_capacity(w * 3);
            for x in 0..w { px.push(byte(r[x])); px.push(byte(g[x])); px.push(byte(b[x])); }
            self.emite(self.fila as i64, px);
            self.fila += 1;
        } else if m.tipo == 1 {
            let ye = self.canal(ts + m.off[0], m.scan, w);
            let ry = self.canal(ts + m.off[1], m.scan, w);
            let by = self.canal(ts + m.off[2], m.scan, w);
            let yo = self.canal(ts + m.off[3], m.scan, w);
            self.emite(self.fila as i64, ycc(&ye, &ry, &by, w));
            self.emite(self.fila as i64 + 1, ycc(&yo, &ry, &by, w));
            self.fila += 2;
        } else {
            let y = self.canal(ts + 0.012, 0.088, 320);
            let fsep = self.fm.frec(ts + 0.1007, ts + 0.1038);
            let c = self.canal(ts + 0.106, 0.044, 160);
            let mut par = self.fila % 2 == 0;
            if fsep != SIN { par = fsep < 1900.0 }
            if par {
                let px = ycc(&y, &c, &[], 320);
                self.emite(self.fila as i64, px);
                self.r36y = y;
                self.r36cr = c;
            } else {
                if !self.r36y.is_empty() {
                    let px = ycc(&self.r36y, &self.r36cr, &c, 320);
                    self.emite(self.fila as i64 - 1, px);
                }
                let px = ycc(&y, &self.r36cr, &c, 320);
                self.emite(self.fila as i64, px);
            }
            self.fila += 1;
        }
    }

    fn termina(&mut self) {
        self.estado = Estado::Buscar;
        self.scan_t = self.scan_t.max(self.esperado);
        self.pulso_t = self.pulso_t.max(self.esperado);
        self.r_ini = -1.0;
    }

    fn paso_imagen(&mut self) -> bool {
        let m = self.modos[self.modo];
        if self.fm.now() < self.esperado + self.tol + m.fin + 0.003 { return false }
        let mut ts = self.busca_sync(self.esperado, self.tol, m.sync);
        if ts == SIN { self.fallos += 1; ts = self.esperado } else { self.fallos = 0 }
        if self.fallos > 40 { self.termina(); return true }
        self.decodifica(ts);
        self.esperado = ts + m.linea;
        self.tol = if self.fallos > 0 { (0.006 + 0.002 * self.fallos as f64).min(0.05) } else { 0.006 };
        if self.fila >= m.h { self.completas += 1; self.termina(); return true }
        let idx = (self.esperado + m.ini - 0.03) * self.fm.fsd;
        self.fm.drop_before(idx);
        true
    }

    /// bloques de hasta 65536 muestras
    pub fn bloque(&mut self, x: &[f64]) {
        for t in x.chunks(65536) {
            self.fm.push(t);
            loop {
                let seguir = match self.estado { Estado::Imagen => self.paso_imagen(), Estado::Buscar => self.paso_buscar() };
                if !seguir { break }
            }
        }
    }
}

// ── Interfaz para wasm (sin wasm-bindgen) ───────────────────────────────
#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    #[no_mangle] pub extern "C" fn sstv_buffer(n: usize) -> *mut f64 { Box::leak(vec![0.0f64; n].into_boxed_slice()).as_mut_ptr() }
    #[no_mangle] pub extern "C" fn sstv_new(fs: f64) -> *mut Dec { Box::into_raw(Box::new(Dec::new(fs))) }
    #[no_mangle] pub unsafe extern "C" fn sstv_free(d: *mut Dec) { drop(Box::from_raw(d)) }
    #[no_mangle] pub unsafe extern "C" fn sstv_block(d: *mut Dec, p: *const f64, n: usize) { (*d).bloque(std::slice::from_raw_parts(p, n)) }
    #[no_mangle] pub unsafe extern "C" fn sstv_fm(d: *mut Dec, p: *const f64, n: usize) { (*d).fm.push(std::slice::from_raw_parts(p, n)) }
    #[no_mangle] pub unsafe extern "C" fn sstv_rows(d: *mut Dec) -> usize { (&(*d).filas).len() }
    #[no_mangle] pub unsafe extern "C" fn sstv_row_y(d: *mut Dec, i: usize) -> usize { (&(*d).filas)[i].0 }
    #[no_mangle] pub unsafe extern "C" fn sstv_row_ptr(d: *mut Dec, i: usize) -> *const u8 { (&(*d).filas)[i].1.as_ptr() }
    #[no_mangle] pub unsafe extern "C" fn sstv_row_len(d: *mut Dec, i: usize) -> usize { (&(*d).filas)[i].1.len() }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use std::time::Instant;
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 2 { eprintln!("uso: sstv audio.f64 [filas.bin]"); return }
    let b = std::fs::read(&a[1]).expect("no puedo leer el audio");
    let x: Vec<f64> = b.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
    let (mut total, mut solo) = (f64::MAX, f64::MAX);
    let mut filas = Vec::new();
    for _ in 0..7 {
        let mut d = Dec::new(48000.0);
        let t = Instant::now();
        for c in x.chunks(4096) { d.bloque(c); }
        total = total.min(t.elapsed().as_secs_f64() * 1000.0);
        let mut fm = Fm::new(48000.0);
        let t = Instant::now();
        for c in x.chunks(4096) { fm.push(c); let i = fm.now() * fm.fsd - 1000.0; fm.drop_before(i); }
        solo = solo.min(t.elapsed().as_secs_f64() * 1000.0);
        std::hint::black_box(&fm.re);
        filas = d.filas;
    }
    println!("total {total:.0} ms | solo fm_push {solo:.0} ms | filas {}", filas.len());
    if let Some(p) = a.get(2) {
        let mut o = Vec::new();
        for (y, px) in filas { o.extend((y as u32).to_le_bytes()); o.extend((px.len() as u32).to_le_bytes()); o.extend(px); }
        std::fs::write(p, o).unwrap();
    }
}
