//! Captura de micrófono: `audio.mic_open/mic_rate/mic_available/mic_read/mic_close`.
//! Entrega muestras de 16 bits (mono, entre -32768 y 32767) a la frecuencia del dispositivo.

use crate::interp::Value;

#[cfg(feature = "hw")]
mod imp {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, Sample, SampleFormat, SizedSample};
    use std::cell::RefCell;
    use std::collections::{HashMap, VecDeque};
    use std::sync::{Arc, Mutex};

    const MAX_SEG: usize = 30; // segundos que se guardan si el programa no lee

    struct Mic { _flujo: cpal::Stream, buf: Arc<Mutex<VecDeque<i16>>>, rate: i64 }

    thread_local! {
        static MICS: RefCell<HashMap<i64, Mic>> = RefCell::new(HashMap::new());
        static NEXT: RefCell<i64> = const { RefCell::new(1) };
    }

    pub fn reset() { MICS.with(|m| m.borrow_mut().clear()); NEXT.with(|n| *n.borrow_mut() = 1); }

    fn crea<T>(dev: &cpal::Device, cfg: &cpal::StreamConfig, buf: Arc<Mutex<VecDeque<i16>>>, tope: usize) -> Result<cpal::Stream, String>
    where T: SizedSample + Sample, f32: FromSample<T> {
        let canales = cfg.channels.max(1) as usize;
        dev.build_input_stream(
            cfg,
            move |datos: &[T], _| {
                let mut b = match buf.lock() { Ok(b) => b, Err(_) => return };
                for fr in datos.chunks(canales) {
                    let mut s = 0.0f32;
                    for x in fr { s += x.to_sample::<f32>(); }
                    let v = (s / fr.len() as f32).clamp(-1.0, 1.0);
                    b.push_back((v * 32767.0) as i16);
                }
                while b.len() > tope { b.pop_front(); }
            },
            |e| eprintln!("audio: error del micrófono: {}", e),
            None,
        ).map_err(|e| format!("no puedo abrir el micrófono: {}", e))
    }

    pub fn open() -> Result<i64, String> {
        let host = cpal::default_host();
        let dev = host.default_input_device().ok_or("no hay micrófono (¿permiso de Windows en Privacidad > Micrófono?)")?;
        let conf = dev.default_input_config().map_err(|e| format!("no puedo leer la configuración del micrófono: {}", e))?;
        let rate = conf.sample_rate().0 as i64;
        let tope = rate as usize * MAX_SEG;
        let buf = Arc::new(Mutex::new(VecDeque::with_capacity(rate as usize)));
        let cfg: cpal::StreamConfig = conf.clone().into();
        let flujo = match conf.sample_format() {
            SampleFormat::F32 => crea::<f32>(&dev, &cfg, buf.clone(), tope)?,
            SampleFormat::I16 => crea::<i16>(&dev, &cfg, buf.clone(), tope)?,
            SampleFormat::U16 => crea::<u16>(&dev, &cfg, buf.clone(), tope)?,
            SampleFormat::I32 => crea::<i32>(&dev, &cfg, buf.clone(), tope)?,
            f => return Err(format!("formato de audio no admitido: {:?}", f)),
        };
        flujo.play().map_err(|e| format!("no puedo iniciar el micrófono: {}", e))?;
        let id = NEXT.with(|n| { let mut n = n.borrow_mut(); let id = *n; *n += 1; id });
        MICS.with(|m| m.borrow_mut().insert(id, Mic { _flujo: flujo, buf, rate }));
        Ok(id)
    }

    fn con<T>(h: i64, f: impl FnOnce(&Mic) -> T) -> Result<T, String> {
        MICS.with(|m| m.borrow().get(&h).map(f).ok_or_else(|| format!("el micrófono {} no existe o ya está cerrado", h)))
    }
    pub fn rate(h: i64) -> Result<i64, String> { con(h, |m| m.rate) }
    pub fn available(h: i64) -> Result<i64, String> { con(h, |m| m.buf.lock().map(|b| b.len() as i64).unwrap_or(0)) }
    pub fn read(h: i64, max: usize) -> Result<Vec<i64>, String> {
        con(h, |m| match m.buf.lock() {
            Ok(mut b) => { let n = max.min(b.len()); b.drain(..n).map(|x| x as i64).collect() }
            Err(_) => vec![],
        })
    }

    // ---- reproducción (para la ventana nativa --fltk, que no tiene sonido propio) ----
    thread_local! { static SALIDA: RefCell<Option<cpal::Stream>> = const { RefCell::new(None) }; }

    fn sale<T>(dev: &cpal::Device, cfg: &cpal::StreamConfig, datos: Vec<f32>, rate: f64, repite: bool, vol: f32) -> Result<cpal::Stream, String>
    where T: SizedSample + Sample + FromSample<f32> {
        let canales = cfg.channels.max(1) as usize;
        let paso = rate / cfg.sample_rate.0 as f64;
        let mut pos = 0.0f64;
        dev.build_output_stream(
            cfg,
            move |salida: &mut [T], _| {
                for fr in salida.chunks_mut(canales) {
                    let mut i = pos as usize;
                    if i >= datos.len() && repite && !datos.is_empty() { pos -= datos.len() as f64; i = pos as usize; }
                    let v = if i < datos.len() { datos[i] * vol } else { 0.0 };
                    pos += paso;
                    for x in fr.iter_mut() { *x = <T as Sample>::from_sample(v); }
                }
            },
            |e| eprintln!("audio: error de salida: {}", e),
            None,
        ).map_err(|e| format!("no puedo abrir la salida de audio: {}", e))
    }

    /// Lee un WAV PCM de 8 o 16 bits (mono o estéreo) y devuelve las muestras en mono y su frecuencia.
    fn lee_wav(ruta: &std::path::Path) -> Result<(Vec<f32>, f64), String> {
        let b = std::fs::read(ruta).map_err(|e| format!("no puedo leer '{}': {}", ruta.display(), e))?;
        if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" { return Err("solo sé reproducir archivos WAV en la ventana nativa".into()); }
        let (mut canales, mut rate, mut bits, mut i) = (1usize, 44100u32, 16u16, 12usize);
        while i + 8 <= b.len() {
            let n = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
            let cuerpo = i + 8;
            if &b[i..i + 4] == b"fmt " && cuerpo + 16 <= b.len() {
                if u16::from_le_bytes([b[cuerpo], b[cuerpo + 1]]) != 1 { return Err("el WAV debe ser PCM sin comprimir".into()); }
                canales = (u16::from_le_bytes([b[cuerpo + 2], b[cuerpo + 3]]) as usize).max(1);
                rate = u32::from_le_bytes([b[cuerpo + 4], b[cuerpo + 5], b[cuerpo + 6], b[cuerpo + 7]]);
                bits = u16::from_le_bytes([b[cuerpo + 14], b[cuerpo + 15]]);
            } else if &b[i..i + 4] == b"data" {
                let d = &b[cuerpo..(cuerpo + n).min(b.len())];
                let mut v = Vec::new();
                match bits {
                    16 => for fr in d.chunks_exact(2 * canales) { v.push(fr.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).sum::<f32>() / canales as f32); },
                    8 => for fr in d.chunks_exact(canales) { v.push(fr.iter().map(|&c| (c as f32 - 128.0) / 128.0).sum::<f32>() / canales as f32); },
                    _ => return Err(format!("WAV de {} bits no admitido (usa 8 o 16)", bits)),
                }
                return Ok((v, rate as f64));
            }
            i = cuerpo + n + (n & 1);
        }
        Err("el WAV no tiene datos".into())
    }

    fn reproduce(datos: Vec<f32>, rate: f64, repite: bool, vol: f32) -> Result<(), String> {
        let dev = cpal::default_host().default_output_device().ok_or("no hay salida de audio")?;
        let conf = dev.default_output_config().map_err(|e| format!("no puedo leer la salida de audio: {}", e))?;
        let cfg: cpal::StreamConfig = conf.clone().into();
        let flujo = match conf.sample_format() {
            SampleFormat::F32 => sale::<f32>(&dev, &cfg, datos, rate, repite, vol)?,
            SampleFormat::I16 => sale::<i16>(&dev, &cfg, datos, rate, repite, vol)?,
            SampleFormat::U16 => sale::<u16>(&dev, &cfg, datos, rate, repite, vol)?,
            f => return Err(format!("formato de salida no admitido: {:?}", f)),
        };
        flujo.play().map_err(|e| format!("no puedo iniciar la salida de audio: {}", e))?;
        SALIDA.with(|s| *s.borrow_mut() = Some(flujo));
        Ok(())
    }

    pub fn play_wav(ruta: &std::path::Path, repite: bool, vol: f32) -> Result<(), String> { let (d, r) = lee_wav(ruta)?; reproduce(d, r, repite, vol) }
    pub fn tone(hz: f64, ms: f64) -> Result<(), String> {
        let rate = 44100.0;
        let n = (rate * ms.max(1.0) / 1000.0) as usize;
        let d = (0..n).map(|i| (2.0 * std::f64::consts::PI * hz * i as f64 / rate).sin() as f32 * 0.3).collect();
        reproduce(d, rate, false, 1.0)
    }
    pub fn stop() { SALIDA.with(|s| *s.borrow_mut() = None); }
    pub fn close(h: i64) { MICS.with(|m| { m.borrow_mut().remove(&h); }); }
}

/// Cierra los micrófonos abiertos (se llama al reiniciar el programa).
pub fn reset() {
    #[cfg(feature = "hw")]
    imp::reset();
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    #[cfg(not(feature = "hw"))]
    { let _ = a; return Err(format!("{}: no disponible en esta compilación", name)); }
    #[cfg(feature = "hw")]
    {
        use std::rc::Rc;
        use Value::*;
        Ok(match (name, a) {
            ("audio.mic_open", []) => Int(imp::open()?),
            ("audio.mic_rate", [Int(h)]) => Int(imp::rate(*h)?),
            ("audio.mic_available", [Int(h)]) => Int(imp::available(*h)?),
            ("audio.mic_read", [Int(h), Int(max)]) => Arr(Rc::new(imp::read(*h, (*max).clamp(1, 1 << 24) as usize)?.into_iter().map(Int).collect())),
            ("audio.mic_close", [Int(h)]) => { imp::close(*h); Unit }
            _ => return Err("llamada a función nativa no válida".into()),
        })
    }
}

/// Sonido de la ventana nativa (`--fltk`): WAV, un solo sonido a la vez.
#[allow(dead_code)]
pub fn play_wav(ruta: &std::path::Path, repite: bool, volumen: f32) -> Result<(), String> {
    #[cfg(feature = "hw")]
    { imp::play_wav(ruta, repite, volumen) }
    #[cfg(not(feature = "hw"))]
    { let _ = (ruta, repite, volumen); Err("sonido no disponible en esta compilación".into()) }
}
#[allow(dead_code)]
pub fn tone(hz: f64, ms: f64) -> Result<(), String> {
    #[cfg(feature = "hw")]
    { imp::tone(hz, ms) }
    #[cfg(not(feature = "hw"))]
    { let _ = (hz, ms); Err("sonido no disponible en esta compilación".into()) }
}
#[allow(dead_code)]
pub fn stop() {
    #[cfg(feature = "hw")]
    imp::stop();
}
