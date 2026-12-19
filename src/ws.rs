//! WebSocket: cliente (`net.ws_connect`, `ws://` y `wss://`) y servidor (`net.ws_listen/ws_accept`, solo `ws://`).
//! Los mensajes llegan enteros. La lectura se hace sin bloquear y consultando cada 2 ms, como `net.ready`.

use crate::interp::Value;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::rc::Rc;
use std::time::{Duration, Instant};
use tungstenite::{client::IntoClientRequest, stream::MaybeTlsStream, Error, Message, WebSocket};

struct Ws { sock: WebSocket<MaybeTlsStream<TcpStream>>, queue: VecDeque<String>, open: bool }

/// `pending`: clientes que ya han saludado y esperan su `ws_accept`
struct Server { sock: TcpListener, pending: VecDeque<Ws> }

thread_local! {
    static SERVERS: RefCell<HashMap<i64, Server>> = RefCell::new(HashMap::new());
    static SOCKS: RefCell<HashMap<i64, Ws>> = RefCell::new(HashMap::new());
    static NEXT: RefCell<i64> = const { RefCell::new(1) };
}

/// Cierra todas las conexiones y reinicia los manejadores.
pub fn reset() {
    SOCKS.with(|s| s.borrow_mut().clear());
    SERVERS.with(|s| s.borrow_mut().clear());
    NEXT.with(|n| *n.borrow_mut() = 1);
}

fn tcp(w: &Ws) -> Option<&TcpStream> {
    match w.sock.get_ref() {
        MaybeTlsStream::Plain(s) => Some(s),
        MaybeTlsStream::Rustls(s) => Some(&s.sock),
        _ => None,
    }
}

fn nonblocking(w: &Ws, yes: bool) {
    if let Some(s) = tcp(w) { let _ = s.set_nonblocking(yes); }
}

/// mete en la cola todo lo que ya haya llegado, sin esperar
fn pump(w: &mut Ws) {
    if !w.open { return; }
    nonblocking(w, true);
    loop {
        match w.sock.read() {
            Ok(Message::Text(t)) => w.queue.push_back(t.to_string()),
            Ok(Message::Binary(b)) => w.queue.push_back(String::from_utf8_lossy(&b).into_owned()),
            Ok(_) => {} // ping y pong los contesta la librería; el cierre acaba en error
            Err(Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => { w.open = false; break; }
        }
        if w.queue.len() >= 10_000 { break; }
    }
    nonblocking(w, false);
}

fn new_id() -> i64 {
    NEXT.with(|n| { let mut n = n.borrow_mut(); let id = *n; *n += 1; id })
}

fn add(w: Ws) -> i64 {
    let id = new_id();
    SOCKS.with(|m| m.borrow_mut().insert(id, w));
    id
}

fn listen(port: i64) -> Result<i64, String> {
    if !(0..=65535).contains(&port) { return Err(format!("puerto {} no válido (0 a 65535)", port)); }
    let fail = |e: std::io::Error| format!("no puedo escuchar en el puerto {}: {}", port, if e.kind() == std::io::ErrorKind::AddrInUse { "el puerto ya está en uso".into() } else { e.to_string() });
    let sock = TcpListener::bind(("0.0.0.0", port as u16)).map_err(fail)?;
    sock.set_nonblocking(true).map_err(fail)?;
    let id = new_id();
    SERVERS.with(|m| m.borrow_mut().insert(id, Server { sock, pending: VecDeque::new() }));
    Ok(id)
}

/// atiende a los que estén llamando; quien no hable WebSocket se descarta sin molestar al programa
fn greet(s: &mut Server) {
    while s.pending.len() < 64 {
        let Ok((c, _)) = s.sock.accept() else { break };
        // en Windows la conexión hereda el modo sin bloqueo del servidor
        let _ = c.set_nonblocking(false);
        let _ = c.set_nodelay(true);
        let _ = c.set_read_timeout(Some(Duration::from_secs(2)));
        let _ = c.set_write_timeout(Some(Duration::from_secs(10)));
        if let Ok(sock) = tungstenite::accept(MaybeTlsStream::Plain(c)) {
            let w = Ws { sock, queue: VecDeque::new(), open: true };
            if let Some(t) = tcp(&w) { let _ = t.set_read_timeout(None); }
            s.pending.push_back(w);
        }
    }
}

/// espera (hasta `ms`; sin límite si es negativo) a que haya un cliente
fn client_ready(s: &mut Server, ms: i64) -> bool {
    let end = Instant::now() + Duration::from_millis(ms.max(0) as u64);
    loop {
        greet(s);
        if !s.pending.is_empty() { return true; }
        if ms >= 0 && Instant::now() >= end { return false; }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn with_server<T>(h: i64, f: impl FnOnce(&mut Server) -> T) -> Option<T> {
    SERVERS.with(|m| m.borrow_mut().get_mut(&h).map(f))
}

fn connect(url: &str) -> Result<i64, String> {
    let fail = |why: String| format!("no puedo conectar con '{}': {}", url, why);
    let req = url.into_client_request().map_err(|_| fail("la dirección debe ser ws://servidor:puerto/ruta o wss://...".into()))?;
    let uri = req.uri();
    let secure = match uri.scheme_str() { Some("ws") => false, Some("wss") => true, _ => return Err(fail("la dirección debe empezar por ws:// o wss://".into())) };
    let host = uri.host().ok_or_else(|| fail("falta el servidor".into()))?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = uri.port_u16().unwrap_or(if secure { 443 } else { 80 });
    let addrs = (host.as_str(), port).to_socket_addrs().map_err(|e| fail(e.to_string()))?;
    let mut last = "no encuentro el servidor".to_string();
    let limit = Duration::from_secs(10);
    for a in addrs {
        let s = match TcpStream::connect_timeout(&a, limit) {
            Ok(s) => s,
            Err(e) => { last = if e.kind() == std::io::ErrorKind::ConnectionRefused { "conexión rechazada (¿está el servidor en marcha?)".into() } else { e.to_string() }; continue; }
        };
        let _ = s.set_nodelay(true);
        let _ = s.set_read_timeout(Some(limit));
        let _ = s.set_write_timeout(Some(limit));
        match tungstenite::client_tls(req.clone(), s) {
            Ok((sock, _)) => {
                let w = Ws { sock, queue: VecDeque::new(), open: true };
                if let Some(s) = tcp(&w) { let _ = s.set_read_timeout(None); }
                return Ok(add(w));
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(fail(last))
}

fn with<T>(h: i64, f: impl FnOnce(&mut Ws) -> Result<T, String>) -> Result<T, String> {
    SOCKS.with(|m| match m.borrow_mut().get_mut(&h) {
        Some(w) => f(w),
        None => Err(format!("el WebSocket {} no existe o ya está cerrado", h)),
    })
}

/// ¿hay un mensaje en `ms` milisegundos? (0 = no espera)
fn ready(w: &mut Ws, ms: i64) -> bool {
    let end = Instant::now() + Duration::from_millis(ms.max(0) as u64);
    loop {
        if w.queue.is_empty() { pump(w); }
        if !w.queue.is_empty() { return true; }
        if !w.open || Instant::now() >= end { return false; }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// siguiente mensaje; espera lo que haga falta. "" si la conexión se ha cerrado y no queda ninguno
fn recv(w: &mut Ws) -> String {
    loop {
        if let Some(m) = w.queue.pop_front() { return m; }
        if !w.open { return String::new(); }
        pump(w);
        if w.queue.is_empty() && w.open { std::thread::sleep(Duration::from_millis(2)); }
    }
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    Ok(match (name, a) {
        ("net.ws_connect", [Str(u)]) => Int(connect(u)?),
        ("net.ws_send", [Int(h), Str(t)]) => {
            with(*h, |w| {
                if !w.open { return Err("no se puede enviar: el WebSocket está cerrado".into()); }
                w.sock.send(Message::text(t.as_str())).map_err(|e| { w.open = false; format!("error enviando: {}", e) })
            })?;
            Unit
        }
        ("net.ws_recv", [Int(h)]) => Str(Rc::new(with(*h, |w| Ok(recv(w)))?)),
        ("net.ws_ready", [Int(h), Int(ms)]) => match with_server(*h, |s| client_ready(s, (*ms).max(0))) {
            Some(r) => Bool(r),
            None => Bool(with(*h, |w| Ok(ready(w, *ms)))?),
        },
        ("net.ws_listen", [Int(p)]) => Int(listen(*p)?),
        ("net.ws_accept", [Int(h)]) => {
            let w = with_server(*h, |s| { client_ready(s, -1); s.pending.pop_front() }).flatten().ok_or("ws_accept necesita un servidor creado con net.ws_listen")?;
            Int(add(w))
        }
        ("net.ws_port", [Int(h)]) => Int(with_server(*h, |s| s.sock.local_addr().map(|a| a.port() as i64).unwrap_or(0)).ok_or("ws_port necesita un servidor creado con net.ws_listen")?),
        ("net.ws_open", [Int(h)]) => Bool(with(*h, |w| { pump(w); Ok(w.open || !w.queue.is_empty()) })?),
        ("net.ws_close", [Int(h)]) => {
            SERVERS.with(|m| m.borrow_mut().remove(h));
            if let Some(mut w) = SOCKS.with(|m| m.borrow_mut().remove(h)) {
                let _ = w.sock.close(None);
                let _ = w.sock.flush();
            }
            Unit
        }
        _ => return Err("llamada a función nativa no válida".into()),
    })
}
