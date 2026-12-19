//! Conexiones con manejador entero: sockets TCP (`net.connect/listen/accept/...`) y puertos serie
//! (`serial.*`, que también sirve para Bluetooth clásico SPP, que el sistema ve como un puerto COM).

use crate::interp::Value;
#[cfg(feature = "hw")]
use serialport::SerialPort;
#[cfg(not(feature = "hw"))]
pub trait SerialPort: std::io::Read + std::io::Write {
    fn set_timeout(&mut self, _d: Duration) -> Result<(), String> { Ok(()) }
    fn bytes_to_read(&self) -> Result<u32, String> { Ok(0) }
    fn write_data_terminal_ready(&mut self, _v: bool) -> Result<(), String> { Ok(()) }
    fn write_request_to_send(&mut self, _v: bool) -> Result<(), String> { Ok(()) }
}
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::rc::Rc;
use std::time::Duration;

#[allow(dead_code)]
enum Conn {
    Tcp(TcpStream),
    Listener(TcpListener),
    Serial(Box<dyn SerialPort>),
}

struct Entry { conn: Conn, buf: Vec<u8>, eof: bool, pending: Vec<TcpStream> }

thread_local! {
    static CONNS: RefCell<HashMap<i64, Entry>> = RefCell::new(HashMap::new());
    static NEXT: RefCell<i64> = const { RefCell::new(1) };
}

/// Cierra todas las conexiones y reinicia los manejadores.
pub fn reset() {
    CONNS.with(|c| c.borrow_mut().clear());
    NEXT.with(|n| *n.borrow_mut() = 1);
}

fn add(conn: Conn) -> i64 {
    let id = NEXT.with(|n| { let mut n = n.borrow_mut(); let id = *n; *n += 1; id });
    CONNS.with(|c| c.borrow_mut().insert(id, Entry { conn, buf: vec![], eof: false, pending: vec![] }));
    id
}

fn with<T>(h: i64, f: impl FnOnce(&mut Entry) -> Result<T, String>) -> Result<T, String> {
    CONNS.with(|c| match c.borrow_mut().get_mut(&h) {
        Some(e) => f(e),
        None => Err(format!("la conexión {} no existe o ya está cerrada", h)),
    })
}

fn io_msg(what: &str, e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    let why = match e.kind() {
        TimedOut | WouldBlock => "tiempo de espera agotado".to_string(),
        ConnectionRefused => "conexión rechazada (¿está el servidor en marcha?)".to_string(),
        ConnectionReset | ConnectionAborted | BrokenPipe => "la conexión se ha cerrado".to_string(),
        AddrInUse => "el puerto ya está en uso".to_string(),
        PermissionDenied => "permiso denegado".to_string(),
        NotFound => "no existe".to_string(),
        _ => e.to_string(),
    };
    format!("{}: {}", what, why)
}

fn set_timeout(conn: &mut Conn, ms: i64) -> Result<(), String> {
    let d = if ms <= 0 { None } else { Some(Duration::from_millis(ms as u64)) };
    match conn {
        Conn::Tcp(s) => { s.set_read_timeout(d).and_then(|_| s.set_write_timeout(d)).map_err(|e| io_msg("timeout", &e)) }
        Conn::Serial(p) => p.set_timeout(d.unwrap_or(Duration::from_secs(3600 * 24))).map_err(|e| format!("timeout: {}", e)),
        Conn::Listener(_) => Err("un servidor (listen) no admite timeout; usa uno en la conexión".into()),
    }
}

fn read_raw(e: &mut Entry, max: usize) -> Result<Vec<u8>, String> {
    if !e.buf.is_empty() {
        let n = max.min(e.buf.len());
        return Ok(e.buf.drain(..n).collect());
    }
    let mut tmp = vec![0u8; max.max(1)];
    let r = match &mut e.conn {
        Conn::Tcp(s) => s.read(&mut tmp),
        Conn::Serial(p) => p.read(&mut tmp),
        Conn::Listener(_) => return Err("no se puede leer de un servidor: usa accept".into()),
    };
    match r {
        Ok(0) => { e.eof = true; Ok(vec![]) }
        Ok(n) => { tmp.truncate(n); Ok(tmp) }
        Err(er) => Err(io_msg("error leyendo", &er)),
    }
}

fn read_line(e: &mut Entry) -> Result<String, String> {
    loop {
        if let Some(p) = e.buf.iter().position(|&b| b == b'\n') {
            let mut line: Vec<u8> = e.buf.drain(..=p).collect();
            line.pop();
            if line.last() == Some(&b'\r') { line.pop(); }
            return Ok(String::from_utf8_lossy(&line).into_owned());
        }
        let chunk = {
            let mut tmp = vec![0u8; 4096];
            let r = match &mut e.conn { Conn::Tcp(s) => s.read(&mut tmp), Conn::Serial(p) => p.read(&mut tmp), Conn::Listener(_) => return Err("no se puede leer de un servidor: usa accept".into()) };
            match r {
                Ok(0) => { e.eof = true; let rest = std::mem::take(&mut e.buf); return Ok(String::from_utf8_lossy(&rest).into_owned()); }
                Ok(n) => { tmp.truncate(n); tmp }
                Err(er) => return Err(io_msg("error leyendo", &er)),
            }
        };
        e.buf.extend_from_slice(&chunk);
    }
}

fn write_all(e: &mut Entry, data: &[u8]) -> Result<(), String> {
    let r = match &mut e.conn {
        Conn::Tcp(s) => s.write_all(data).and_then(|_| s.flush()),
        Conn::Serial(p) => p.write_all(data).and_then(|_| p.flush()),
        Conn::Listener(_) => return Err("no se puede enviar por un servidor: usa accept".into()),
    };
    r.map_err(|er| io_msg("error enviando", &er))
}

/// ¿hay algo que leer (o un cliente que aceptar) en `ms` milisegundos? Consulta cada 2 ms.
fn ready(e: &mut Entry, ms: i64) -> Result<bool, String> {
    let end = std::time::Instant::now() + Duration::from_millis(ms.max(0) as u64);
    loop {
        if !e.buf.is_empty() || e.eof || !e.pending.is_empty() { return Ok(true); }
        let r = match &mut e.conn {
            Conn::Listener(l) => {
                let _ = l.set_nonblocking(true);
                let r = match l.accept() {
                    Ok((c, _)) => { let _ = c.set_nonblocking(false); e.pending.push(c); true }
                    Err(er) => er.kind() != std::io::ErrorKind::WouldBlock,
                };
                let _ = l.set_nonblocking(false);
                r
            }
            Conn::Tcp(s) => {
                let _ = s.set_nonblocking(true);
                let mut b = [0u8; 1];
                let r = match s.peek(&mut b) { Ok(0) => { e.eof = true; true } Ok(_) => true, Err(er) => er.kind() != std::io::ErrorKind::WouldBlock };
                let _ = s.set_nonblocking(false);
                r
            }
            Conn::Serial(p) => p.bytes_to_read().map_err(|er| format!("ready: {}", er))? > 0,
        };
        if r { return Ok(true); }
        if std::time::Instant::now() >= end { return Ok(false); }
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[allow(dead_code)]
fn strs(v: Vec<String>) -> Value { Value::Arr(Rc::new(v.into_iter().map(|s| Value::Str(Rc::new(s))).collect())) }

fn bytes_of(v: &Value) -> Result<Vec<u8>, String> {
    match v {
        Value::Arr(a) => a.iter().map(|x| match x { Value::Int(i) if (0..=255).contains(i) => Ok(*i as u8), _ => Err("los bytes deben ser int entre 0 y 255".to_string()) }).collect(),
        _ => Err("se esperaba un array de bytes".into()),
    }
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    use Value::*;
    let s = |t: String| Str(Rc::new(t));
    Ok(match (name, a) {
        // ---- TCP ----
        ("net.connect", [Str(host), Int(port)]) => {
            let addr = format!("{}:{}", host, port);
            let mut last = None;
            let addrs = addr.to_socket_addrs().map_err(|e| format!("no encuentro '{}': {}", host, e))?;
            for sa in addrs {
                match TcpStream::connect_timeout(&sa, Duration::from_secs(10)) { Ok(c) => { let _ = c.set_nodelay(true); return Ok(Int(add(Conn::Tcp(c)))); } Err(e) => last = Some(e) }
            }
            return Err(io_msg(&format!("no puedo conectar con {}", addr), &last.unwrap_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))));
        }
        ("net.listen", [Int(port)]) => {
            if !(0..=65535).contains(port) { return Err(format!("puerto {} no válido (0 a 65535)", port)); }
            let l = TcpListener::bind(("0.0.0.0", *port as u16)).map_err(|e| io_msg(&format!("no puedo escuchar en el puerto {}", port), &e))?;
            Int(add(Conn::Listener(l)))
        }
        ("net.accept", [Int(h)]) => {
            let l = with(*h, |e| match &e.conn { Conn::Listener(l) => l.try_clone().map_err(|er| io_msg("accept", &er)), _ => Err("accept necesita un servidor creado con net.listen".to_string()) })?;
            if let Some(c) = with(*h, |e| Ok(e.pending.pop()))? {
                let _ = c.set_nodelay(true);
                return Ok(Int(add(Conn::Tcp(c))));
            }
            let (c, _) = l.accept().map_err(|e| io_msg("accept", &e))?;
            let _ = c.set_nodelay(true);
            Int(add(Conn::Tcp(c)))
        }
        ("net.ready", [Int(h), Int(ms)]) | ("serial.ready", [Int(h), Int(ms)]) => Bool(with(*h, |e| ready(e, *ms))?),
        ("net.port", [Int(h)]) => Int(with(*h, |e| match &e.conn { Conn::Listener(l) => l.local_addr().map(|a| a.port() as i64).map_err(|er| io_msg("port", &er)), Conn::Tcp(c) => c.local_addr().map(|a| a.port() as i64).map_err(|er| io_msg("port", &er)), _ => Err("no es un socket".to_string()) })?),
        ("net.peer", [Int(h)]) => s(with(*h, |e| match &e.conn { Conn::Tcp(c) => c.peer_addr().map(|a| a.to_string()).map_err(|er| io_msg("peer", &er)), _ => Err("peer necesita una conexión".to_string()) })?),
        ("net.send", [Int(h), Str(t)]) | ("serial.write", [Int(h), Str(t)]) => { with(*h, |e| write_all(e, t.as_bytes()))?; Unit }
        ("net.send_bytes", [Int(h), b]) | ("serial.write_bytes", [Int(h), b]) => { let d = bytes_of(b)?; with(*h, |e| write_all(e, &d))?; Unit }
        ("net.recv", [Int(h), Int(max)]) | ("serial.read", [Int(h), Int(max)]) => s(String::from_utf8_lossy(&with(*h, |e| read_raw(e, (*max).clamp(1, 1 << 24) as usize))?).into_owned()),
        ("net.recv_bytes", [Int(h), Int(max)]) | ("serial.read_bytes", [Int(h), Int(max)]) => {
            let d = with(*h, |e| read_raw(e, (*max).clamp(1, 1 << 24) as usize))?;
            Arr(Rc::new(d.into_iter().map(|b| Int(b as i64)).collect()))
        }
        ("net.recv_line", [Int(h)]) | ("serial.read_line", [Int(h)]) => s(with(*h, read_line)?),
        ("net.eof", [Int(h)]) | ("serial.eof", [Int(h)]) => Bool(with(*h, |e| Ok(e.eof && e.buf.is_empty()))?),
        ("net.timeout_conn", [Int(h), Int(ms)]) | ("serial.timeout", [Int(h), Int(ms)]) => { with(*h, |e| set_timeout(&mut e.conn, *ms))?; Unit }
        ("net.close", [Int(h)]) | ("serial.close", [Int(h)]) => { CONNS.with(|c| c.borrow_mut().remove(h)); Unit }
        // ---- serie ----
        #[cfg(not(feature = "hw"))]
        ("serial.list", []) | ("serial.open", _) => return Err("serial: no disponible en esta compilación (WebAssembly)".into()),
        #[cfg(feature = "hw")]
        ("serial.list", []) => strs(serialport::available_ports().map_err(|e| format!("no puedo listar los puertos serie: {}", e))?.into_iter().map(|p| p.port_name).collect()),
        #[cfg(feature = "hw")]
        ("serial.open", [Str(port), Int(baud)]) => {
            let p = serialport::new(port.as_str(), (*baud).max(1) as u32).timeout(Duration::from_millis(1000)).open().map_err(|e| {
                use serialport::ErrorKind::*;
                let why = match e.kind() { NoDevice => "no existe ese puerto".to_string(), Io(k) if k == std::io::ErrorKind::PermissionDenied => "permiso denegado (¿lo usa otro programa?)".to_string(),
                    Io(k) if k == std::io::ErrorKind::NotFound => "no existe ese puerto".to_string(), _ => e.description.clone() };
                format!("no puedo abrir '{}': {}", port, why)
            })?;
            Int(add(Conn::Serial(p)))
        }
        ("serial.set_dtr", [Int(h), Bool(v)]) => { with(*h, |e| match &mut e.conn { Conn::Serial(p) => p.write_data_terminal_ready(*v).map_err(|er| er.to_string()), _ => Err("no es un puerto serie".into()) })?; Unit }
        ("serial.set_rts", [Int(h), Bool(v)]) => { with(*h, |e| match &mut e.conn { Conn::Serial(p) => p.write_request_to_send(*v).map_err(|er| er.to_string()), _ => Err("no es un puerto serie".into()) })?; Unit }
        ("serial.available", [Int(h)]) => Int(with(*h, |e| match &mut e.conn { Conn::Serial(p) => p.bytes_to_read().map(|n| n as i64 + e.buf.len() as i64).map_err(|er| er.to_string()), _ => Err("no es un puerto serie".into()) })?),
        _ => return Err("llamada a función nativa no válida".into()),
    })
}
