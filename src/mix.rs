//! Motor del mezclador (`import mix`): decodifica pistas (mp3, wav, ogg, flac, aac), calcula las ondas y el BPM,
//! y las reproduce con dos cubiertas (A y B) con tempo, desfase y volumen propios.

use crate::interp::Value;

#[cfg(feature = "hw")]
mod imp {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, Sample, SampleFormat, SizedSample};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::{Arc, LazyLock, Mutex};

    pub struct Track { pub l: Vec<f32>, pub r: Vec<f32>, pub sr: f64 }

    struct Deck { track: Option<Arc<Track>>, off: f64, rate: f64, gain: f32, cur: f32 }
    struct Eng { decks: [Deck; 2], t: f64, playing: bool }

    static TRACKS: LazyLock<Mutex<HashMap<i64, Arc<Track>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    static ENG: LazyLock<Mutex<Eng>> = LazyLock::new(|| Mutex::new(Eng {
        decks: [Deck { track: None, off: 0.0, rate: 1.0, gain: 1.0, cur: 1.0 }, Deck { track: None, off: 0.0, rate: 1.0, gain: 1.0, cur: 1.0 }],
        t: 0.0, playing: false,
    }));
    thread_local! {
        static SALIDA: RefCell<Option<cpal::Stream>> = const { RefCell::new(None) };
        static NEXT: RefCell<i64> = const { RefCell::new(1) };
    }

    fn eng() -> std::sync::MutexGuard<'static, Eng> { ENG.lock().unwrap_or_else(|e| e.into_inner()) }

    // ---- decodificación ----
    pub fn decode(path: &str) -> Result<Track, String> {
        use symphonia::core::audio::SampleBuffer;
        use symphonia::core::codecs::DecoderOptions;
        use symphonia::core::errors::Error;
        use symphonia::core::formats::FormatOptions;
        use symphonia::core::io::MediaSourceStream;
        use symphonia::core::meta::MetadataOptions;
        use symphonia::core::probe::Hint;
        let file = std::fs::File::open(path).map_err(|e| format!("no puedo abrir '{}': {}", path, e))?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());
        let mut hint = Hint::new();
        if let Some(ext) = std::path::Path::new(path).extension().and_then(|e| e.to_str()) { hint.with_extension(ext); }
        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
            .map_err(|e| format!("formato de audio no reconocido: {}", e))?;
        let mut format = probed.format;
        let track = format.default_track().ok_or("el archivo no tiene audio")?;
        let id = track.id;
        let sr = track.codec_params.sample_rate.ok_or("el archivo no dice su frecuencia de muestreo")? as f64;
        let mut dec = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("no sé decodificar ese audio: {}", e))?;
        let (mut l, mut r) = (Vec::new(), Vec::new());
        let mut sb: Option<SampleBuffer<f32>> = None;
        loop {
            let pkt = match format.next_packet() {
                Ok(p) => p,
                Err(Error::IoError(_)) | Err(Error::ResetRequired) => break,
                Err(e) => return Err(format!("error leyendo el audio: {}", e)),
            };
            if pkt.track_id() != id { continue; }
            match dec.decode(&pkt) {
                Ok(buf) => {
                    let spec = *buf.spec();
                    let ch = spec.channels.count().max(1);
                    if sb.as_ref().map(|b| b.capacity() < buf.capacity() * ch).unwrap_or(true) { sb = Some(SampleBuffer::<f32>::new(buf.capacity() as u64, spec)); }
                    let s = sb.as_mut().unwrap();
                    s.copy_interleaved_ref(buf);
                    for fr in s.samples().chunks(ch) { l.push(fr[0]); r.push(if ch > 1 { fr[1] } else { fr[0] }); }
                }
                Err(Error::DecodeError(_)) => continue,
                Err(_) => break,
            }
        }
        if l.is_empty() { return Err("no se pudo decodificar ningún sonido".into()); }
        Ok(Track { l, r, sr })
    }

    pub fn load(path: &str) -> Result<i64, String> {
        let t = decode(path)?;
        let id = NEXT.with(|n| { let mut n = n.borrow_mut(); let id = *n; *n += 1; id });
        TRACKS.lock().unwrap_or_else(|e| e.into_inner()).insert(id, Arc::new(t));
        Ok(id)
    }
    pub fn track(id: i64) -> Result<Arc<Track>, String> {
        TRACKS.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned().ok_or_else(|| format!("la pista {} no existe", id))
    }

    /// máximo de |x| en bloques de sr/200 (200 por segundo), de 0 a 1000
    pub fn peaks(t: &Track) -> Vec<i64> {
        let blk = ((t.sr / 200.0) as usize).max(1);
        let n = t.l.len().div_ceil(blk);
        (0..n).map(|i| {
            let (s, e) = (i * blk, ((i + 1) * blk).min(t.l.len()));
            let m = (s..e).fold(0f32, |m, j| m.max(t.l[j].abs()).max(t.r[j].abs()));
            (m.min(1.0) * 1000.0) as i64
        }).collect()
    }

    /// (bpm, inicio de la rejilla en s): mismo algoritmo que el mezclador en JS
    pub fn analyse(t: &Track) -> (f64, f64) {
        let sr = t.sr;
        let hop = (sr / 100.0).round().max(1.0) as usize;
        let fs = sr / hop as f64;
        let n = t.l.len();
        let seg_len = n.min((sr * 120.0) as usize);
        let seg_start = ((n as f64 * 0.3 - seg_len as f64 / 2.0).min((n - seg_len) as f64).max(0.0)) as usize;
        let frames = seg_len / hop;
        if frames < 400 { return (120.0, 0.0); }
        let (mut el, mut eh) = (vec![0f64; frames], vec![0f64; frames]);
        let a = 1.0 - (-2.0 * std::f64::consts::PI * 150.0 / sr).exp();
        let mut y = 0.0f64;
        for f in 0..frames {
            let (mut sl, mut sh) = (0.0f64, 0.0f64);
            let s0 = seg_start + f * hop;
            for i in 0..hop {
                let x = (t.l[s0 + i] as f64 + t.r[s0 + i] as f64) * 0.5;
                y += a * (x - y);
                let h = x - y;
                sl += y * y; sh += h * h;
            }
            el[f] = (sl / hop as f64).sqrt(); eh[f] = (sh / hop as f64).sqrt();
        }
        let flux = |e: &Vec<f64>| -> Vec<f64> {
            let mut o = vec![0f64; frames];
            let mut prev = (1.0 + 100.0 * e[0]).ln();
            let mut sum = 0.0;
            for f in 1..frames { let c = (1.0 + 100.0 * e[f]).ln(); let d = c - prev; prev = c; o[f] = d.max(0.0); sum += o[f]; }
            let m = if sum / frames as f64 > 0.0 { sum / frames as f64 } else { 1.0 };
            for v in o.iter_mut() { *v /= m; }
            o
        };
        let (ol, oh) = (flux(&el), flux(&eh));
        let o: Vec<f64> = (0..frames).map(|f| ol[f] + 0.5 * oh[f]).collect();
        let mut ps = vec![0f64; frames + 1];
        for f in 0..frames { ps[f + 1] = ps[f] + o[f]; }
        let mut o2 = vec![0f64; frames + 2];
        for f in 0..frames {
            let lo = f.saturating_sub(50);
            let hi = (f + 50).min(frames - 1);
            let m = (ps[hi + 1] - ps[lo]) / (hi - lo + 1) as f64;
            o2[f] = (o[f] - m).max(0.0);
        }
        let l_min = (fs * 60.0 / 180.0).floor() as usize;
        let l_max = (fs * 60.0 / 70.0).ceil() as usize;
        let mut acs = vec![0f64; l_max + 3];
        for l in l_min.saturating_sub(1)..=l_max + 1 {
            let mut s = 0.0;
            for i in 0..frames.saturating_sub(l) { s += o2[i] * o2[i + l]; }
            acs[l] = s / (frames - l) as f64;
        }
        let (mut best, mut bl) = (-1.0f64, l_min);
        for l in l_min..=l_max {
            let bpm = fs * 60.0 / l as f64;
            let w = (-0.5 * (bpm / 120.0).log2().powi(2)).exp();
            let v = acs[l] * w;
            if v > best { best = v; bl = l; }
        }
        let (y0, y1, y2) = (acs[bl - 1], acs[bl], acs[bl + 1]);
        let den = y0 - 2.0 * y1 + y2;
        let lr = bl as f64 + if den != 0.0 { (0.5 * (y0 - y2) / den).clamp(-0.5, 0.5) } else { 0.0 };
        let bpm0 = fs * 60.0 / lr;
        let score = |b: f64| -> (f64, f64) {
            let pe = fs * 60.0 / b;
            let nb = (((frames - 2) as f64) / pe).floor().max(1.0) as usize;
            let (mut bs, mut bp) = (-1.0f64, 0.0f64);
            let mut ph = 0.0;
            while ph < pe {
                let mut s = 0.0;
                for k in 0..nb {
                    let p = ph + k as f64 * pe;
                    let i = p as usize;
                    if i + 1 >= o2.len() { break; }
                    let fr = p - i as f64;
                    s += o2[i] * (1.0 - fr) + o2[i + 1] * fr;
                }
                s /= nb as f64;
                if s > bs { bs = s; bp = ph; }
                ph += 0.5;
            }
            (bs, bp)
        };
        let (mut bb, mut bs) = (bpm0, -1.0f64);
        let mut b = bpm0 - 2.0;
        while b <= bpm0 + 2.0 { let r = score(b); if r.0 > bs { bs = r.0; bb = b; } b += 0.02; }
        let rb = bb.round();
        if (bb - rb).abs() < 0.05 { bb = rb; }
        let r = score(bb);
        let pt = 60.0 / bb;
        let grid = (seg_start as f64 + r.1 * hop as f64) / sr;
        ((bb * 100.0).round() / 100.0, ((grid % pt) + pt) % pt)
    }

    // ---- reproducción ----
    fn sale<T>(dev: &cpal::Device, cfg: &cpal::StreamConfig) -> Result<cpal::Stream, String>
    where T: SizedSample + Sample + FromSample<f32> {
        let canales = cfg.channels.max(1) as usize;
        let paso = 1.0 / cfg.sample_rate.0 as f64;
        dev.build_output_stream(
            cfg,
            move |salida: &mut [T], _| {
                let mut e = eng();
                for fr in salida.chunks_mut(canales) {
                    let (mut l, mut r) = (0f32, 0f32);
                    if e.playing {
                        let t = e.t;
                        for d in e.decks.iter_mut() {
                            d.cur += (d.gain - d.cur) * 0.002;
                            if let Some(tr) = &d.track {
                                let pos = (t - d.off) * d.rate;
                                if pos >= 0.0 {
                                    let idx = pos * tr.sr;
                                    let i = idx as usize;
                                    if i + 1 < tr.l.len() {
                                        let f = (idx - i as f64) as f32;
                                        l += (tr.l[i] * (1.0 - f) + tr.l[i + 1] * f) * d.cur;
                                        r += (tr.r[i] * (1.0 - f) + tr.r[i + 1] * f) * d.cur;
                                    }
                                }
                            }
                        }
                        e.t += paso;
                    }
                    let (l, r) = ((l * 0.9).tanh() / 0.9, (r * 0.9).tanh() / 0.9);
                    if canales == 1 { fr[0] = <T as Sample>::from_sample((l + r) * 0.5); }
                    else { fr[0] = <T as Sample>::from_sample(l); fr[1] = <T as Sample>::from_sample(r); for x in fr.iter_mut().skip(2) { *x = <T as Sample>::from_sample(0.0f32); } }
                }
            },
            |e| eprintln!("mix: error de salida: {}", e),
            None,
        ).map_err(|e| format!("no puedo abrir la salida de audio: {}", e))
    }

    fn asegura() -> Result<(), String> {
        if SALIDA.with(|s| s.borrow().is_some()) { return Ok(()); }
        let dev = cpal::default_host().default_output_device().ok_or("no hay salida de audio")?;
        let conf = dev.default_output_config().map_err(|e| format!("no puedo leer la salida de audio: {}", e))?;
        let cfg: cpal::StreamConfig = conf.clone().into();
        let flujo = match conf.sample_format() {
            SampleFormat::F32 => sale::<f32>(&dev, &cfg)?,
            SampleFormat::I16 => sale::<i16>(&dev, &cfg)?,
            SampleFormat::U16 => sale::<u16>(&dev, &cfg)?,
            f => return Err(format!("formato de salida no admitido: {:?}", f)),
        };
        flujo.play().map_err(|e| format!("no puedo iniciar la salida de audio: {}", e))?;
        SALIDA.with(|s| *s.borrow_mut() = Some(flujo));
        Ok(())
    }

    pub fn set(deck: i64, track_id: i64, off: f64, rate: f64, gain: f64) -> Result<(), String> {
        let tr = if track_id >= 0 { Some(track(track_id)?) } else { None };
        let mut e = eng();
        let d = e.decks.get_mut(deck as usize).ok_or("la cubierta es 0 (A) o 1 (B)")?;
        d.track = tr; d.off = off; d.rate = rate.clamp(0.25, 4.0); d.gain = gain as f32;
        Ok(())
    }
    pub fn play(t0: f64) -> Result<(), String> { asegura()?; let mut e = eng(); e.t = t0; e.playing = true; Ok(()) }
    pub fn pause() -> f64 { let mut e = eng(); e.playing = false; e.t }
    pub fn seek(t: f64) { eng().t = t; }
    pub fn time() -> f64 { eng().t }
    pub fn playing() -> bool { eng().playing }
    pub fn pick(titulo: &str, filtros: &str) -> String {
        let mut d = rfd::FileDialog::new().set_title(titulo);
        let ext: Vec<&str> = filtros.split([',', ';', ' ']).filter(|s| !s.is_empty()).collect();
        if !ext.is_empty() { d = d.add_filter("Audio", &ext); }
        d.pick_file().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
    }
}

pub fn call(name: &str, a: &[Value]) -> Result<Value, String> {
    #[cfg(not(feature = "hw"))]
    { let _ = a; return Err(format!("{}: no disponible en esta compilación", name)); }
    #[cfg(feature = "hw")]
    {
        use std::rc::Rc;
        use Value::*;
        let f = |v: &Value| -> f64 { match v { Float(x) => *x, Int(i) => *i as f64, _ => 0.0 } };
        let ints = |v: Vec<i64>| Arr(Rc::new(v.into_iter().map(Int).collect()));
        Ok(match (name, a) {
            ("mix.load", [Str(p)]) => Int(imp::load(p)?),
            ("mix.info", [Int(id)]) => { let t = imp::track(*id)?; ints(vec![(t.l.len() as f64 / t.sr * 1000.0) as i64, t.sr as i64]) }
            ("mix.peaks", [Int(id)]) => ints(imp::peaks(&*imp::track(*id)?)),
            ("mix.bpm", [Int(id)]) => { let (b, g) = imp::analyse(&*imp::track(*id)?); ints(vec![(b * 100.0).round() as i64, (g * 1_000_000.0).round() as i64]) }
            ("mix.set", [Int(d), Int(t), o, r, g]) => { imp::set(*d, *t, f(o), f(r), f(g))?; Unit }
            ("mix.play", [t]) => { imp::play(f(t))?; Unit }
            ("mix.pause", []) => Float(imp::pause()),
            ("mix.seek", [t]) => { imp::seek(f(t)); Unit }
            ("mix.time", []) => Float(imp::time()),
            ("mix.playing", []) => Bool(imp::playing()),
            ("mix.pick", [Str(t), Str(fl)]) => Str(Rc::new(imp::pick(t, fl))),
            _ => return Err("llamada a función nativa no válida".into()),
        })
    }
}
