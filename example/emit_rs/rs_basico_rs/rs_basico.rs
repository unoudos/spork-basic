// Generado por `spk rs`. No lo edites a mano.
#![allow(warnings, arithmetic_overflow, unconditional_panic)]

fn sb_float(f: f64) -> String {
    if !f.is_finite() { return format!("{}", f); }
    let r: f64 = format!("{:.14e}", f).parse().unwrap_or(f);
    if r == r.trunc() && r.abs() < 1e15 { format!("{:.1}", r) } else { format!("{}", r) }
}

trait SbShow { fn show(&self) -> String; }
impl SbShow for i64 { fn show(&self) -> String { self.to_string() } }
impl SbShow for bool { fn show(&self) -> String { self.to_string() } }
impl SbShow for f64 { fn show(&self) -> String { sb_float(*self) } }
impl SbShow for String { fn show(&self) -> String { format!("\"{}\"", self) } }
impl<T: SbShow> SbShow for Vec<T> {
    fn show(&self) -> String { format!("[{}]", self.iter().map(|x| x.show()).collect::<Vec<String>>().join(", ")) }
}

/// diccionario que conserva el orden de inserción
#[derive(Clone)]
struct SbDict<K, V> { keys: Vec<K>, map: std::collections::HashMap<K, V> }
impl<K, V> Default for SbDict<K, V> { fn default() -> Self { SbDict { keys: Vec::new(), map: std::collections::HashMap::new() } } }
impl<K: std::hash::Hash + Eq, V: PartialEq> PartialEq for SbDict<K, V> { fn eq(&self, o: &Self) -> bool { self.map == o.map } }
impl<K: std::hash::Hash + Eq + Clone + SbShow, V: Clone> SbDict<K, V> {
    fn new() -> Self { Default::default() }
    fn from(v: Vec<(K, V)>) -> Self { let mut d = Self::new(); for (k, x) in v { d.set(k, x); } d }
    fn set(&mut self, k: K, v: V) { if !self.map.contains_key(&k) { self.keys.push(k.clone()); } self.map.insert(k, v); }
    fn at(&self, k: &K) -> &V { match self.map.get(k) { Some(v) => v, None => panic!("la clave {} no existe en el diccionario", k.show()) } }
    fn at_mut(&mut self, k: &K) -> &mut V { match self.map.get_mut(k) { Some(v) => v, None => panic!("la clave {} no existe en el diccionario", k.show()) } }
    fn has(&self, k: &K) -> bool { self.map.contains_key(k) }
    fn get(&self, k: &K, def: V) -> V { self.map.get(k).cloned().unwrap_or(def) }
    fn remove(&mut self, k: &K) { if self.map.remove(k).is_some() { self.keys.retain(|x| x != k); } }
    fn len(&self) -> usize { self.keys.len() }
    fn keys(&self) -> Vec<K> { self.keys.clone() }
    fn values(&self) -> Vec<V> { self.keys.iter().map(|k| self.map[k].clone()).collect() }
}
impl<K: std::hash::Hash + Eq + Clone + SbShow, V: Clone + SbShow> SbShow for SbDict<K, V> {
    fn show(&self) -> String { format!("{{{}}}", self.keys.iter().map(|k| format!("{}: {}", k.show(), self.map[k].show())).collect::<Vec<String>>().join(", ")) }
}

enum SbFlow<R> { Next, Ret(R), Break, Cont }
/// mensaje de un error, con las mismas palabras que spk
fn sb_msg(e: Box<dyn std::any::Any + Send>) -> String {
    let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
    if m == "attempt to divide by zero" || m == "attempt to calculate the remainder with a divisor of zero" { return "división por cero".into(); }
    if m.starts_with("attempt to") && m.ends_with("with overflow") { return "desbordamiento de int".into(); }
    if let Some(r) = m.strip_prefix("index out of bounds: the len is ") {
        if let Some((len, i)) = r.split_once(" but the index is ") {
            return format!("índice {} fuera de rango (len {})", i.parse::<u64>().map(|x| x as i64).unwrap_or(0), len);
        }
    }
    m
}
fn sb_err_fail(m: &str) { std::panic::panic_any(m.to_string()) }

#[derive(Clone, Default, PartialEq)]
struct Punto {
    x: f64,
    y: f64,
    toques: i64,
}
impl SbShow for Punto {
    fn show(&self) -> String { format!("Punto {{ x: {}, y: {}, toques: {} }}", self.x.show(), self.y.show(), self.toques.show()) }
}

thread_local! {
    static G_total: std::cell::RefCell<i64> = std::cell::RefCell::new(Default::default());
}

fn apunta(n: i64) {
    { let sb_v = n; G_total.with(|g| *g.borrow_mut() += sb_v); }
}

fn cuadrados(lista: &mut Vec<i64>, n: i64) {
    for i in (0i64)..(n) {
        lista.push((i * i));
    }
}

fn sb_main() {
    let mut p: Punto = Punto { x: 1.0f64, y: 2.0f64, toques: 0i64 };
    { let sb_a1 = 0.5f64; let sb_a2 = -(1.0f64); Punto__mueve(&mut p, sb_a1, sb_a2) };
    println!("{}", p.show());
    let mut v: Vec<i64> = vec![1i64, 2i64, 3i64];
    { let sb_a3 = (v.len() as i64); cuadrados(&mut v, sb_a3) };
    for n in v.iter().cloned() {
        apunta(n);
    }
    println!("{}", format!("lista: {} total: {}", v.show(), G_total.with(|g| *g.borrow())));
    let mut s: String = String::from("hola mundo");
    println!("{} {} {}", s.to_uppercase(), (s.chars().count() as i64), { let sb_sep: &str = &String::from(" "); if sb_sep.is_empty() { s.chars().map(|c| c.to_string()).collect::<Vec<String>>() } else { s.split(sb_sep).map(|p| p.to_string()).collect() } }.show());
    let mut edades: SbDict<String, i64> = SbDict::from(vec![(String::from("ana"), 31i64)]);
    { let sb_v = 27i64; let sb_k = String::from("luis"); edades.set(sb_k, sb_v); }
    if true {
        let it_0: SbDict<String, i64> = edades.clone();
        for nombre in it_0.keys() {
            let e: i64 = it_0.at(&nombre.clone()).clone();
            println!("{} {}", nombre, e);
        }
    }
    let doble: std::rc::Rc<dyn Fn(i64) -> i64> = { let sb_f: std::rc::Rc<dyn Fn(i64) -> i64> = std::rc::Rc::new(lambda_2); sb_f };
    println!("{}", aplica(&doble, 21i64));
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> SbFlow<()> {
        sb_err_fail(&String::from("algo va mal"));
        SbFlow::Next
    })) {
        Ok(SbFlow::Next) => {}
        Ok(SbFlow::Ret(v)) => return v,
        Ok(SbFlow::Break) => {}
        Ok(SbFlow::Cont) => {}
        Err(sb_e) => {
            let e: String = sb_msg(sb_e);
            println!("{}", format!("capturado: {}", e));
        }
    }
}

fn aplica(f: &std::rc::Rc<dyn Fn(i64) -> i64>, x: i64) -> i64 {
    return f(x);
}

fn Punto__mueve(self_: &mut Punto, dx: f64, dy: f64) {
    self_.x += dx;
    self_.y += dy;
    self_.toques += 1i64;
}

fn lambda_2(x: i64) -> i64 {
    return (x * 2i64);
}

fn sb_run() {
    { let sb_v = 0i64; G_total.with(|g| *g.borrow_mut() = sb_v); }
    sb_main();
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    if let Err(e) = std::panic::catch_unwind(sb_run) {
        eprintln!("Error de ejecución: {}", sb_msg(e));
        std::process::exit(1);
    }
}
