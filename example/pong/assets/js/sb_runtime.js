// ---- runtime de spk para JavaScript/TypeScript (lo añade `spk ts|js|html`; no lo edites en el archivo generado) ----
// int = bigint (64 bits con comprobación de desbordamiento), float = number, string, boolean, array = Array, dict = Map, struct = clase.
const SB_WEB = typeof document !== 'undefined';
const SB_FS = (!SB_WEB && typeof require !== 'undefined') ? require('fs') : null;
const SB_MIN = -(2n ** 63n), SB_MAX = 2n ** 63n - 1n;
class SbError extends Error { constructor(msg, noLine) { super(msg); this.noLine = !!noLine; } }
class SbExit { constructor(code) { this.code = code; } }
let sb_line = 0;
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
const sb_len = x => typeof x === 'string' ? BigInt(sb_cps(x).length) : x instanceof Map ? BigInt(x.size) : BigInt(x.length);
function sb_idx(b, i) {
  if (Array.isArray(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); return b[Number(i)]; }
  if (typeof b === 'string') { const c = sb_cps(b); if (i < 0n || i >= BigInt(c.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + c.length + ')'); return c[Number(i)]; }
  if (b instanceof Map) { if (!b.has(i)) throw new SbError('la clave ' + sb_show(i) + ' no existe en el diccionario'); return b.get(i); }
  throw new SbError('no se puede indexar');
}
function sb_set(b, i, v) {
  if (Array.isArray(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); b[Number(i)] = v; }
  else b.set(i, v);
}
const sb_iter = x => typeof x === 'string' ? sb_cps(x) : x instanceof Map ? [...x.keys()] : x.slice();
const sb_push = (a, x) => { const n = a.slice(); n.push(x); return n; };
const sb_has = (m, k) => m.has(k);
const sb_keys = m => [...m.keys()];
const sb_values = m => [...m.values()];
const sb_remove = (m, k) => { const n = new Map(m); n.delete(k); return n; };
const sb_get = (m, k, d) => m.has(k) ? m.get(k) : d;
const sb_dict = (...p) => new Map(p);

function sb_substr(s, st, n) { const c = sb_cps(s), t = c.length; const a = Math.min(Math.max(Number(st), 0), t); const e = Math.min(a + Math.max(Number(n), 0), t); return c.slice(a, e).join(''); }
const sb_upper = s => s.toUpperCase(), sb_lower = s => s.toLowerCase(), sb_trim = s => s.trim();
function sb_find(s, sub) { const i = s.indexOf(sub); return i < 0 ? -1n : BigInt(sb_cps(s.slice(0, i)).length); }
const sb_contains = (s, sub) => s.includes(sub), sb_starts_with = (s, p) => s.startsWith(p), sb_ends_with = (s, p) => s.endsWith(p);
const sb_replace = (s, f, t) => f === '' ? s : s.split(f).join(t);
const sb_split = (s, sep) => sep === '' ? sb_cps(s) : s.split(sep);
const sb_join = (a, sep) => a.join(sep);
function sb_repeat(s, n) { if (n < 0n) throw new SbError('repeat: el número de veces no puede ser negativo'); if (BigInt(Buffer ? Buffer.byteLength(s) : s.length) * n > 1000000000n) throw new SbError('repeat: resultado demasiado grande'); return s.repeat(Number(n)); }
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
function sb_fail(e) {
  if (e instanceof SbExit) return e.code;
  if (e instanceof SbError) { sb_flush(); sb_errln('Error de ejecución: ' + (e.noLine || !sb_line ? '' : sb_at(sb_line) + ': ') + e.message); return 1; }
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
  const n = sb_cps(s).length, pad = Number(w) - n; if (pad <= 0 || c === '') return s;
  const cp = sb_cps(c)[0], fill = k => cp.repeat(k);
  return center ? fill(Math.floor(pad / 2)) + s + fill(pad - Math.floor(pad / 2)) : left ? fill(pad) + s : s + fill(pad);
}
const nat_text_pad_left = (s, w, c) => sb_pad(s, w, c, true, false), nat_text_pad_right = (s, w, c) => sb_pad(s, w, c, false, false), nat_text_center = (s, w, c) => sb_pad(s, w, c, false, true);
const nat_text_trim_left = s => s.trimStart(), nat_text_trim_right = s => s.trimEnd();
const nat_text_reverse = s => sb_cps(s).reverse().join('');
function nat_text_count(s, sub) { if (sub === '') return 0n; let c = 0n, i = s.indexOf(sub); while (i >= 0) { c++; i = s.indexOf(sub, i + sub.length); } return c; }
function nat_text_index_of(s, sub, from) { const c = sb_cps(s); const f = Math.min(Math.max(Number(from), 0), c.length); const start = c.slice(0, f).join('').length; const i = s.indexOf(sub, start); return i < 0 ? -1n : BigInt(sb_cps(s.slice(0, i)).length); }
function nat_text_last_index_of(s, sub) { const i = s.lastIndexOf(sub); return i < 0 ? -1n : BigInt(sb_cps(s.slice(0, i)).length); }
function nat_text_lines(s) { const l = s.split('\n'); if (l.length && l[l.length - 1] === '') l.pop(); return l.map(x => x.replace(/\r$/, '')); }
const nat_text_words = s => s.trim().split(/\s+/).filter(x => x !== '');
const nat_text_capitalize = s => { const c = sb_cps(s); return c.length ? c[0].toUpperCase() + c.slice(1).join('').toLowerCase() : s; };
const nat_text_title = s => s.split(' ').map(nat_text_capitalize).join(' ');
const nat_text_is_int = s => /^[+-]?\d+$/.test(s.trim()) && BigInt(s.trim()) <= SB_MAX && BigInt(s.trim()) >= SB_MIN;
const nat_text_is_float = s => { const t = s.trim(); return t !== '' && /^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/.test(t) && Number.isFinite(Number(t)); };
const nat_text_is_blank = s => s.trim() === '';
const nat_text_is_alpha = s => s !== '' && /^\p{L}+$/u.test(s), nat_text_is_digit = s => /^[0-9]+$/.test(s);
const nat_text_left = (s, n) => sb_substr(s, 0n, n);
const nat_text_right = (s, n) => { const l = sb_cps(s).length; return sb_substr(s, BigInt(Math.max(l - Math.max(Number(n), 0), 0)), BigInt(l)); };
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
const nat_text_base64 = s => Buffer.from(s, 'utf8').toString('base64');
const nat_text_from_base64 = s => { if (!/^[A-Za-z0-9+/]*={0,2}$/.test(s.trim())) throw new SbError('base64 no válido'); return Buffer.from(s.trim(), 'base64').toString('utf8'); };
function nat_net_encode(s) { let o = ''; for (const b of Buffer.from(s, 'utf8')) { const c = String.fromCharCode(b); o += /[A-Za-z0-9\-_.~]/.test(c) ? c : '%' + b.toString(16).toUpperCase().padStart(2, '0'); } return o; }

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
function nat_time_sleep(s) { sb_flush(); const end = Date.now() + Number(s) * 1000; if (typeof SharedArrayBuffer !== 'undefined' && !SB_WEB) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, Math.max(0, end - Date.now())); } else while (Date.now() < end); }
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

function ui_wait(ms) { nat_time_sleep(Number(ms) / 1000); }

// ---- fs (node) ----
function sb_ioerr(what, p, e) { const why = e.code === 'ENOENT' ? 'no existe' : e.code === 'EACCES' || e.code === 'EPERM' ? 'permiso denegado' : e.code === 'EEXIST' ? 'ya existe' : e.message; return new SbError('no puedo ' + what + " '" + p + "': " + why); }
function sb_fsx(what, p, f) { if (!SB_FS) sb_unsupported('fs'); try { return f(); } catch (e) { if (e instanceof SbError) throw e; throw sb_ioerr(what, p, e); } }
const nat_fs_read = p => sb_fsx('leer', p, () => SB_FS.readFileSync(p, 'utf8'));
const nat_fs_lines = p => nat_text_lines(nat_fs_read(p));
const nat_fs_write = (p, t) => sb_fsx('escribir', p, () => SB_FS.writeFileSync(p, t));
const nat_fs_append = (p, t) => sb_fsx('escribir', p, () => SB_FS.appendFileSync(p, t));
const nat_fs_exists = p => !!SB_FS && SB_FS.existsSync(p);
const nat_fs_is_dir = p => !!SB_FS && SB_FS.existsSync(p) && SB_FS.statSync(p).isDirectory();
const nat_fs_size = p => sb_fsx('leer', p, () => BigInt(SB_FS.statSync(p).size));
const nat_fs_remove = p => sb_fsx('borrar', p, () => { if (SB_FS.statSync(p).isDirectory()) SB_FS.rmdirSync(p); else SB_FS.unlinkSync(p); });
const nat_fs_mkdir = p => sb_fsx('crear la carpeta', p, () => { SB_FS.mkdirSync(p, { recursive: true }); });
const nat_fs_list = p => sb_fsx('listar', p, () => SB_FS.readdirSync(p).sort());

// ---- re ----
function sb_rxmsg(m) { m = String(m).replace(/^.*: /, ''); return /Unterminated group|missing \)/i.test(m) ? 'unclosed group' : /Unterminated character class/i.test(m) ? 'unclosed character class' : /Unmatched '\)'/i.test(m) ? 'unopened group' : /Nothing to repeat/i.test(m) ? 'repetition operator missing expression' : m.toLowerCase(); }
function sb_rx(p, flags) {
  flags = flags || ''; let q = p; const m = /^\(\?([imsx]+)\)/.exec(p);
  if (m) { q = p.slice(m[0].length); for (const c of m[1]) if (c !== 'x' && !flags.includes(c)) flags += c; }
  try { return new RegExp(q, flags); } catch (e) { throw new SbError("expresión regular no válida '" + p + "': error: " + sb_rxmsg(e.message)); }
}
const sb_rrep = r => r.replace(/\$\{(\w+)\}/g, '$<$1>');
const nat_re_is_match = (p, s) => sb_rx(p).test(s);
const nat_re_pos = (p, s) => { const m = sb_rx(p).exec(s); return m ? BigInt(sb_cps(s.slice(0, m.index)).length) : -1n; };
const nat_re_find = (p, s) => { const m = sb_rx(p).exec(s); return m ? m[0] : ''; };
const nat_re_groups = (p, s) => { const m = sb_rx(p).exec(s); return m ? [...m].map(x => x ?? '') : []; };
const nat_re_find_all = (p, s) => [...s.matchAll(sb_rx(p, 'g'))].map(m => m[0]);
const nat_re_replace = (p, s, r) => s.replace(sb_rx(p, 'g'), sb_rrep(r));
const nat_re_replace_first = (p, s, r) => s.replace(sb_rx(p), sb_rrep(r));
const nat_re_split = (p, s) => s.split(sb_rx(p));
const nat_re_escape = s => s.replace(/[\\.+*?()|\[\]{}^$#&\-~ ]/g, '\\$&');
