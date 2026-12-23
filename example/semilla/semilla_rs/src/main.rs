// Generado por `spk rs`. No lo edites a mano.
#![allow(warnings, arithmetic_overflow, unconditional_panic)]

fn sb_secs() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() }
fn sb_time_now() -> f64 { sb_secs() }
fn sb_time_millis() -> i64 { (sb_secs() * 1000.0) as i64 }
fn sb_time_clock() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}
fn sb_time_sleep(s: f64) { if s > 0.0 { std::thread::sleep(std::time::Duration::from_secs_f64(s)) } }

thread_local! {
    static G_CX: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
    static G_CY: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
    static G_ESC: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
    static G_GOLD: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
    static G_SEEDS: std::cell::RefCell<i64> = std::cell::RefCell::new(Default::default());
    static G_estilo__borde: std::cell::RefCell<String> = std::cell::RefCell::new(Default::default());
    static G_estilo__grosor: std::cell::RefCell<i64> = std::cell::RefCell::new(Default::default());
    static G_estilo__pila: std::cell::RefCell<String> = std::cell::RefCell::new(Default::default());
    static G_estilo__relleno: std::cell::RefCell<String> = std::cell::RefCell::new(Default::default());
    static G_game__last_ms: std::cell::RefCell<i64> = std::cell::RefCell::new(Default::default());
    static G_math__E: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
    static G_math__PI: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
    static G_math__TAU: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
    static G_t: std::cell::RefCell<f64> = std::cell::RefCell::new(Default::default());
}

fn estilo__color(r: i64, g: i64, b: i64) -> String {
    return format!("rgb({},{},{})", r, g, b);
}

fn estilo__fill(c: &String) {
    { let sb_v = c.clone(); G_estilo__relleno.with(|g| *g.borrow_mut() = sb_v); }
}

fn estilo__stroke(c: &String) {
    { let sb_v = c.clone(); G_estilo__borde.with(|g| *g.borrow_mut() = sb_v); }
}

fn estilo__weight(w: i64) {
    { let sb_v = w; G_estilo__grosor.with(|g| *g.borrow_mut() = sb_v); }
}

fn estilo__ellipse(x: i64, y: i64, w: i64, h: i64) {
    spk_ui::v("draw_shape", &[spk_ui::A::I(1i64), spk_ui::A::I(x), spk_ui::A::I(y), spk_ui::A::I(w), spk_ui::A::I(h), spk_ui::A::S(&&G_estilo__relleno.with(|g| g.borrow().clone())), spk_ui::A::S(&&G_estilo__borde.with(|g| g.borrow().clone())), spk_ui::A::I(G_estilo__grosor.with(|g| *g.borrow()))]);
}

fn draw__no_fill() {
    estilo__fill(&String::from(""));
}

fn draw__stroke(r: i64, g: i64, b: i64) {
    estilo__stroke(&estilo__color(r, g, b));
}

fn draw__stroke_weight(w: i64) {
    estilo__weight(w);
}

fn draw__circle(x: i64, y: i64, diametro: i64) {
    estilo__ellipse(x, y, diametro, diametro);
}

fn game__frame(fps: i64) -> i64 {
    let mut f: i64 = fps;
    if (f < 1i64) {
        f = 1i64;
    }
    let target: i64 = (1000i64 / f);
    spk_ui::v("wait", &[spk_ui::A::I(target)]);
    let now: i64 = sb_time_millis();
    let mut dt: i64 = target;
    if (G_game__last_ms.with(|g| *g.borrow()) > 0i64) {
        dt = (now - G_game__last_ms.with(|g| *g.borrow()));
    }
    if (dt > 100i64) {
        dt = 100i64;
    }
    if (dt < 1i64) {
        dt = 1i64;
    }
    { let sb_v = now; G_game__last_ms.with(|g| *g.borrow_mut() = sb_v); }
    return dt;
}

fn game__secs(dt: i64) -> f64 {
    return (((dt) as f64) / 1000.0f64);
}

fn sb_main() {
    spk_ui::v("window", &[spk_ui::A::S(&&String::from("Semilla")), spk_ui::A::I(800i64), spk_ui::A::I(800i64)]);
    spk_ui::v("ui_theme", &[spk_ui::A::S(&&String::from("light"))]);
    draw__no_fill();
    draw__stroke_weight(1i64);
    while true {
        let dt: i64 = game__frame(60i64);
        { let sb_v = (G_t.with(|g| *g.borrow()) + game__secs(dt)); G_t.with(|g| *g.borrow_mut() = sb_v); }
        let k: f64 = (0.5f64 + (0.5f64 * ((G_t.with(|g| *g.borrow()) * 0.4f64)).sin()));
        spk_ui::v("draw_clear", &[spk_ui::A::S(&&String::from("black"))]);
        for i in (0i64)..(G_SEEDS.with(|g| *g.borrow())) {
            let fi: f64 = (((i) as f64) * 1.0f64);
            let r: f64 = (((fi / 1200.0f64)).sqrt() * (1.0f64 + (0.04f64 * k)));
            let e: f64 = __g_1(((5.0f64 * G_t.with(|g| *g.borrow())) - (fi / 60.0f64)), 0.0f64, 1.0f64);
            let R: f64 = (r + ((1.6f64 - r) * ((1.0f64 - e)).powf(2.0f64)));
            let a: f64 = ((fi * G_GOLD.with(|g| *g.borrow())) + (3.0f64 * (1.0f64 - e)));
            let h: f64 = (r + (0.05f64 * G_t.with(|g| *g.borrow())));
            let rojo: i64 = (((127.0f64 + (127.0f64 * ((6.28318f64 * h)).cos()))) as i64);
            let verde: i64 = (((127.0f64 + (127.0f64 * ((6.28318f64 * (h - 0.33333f64))).cos()))) as i64);
            let azul: i64 = (((127.0f64 + (127.0f64 * ((6.28318f64 * (h - 0.66667f64))).cos()))) as i64);
            draw__stroke(rojo, verde, azul);
            let x: f64 = (G_CX.with(|g| *g.borrow()) + ((G_ESC.with(|g| *g.borrow()) * R) * (a).cos()));
            let y: f64 = (G_CY.with(|g| *g.borrow()) + ((G_ESC.with(|g| *g.borrow()) * R) * (a).sin()));
            draw__circle(((x) as i64), ((y) as i64), 12i64);
        }
    }
    while true {
        spk_ui::v("wait", &[spk_ui::A::I(10i64)]);
    }
}

fn __g_1(a0: f64, a1: f64, a2: f64) -> f64 {
    let x: f64 = a0;
    let lo: f64 = a1;
    let hi: f64 = a2;
    if (x < lo) {
        return lo;
    }
    if (x > hi) {
        return hi;
    }
    return x;
}

fn sb_start() {
    { let sb_v = String::from("rgb(255,255,255)"); G_estilo__relleno.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = String::from("rgb(0,0,0)"); G_estilo__borde.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 1i64; G_estilo__grosor.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = String::from(""); G_estilo__pila.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 0i64; G_game__last_ms.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 3.141592653589793f64; G_math__PI.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 6.283185307179586f64; G_math__TAU.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 2.718281828459045f64; G_math__E.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 1200i64; G_SEEDS.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 2.39996f64; G_GOLD.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 400.0f64; G_CX.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 400.0f64; G_CY.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 380.0f64; G_ESC.with(|g| *g.borrow_mut() = sb_v); }
    { let sb_v = 0.0f64; G_t.with(|g| *g.borrow_mut() = sb_v); }
    sb_main();
}

fn main() {
    spk_ui::run("C:\\00\\spork-basic\\example\\semilla\\semilla.sb", sb_start);
}
