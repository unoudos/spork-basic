//! La parte que usa FLTK. Todo lo de aquí corre en el hilo que llamó a `run`.
use crate::*;
use fltk::app;
use fltk::browser::HoldBrowser;
use fltk::button::{Button, CheckButton};
use fltk::dialog;
use fltk::draw;
use fltk::enums::{Align, CallbackTrigger, Color, ColorDepth, Event, Font, FrameType, Key};
use fltk::frame::Frame;
use fltk::image::{RgbImage, SharedImage};
use fltk::input::Input;
use fltk::menu::Choice;
use fltk::prelude::*;
use fltk::text::{TextBuffer, TextEditor, WrapMode};
use fltk::valuator::{Slider, SliderType};
use fltk::window::{DoubleWindow, Window};
use std::cell::{Cell, RefCell};

enum Widget { Label(Frame), Button(Button), Input(Input), TextArea(TextEditor), Checkbox(CheckButton), Combo(Choice), List(HoldBrowser), Slider(Slider) }

macro_rules! each {
    ($w:expr, $v:ident => $body:expr) => {
        match $w {
            Widget::Label($v) => $body, Widget::Button($v) => $body, Widget::Input($v) => $body, Widget::TextArea($v) => $body,
            Widget::Checkbox($v) => $body, Widget::Combo($v) => $body, Widget::List($v) => $body, Widget::Slider($v) => $body,
        }
    };
}

struct WinView { id: i64, window: DoubleWindow, canvas: Frame, size: (i32, i32), shown: bool }

#[derive(Default)]
struct View { wins: Vec<WinView>, ctls: HashMap<i64, Widget> }

thread_local! {
    static UI: Cell<bool> = const { Cell::new(false) };
    static VIEW: RefCell<View> = RefCell::new(View::default());
    static BASE: RefCell<PathBuf> = RefCell::new(PathBuf::new());
    static IMAGES: RefCell<HashMap<String, Option<(Vec<u8>, i32, i32)>>> = RefCell::new(HashMap::new());
    static SCALED: RefCell<HashMap<String, RgbImage>> = RefCell::new(HashMap::new());
    /// ids de los controles en los que se escribe: con el foco en uno, las teclas no cuentan para el programa
    static TYPING: RefCell<Vec<(i64, usize)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn on_ui_thread() -> bool { UI.with(|u| u.get()) }

/// El negro puro va aparte: `from_rgb(0,0,0)` es para FLTK "color de texto del tema" (gris claro en el tema oscuro).
fn rgb(c: Rgb) -> Color { if (c.0, c.1, c.2) == (0, 0, 0) { Color::Black } else { Color::from_rgb(c.0, c.1, c.2) } }

struct Palette { back: Color, field: Color, text: Color, button: Color, accent: Color }
fn palette(light: bool) -> Palette {
    let c = Color::from_rgb;
    if light { Palette { back: c(0xfa, 0xfa, 0xfa), field: c(0xff, 0xff, 0xff), text: c(0x20, 0x20, 0x20), button: c(0x67, 0x50, 0xa4), accent: c(0x67, 0x50, 0xa4) } }
    else { Palette { back: c(0x12, 0x12, 0x12), field: c(0x22, 0x22, 0x24), text: c(0xe0, 0xe0, 0xe0), button: c(0x67, 0x50, 0xa4), accent: c(0x9a, 0x82, 0xdb) } }
}

/// colores generales de FLTK: valen para lo que no se pinta uno a uno (menús, líneas de la lista, diálogos)
fn set_colors(light: bool) {
    let p = palette(light);
    let parts = |c: Color| c.to_rgb();
    let (r, g, b) = parts(p.back);
    app::background(r, g, b);
    let (r, g, b) = parts(p.field);
    app::background2(r, g, b);
    let (r, g, b) = parts(p.text);
    app::foreground(r, g, b);
}

/// FLTK trata `@` en una etiqueta como el inicio de un símbolo
fn plain(s: &str) -> String { s.replace('@', "@@") }
/// y en los menús `/`, `|`, `&` y `_` tienen significado propio
fn menu_item(s: &str) -> String {
    let mut o = String::new();
    for ch in s.chars() { if matches!(ch, '/' | '\\' | '&' | '_') { o.push('\\'); } o.push(ch); }
    o
}

// ---- aspecto ----

/// campos y listas: caja redondeada con un borde suave en vez de la línea negra de FLTK
fn soft_box(x: i32, y: i32, w: i32, h: i32, c: Color) {
    let r = (w.min(h) / 4).clamp(2, 6); // en una casilla, poco redondeo: si no parece un botón de opción
    draw::set_draw_color(c);
    draw::draw_rounded_rectf(x, y, w, h, r);
    draw::set_draw_color(Color::color_average(Color::Foreground, c, 0.22));
    draw::draw_rounded_rect(x, y, w, h, r);
}

/// barra fina, con la parte recorrida en el color de acento y un tirador redondo
fn soft_slider(s: &Slider) {
    let (x, y, w, h) = (s.x(), s.y(), s.w(), s.h());
    let span = s.maximum() - s.minimum();
    let part = if span == 0.0 { 0.0 } else { ((s.value() - s.minimum()) / span).clamp(0.0, 1.0) };
    let d = h.min(18);
    let knob = x + (part * (w - d) as f64).round() as i32;
    let track = y + h / 2 - 2;
    draw::draw_rect_fill(x, y, w, h, s.color());
    draw::set_draw_color(Color::color_average(Color::Foreground, s.color(), 0.18));
    draw::draw_rounded_rectf(x, track, w, 4, 2);
    let accent = if s.active_r() { s.selection_color() } else { s.selection_color().inactive() };
    draw::set_draw_color(accent);
    draw::draw_rounded_rectf(x, track, (knob - x + d / 2).max(4), 4, 2);
    draw::draw_pie(knob, y + (h - d) / 2, d, d, 0.0, 360.0);
}

/// desplegable: la misma caja que los campos y una punta de flecha, sin el botón cuadrado
fn soft_choice(m: &Choice) {
    let (x, y, w, h) = (m.x(), m.y(), m.w(), m.h());
    draw::draw_rect_fill(x, y, w, h, Color::Background); // las esquinas que no tapa la caja
    soft_box(x, y, w, h, m.color());
    let text = if m.active_r() { m.text_color() } else { m.text_color().inactive() };
    draw::set_draw_color(text);
    draw::set_font(m.text_font(), m.text_size());
    if let Some(value) = m.choice() {
        draw::push_clip(x + 4, y, (w - 30).max(0), h);
        draw::draw_text2(&plain(&value), x + 8, y, (w - 38).max(0), h, Align::Left | Align::Inside);
        draw::pop_clip();
    }
    let (cx, cy) = (x + w - 16, y + h / 2);
    draw::set_line_style(draw::LineStyle::Solid, 2);
    draw::draw_line(cx - 5, cy - 2, cx, cy + 3);
    draw::draw_line(cx, cy + 3, cx + 5, cy - 2);
    draw::set_line_style(draw::LineStyle::Solid, 0);
}

/// una vez por proceso: la letra del sistema y las cajas nuevas
fn set_look() {
    // en Windows FLTK usa Arial; el primer carácter del nombre es el estilo (espacio = normal)
    #[cfg(windows)]
    Font::set_font(Font::Helvetica, " Segoe UI");
    app::set_frame_type_cb(FrameType::BorderBox, soft_box, 4, 2, 8, 4);
    // la casilla usa esta: cambiándola conserva la marca (con otra caja FLTK solo la rellena)
    app::set_frame_type_cb(FrameType::DownBox, soft_box, 4, 2, 8, 4);
}

// ---- eventos de los widgets: apuntan en el modelo y en la cola ----

fn changed(id: i64, value: String) {
    let mut s = scene();
    let Some(c) = s.ctl(id) else { return };
    if c.state == value { return; }
    c.state = value.clone();
    s.events.push_back((id, "change", value));
}

fn create(c: &Ctl) -> Widget {
    let id = c.id;
    match c.kind {
        Kind::Label => Widget::Label(Frame::default()),
        Kind::Button => {
            let mut b = Button::default();
            b.set_frame(FrameType::RFlatBox);
            b.set_down_frame(FrameType::RFlatBox);
            b.clear_visible_focus();
            b.set_callback(move |_| {
                let mut s = scene();
                s.clicked.insert(id);
                s.events.push_back((id, "click", String::new()));
            });
            Widget::Button(b)
        }
        Kind::Input => {
            let mut i = Input::default();
            i.set_frame(FrameType::BorderBox);
            i.set_trigger(CallbackTrigger::Changed);
            i.set_callback(move |i| changed(id, i.value()));
            TYPING.with(|t| t.borrow_mut().push((id, i.as_widget_ptr() as usize)));
            Widget::Input(i)
        }
        Kind::TextArea => {
            let mut e = TextEditor::default();
            let mut buf = TextBuffer::default();
            buf.add_modify_callback({
                let buf = buf.clone();
                move |_, inserted, deleted, _, _| { if inserted > 0 || deleted > 0 { changed(id, buf.text()); } }
            });
            e.set_buffer(buf);
            e.set_frame(FrameType::BorderBox);
            e.wrap_mode(WrapMode::AtBounds, 0);
            TYPING.with(|t| t.borrow_mut().push((id, e.as_widget_ptr() as usize)));
            Widget::TextArea(e)
        }
        Kind::Checkbox => {
            let mut b = CheckButton::default();
            b.clear_visible_focus();
            b.set_callback(move |b| changed(id, if b.is_checked() { "1" } else { "0" }.to_string()));
            Widget::Checkbox(b)
        }
        Kind::Combo => {
            let mut m = Choice::default();
            m.set_frame(FrameType::BorderBox);
            m.draw(|m| soft_choice(m));
            m.clear_visible_focus();
            m.set_callback(move |m| {
                let i = m.value();
                let item = scene().ctl(id).and_then(|c| c.items().get(i.max(0) as usize).map(|s| s.to_string()));
                if let Some(item) = item { changed(id, item); }
            });
            Widget::Combo(m)
        }
        Kind::List => {
            let mut l = HoldBrowser::default();
            l.set_frame(FrameType::BorderBox);
            l.set_format_char('\0');
            l.set_column_char('\0');
            l.set_callback(move |l| {
                let i = l.value();
                if i < 1 { return; }
                let item = scene().ctl(id).and_then(|c| c.items().get(i as usize - 1).map(|s| s.to_string()));
                if let Some(item) = item { changed(id, item); }
            });
            Widget::List(l)
        }
        Kind::Slider => {
            let mut sl = Slider::default();
            sl.set_type(SliderType::HorizontalNice);
            sl.set_frame(FrameType::FlatBox);
            sl.clear_visible_focus();
            sl.draw(|s| soft_slider(s));
            sl.set_callback(move |sl| changed(id, (sl.value().round() as i64).to_string()));
            Widget::Slider(sl)
        }
    }
}

/// copia el modelo al widget (sin candados cogidos: FLTK puede llamar a las funciones de arriba)
fn apply(w: &mut Widget, c: &Ctl, light: bool) {
    let p = palette(light);
    let fore = c.fore.map(rgb);
    let back = c.back.map(rgb);
    let size = c.font.unwrap_or(14);
    each!(w, v => {
        if c.enabled { v.activate(); } else { v.deactivate(); }
        if c.visible { v.show(); } else { v.hide(); }
        v.set_label_size(size);
        v.set_label_color(fore.unwrap_or(p.text));
    });
    match w {
        Widget::Label(f) => {
            f.set_label(&plain(&c.text));
            f.set_frame(if back.is_some() { FrameType::FlatBox } else { FrameType::NoBox });
            if let Some(b) = back { f.set_color(b); }
            let side = if c.center { Align::Center } else { Align::Left };
            f.set_align(side | Align::Inside | Align::Wrap);
        }
        Widget::Button(b) => {
            b.set_label(&plain(&c.text));
            b.set_color(back.unwrap_or(p.button));
            b.set_selection_color(back.unwrap_or(p.button).darker());
            b.set_label_color(fore.unwrap_or(Color::White));
        }
        Widget::Input(i) => {
            if i.value() != c.state { i.set_value(&c.state); }
            i.set_color(back.unwrap_or(p.field));
            i.set_text_color(fore.unwrap_or(p.text));
            i.set_cursor_color(p.text);
            i.set_selection_color(p.accent);
            i.set_text_size(size);
        }
        Widget::TextArea(e) => {
            if let Some(mut buf) = e.buffer() { if buf.text() != c.state { buf.set_text(&c.state); } }
            e.set_color(back.unwrap_or(p.field));
            e.set_text_color(fore.unwrap_or(p.text));
            e.set_cursor_color(p.text);
            e.set_selection_color(p.accent);
            e.set_text_size(size);
        }
        Widget::Checkbox(b) => {
            b.set_label(&plain(&c.text));
            b.set_checked(c.state == "1");
            b.set_color(p.field);
            b.set_selection_color(p.accent);
        }
        Widget::Combo(m) => {
            m.clear();
            let items = c.items();
            for item in &items { m.add_choice(&menu_item(item)); }
            if let Some(i) = items.iter().position(|i| *i == c.state) { m.set_value(i as i32); }
            m.set_color(back.unwrap_or(p.field));
            m.set_text_color(fore.unwrap_or(p.text));
            m.set_selection_color(p.accent);
            m.set_text_size(size);
        }
        Widget::List(l) => {
            l.clear();
            for (n, item) in c.items().iter().enumerate() {
                l.add(item);
                if *item == c.state { l.select(n as i32 + 1); }
            }
            l.set_color(back.unwrap_or(p.field));
            l.set_selection_color(p.accent);
            l.set_text_size(size);
        }
        Widget::Slider(s) => {
            s.set_bounds(c.min as f64, c.max as f64);
            s.set_step(1.0, 1);
            s.set_value(c.state.trim().parse().unwrap_or(c.min) as f64);
            s.set_color(back.unwrap_or(p.back));
            s.set_selection_color(p.accent);
        }
    }
    each!(w, v => v.redraw());
}

// ---- dibujos ----

/// primer fotograma de un GIF, en RGBA
fn load_gif(file: &std::path::Path) -> Option<(Vec<u8>, i32, i32)> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut reader = options.read_info(std::fs::File::open(file).ok()?).ok()?;
    let (w, h) = (reader.width() as usize, reader.height() as usize);
    let frame = reader.read_next_frame().ok()??;
    // el fotograma puede ser más pequeño que el lienzo
    let mut out = vec![0u8; w * h * 4];
    for y in 0..frame.height as usize {
        for x in 0..frame.width as usize {
            let (cx, cy) = (x + frame.left as usize, y + frame.top as usize);
            if cx >= w || cy >= h { continue; }
            let from = (y * frame.width as usize + x) * 4;
            out[(cy * w + cx) * 4..][..4].copy_from_slice(&frame.buffer[from..from + 4]);
        }
    }
    Some((out, w as i32, h as i32))
}

fn load(path: &str) -> Option<(Vec<u8>, i32, i32)> {
    let rel = path.replace('\\', "/");
    let rel = rel.strip_prefix("./").unwrap_or(&rel).trim_start_matches("assets/").to_string();
    let base = BASE.with(|b| b.borrow().clone());
    let places = [base.join("assets"), base.clone(), base.join("assets").join("img"), base.join("img")];
    let file = places.iter().map(|d| d.join(&rel)).find(|f| f.is_file()).unwrap_or_else(|| base.join("assets").join(&rel));
    if file.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif")) {
        let found = load_gif(&file);
        if found.is_none() { warn_once(&format!("no puedo abrir la imagen {}", file.display())); }
        return found;
    }
    let image = SharedImage::load(&file).ok().and_then(|i| i.to_rgb_image().ok());
    let Some(image) = image else { warn_once(&format!("no puedo abrir la imagen {}", file.display())); return None };
    let (w, h, depth) = (image.data_w(), image.data_h(), image.depth() as usize);
    let data = image.to_rgb_data();
    if data.len() < (w * h) as usize * depth { return None; }
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for px in data.chunks_exact(depth).take((w * h) as usize) {
        match depth {
            1 => rgba.extend_from_slice(&[px[0], px[0], px[0], 255]),
            2 => rgba.extend_from_slice(&[px[0], px[0], px[0], px[1]]),
            3 => rgba.extend_from_slice(&[px[0], px[1], px[2], 255]),
            _ => rgba.extend_from_slice(&px[..4]),
        }
    }
    Some((rgba, w, h))
}

/// Recorta, escala, gira y voltea (sin suavizado, como los sprites del lienzo web) y pinta el resultado.
/// buffer de `pixels`, ampliado por vecino más próximo
fn pixel_buffer(id: i64, x: i32, y: i32, k: i32) {
    let (w, h, data) = {
        let m = PIXELS.lock().unwrap_or_else(|e| e.into_inner());
        let Some((w, h, d, _)) = m.get(&id) else { return };
        (*w, *h, d.clone())
    };
    let Ok(mut img) = RgbImage::new(&data, w, h, ColorDepth::Rgb8) else { return };
    if k > 1 {
        RgbImage::set_scaling_algorithm(fltk::image::RgbScaling::Nearest);
        img.scale(w * k, h * k, false, true);
    }
    img.draw(x, y, w * k, h * k);
}

fn picture(path: &str, src: Option<[i32; 4]>, dst: [i32; 2], size: Option<[i32; 2]>, angle: i32, flip: i64) {
    IMAGES.with(|images| {
        let mut images = images.borrow_mut();
        let Some((data, iw, ih)) = images.entry(path.to_string()).or_insert_with(|| load(path)) else { return };
        let (iw, ih) = (*iw, *ih);
        let s = src.unwrap_or([0, 0, iw, ih]);
        let [w, h] = size.unwrap_or([s[2], s[3]]);
        if w <= 0 || h <= 0 || w > 8192 || h > 8192 { return; }
        let (sin, cos) = (angle as f32).to_radians().sin_cos();
        // caja que ocupa ya girada
        let bw = (w as f32 * cos.abs() + h as f32 * sin.abs() - 0.001).ceil().max(1.0) as i32;
        let bh = (w as f32 * sin.abs() + h as f32 * cos.abs() - 0.001).ceil().max(1.0) as i32;
        let key = format!("{path}|{s:?}|{w}x{h}|{angle}|{flip}");
        SCALED.with(|scaled| {
            let mut scaled = scaled.borrow_mut();
            if scaled.len() > 512 { scaled.clear(); }
            if !scaled.contains_key(&key) {
                let mut out = vec![0u8; (bw * bh * 4) as usize];
                for y in 0..bh {
                    for x in 0..bw {
                        let (dx, dy) = (x as f32 + 0.5 - bw as f32 / 2.0, y as f32 + 0.5 - bh as f32 / 2.0);
                        let (mut u, mut v) = ((dx * cos + dy * sin) / w as f32 + 0.5, (-dx * sin + dy * cos) / h as f32 + 0.5);
                        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) { continue; }
                        if flip & 1 != 0 { u = 1.0 - u; }
                        if flip & 2 != 0 { v = 1.0 - v; }
                        let px = s[0] + ((u * s[2] as f32) as i32).min(s[2] - 1);
                        let py = s[1] + ((v * s[3] as f32) as i32).min(s[3] - 1);
                        if px < 0 || py < 0 || px >= iw || py >= ih { continue; }
                        let from = ((py * iw + px) * 4) as usize;
                        let to = ((y * bw + x) * 4) as usize;
                        out[to..to + 4].copy_from_slice(&data[from..from + 4]);
                    }
                }
                let Ok(img) = RgbImage::new(&out, bw, bh, ColorDepth::Rgba8) else { return };
                scaled.insert(key.clone(), img);
            }
            if let Some(img) = scaled.get_mut(&key) { img.draw(dst[0] + (w - bw) / 2, dst[1] + (h - bh) / 2, bw, bh); }
        });
    });
}

fn shape(kind: i64, [x, y, w, h]: [i32; 4], fill: Option<Rgb>, stroke: Option<Rgb>, weight: i32) {
    let fill = fill.filter(|c| c.3 > 0 && kind != 2);
    let stroke = stroke.filter(|c| c.3 > 0 && weight > 0);
    // la elipse va por el centro; el rectángulo admite medidas negativas
    let (bx, by, bw, bh) = match kind {
        1 => (x - w.abs() / 2, y - h.abs() / 2, w.abs(), h.abs()),
        _ => (x.min(x + w), y.min(y + h), w.abs(), h.abs()),
    };
    if let Some(c) = fill {
        draw::set_draw_color(rgb(c));
        if kind == 1 { draw::draw_pie(bx, by, bw, bh, 0.0, 360.0) } else { draw::draw_rectf(bx, by, bw, bh) }
    }
    if let Some(c) = stroke {
        draw::set_draw_color(rgb(c));
        // en Windows el grosor se pone después del color
        draw::set_line_style(draw::LineStyle::Solid, weight);
        match kind {
            2 => draw::draw_line(x, y, w, h),
            1 => draw::draw_arc(bx, by, bw, bh, 0.0, 360.0),
            _ => draw::draw_rect(bx, by, bw, bh),
        }
        draw::set_line_style(draw::LineStyle::Solid, 0);
    }
}

fn paint_canvas(win: i64, w: i32, h: i32) {
    let (list, background, light) = {
        let s = scene();
        let Some(i) = s.index(win) else { return };
        (s.wins[i].canvas.clone(), s.wins[i].background, s.light)
    };
    draw::push_clip(0, 0, w, h);
    draw::draw_rect_fill(0, 0, w, h, background.map(rgb).unwrap_or(palette(light).back));
    for d in &list {
        match d {
            Draw::Rect(x, y, w, h, c) => if c.3 > 0 { draw::draw_rect_fill(*x, *y, *w, *h, rgb(*c)) },
            Draw::Circle(x, y, r, c) => if c.3 > 0 && *r > 0 { draw::set_draw_color(rgb(*c)); draw::draw_pie(x - r, y - r, 2 * r, 2 * r, 0.0, 360.0) },
            Draw::Line(x, y, x2, y2, c) => if c.3 > 0 { draw::set_draw_color(rgb(*c)); draw::draw_line(*x, *y, *x2, *y2) },
            Draw::Text(x, y, t, size, c) => if c.3 > 0 && *size > 0 {
                draw::set_draw_color(rgb(*c));
                draw::set_font(Font::Courier, *size);
                draw::draw_text(t, *x, *y);
            },
            Draw::Shape(kind, x, y, w, h, fill, stroke, weight) => shape(*kind, [*x, *y, *w, *h], *fill, *stroke, *weight),
            Draw::Image(path, src, dst, size, angle, flip) => picture(path, *src, *dst, *size, *angle, *flip),
            Draw::Pixels(id, x, y, k) => pixel_buffer(*id, *x, *y, *k),
        }
    }
    draw::pop_clip();
}

// ---- ventanas ----

fn new_window(id: i64, title: &str, w: i32, h: i32) -> WinView {
    let mut window = Window::default().with_size(w, h);
    window.set_label(title);
    let mut canvas = Frame::new(0, 0, w, h, None);
    canvas.draw(move |f| paint_canvas(id, f.w(), f.h()));
    window.end();
    // se puede agrandar, pero los controles no se escalan solos: los coloca `sync` según sus anclajes
    window.size_range(80, 60, 0, 0);
    window.set_callback(move |_| {
        // Esc no cierra la ventana
        if app::event() == Event::Shortcut && app::event_key() == Key::Escape { return; }
        let mut s = scene();
        if id == 0 { s.quit = true; return; }
        if let Some(i) = s.index(id) { s.wins[i].open = false; s.wins[i].dirty = true; }
        s.events.push_back((id, "close", String::new()));
    });
    WinView { id, window, canvas, size: (w, h), shown: false }
}

/// Lleva a los widgets todo lo que haya cambiado en el modelo, y coloca según el tamaño de cada ventana.
fn sync() {
    // el hilo de la ventana no puede entrar dos veces (un diálogo abierto dentro de otro cambio)
    VIEW.with(|v| {
        let Ok(mut view) = v.try_borrow_mut() else { return };
        let (new_wins, light, theme) = {
            let mut s = scene();
            let theme = std::mem::take(&mut s.theme_dirty);
            let new: Vec<(i64, String, i32, i32)> = s.wins.iter()
                .filter(|w| w.open && !view.wins.iter().any(|x| x.id == w.id))
                .map(|w| (w.id, w.title.clone(), w.w, w.h)).collect();
            (new, s.light, theme)
        };
        if theme { set_colors(light); }
        for (id, title, w, h) in new_wins {
            let win = new_window(id, &title, w, h);
            view.wins.push(win);
        }
        let View { wins, ctls } = &mut *view;
        for wv in wins.iter_mut() {
            let (title, open, dirty, redraw, w, h) = {
                let mut s = scene();
                let Some(i) = s.index(wv.id) else { continue };
                let w = &mut s.wins[i];
                w.size = (wv.window.w(), wv.window.h());
                (w.title.clone(), w.open, std::mem::take(&mut w.dirty), std::mem::take(&mut w.redraw), w.w, w.h)
            };
            let size = (wv.window.w(), wv.window.h());
            let resized = size != wv.size;
            wv.size = size;
            // controles nuevos o cambiados
            let list: Vec<(Ctl, bool)> = {
                let mut s = scene();
                s.ctls.iter_mut().filter(|c| c.win == wv.id).filter_map(|c| {
                    let dirty = std::mem::take(&mut c.dirty) || theme;
                    (dirty || resized).then(|| (c.clone(), dirty))
                }).collect()
            };
            for (c, dirty) in list {
                if !ctls.contains_key(&c.id) {
                    wv.window.begin();
                    let widget = create(&c);
                    wv.window.end();
                    ctls.insert(c.id, widget);
                }
                let widget = ctls.get_mut(&c.id).unwrap();
                let (x, y, cw, ch) = c.place(size.0 - w, size.1 - h);
                each!(widget, v => v.resize(x, y, cw, ch));
                if dirty { apply(widget, &c, light); }
            }
            if resized { wv.canvas.resize(0, 0, size.0, size.1); }
            if dirty {
                wv.window.set_label(&title);
                if open && !wv.shown { wv.window.show(); wv.shown = true; }
                if !open && wv.shown { wv.window.hide(); wv.shown = false; }
            }
            if resized || redraw || theme || dirty { wv.window.redraw(); }
        }
    });
}

/// teclado y ratón con los mismos nombres que en la ventana web (`left`, `space`, `a`, `mouse`…)
fn watch(event: Event, window: app::WindowPtr) -> bool {
    let win = VIEW.with(|v| v.try_borrow().ok().and_then(|v| v.wins.iter().find(|w| w.window.as_widget_ptr() as usize == window as usize).map(|w| w.id)));
    match event {
        Event::KeyDown | Event::KeyUp => {
            let down = event == Event::KeyDown;
            let focus = app::focus().map(|f| f.as_widget_ptr() as usize);
            let typing = TYPING.with(|t| focus.is_some_and(|f| t.borrow().iter().any(|(_, p)| *p == f)));
            let key = app::event_key();
            let name = match key {
                Key::Left => "left".to_string(), Key::Right => "right".to_string(), Key::Up => "up".to_string(), Key::Down => "down".to_string(),
                Key::Enter | Key::KPEnter => "enter".to_string(), Key::Escape => "escape".to_string(), Key::Tab => "tab".to_string(),
                Key::BackSpace => "backspace".to_string(), Key::Delete => "delete".to_string(),
                Key::ShiftL | Key::ShiftR => "shift".to_string(), Key::ControlL | Key::ControlR => "control".to_string(),
                Key::AltL | Key::AltR => "alt".to_string(),
                k => {
                    let b = k.bits();
                    if b == 32 { "space".to_string() }
                    else if (33..127).contains(&b) { (b as u8 as char).to_ascii_lowercase().to_string() }
                    else { String::new() }
                }
            };
            if !name.is_empty() {
                let mut s = scene();
                if down { if !typing { s.keys.insert(name); } } else { s.keys.remove(&name); }
            }
        }
        Event::Push | Event::Released | Event::Move | Event::Drag => {
            if let Some(id) = win {
                let (x, y) = (app::event_x(), app::event_y());
                let mut s = scene();
                if let Some(i) = s.index(id) {
                    s.wins[i].mouse = (x as i64, y as i64);
                    let (dx, dy) = (s.wins[i].size.0 - s.wins[i].w, s.wins[i].size.1 - s.wins[i].h);
                    if event == Event::Push {
                        let on_control = s.ctls.iter().any(|c| {
                            let (cx, cy, cw, ch) = c.place(dx, dy);
                            c.win == id && c.visible && x >= cx && y >= cy && x < cx + cw && y < cy + ch
                        });
                        if !on_control { s.keys.insert("mouse".to_string()); }
                    }
                    if event == Event::Released { s.keys.remove("mouse"); }
                }
            }
        }
        Event::Unfocus => scene().keys.clear(),
        _ => {}
    }
    unsafe { app::handle_raw(event, window) }
}

fn filters(f: &str) -> String {
    let parts: Vec<&str> = f.split('|').collect();
    parts.chunks_exact(2).filter_map(|p| {
        let ext: Vec<&str> = p[1].split(',').map(|e| e.trim().trim_start_matches("*.")).filter(|e| !e.is_empty()).collect();
        match ext.len() {
            0 => None,
            1 => Some(format!("{}\t*.{}", p[0], ext[0])),
            _ => Some(format!("{}\t*.{{{}}}", p[0], ext.join(","))),
        }
    }).collect::<Vec<_>>().join("\n")
}

fn choose(kind: dialog::FileDialogType, title: &str, filter: &str, name: &str) -> Option<String> {
    let mut d = dialog::NativeFileChooser::new(kind);
    d.set_title(title);
    let filter = filters(filter);
    if !filter.is_empty() { d.set_filter(&filter); }
    if !name.is_empty() { d.set_preset_file(name); }
    if kind == dialog::FileDialogType::BrowseSaveFile { d.set_option(dialog::FileDialogOptions::SaveAsConfirm); }
    d.show();
    let path = d.filename();
    (!path.as_os_str().is_empty()).then(|| path.to_string_lossy().into_owned())
}

/// El mensaje de FLTK pone "Close" en su botón y no deja cambiarlo: este es propio.
fn notice(title: &str, text: &str) {
    let lines: usize = text.lines().map(|l| l.chars().count() / 44 + 1).sum();
    let h = (lines.min(20) as i32 * 18 + 80).max(110);
    let mut window = Window::default().with_size(340, h);
    window.set_label(title);
    let mut label = Frame::new(16, 12, 308, h - 68, None);
    label.set_label(&plain(text));
    label.set_align(Align::Left | Align::Inside | Align::Wrap);
    let mut ok = fltk::button::ReturnButton::new(230, h - 44, 94, 30, "Aceptar");
    ok.set_callback({
        let mut window = window.clone();
        move |_| window.hide()
    });
    window.end();
    let (sw, sh) = app::screen_size();
    window.set_pos((sw as i32 - 340) / 2, (sh as i32 - h) / 2);
    window.make_modal(true);
    window.show();
    while window.shown() && app::wait() {}
    Window::delete(window);
}

/// `Some` = aceptado (en abrir y guardar, con la ruta).
pub(crate) fn show_dialog(d: Dialog) -> Option<String> {
    if on_ui_thread() { sync(); }
    match d {
        Dialog::Message(title, text) => { notice(&title, &text); Some(String::new()) }
        Dialog::Confirm(title, text) => {
            dialog::message_title(&title);
            (dialog::choice2_default(&plain(&text), "No", "Sí", "") == Some(1)).then(String::new)
        }
        Dialog::Open(title, f) => choose(dialog::FileDialogType::BrowseFile, &title, &f, ""),
        Dialog::Save(title, f, name) => choose(dialog::FileDialogType::BrowseSaveFile, &title, &f, &name),
    }
}

pub(crate) fn run(base: PathBuf) -> Result<(), String> {
    UI.with(|u| u.set(true));
    BASE.with(|b| *b.borrow_mut() = base);
    let _app = app::App::default();
    app::lock().map_err(|e| e.to_string())?;
    unsafe { app::event_dispatch(watch) };
    set_look();
    set_colors(scene().light);
    RUNNING.store(true, Ordering::SeqCst);
    let mut loaded = false;
    loop {
        sync();
        if !loaded { loaded = true; emit(0, "load", ""); sync(); }
        // temporizadores vencidos
        let now = Instant::now();
        for t in timers().iter_mut() {
            if now >= t.next {
                scene().events.push_back((t.id, "timer", String::new()));
                t.next = (t.next + t.every).max(now);
            }
        }
        // los eventos que haya ahora; los que provoquen ellos, en la vuelta siguiente
        let pending: Vec<_> = scene().events.drain(..).collect();
        for (id, event, value) in pending { emit(id, event, &value); sync(); }
        let asked: Vec<_> = scene().asked.drain(..).collect();
        for (d, reply) in asked { let _ = reply.send(show_dialog(d)); }
        if scene().quit { break; }
        let busy = { let s = scene(); !s.events.is_empty() };
        let next = timers().iter().map(|t| t.next.saturating_duration_since(Instant::now())).min();
        let step = if busy { Some(Duration::ZERO) } else { next };
        match step {
            Some(d) => { let _ = app::wait_for(d.as_secs_f64()); }
            None => { app::wait(); }
        }
    }
    RUNNING.store(false, Ordering::SeqCst);
    // quien espere un diálogo no se queda colgado
    scene().asked.clear();
    VIEW.with(|v| for w in v.borrow_mut().wins.iter_mut() { w.window.hide(); });
    app::flush();
    Ok(())
}
