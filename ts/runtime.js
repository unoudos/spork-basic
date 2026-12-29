// ---- runtime de spk para JavaScript/TypeScript (lo añade `spk ts|js|html`; no lo edites en el archivo generado) ----
// int = bigint (64 bits con comprobación de desbordamiento), float = number, string, boolean, array = Array, dict = Map, struct = clase.
const SB_WEB = typeof document !== 'undefined';
const SB_FS = (!SB_WEB && typeof require !== 'undefined') ? require('fs') : null;
const SB_MIN = -(2n ** 63n), SB_MAX = 2n ** 63n - 1n;
class SbError extends Error { constructor(msg, noLine) { super(msg); this.noLine = !!noLine; } }
class SbExit { constructor(code) { this.code = code; } }
const sb_lineNames = new Map();
const sb_at = l => sb_lineNames.get(l) ?? ('línea ' + l);
let sb_buf = [], sb_buflen = 0;
function sb_write(s) {
  if (SB_WEB) { const e = document.getElementById('spork-console'); if (e) { e.append(document.createTextNode(s)); e.scrollTop = e.scrollHeight; } console.log(s.replace(/\n$/, '')); return; }
  sb_buf.push(s); sb_buflen += s.length; if (sb_buflen > 65536) sb_flush();
}
function sb_flush() { if (SB_FS && sb_buf.length) { const t = sb_buf.join(''); sb_buf = []; sb_buflen = 0; let b = Buffer.from(t, 'utf8'), o = 0; while (o < b.length) { try { o += SB_FS.writeSync(1, b, o); } catch (e) { if (e.code !== 'EAGAIN') throw e; } } } }
function sb_errln(t) { if (SB_WEB) { const e = document.getElementById('spork-console'); if (e) e.append(document.createTextNode(t + '\n')); console.error(t); } else { sb_flush(); try { SB_FS.writeSync(2, t + '\n'); } catch (e) {} } }
function sb_unsupported(what) { throw new SbError("'" + what + "' no está disponible en el destino JavaScript"); }

function sb_fmt(f) {
  if (Number.isNaN(f)) return 'NaN';
  if (!Number.isFinite(f)) return f > 0 ? 'inf' : '-inf';
  const r = Number(f.toPrecision(15));
  if (Number.isInteger(r) && Math.abs(r) < 1e15) return (Object.is(r, -0) ? '-0' : String(r)) + '.0';
  let s = String(r);
  if (/e/i.test(s)) s = r.toLocaleString('en-US', { useGrouping: false, maximumFractionDigits: 20 });
  return s;
}
function sb_show(v, top) {
  switch (typeof v) {
    case 'bigint': return v.toString();
    case 'number': return sb_fmt(v);
    case 'boolean': return String(v);
    case 'string': return top ? v : '"' + v + '"';
    case 'function': return '<fn>';
    case 'undefined': return '';
  }
  if (v === null) return '';
  if (Array.isArray(v)) return '[' + v.map(x => sb_show(x)).join(', ') + ']';
  if (v instanceof Map) return '{' + [...v].map(([k, x]) => sb_show(k) + ': ' + sb_show(x)).join(', ') + '}';
  if (v.sbShow) return v.sbShow();
  return String(v);
}
const sb_str = v => sb_show(v, true);
function sb_js(x) { return typeof x === 'bigint' ? Number(x) : x; }
function sb_print(...a) { sb_write(a.map(x => sb_show(x, true)).join(' ') + '\n'); }
function sb_cp(x) {
  if (x === null || typeof x !== 'object') return x;
  if (Array.isArray(x)) return x.map(sb_cp);
  if (x instanceof Map) { const n = new Map(); for (const [k, v] of x) n.set(k, sb_cp(v)); return n; }
  if (x.sbCopy) return x.sbCopy();
  return x;
}
function sb_eq(a, b) {
  const ta = typeof a, tb = typeof b;
  if (ta !== 'object' || tb !== 'object' || a === null || b === null) { if (ta !== tb && (ta === 'bigint' || ta === 'number') && (tb === 'bigint' || tb === 'number')) return Number(a) === Number(b); return a === b; }
  if (Array.isArray(a)) return Array.isArray(b) && a.length === b.length && a.every((x, i) => sb_eq(x, b[i]));
  if (a instanceof Map) { if (!(b instanceof Map) || a.size !== b.size) return false; for (const [k, v] of a) { if (!b.has(k) || !sb_eq(v, b.get(k))) return false; } return true; }
  if (a.sbFields) { if (a.constructor !== b.constructor) return false; const fa = a.sbFields(), fb = b.sbFields(); return fa.every((p, i) => sb_eq(p[1], fb[i][1])); }
  return a === b;
}
const sb_ne = (a, b) => !sb_eq(a, b);
// comparaciones: bigint con bigint, number con number; si se mezclan, JS ya compara bien
function sb_ck(r) { if (r > SB_MAX || r < SB_MIN) throw new SbError('desbordamiento de int'); return r; }
function sb_add(a, b) { return typeof a === 'bigint' && typeof b === 'bigint' ? sb_ck(a + b) : typeof a === 'string' ? a + b : Number(a) + Number(b); }
function sb_sub(a, b) { return typeof a === 'bigint' && typeof b === 'bigint' ? sb_ck(a - b) : Number(a) - Number(b); }
function sb_mul(a, b) { return typeof a === 'bigint' && typeof b === 'bigint' ? sb_ck(a * b) : Number(a) * Number(b); }
function sb_div(a, b) { if (typeof a === 'bigint' && typeof b === 'bigint') { if (b === 0n) throw new SbError('división por cero'); return sb_ck(a / b); } return Number(a) / Number(b); }
function sb_rem(a, b) { if (typeof a === 'bigint' && typeof b === 'bigint') { if (b === 0n) throw new SbError('división por cero'); if (b === -1n && a === SB_MIN) throw new SbError('desbordamiento de int'); return a % b; } return Number(a) % Number(b); }
function sb_neg(a) { if (typeof a === 'bigint') { if (a === SB_MIN) throw new SbError('desbordamiento de int', true); return -a; } return -a; }

const sb_cps = s => Array.from(s);
// string sin pares sustitutos: índice de puntos de código == índice UTF-16, así que no hace falta Array.from (O(n) y con asignación).
// Un solo string en caché: los bucles que recorren el mismo string no lo vuelven a comprobar.
let sb_bs = '', sb_bb = true;
const sb_bmp = s => s === sb_bs ? sb_bb : (sb_bs = s, sb_bb = !/[\ud800-\udfff]/.test(s));
const sb_cpn = s => sb_bmp(s) ? s.length : Array.from(s).length;
const sb_len = x => typeof x === 'string' ? BigInt(sb_cpn(x)) : x instanceof Map ? BigInt(x.size) : BigInt(x.length);
function sb_idx(b, i) {
  // atajo: contador numérico de un bucle sobre un array
  if (typeof i === 'number' && i >= 0 && i < b.length && Array.isArray(b)) return b[i];
  if (Array.isArray(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); return b[Number(i)]; }
  if (typeof b === 'string') { if (sb_bmp(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); return b[Number(i)]; } const c = sb_cps(b); if (i < 0n || i >= BigInt(c.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + c.length + ')'); return c[Number(i)]; }
  if (b instanceof Map) { if (!b.has(i)) throw new SbError('la clave ' + sb_show(i) + ' no existe en el diccionario'); return b.get(i); }
  throw new SbError('no se puede indexar');
}
function sb_set(b, i, v) {
  if (Array.isArray(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); b[Number(i)] = v; }
  else b.set(i, v);
}
const sb_iter = x => typeof x === 'string' ? (sb_bmp(x) ? x.split('') : sb_cps(x)) : x instanceof Map ? [...x.keys()] : x.slice();
const sb_push = (a, x) => { const n = a.slice(); n.push(x); return n; };
const sb_has = (m, k) => m.has(k);
const sb_keys = m => [...m.keys()];
const sb_values = m => [...m.values()];
const sb_remove = (m, k) => { const n = new Map(m); n.delete(k); return n; };
const sb_get = (m, k, d) => m.has(k) ? m.get(k) : d;
const sb_dict = (...p) => new Map(p);

function sb_substr(s, st, n) { if (sb_bmp(s)) { const t = s.length, a = Math.min(Math.max(Number(st), 0), t); return s.slice(a, Math.min(a + Math.max(Number(n), 0), t)); } const c = sb_cps(s), t = c.length; const a = Math.min(Math.max(Number(st), 0), t); const e = Math.min(a + Math.max(Number(n), 0), t); return c.slice(a, e).join(''); }
const sb_upper = s => s.toUpperCase(), sb_lower = s => s.toLowerCase(), sb_trim = s => s.trim();
function sb_find(s, sub) { const i = s.indexOf(sub); return i < 0 ? -1n : BigInt(sb_bmp(s) ? i : sb_cpn(s.slice(0, i))); }
const sb_contains = (s, sub) => s.includes(sub), sb_starts_with = (s, p) => s.startsWith(p), sb_ends_with = (s, p) => s.endsWith(p);
const sb_replace = (s, f, t) => f === '' ? s : s.split(f).join(t);
const sb_split = (s, sep) => sep === '' ? (sb_bmp(s) ? s.split('') : sb_cps(s)) : s.split(sep);
const sb_join = (a, sep) => a.join(sep);
const sb_utf8 = s => new TextEncoder().encode(s);
function sb_repeat(s, n) { if (n < 0n) throw new SbError('repeat: el número de veces no puede ser negativo'); if (BigInt(sb_utf8(s).length) * n > 1000000000n) throw new SbError('repeat: resultado demasiado grande'); return s.repeat(Number(n)); }
function sb_chr(n) { if (n < 0n || n > 0x10FFFFn || (n >= 0xD800n && n <= 0xDFFFn)) throw new SbError('chr: ' + n + ' no es un carácter Unicode válido'); return String.fromCodePoint(Number(n)); }
function sb_ord(s) { if (s === '') throw new SbError('ord: el string está vacío'); return BigInt(s.codePointAt(0)); }
function sb_int(x) {
  if (typeof x === 'bigint') return x;
  if (typeof x === 'boolean') return x ? 1n : 0n;
  if (typeof x === 'number') { if (Number.isNaN(x)) return 0n; if (x >= 9.223372036854776e18) return SB_MAX; if (x <= -9.223372036854776e18) return SB_MIN; return BigInt(Math.trunc(x)); }
  const t = x.trim(); if (!/^[+-]?\d+$/.test(t)) throw new SbError("'" + x + "' no es un int"); const v = BigInt(t); if (v > SB_MAX || v < SB_MIN) throw new SbError("'" + x + "' no es un int"); return v;
}
function sb_float(x) {
  if (typeof x === 'number') return x; if (typeof x === 'bigint') return Number(x); if (typeof x === 'boolean') return x ? 1 : 0;
  const t = x.trim(); if (t === '' || !/^[+-]?(\d+\.?\d*([eE][+-]?\d+)?|\.\d+([eE][+-]?\d+)?|inf|nan|infinity)$/i.test(t)) throw new SbError("'" + x + "' no es un float"); return Number(t);
}
const sb_sqrt = x => Math.sqrt(Number(x)), sb_abs = x => typeof x === 'bigint' ? (x < 0n ? -x : x) : Math.abs(x), sb_n = x => Number(x);
const sb_random = n => n <= 0n ? 0n : BigInt(Math.floor(Math.random() * Number(n)));
function sb_input(p) { sb_write(p ?? ''); if (SB_WEB) return prompt(p ?? '') ?? ''; sb_flush(); const b = Buffer.alloc(1); let s = []; try { for (;;) { const n = SB_FS.readSync(0, b, 0, 1, null); if (n === 0 || b[0] === 10) break; s.push(b[0]); } } catch (e) {} return Buffer.from(s).toString('utf8').replace(/\r$/, ''); }
function sb_exit(code) { throw new SbExit(Number(code)); }
let sb_args = [];
function sb_done(code) { sb_flush(); if (code !== 0 && !SB_WEB) process.exit(code); }
// posiciones [archivo, línea] de una pila (V8: «at f (url:l:c)»; Firefox/Safari: «f@url:l:c»)
function sb_frames(st) { const r = []; for (const l of String(st).split('\n')) { const m = /([^\s()@]+):(\d+):\d+\)?\s*$/.exec(l); if (m) r.push([m[1], +m[2]]); } return r; }
// línea del .sb donde falló: primera posición de la pila dentro del programa, traducida con sb_map (generado junto al programa)
function sb_lineOf(e) {
  if (e && e.sbLine) return e.sbLine;
  try {
    const p = sb_frames(sb_p0)[0]; if (!p) return 0;
    for (const [f, n] of sb_frames(e.stack)) {
      if (f !== p[0] || n < p[1]) continue;
      const rel = n - p[1]; let l = 0;
      for (let i = 0; i < sb_map.length && sb_map[i] <= rel; i += 2) l = sb_map[i + 1];
      return l;
    }
  } catch (_) {}
  return 0;
}
let sb_ln = 0;
function sb_fail(e) {
  if (e instanceof SbExit) return e.code;
  if (e instanceof SbError) { sb_flush(); sb_errln('Error de ejecución: ' + (e.noLine || !(sb_ln = sb_lineOf(e)) ? '' : sb_at(sb_ln) + ': ') + e.message); return 1; }
  if (e instanceof RangeError && /call stack/i.test(e.message)) { sb_flush(); sb_errln('Error de ejecución: desbordamiento de pila'); return 1; }
  throw e;
}
function sb_run(body) {
  let r;
  try { r = body(); } catch (e) { return sb_done(sb_fail(e)); }
  if (r && typeof r.then === 'function') r.then(() => sb_done(0), e => sb_done(sb_fail(e))); else sb_done(0);
}

// ---- funciones nativas ----
const nat_err_fail = m => { throw new SbError(m); };
const nat_math_sqrt = Math.sqrt, nat_math_abs = Math.abs, nat_math_sin = Math.sin, nat_math_cos = Math.cos, nat_math_tan = Math.tan;
const nat_math_asin = Math.asin, nat_math_acos = Math.acos, nat_math_atan = Math.atan, nat_math_sinh = Math.sinh, nat_math_cosh = Math.cosh, nat_math_tanh = Math.tanh;
const nat_math_exp = Math.exp, nat_math_log = Math.log, nat_math_log2 = Math.log2, nat_math_log10 = Math.log10, nat_math_floor = Math.floor, nat_math_ceil = Math.ceil;
const nat_math_round = x => !Number.isFinite(x) ? x : (x < 0 ? -Math.floor(-x + 0.5) : Math.floor(x + 0.5));
const nat_math_trunc = Math.trunc, nat_math_cbrt = Math.cbrt, nat_math_pow = Math.pow, nat_math_atan2 = Math.atan2, nat_math_hypot = Math.hypot;
const nat_math_min = Math.min, nat_math_max = Math.max;
function sb_pad(s, w, c, left, center) {
  const n = sb_cpn(s), pad = Number(w) - n; if (pad <= 0 || c === '') return s;
  const cp = sb_cps(c)[0], fill = k => cp.repeat(k);
  return center ? fill(Math.floor(pad / 2)) + s + fill(pad - Math.floor(pad / 2)) : left ? fill(pad) + s : s + fill(pad);
}
const nat_text_pad_left = (s, w, c) => sb_pad(s, w, c, true, false), nat_text_pad_right = (s, w, c) => sb_pad(s, w, c, false, false), nat_text_center = (s, w, c) => sb_pad(s, w, c, false, true);
const nat_text_trim_left = s => s.trimStart(), nat_text_trim_right = s => s.trimEnd();
const nat_text_reverse = s => sb_cps(s).reverse().join('');
function nat_text_count(s, sub) { if (sub === '') return 0n; let c = 0n, i = s.indexOf(sub); while (i >= 0) { c++; i = s.indexOf(sub, i + sub.length); } return c; }
function nat_text_index_of(s, sub, from) { const c = sb_cps(s); const f = Math.min(Math.max(Number(from), 0), c.length); const start = c.slice(0, f).join('').length; const i = s.indexOf(sub, start); return i < 0 ? -1n : BigInt(sb_cpn(s.slice(0, i))); }
function nat_text_last_index_of(s, sub) { const i = s.lastIndexOf(sub); return i < 0 ? -1n : BigInt(sb_cpn(s.slice(0, i))); }
function nat_text_lines(s) { const l = s.split('\n'); if (l.length && l[l.length - 1] === '') l.pop(); return l.map(x => x.replace(/\r$/, '')); }
const nat_text_words = s => s.trim().split(/\s+/).filter(x => x !== '');
const nat_text_capitalize = s => { const c = sb_cps(s); return c.length ? c[0].toUpperCase() + c.slice(1).join('').toLowerCase() : s; };
const nat_text_title = s => s.split(' ').map(nat_text_capitalize).join(' ');
const nat_text_is_int = s => /^[+-]?\d+$/.test(s.trim()) && BigInt(s.trim()) <= SB_MAX && BigInt(s.trim()) >= SB_MIN;
const nat_text_is_float = s => { const t = s.trim(); return t !== '' && /^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/.test(t) && Number.isFinite(Number(t)); };
const nat_text_is_blank = s => s.trim() === '';
const nat_text_is_alpha = s => s !== '' && /^\p{L}+$/u.test(s), nat_text_is_digit = s => /^[0-9]+$/.test(s);
const nat_text_left = (s, n) => sb_substr(s, 0n, n);
const nat_text_right = (s, n) => { const l = sb_cpn(s); return sb_substr(s, BigInt(Math.max(l - Math.max(Number(n), 0), 0)), BigInt(l)); };
const nat_text_strip_prefix = (s, p) => s.startsWith(p) ? s.slice(p.length) : s, nat_text_strip_suffix = (s, p) => p !== '' && s.endsWith(p) ? s.slice(0, s.length - p.length) : s;
const nat_text_replace_first = (s, f, t) => { if (f === '') return s; const i = s.indexOf(f); return i < 0 ? s : s.slice(0, i) + t + s.slice(i + f.length); };
const nat_text_fixed = (x, d) => Number.isFinite(x) ? x.toFixed(Math.min(Math.max(Number(d), 0), 30)) : sb_fmt(x);
const nat_text_hex = n => BigInt.asUintN(64, n).toString(16), nat_text_bin = n => BigInt.asUintN(64, n).toString(2);
function nat_text_from_hex(s) { const t = s.trim().replace(/^0x/, ''); if (!/^[+-]?[0-9a-fA-F]+$/.test(t)) throw new SbError("'" + s + "' no es un número hexadecimal"); return BigInt.asIntN(64, BigInt('0x' + t.replace(/^[+-]/, '')) * (t[0] === '-' ? -1n : 1n)); }
function nat_text_from_bin(s) { const t = s.trim().replace(/^0b/, ''); if (!/^[01]+$/.test(t)) throw new SbError("'" + s + "' no es un número binario"); return BigInt.asIntN(64, BigInt('0b' + t)); }
function nat_text_format(f, args) {
  let o = '', i = 0, k = 0;
  while (i < f.length) {
    const c = f[i];
    if (c === '{' && f[i + 1] === '{') { o += '{'; i += 2; }
    else if (c === '}' && f[i + 1] === '}') { o += '}'; i += 2; }
    else if (c === '{' && f[i + 1] === '}') { if (k >= args.length) throw new SbError('text.format: faltan argumentos para los {}'); o += args[k++]; i += 2; }
    else { o += c; i++; }
  }
  return o;
}
const nat_text_base64 = s => { let b = ''; for (const c of sb_utf8(s)) b += String.fromCharCode(c); return btoa(b); };
const nat_text_from_base64 = s => { const t = s.trim(), q = t.replace(/=+$/, ''); if (!/^[A-Za-z0-9+/]*={0,2}$/.test(t)) throw new SbError('base64 no válido'); const b = atob(q.length % 4 === 1 ? q.slice(0, -1) : q); return new TextDecoder('utf-8', { ignoreBOM: true }).decode(Uint8Array.from(b, c => c.charCodeAt(0))); };
function nat_net_encode(s) { let o = ''; for (const b of sb_utf8(s)) { const c = String.fromCharCode(b); o += /[A-Za-z0-9\-_.~]/.test(c) ? c : '%' + b.toString(16).toUpperCase().padStart(2, '0'); } return o; }

// ---- local_storage / session_storage ----
// En una página son el localStorage / sessionStorage del navegador (si no se pueden usar, vive en memoria);
// en bun/node `local_storage` se guarda en spork_local_storage.json (carpeta actual) y `session_storage` solo en memoria.
function sb_store(kind) {
  const mem = new Map();
  if (SB_WEB) {
    let w = null;
    try { w = kind === 'local' ? window.localStorage : window.sessionStorage; w.getItem('__sb__'); } catch (e) { w = null; }
    if (!w) return { get: k => mem.get(k), has: k => mem.has(k), set: (k, v) => { mem.set(k, v); }, remove: k => { mem.delete(k); }, clear: () => mem.clear(), keys: () => [...mem.keys()] };
    return { get: k => w.getItem(k) ?? undefined, has: k => w.getItem(k) !== null, set: (k, v) => { try { w.setItem(k, v); } catch (e) { throw new SbError(kind + '_storage: no se pudo guardar (' + (e.name || e) + ')'); } }, remove: k => w.removeItem(k), clear: () => w.clear(),
      keys: () => { const r = []; for (let i = 0; i < w.length; i++) r.push(w.key(i)); return r; } };
  }
  if (kind === 'local') {
    const F = 'spork_local_storage.json', fs = require('fs');
    try { const o = JSON.parse(fs.readFileSync(F, 'utf8')); for (const k of Object.keys(o)) if (typeof o[k] === 'string') mem.set(k, o[k]); } catch (e) {}
    const save = () => { try { fs.writeFileSync(F, JSON.stringify(Object.fromEntries(mem), null, 2)); } catch (e) { throw new SbError('local_storage: no puedo guardar ' + F + ': ' + e.message); } };
    return { get: k => mem.get(k), has: k => mem.has(k), set: (k, v) => { mem.set(k, v); save(); }, remove: k => { if (mem.delete(k)) save(); }, clear: () => { mem.clear(); save(); }, keys: () => [...mem.keys()] };
  }
  return { get: k => mem.get(k), has: k => mem.has(k), set: (k, v) => { mem.set(k, v); }, remove: k => { mem.delete(k); }, clear: () => mem.clear(), keys: () => [...mem.keys()] };
}
let sb_local_s = null, sb_session_s = null;
const sb_ls = () => sb_local_s || (sb_local_s = sb_store('local')), sb_ss = () => sb_session_s || (sb_session_s = sb_store('session'));
// móvil en el navegador: ubicación y vibración de la propia página; no hay segundo plano con la pantalla apagada
let sb_gps_id = null; const sb_gps_q = [];
function nat_os_gps_start() {
  if (typeof navigator === 'undefined' || !navigator.geolocation) return false;
  if (sb_gps_id !== null) return true;
  return new Promise(done => {
    let first = true;
    sb_gps_id = navigator.geolocation.watchPosition(p => {
      const c = p.coords;
      if (sb_gps_q.length >= 3600) sb_gps_q.shift();
      sb_gps_q.push(JSON.stringify({ lat: c.latitude, lon: c.longitude, vel: c.speed ?? -1, precision: c.accuracy, hora: p.timestamp / 1000 }));
      if (first) { first = false; done(true); }
    }, e => {
      if (first && e.code === 1) { first = false; nat_os_gps_stop(); done(false); }
    }, { enableHighAccuracy: true });
  });
}
const nat_os_gps_next = () => sb_gps_q.shift() ?? '';
function nat_os_gps_stop() { if (sb_gps_id !== null) { navigator.geolocation.clearWatch(sb_gps_id); sb_gps_id = null; } sb_gps_q.length = 0; }
const nat_os_vibrate = ms => { if (typeof navigator !== 'undefined' && navigator.vibrate) navigator.vibrate(Number(ms)); };
const nat_os_background = () => false;
const nat_local_storage_get = k => sb_ls().get(k) ?? '';
const nat_local_storage_has = k => sb_ls().has(k);
const nat_local_storage_set = (k, v) => { sb_ls().set(k, v); };
const nat_local_storage_remove = k => { sb_ls().remove(k); };
const nat_local_storage_clear = () => { sb_ls().clear(); };
const nat_local_storage_keys = () => sb_ls().keys().sort();
const nat_session_storage_get = k => sb_ss().get(k) ?? '';
const nat_session_storage_has = k => sb_ss().has(k);
const nat_session_storage_set = (k, v) => { sb_ss().set(k, v); };
const nat_session_storage_remove = k => { sb_ss().remove(k); };
const nat_session_storage_clear = () => { sb_ss().clear(); };
const nat_session_storage_keys = () => sb_ss().keys().sort();

// ---- sql (SQLite) ----
// Solo en una página abierta con spk (`#@htv`, `#@htx`, `#@html` en ventana): el SQLite es el de spk (Rust), al que la página llega con `__spkui.invoke('sql', …)`.
// En un navegador normal, o con bun/node, no hay SQLite.
async function sb_sql(op, a) {
  if (typeof __spkui === 'undefined' || !__spkui.invoke) throw new SbError('sql solo está disponible con spk (ventana o consola), no en un navegador normal');
  const r = await __spkui.invoke('sql', Object.assign({ op }, a));
  if (r && r.err) throw new SbError(r.err);
  return r ? r.v : undefined;
}
const nat_sql_open = async ruta => BigInt(await sb_sql('open', { ruta }));
const nat_sql_close = async db => { await sb_sql('close', { db: Number(db) }); };
const nat_sql_run = async (db, sql) => { await sb_sql('run', { db: Number(db), sql }); };
const nat_sql_exec = async (db, sql) => BigInt(await sb_sql('exec', { db: Number(db), sql, p: [] }));
const nat_sql_exec_with = async (db, sql, valores) => BigInt(await sb_sql('exec', { db: Number(db), sql, p: valores.map(String) }));
const nat_sql_last_id = async db => BigInt(await sb_sql('last_id', { db: Number(db) }));
const nat_sql_query = async (db, sql) => sb_sql('query', { db: Number(db), sql, p: [] });
const nat_sql_query_with = async (db, sql, valores) => sb_sql('query', { db: Number(db), sql, p: valores.map(String) });

// ---- os / time ----
const sb_env = new Map();
const nat_os_platform = () => SB_WEB ? 'web' : ({ win32: 'windows', darwin: 'macos' }[process.platform] ?? process.platform);
const nat_os_cwd = () => SB_WEB ? '/' : process.cwd();
const nat_os_env = n => sb_env.get(n) ?? (SB_WEB ? '' : (process.env[n] ?? ''));
const nat_os_has_env = n => sb_env.has(n) || (!SB_WEB && n in process.env);
function nat_os_set_env(n, v) { if (n === '' || n.includes('=') || n.includes('\0') || v.includes('\0')) throw new SbError('nombre de variable no válido'); sb_env.set(n, v); }
const nat_os_exit = c => sb_exit(c);
const nat_os_args = () => sb_args.slice();
function nat_os_chdir(p) { try { process.chdir(p); } catch (e) { throw new SbError("no puedo entrar en '" + p + "': no existe"); } }
function nat_os_run(c) { sb_flush(); const r = require('child_process').spawnSync(c, { shell: true, stdio: 'inherit', env: { ...process.env, ...Object.fromEntries(sb_env) } }); return BigInt(r.status ?? -1); }
function nat_os_output(c) { sb_flush(); const r = require('child_process').spawnSync(c, { shell: true, stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, ...Object.fromEntries(sb_env) } }); return String(r.stdout ?? ''); }
const nat_time_millis = () => BigInt(Date.now()), nat_time_now = () => Date.now() / 1000;
const nat_time_clock = (() => { const t0 = performance.now(); return () => (performance.now() - t0) / 1000; })();
function nat_time_sleep(s) { sb_flush(); if (SB_WEB) return new Promise(r => setTimeout(r, Math.max(0, Number(s) * 1000))); const end = Date.now() + Number(s) * 1000; if (typeof SharedArrayBuffer !== 'undefined') { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, Math.max(0, end - Date.now())); } else while (Date.now() < end); }
function sb_date(t, utc) { const x = Number(t); if (!Number.isFinite(x)) throw new SbError('fecha no válida'); const d = new Date(Math.floor(x) * 1000); if (Number.isNaN(d.getTime())) throw new SbError('fecha fuera de rango'); return d; }
function sb_dparts(d, utc) { const g = n => utc ? d['getUTC' + n]() : d['get' + n](); const wd = g('Day'); return { y: g('FullYear'), mo: g('Month') + 1, d: g('Date'), h: g('Hours'), mi: g('Minutes'), s: g('Seconds'), wd: wd === 0 ? 7 : wd }; }
const nat_time_local = t => { const p = sb_dparts(sb_date(t), false); return [p.y, p.mo, p.d, p.h, p.mi, p.s, p.wd].map(BigInt); };
const nat_time_utc = t => { const p = sb_dparts(sb_date(t), true); return [p.y, p.mo, p.d, p.h, p.mi, p.s, p.wd].map(BigInt); };
const SB_DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'], SB_MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
function sb_strftime(d, f, utc) {
  const p = sb_dparts(d, utc), z = (n, w = 2) => String(n).padStart(w, '0'); let o = '';
  for (let i = 0; i < f.length; i++) {
    if (f[i] !== '%') { o += f[i]; continue; }
    i++; if (i >= f.length) throw new SbError("formato de fecha no válido: '" + f + "'");
    switch (f[i]) {
      case 'Y': o += p.y; break; case 'y': o += z(p.y % 100); break; case 'm': o += z(p.mo); break; case 'd': o += z(p.d); break; case 'e': o += String(p.d).padStart(2, ' '); break;
      case 'H': o += z(p.h); break; case 'M': o += z(p.mi); break; case 'S': o += z(p.s); break; case 'I': o += z(p.h % 12 === 0 ? 12 : p.h % 12); break; case 'p': o += p.h < 12 ? 'AM' : 'PM'; break;
      case 'j': { const st = utc ? Date.UTC(p.y, 0, 1) : new Date(p.y, 0, 1).getTime(); const cur = utc ? Date.UTC(p.y, p.mo - 1, p.d) : new Date(p.y, p.mo - 1, p.d).getTime(); o += z(Math.round((cur - st) / 864e5) + 1, 3); break; }
      case 'a': o += SB_DAYS[p.wd - 1].slice(0, 3); break; case 'A': o += SB_DAYS[p.wd - 1]; break;
      case 'b': o += SB_MONTHS[p.mo - 1].slice(0, 3); break; case 'B': o += SB_MONTHS[p.mo - 1]; break;
      case 'F': o += p.y + '-' + z(p.mo) + '-' + z(p.d); break; case 'T': o += z(p.h) + ':' + z(p.mi) + ':' + z(p.s); break; case 'u': o += p.wd; break; case '%': o += '%'; break;
      default: throw new SbError("formato de fecha no válido: '" + f + "'");
    }
  }
  return o;
}
const nat_time_format = (t, f) => sb_strftime(sb_date(t), f, false), nat_time_format_utc = (t, f) => sb_strftime(sb_date(t), f, true);
function sb_make(y, mo, d, h, mi, s, utc) {
  y = Number(y); mo = Number(mo); d = Number(d); h = Number(h); mi = Number(mi); s = Number(s);
  const dt = utc ? new Date(Date.UTC(y, mo - 1, d, h, mi, s)) : new Date(y, mo - 1, d, h, mi, s);
  const g = n => utc ? dt['getUTC' + n]() : dt['get' + n]();
  if (mo < 1 || mo > 12 || d < 1 || h < 0 || h > 23 || mi < 0 || mi > 59 || s < 0 || s > 59 || g('Month') + 1 !== mo || g('Date') !== d) throw new SbError('fecha u hora no válida');
  return dt.getTime() / 1000;
}
const nat_time_make = (...a) => sb_make(...a, false), nat_time_make_utc = (...a) => sb_make(...a, true);

function ui_wait(ms) { return nat_time_sleep(Number(ms) / 1000); }
// ui.web en node: no hay ventana propia, así que la página se abre en el navegador y el programa termina
function nat_ui_web(p) {
  if (SB_WEB) sb_unsupported('ui_web');
  const abs = /^https?:/.test(p) ? p : require('path').resolve(p);
  if (abs === p || SB_FS.existsSync(abs)) {
    const cmd = process.platform === 'win32' ? 'explorer.exe' : process.platform === 'darwin' ? 'open' : 'xdg-open';
    const r = require('child_process').spawnSync(cmd, [abs], { stdio: 'ignore' });
    sb_print(r.error ? 'Abre en el navegador: ' + abs : 'Abierto en el navegador: ' + abs);
  } else throw new SbError("ui.web: no existe '" + p + "'");
  sb_flush(); process.exit(0);
}

// ---- fs (node) ----
function sb_ioerr(what, p, e) { const why = e.code === 'ENOENT' ? 'no existe' : e.code === 'EACCES' || e.code === 'EPERM' ? 'permiso denegado' : e.code === 'EEXIST' ? 'ya existe' : e.message; return new SbError('no puedo ' + what + " '" + p + "': " + why); }
function sb_fsx(what, p, f) { if (!SB_FS) sb_unsupported('fs'); try { return f(); } catch (e) { if (e instanceof SbError) throw e; throw sb_ioerr(what, p, e); } }
const nat_fs_read = p => sb_fsx('leer', p, () => SB_FS.readFileSync(p, 'utf8'));
const nat_fs_lines = p => nat_text_lines(nat_fs_read(p));
const nat_fs_read_bytes = (p, a, n) => { if (a < 0n || n < 0n) throw new SbError('fs.read_bytes: inicio y cuantos no pueden ser negativos'); return sb_fsx('leer', p, () => { const fd = SB_FS.openSync(p, 'r'); try { const b = Buffer.alloc(Number(n)); const r = SB_FS.readSync(fd, b, 0, Number(n), Number(a)); return Array.from(b.subarray(0, r), x => BigInt(x)); } finally { SB_FS.closeSync(fd); } }); };
const nat_fs_write = (p, t) => sb_fsx('escribir', p, () => SB_FS.writeFileSync(p, t));
const nat_fs_append = (p, t) => sb_fsx('escribir', p, () => SB_FS.appendFileSync(p, t));
const nat_fs_exists = p => SB_FS ? SB_FS.existsSync(p) : SB_WEB && SB_FILES.has(p);
const nat_fs_is_dir = p => !!SB_FS && SB_FS.existsSync(p) && SB_FS.statSync(p).isDirectory();
const nat_fs_size = p => sb_fsx('leer', p, () => BigInt(SB_FS.statSync(p).size));
const nat_fs_remove = p => SB_WEB && !SB_FS ? sb_web_borra(p) : sb_fsx('borrar', p, () => { if (SB_FS.statSync(p).isDirectory()) SB_FS.rmdirSync(p); else SB_FS.unlinkSync(p); });
const nat_fs_mkdir = p => SB_WEB ? undefined : sb_fsx('crear la carpeta', p, () => { SB_FS.mkdirSync(p, { recursive: true }); });
const nat_fs_list = p => sb_fsx('listar', p, () => SB_FS.readdirSync(p).sort());

// ---- escribir bytes / PNG; en la página son archivos en memoria (SB_FILES) y el PNG además se descarga ----
function sb_web_borra(p) { const u = SB_FILES.get(p); if (u) { URL.revokeObjectURL(u); SB_FILES.delete(p); } }
function sb_web_guarda(p, blob, descarga) {
  sb_web_borra(p);
  const u = URL.createObjectURL(blob); SB_FILES.set(p, u);
  if (descarga) { const a = document.createElement('a'); a.href = u; a.download = p.split('/').pop(); document.body.appendChild(a); a.click(); a.remove(); }
}
const sb_mime = p => /\.wav$/i.test(p) ? 'audio/wav' : /\.png$/i.test(p) ? 'image/png' : 'application/octet-stream';
const sb_u8 = a => Uint8Array.from(a, v => Math.max(0, Math.min(255, Number(v))));
function nat_fs_write_bytes(p, b) {
  if (SB_WEB && !SB_FS) return sb_web_guarda(p, new Blob([sb_u8(b)], { type: sb_mime(p) }), false);
  sb_fsx('escribir', p, () => SB_FS.writeFileSync(p, Buffer.from(sb_u8(b))));
}
function nat_fs_write_png(p, w, h, rgb) {
  w = Number(w); h = Number(h);
  if (w <= 0 || h <= 0 || rgb.length !== w * h * 3) throw new SbError('fs.write_png: se esperaban ' + (w * h * 3) + ' valores (ancho × alto × 3) y llegaron ' + rgb.length);
  const d = sb_u8(rgb);
  if (SB_WEB && !SB_FS) {
    const c = document.createElement('canvas'); c.width = w; c.height = h;
    const g = c.getContext('2d'), im = g.createImageData(w, h);
    for (let i = 0, j = 0, k = 0; i < w * h; i++) { im.data[j++] = d[k++]; im.data[j++] = d[k++]; im.data[j++] = d[k++]; im.data[j++] = 255; }
    g.putImageData(im, 0, 0);
    sb_web_guarda(p, new Blob([], { type: 'image/png' }), false);   // la ruta existe ya (fs.exists); el PNG real llega con toBlob
    c.toBlob(b => { if (b) sb_web_guarda(p, b, true); }, 'image/png');
    return;
  }
  const z = require('zlib'), raw = Buffer.alloc(h * (w * 3 + 1));
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; Buffer.from(d.buffer, y * w * 3, w * 3).copy(raw, y * (w * 3 + 1) + 1); }
  const T = new Int32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320 ^ (c >>> 1) : c >>> 1; T[n] = c; }
  const crc = b => { let c = -1; for (const x of b) c = T[(c ^ x) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
  const ch = (t, data) => { const a = Buffer.alloc(8 + data.length + 4); a.writeUInt32BE(data.length, 0); a.write(t, 4, 'latin1'); data.copy(a, 8); a.writeUInt32BE(crc(a.subarray(4, 8 + data.length)), 8 + data.length); return a; };
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 2;
  sb_fsx('escribir', p, () => SB_FS.writeFileSync(p, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), ch('IHDR', ih), ch('IDAT', z.deflateSync(raw)), ch('IEND', Buffer.alloc(0))])));
}

// ---- audio: micrófono (solo en la página: https, localhost o la ventana de spk; pide permiso) ----
const SB_MICS = new Map(); let SB_MIC_N = 1n;
function nat_audio_mic_open() {
  if (!SB_WEB || !navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) throw new SbError('audio.mic_open: el micrófono solo está en la página (https, localhost o la ventana de spk)');
  const AC = window.AudioContext || window.webkitAudioContext, ctx = new AC(), id = SB_MIC_N++, m = { ctx, buf: [], stream: null, node: null, off: false };
  SB_MICS.set(id, m);
  if (ctx.resume) ctx.resume();
  navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false, channelCount: 1 } }).then(st => {
    if (m.off) { st.getTracks().forEach(t => t.stop()); return; }
    m.stream = st;
    const src = ctx.createMediaStreamSource(st), nodo = m.node = ctx.createScriptProcessor(2048, 1, 1), tope = 30 * ctx.sampleRate;
    nodo.onaudioprocess = e => {
      const d = e.inputBuffer.getChannelData(0);
      for (let i = 0; i < d.length; i++) m.buf.push(Math.max(-32768, Math.min(32767, Math.round(d[i] * 32767))));
      if (m.buf.length > tope) m.buf.splice(0, m.buf.length - tope);
    };
    src.connect(nodo); nodo.connect(ctx.destination);
  }).catch(e => console.error('audio: no puedo abrir el micrófono:', e));
  return id;
}
function sb_mic(h) { const m = SB_MICS.get(h); if (!m) throw new SbError('el micrófono ' + h + ' no existe o ya está cerrado'); return m; }
const nat_audio_mic_rate = h => BigInt(Math.round(sb_mic(h).ctx.sampleRate));
const nat_audio_mic_available = h => BigInt(sb_mic(h).buf.length);
const nat_audio_mic_read = (h, max) => { const m = sb_mic(h); return m.buf.splice(0, Math.min(Number(max), m.buf.length)).map(BigInt); };
function nat_audio_mic_close(h) { const m = SB_MICS.get(h); if (!m) return; m.off = true; if (m.stream) m.stream.getTracks().forEach(t => t.stop()); if (m.node) m.node.disconnect(); m.ctx.close().catch(() => {}); SB_MICS.delete(h); }

// ---- ui.pixels: buffer de píxeles en el lienzo (la ventana de spk run lo hace en Rust) ----
function nat_ui_pixels(id, x, y, w, h, k, row, px) {
  let t = ''; for (let i = 0; i < px.length; i += 8192) t += String.fromCharCode.apply(null, Array.from(px.slice(i, i + 8192), v => Math.max(0, Math.min(255, Number(v)))));
  sbui.pixels(Number(id), Number(x), Number(y), Number(w), Number(h), Number(k), Number(row), btoa(t));
}

// ---- re ----
function sb_rxmsg(m) { m = String(m).replace(/^.*: /, ''); return /Unterminated group|missing \)/i.test(m) ? 'unclosed group' : /Unterminated character class/i.test(m) ? 'unclosed character class' : /Unmatched '\)'/i.test(m) ? 'unopened group' : /Nothing to repeat/i.test(m) ? 'repetition operator missing expression' : m.toLowerCase(); }
function sb_rx(p, flags) {
  flags = flags || ''; let q = p; const m = /^\(\?([imsx]+)\)/.exec(p);
  if (m) { q = p.slice(m[0].length); for (const c of m[1]) if (c !== 'x' && !flags.includes(c)) flags += c; }
  try { return new RegExp(q, flags); } catch (e) { throw new SbError("expresión regular no válida '" + p + "': error: " + sb_rxmsg(e.message)); }
}
const sb_rrep = r => r.replace(/\$\{(\w+)\}/g, '$<$1>');
const nat_re_is_match = (p, s) => sb_rx(p).test(s);
const nat_re_pos = (p, s) => { const m = sb_rx(p).exec(s); return m ? BigInt(sb_cpn(s.slice(0, m.index))) : -1n; };
const nat_re_find = (p, s) => { const m = sb_rx(p).exec(s); return m ? m[0] : ''; };
const nat_re_groups = (p, s) => { const m = sb_rx(p).exec(s); return m ? [...m].map(x => x ?? '') : []; };
const nat_re_find_all = (p, s) => [...s.matchAll(sb_rx(p, 'g'))].map(m => m[0]);
const nat_re_replace = (p, s, r) => s.replace(sb_rx(p, 'g'), sb_rrep(r));
const nat_re_replace_first = (p, s, r) => s.replace(sb_rx(p), sb_rrep(r));
const nat_re_split = (p, s) => s.split(sb_rx(p));
const nat_re_escape = s => s.replace(/[\\.+*?()|\[\]{}^$#&\-~ ]/g, '\\$&');

// ---- json y xml ----
// objeto = Map (conserva el orden), array = Array, int = bigint, float = number, null = null.
const sb_jerr = m => new SbError(m);
const sb_jkind = j => j === null ? 'null' : Array.isArray(j) ? 'array' : j instanceof Map ? 'object' : typeof j === 'boolean' ? 'bool' : typeof j === 'string' ? 'string' : 'number';
function sb_jparse(s) {
  let i = 0, depth = 0;
  const err = m => { const t = s.slice(0, i).split('\n'); throw sb_jerr('JSON no válido (texto: línea ' + t.length + ', columna ' + ([...t[t.length - 1]].length + 1) + '): ' + m); };
  const ws = () => { while (i < s.length && ' \t\n\r'.includes(s[i])) i++; };
  const str = () => {
    let out = ''; i++;
    for (;;) {
      if (i >= s.length) err("texto sin cerrar (falta '\"')");
      const c = s[i++];
      if (c === '"') return out;
      if (c === '\\') {
        const e = s[i++];
        if (e === 'u') { const h = s.slice(i, i + 4); if (!/^[0-9a-fA-F]{4}$/.test(h)) err('secuencia \\u no válida'); out += String.fromCharCode(parseInt(h, 16)); i += 4; continue; }
        const r = { '"': '"', '\\': '\\', '/': '/', b: '\b', f: '\f', n: '\n', r: '\r', t: '\t' }[e];
        if (r === undefined) err('escape no válido en el texto');
        out += r;
      } else { if (c < ' ') { i--; err('carácter de control sin escapar en el texto'); } out += c; }
    }
  };
  const val = () => {
    ws();
    if (i >= s.length) err('el texto termina antes de tiempo');
    const c = s[i];
    if (c === '"') return str();
    for (const [w, v] of [['null', null], ['true', true], ['false', false]]) if (s.startsWith(w, i)) { i += w.length; return v; }
    if (c === '[' || c === '{') {
      if (++depth > 512) err('demasiado anidado');
      const obj = c === '{', end = obj ? '}' : ']', out = obj ? new Map() : [];
      i++; ws();
      if (s[i] === end) { i++; depth--; return out; }
      for (;;) {
        if (obj) {
          ws(); if (s[i] !== '"') err('se esperaba el nombre de una clave entre comillas');
          const k = str(); ws(); if (s[i] !== ':') err("se esperaba ':'"); i++;
          out.set(k, val());
        } else out.push(val());
        ws();
        if (s[i] === ',') i++; else if (s[i] === end) { i++; break; } else err("se esperaba ',' o '" + end + "'");
      }
      depth--; return out;
    }
    const m = /-?[0-9][0-9.eE+-]*|-/y; m.lastIndex = i; const r = m.exec(s);
    if (!r) err('valor no reconocido');
    if (!/[.eE+]|.-/.test(r[0]) && r[0] !== '-') { const n = BigInt(r[0]); if (n >= SB_MIN && n <= SB_MAX) { i += r[0].length; return n; } }
    const f = Number(r[0]); if (!Number.isFinite(f)) err('número no válido');
    i += r[0].length; return f;
  };
  const v = val(); ws(); if (i < s.length) err('hay texto después del valor');
  return v;
}
function sb_jof(v) {
  if (v === null || v === undefined) return null;
  if (typeof v === 'number') { if (!Number.isFinite(v)) throw sb_jerr('json: NaN e infinito no existen en JSON'); return v; }
  if (typeof v === 'function') throw sb_jerr('json: una función no se puede convertir');
  if (typeof v !== 'object') return v;
  if (Array.isArray(v)) return v.map(sb_jof);
  const o = new Map();
  for (const [k, x] of v instanceof Map ? v : Object.entries(v)) o.set(String(k), sb_jof(x));
  return o;
}
function sb_jtext(v, pretty, ind) {
  if (v === null) return 'null';
  if (typeof v === 'string') return JSON.stringify(v);
  if (typeof v === 'number') return Number.isInteger(v) && Math.abs(v) < 1e15 ? (Object.is(v, -0) ? '-0.0' : v.toFixed(1)) : String(v);
  if (typeof v !== 'object') return String(v);
  const arr = Array.isArray(v), n = arr ? v.length : v.size;
  if (!n) return arr ? '[]' : '{}';
  const nl = d => pretty ? '\n' + '  '.repeat(d) : '';
  const parts = arr ? v.map(x => sb_jtext(x, pretty, ind + 1)) : [...v].map(([k, x]) => JSON.stringify(k) + (pretty ? ': ' : ':') + sb_jtext(x, pretty, ind + 1));
  return (arr ? '[' : '{') + parts.map(p => nl(ind + 1) + p).join(',') + nl(ind) + (arr ? ']' : '}');
}
const nat_json_parse = t => sb_jparse(t);
const nat_json_encode = x => sb_jtext(sb_jof(x), false, 0);
const nat_json_pretty = x => sb_jtext(sb_jof(x), true, 0);
const nat_json_of = x => sb_jof(x);
const nat_json_kind = j => sb_jkind(j);
function nat_json_len(j) { if (Array.isArray(j)) return BigInt(j.length); if (j instanceof Map) return BigInt(j.size); if (typeof j === 'string') return BigInt([...j].length); throw sb_jerr('json.len: un ' + sb_jkind(j) + ' no tiene longitud'); }
function nat_json_keys(j) { if (j instanceof Map) return [...j.keys()]; throw sb_jerr('json.keys: se esperaba un object y es un ' + sb_jkind(j)); }
function nat_json_items(j) { if (Array.isArray(j)) return j.slice(); if (j instanceof Map) return [...j.values()]; throw sb_jerr('json.items: se esperaba un array u object y es un ' + sb_jkind(j)); }
const nat_json_has = (j, k) => j instanceof Map && j.has(k);
const nat_json_get = (j, k) => j instanceof Map && j.has(k) ? j.get(k) : null;
const nat_json_to_str = j => typeof j === 'string' ? j : sb_jtext(j, false, 0);
function nat_json_to_int(j) { if (typeof j === 'bigint') return j; if (typeof j === 'number' && Number.isInteger(j) && Math.abs(j) < 9.2e18) return BigInt(j); throw sb_jerr('json.to_int: no es un entero (' + (typeof j === 'number' ? 'tiene decimales' : 'es un ' + sb_jkind(j)) + ')'); }
function nat_json_to_float(j) { if (typeof j === 'bigint' || typeof j === 'number') return Number(j); throw sb_jerr('json.to_float: no es un número (es un ' + sb_jkind(j) + ')'); }
function nat_json_to_bool(j) { if (typeof j === 'boolean') return j; throw sb_jerr('json.to_bool: no es un bool (es un ' + sb_jkind(j) + ')'); }
function nat_json_set(j, k, v) { if (j !== null && !(j instanceof Map)) throw sb_jerr('json.set: se esperaba un object y es un ' + sb_jkind(j)); const o = new Map(j || []); o.set(k, v); return o; }
function nat_json_push(j, v) { if (j !== null && !Array.isArray(j)) throw sb_jerr('json.push: se esperaba un array y es un ' + sb_jkind(j)); const a = (j || []).slice(); a.push(v); return a; }

// un elemento XML es un objeto {name, attrs, text, children} (como en el intérprete)
function nat_xml_parse(s) {
  let i = s.charCodeAt(0) === 0xFEFF ? 1 : 0, depth = 0;
  const err = m => { const t = s.slice(0, i).split('\n'); throw sb_jerr('XML no válido (texto: línea ' + t.length + ', columna ' + ([...t[t.length - 1]].length + 1) + '): ' + m); };
  const ws = () => { while (i < s.length && ' \t\n\r\f'.includes(s[i])) i++; };
  const skip = (end, what) => { const p = s.indexOf(end, i); if (p < 0) err(what + ' sin cerrar'); i = p + end.length; };
  const name = () => { const m = /[A-Za-z0-9_:.\-\u0080-￿]+/y; m.lastIndex = i; const r = m.exec(s); if (!r) err('se esperaba un nombre'); i += r[0].length; return r[0]; };
  const ENT = { lt: '<', gt: '>', amp: '&', quot: '"', apos: "'" };
  const entities = raw => raw.replace(/&([^;&]*);?/g, (all, e) => {
    if (!all.endsWith(';')) err("'&' sin ';' (usa &amp;)");
    if (Object.prototype.hasOwnProperty.call(ENT, e)) return ENT[e];
    if (e[0] === '#') { const n = e[1] === 'x' || e[1] === 'X' ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10); return n >= 0 && n <= 0x10FFFF && !(n >= 0xD800 && n < 0xE000) ? String.fromCodePoint(n) : '�'; }
    err("entidad desconocida '&" + e + ";'");
  });
  const mk = (n, a, t, k) => new Map([['name', n], ['attrs', a], ['text', t], ['children', k]]);
  const element = () => {
    if (++depth > 512) err('demasiado anidado');
    i++;
    const tag = name(), attrs = new Map();
    for (;;) {
      ws();
      if (i >= s.length) err('etiqueta sin cerrar');
      if (s[i] === '/') { if (s[i + 1] !== '>') err("se esperaba '>' tras '/'"); i += 2; depth--; return mk(tag, attrs, '', []); }
      if (s[i] === '>') { i++; break; }
      const k = name(); ws(); if (s[i] !== '=') err("se esperaba '=' después del atributo"); i++; ws();
      const q = s[i]; if (q !== '"' && q !== "'") err('el valor del atributo va entre comillas'); i++;
      const p = s.indexOf(q, i); if (p < 0) err('atributo sin cerrar');
      const v = entities(s.slice(i, p)); i = p + 1;
      if (attrs.has(k)) err("atributo '" + k + "' repetido");
      attrs.set(k, v);
    }
    let text = ''; const kids = [];
    for (;;) {
      if (i >= s.length) err('falta cerrar <' + tag + '>');
      if (s.startsWith('</', i)) { i += 2; const c = name(); ws(); if (s[i] !== '>') err("se esperaba '>'"); i++; if (c !== tag) err('</' + c + '> no coincide con <' + tag + '>'); break; }
      else if (s.startsWith('<!--', i)) { i += 4; skip('-->', 'comentario'); }
      else if (s.startsWith('<![CDATA[', i)) { i += 9; const st = i; skip(']]>', 'CDATA'); text += s.slice(st, i - 3); }
      else if (s.startsWith('<?', i)) { i += 2; skip('?>', 'instrucción'); }
      else if (s[i] === '<') kids.push(element());
      else { let p = s.indexOf('<', i); if (p < 0) p = s.length; const raw = s.slice(i, p); text += entities(raw); i = p; }
    }
    depth--; return mk(tag, attrs, text.trim(), kids);
  };
  for (;;) {
    ws();
    if (s.startsWith('<?', i)) { i += 2; skip('?>', 'instrucción'); }
    else if (s.startsWith('<!--', i)) { i += 4; skip('-->', 'comentario'); }
    else if (s.startsWith('<!', i)) { let d = 0; for (; i < s.length; i++) { if (s[i] === '[') d++; else if (s[i] === ']') d--; else if (s[i] === '>' && d <= 0) break; } if (i >= s.length) err('DOCTYPE sin cerrar'); i++; }
    else break;
  }
  if (s[i] !== '<') err("se esperaba un elemento raíz '<...>'");
  const root = element();
  for (;;) { ws(); if (s.startsWith('<!--', i)) { i += 4; skip('-->', 'comentario'); } else if (s.startsWith('<?', i)) { i += 2; skip('?>', 'instrucción'); } else break; }
  if (i < s.length) err('hay texto después del elemento raíz');
  return root;
}

// ---- net (solo en la página: `await`; dentro de spkui `fetch` no tiene CORS) ----
const SB_FILES = new Map();   // ruta -> URL en memoria de lo descargado con net.download
// archivo único (`single`): la página lleva sus imágenes y sonidos en SB_ASSETS (data: URL en base64)
function sb_asset(u) {
  if (typeof u === 'string') { const f = SB_FILES.get(u) || SB_FILES.get('assets/' + u); if (f) return f; }
  const A = typeof SB_ASSETS === 'object' ? SB_ASSETS : null;
  if (!A || typeof u !== 'string') return u;
  if (A[u]) return A[u];
  for (const p of ['assets/', 'assets/img/', 'img/', 'assets/sound/', 'sound/', 'assets/snd/', 'snd/']) if (A[p + u]) return A[p + u];
  return u;
}
async function sb_fetch(url) {
  let r;
  try { r = await fetch(sb_asset(url), { signal: AbortSignal.timeout(30000) }); }
  catch (e) { throw new SbError("error de red en '" + url + "': " + (e.name === 'TimeoutError' ? 'tiempo agotado' : 'no se puede conectar (en un navegador normal puede ser CORS; con spk run no pasa)')); }
  if (!r.ok) throw new SbError("error HTTP " + r.status + " en '" + url + "'");
  return r;
}
// el texto se lee como UTF-8 salvo que el servidor diga otra cosa
async function nat_net_get(url) {
  const r = await sb_fetch(url), cs = /charset=([^;]+)/i.exec(r.headers.get('content-type') || '');
  const b = await r.arrayBuffer();
  try { return new TextDecoder(cs ? cs[1].trim().replace(/"/g, '') : 'utf-8').decode(b); } catch (e) { return new TextDecoder().decode(b); }
}
async function nat_net_download(url, ruta) {
  const r = await sb_fetch(url), blob = await r.blob(), old = SB_FILES.get(ruta);
  if (old) URL.revokeObjectURL(old);
  SB_FILES.set(ruta, URL.createObjectURL(blob));
  return BigInt(blob.size);
}

// ---- WebSocket (solo en la página): el del navegador, con una cola para leer los mensajes en orden ----
const SB_WS = new Map();
let sb_ws_next = 1;
function sb_ws(h) {
  const w = SB_WS.get(Number(h));
  if (!w) throw new SbError('el WebSocket ' + h + ' no existe o ya está cerrado');
  return w;
}
// espera a que llegue un mensaje o se cierre; ms < 0 = sin límite
function sb_ws_wait(w, ms) {
  return new Promise(res => {
    let t = null;
    const fin = () => { if (t !== null) clearTimeout(t); w.esperan.delete(fin); res(); };
    w.esperan.add(fin);
    if (ms >= 0) t = setTimeout(fin, ms);
  });
}
async function nat_net_ws_connect(url) {
  const fallo = por => new SbError("no puedo conectar con '" + url + "': " + por);
  if (!/^wss?:\/\//.test(url)) throw fallo('la dirección debe empezar por ws:// o wss://');
  let s;
  try { s = new WebSocket(url); } catch (e) { throw fallo('dirección no válida'); }
  const w = { s, cola: [], abierto: false, esperan: new Set() };
  const avisa = () => [...w.esperan].forEach(f => f());
  const texto = new TextDecoder();
  s.binaryType = 'arraybuffer';
  s.onmessage = e => { w.cola.push(typeof e.data === 'string' ? e.data : texto.decode(e.data)); avisa(); };
  await new Promise((res, rej) => {
    const t = setTimeout(() => { s.close(); rej(fallo('tiempo agotado')); }, 10000);
    s.onopen = () => { clearTimeout(t); w.abierto = true; res(); };
    s.onclose = () => { clearTimeout(t); w.abierto = false; avisa(); rej(fallo('el servidor no responde')); };
  });
  const h = sb_ws_next++;
  SB_WS.set(h, w);
  return BigInt(h);
}
async function nat_net_ws_send(h, t) {
  const w = sb_ws(h);
  if (!w.abierto || w.s.readyState !== 1) throw new SbError('no se puede enviar: el WebSocket está cerrado');
  w.s.send(t);
}
async function nat_net_ws_recv(h) {
  const w = sb_ws(h);
  while (!w.cola.length && w.abierto) await sb_ws_wait(w, -1);
  return w.cola.length ? w.cola.shift() : '';
}
// siempre cede el turno (también con 0 ms): si no, en un bucle no llegaría ningún mensaje
async function nat_net_ws_ready(h, ms) {
  const w = sb_ws(h);
  if (!w.cola.length && w.abierto) await sb_ws_wait(w, Math.max(0, Number(ms)));
  else await new Promise(r => setTimeout(r, 0));
  return w.cola.length > 0;
}
async function nat_net_ws_open(h) {
  const w = sb_ws(h);
  await new Promise(r => setTimeout(r, 0));
  return w.abierto || w.cola.length > 0;
}
async function nat_net_ws_close(h) {
  const w = SB_WS.get(Number(h));
  if (w) { SB_WS.delete(Number(h)); w.abierto = false; w.s.close(); [...w.esperan].forEach(f => f()); }
}

// ---- int53 (`#@int53`): int = number, exacto hasta 2^53-1; el resto del runtime sigue en bigint y se convierte en la frontera ----
function sb_ck53(r) { if (r > 9007199254740991 || r < -9007199254740991) sb_ovf(); return r + 0; }
function sb_ovf() { throw new SbError('int fuera del rango de int53'); }
// error de desborde ya creado, uno por línea: en un bucle se lanza sin llamar a nada (una llamada frenaría a V8 aunque no se ejecute)
function sb_ovfl(l) { const e = new SbError('int fuera del rango de int53'); e.sbLine = l; return e; }
function sb_oob(b, i) { throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
function sb_idiv(a, b) { if (b === 0) throw new SbError('división por cero'); return (a - a % b) / b + 0; }
function sb_irem(a, b) { if (b === 0) throw new SbError('división por cero'); return a % b + 0; }
function sb_at53(b, i) {
  if (Array.isArray(b)) { if (i >= 0 && i < b.length) return b[i]; throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
  if (b instanceof Map) { if (!b.has(i)) throw new SbError('la clave ' + (typeof i === 'number' ? String(i) : sb_show(i)) + ' no existe en el diccionario'); return b.get(i); }
  return sb_idx(b, BigInt(i));
}
function sb_put53(b, i, v) {
  if (Array.isArray(b)) { if (i >= 0 && i < b.length) { b[i] = v; return; } throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
  b.set(i, v);
}
const sb_len53 = x => typeof x === 'string' ? sb_cpn(x) : x instanceof Map ? x.size : x.length;
function sb_int53(x) { if (typeof x === 'number') return Number.isNaN(x) ? 0 : sb_ck53(Math.trunc(x)); return sb_ck53(Number(sb_int(x))); }
// bigint -> number (lo que devuelven las funciones del runtime)
function sb_num(x) {
  if (typeof x === 'bigint') return sb_ck53(Number(x));
  if (Array.isArray(x)) return x.map(sb_num);
  if (x instanceof Map) return new Map([...x].map(([k, v]) => [sb_num(k), sb_num(v)]));
  return x;
}
// number -> bigint donde el tipo dice que es int (para mostrarlo o pasarlo al runtime). d: 'i' | ['a', d] | ['m', clave, valor] | 0
function sb_big(x, d) {
  if (d === 'i') return BigInt(x);
  if (d === 0) return x;
  if (d[0] === 'a') return x.map(v => sb_big(v, d[1]));
  return new Map([...x].map(([k, v]) => [sb_big(k, d[1]), sb_big(v, d[2])]));
}
