//! Núcleos acelerados para `@acelera("...")`: el JIT cambia el cuerpo de la función por uno de estos, en Rust
//! y con SIMD. El intérprete y las salidas TS, JS, HTML, Kotlin y Rust compilan el cuerpo en spk, que tiene
//! que dar el mismo resultado.
use super::strs::fail;
use super::Hdr;

fn leer<'a>(h: *const Hdr) -> &'a [f64] {
    unsafe { std::slice::from_raw_parts((*h).data as *const f64, (*h).len as usize) }
}
fn escribir<'a>(h: *mut Hdr) -> &'a mut [f64] {
    unsafe { std::slice::from_raw_parts_mut((*h).data as *mut f64, (*h).len as usize) }
}

/// c += a (n×m) · b (m×p), las tres por filas. Bloques, SIMD y varios núcleos (crate `matrixmultiply`).
pub extern "C" fn rt_acc_matmul(a: *const Hdr, b: *const Hdr, c: *mut Hdr, n: i64, m: i64, p: i64, line: i64) {
    matmul(a, b, c, n, m, p, 0, line)
}

/// Lo mismo con las matrices de `mat`: las dos primeras casillas de cada lista son filas y columnas.
pub extern "C" fn rt_acc_matmul_mat(a: *const Hdr, b: *const Hdr, c: *mut Hdr, n: i64, m: i64, p: i64, line: i64) {
    matmul(a, b, c, n, m, p, 2, line)
}

fn matmul(a: *const Hdr, b: *const Hdr, c: *mut Hdr, n: i64, m: i64, p: i64, ini: usize, line: i64) {
    let cabe = |h: *const Hdr, x: i64, y: i64| x >= 0 && y >= 0 && x.checked_mul(y).map_or(false, |t| t <= unsafe { (*h).len } - ini as i64);
    if !cabe(a, n, m) || !cabe(b, m, p) || !cabe(c, n, p) { return fail(line, "matmul: los tamaños no cuadran con las listas"); }
    if n == 0 || m == 0 || p == 0 { return; }
    let (n, m, p) = (n as usize, m as usize, p as usize);
    // si el destino es una de las entradas, se trabaja sobre copias de las entradas
    let copia_a = if a == c as *const Hdr { Some(leer(a).to_vec()) } else { None };
    let copia_b = if b == c as *const Hdr { Some(leer(b).to_vec()) } else { None };
    let x = copia_a.as_deref().unwrap_or_else(|| leer(a));
    let y = copia_b.as_deref().unwrap_or_else(|| leer(b));
    let (x, y, z) = (&x[ini..], &y[ini..], &mut escribir(c)[ini..]);
    // matrices pequeñas de `mat`: el mismo bucle que en spk, para que no cambien los últimos decimales
    if ini > 0 && n.saturating_mul(m).saturating_mul(p) <= 32 * 32 * 32 {
        for i in 0..n {
            for k in 0..m {
                let v = x[i * m + k];
                for j in 0..p { z[i * p + j] += v * y[k * p + j]; }
            }
        }
        return;
    }
    unsafe {
        matrixmultiply::dgemm(n, m, p, 1.0, x.as_ptr(), m as isize, 1, y.as_ptr(), p as isize, 1,
                              1.0, z.as_mut_ptr(), p as isize, 1);
    }
}

#[inline(always)]
fn raices(a: *const f64, r: *mut f64, n: usize) {
    // con punteros porque `a` y `r` pueden ser la misma lista
    for i in 0..n { unsafe { *r.add(i) = (*a.add(i)).sqrt(); } }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn raices_avx2(a: *const f64, r: *mut f64, n: usize) { raices(a, r, n) }

/// r[i] = sqrt(a[i])
pub extern "C" fn rt_acc_raiz(a: *const Hdr, r: *mut Hdr, line: i64) {
    let n = unsafe { (*a).len };
    if unsafe { (*r).len } < n { return fail(line, "raiz: la lista de destino es más corta"); }
    let (x, z, n) = unsafe { ((*a).data as *const f64, (*r).data as *mut f64, n as usize) };
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") { unsafe { raices_avx2(x, z, n) }; return; }
    raices(x, z, n);
}

#[inline(always)]
fn escalar(a: &[f64], b: &[f64]) -> f64 {
    let mut s = 0.0;
    for i in 0..a.len() { s += a[i] * b[i]; }
    s
}

/// 16 sumas a la vez (4 registros de 4) para no esperar a que termine cada una.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn escalar_avx2(a: &[f64], b: &[f64]) -> f64 {
    use std::arch::x86_64::*;
    let n = a.len().min(b.len());
    let (x, y) = (a.as_ptr(), b.as_ptr());
    let mut s = [_mm256_setzero_pd(); 4];
    let mut i = 0;
    while i + 16 <= n {
        for k in 0..4 { s[k] = _mm256_fmadd_pd(_mm256_loadu_pd(x.add(i + 4 * k)), _mm256_loadu_pd(y.add(i + 4 * k)), s[k]); }
        i += 16;
    }
    let t = _mm256_add_pd(_mm256_add_pd(s[0], s[1]), _mm256_add_pd(s[2], s[3]));
    let mut v = [0.0f64; 4];
    _mm256_storeu_pd(v.as_mut_ptr(), t);
    v[0] + v[1] + v[2] + v[3] + escalar(&a[i..n], &b[i..n])
}

/// producto escalar de dos listas del mismo tamaño
pub extern "C" fn rt_acc_punto(a: *const Hdr, b: *const Hdr, line: i64) -> f64 {
    let (x, y) = (leer(a), leer(b));
    if x.len() != y.len() { return fail(line, "punto: las listas no miden lo mismo"); }
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") { return unsafe { escalar_avx2(x, y) }; }
    escalar(x, y)
}

#[inline(always)]
fn sumas(a: *const f64, b: *const f64, r: *mut f64, n: usize) {
    // con punteros porque `r` puede ser `a` o `b`
    for i in 0..n { unsafe { *r.add(i) = *a.add(i) + *b.add(i); } }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn sumas_avx2(a: *const f64, b: *const f64, r: *mut f64, n: usize) { sumas(a, b, r, n) }

/// r[i] = a[i] + b[i]
pub extern "C" fn rt_acc_suma(a: *const Hdr, b: *const Hdr, r: *mut Hdr, line: i64) {
    let n = unsafe { (*a).len };
    if unsafe { (*b).len } < n || unsafe { (*r).len } < n { return fail(line, "suma: las listas no miden lo mismo"); }
    let (x, y, z, n) = unsafe { ((*a).data as *const f64, (*b).data as *const f64, (*r).data as *mut f64, n as usize) };
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") { unsafe { sumas_avx2(x, y, z, n) }; return; }
    sumas(x, y, z, n);
}

pub fn table() -> Vec<(&'static str, *const u8, &'static str, &'static str)> {
    vec![
        ("rt_acc_matmul", rt_acc_matmul as *const u8, "iiiiiii", ""),
        ("rt_acc_matmul_mat", rt_acc_matmul_mat as *const u8, "iiiiiii", ""),
        ("rt_acc_punto", rt_acc_punto as *const u8, "iii", "f"),
        ("rt_acc_suma", rt_acc_suma as *const u8, "iiii", ""),
        ("rt_acc_raiz", rt_acc_raiz as *const u8, "iii", ""),
    ]
}
