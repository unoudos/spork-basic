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
    let cabe = |h: *const Hdr, x: i64, y: i64| x >= 0 && y >= 0 && x.checked_mul(y).map_or(false, |t| t <= unsafe { (*h).len });
    if !cabe(a, n, m) || !cabe(b, m, p) || !cabe(c, n, p) { return fail(line, "matmul: los tamaños no cuadran con las listas"); }
    if n == 0 || m == 0 || p == 0 { return; }
    let (n, m, p) = (n as usize, m as usize, p as usize);
    // si el destino es una de las entradas, se trabaja sobre copias de las entradas
    let copia_a = if a == c as *const Hdr { Some(leer(a).to_vec()) } else { None };
    let copia_b = if b == c as *const Hdr { Some(leer(b).to_vec()) } else { None };
    let x = copia_a.as_deref().unwrap_or_else(|| leer(a));
    let y = copia_b.as_deref().unwrap_or_else(|| leer(b));
    let z = escribir(c);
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

pub fn table() -> Vec<(&'static str, *const u8, &'static str, &'static str)> {
    vec![
        ("rt_acc_matmul", rt_acc_matmul as *const u8, "iiiiiii", ""),
        ("rt_acc_raiz", rt_acc_raiz as *const u8, "iii", ""),
    ]
}
