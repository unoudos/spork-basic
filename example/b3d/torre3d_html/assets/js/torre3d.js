// Generado por spk (#@html). No lo edites a mano.
const SB_WEB = typeof document !== 'undefined';
const SB_FS = (!SB_WEB && typeof require !== 'undefined') ? require('fs') : null;
class SbError extends Error { constructor(msg, noLine) { super(msg); this.noLine = !!noLine; } }
class SbExit { constructor(code) { this.code = code; } }
const sb_lineNames = new Map();
const sb_at = l => sb_lineNames.get(l) ?? ('línea ' + l);
let sb_buf = [], sb_buflen = 0;
function sb_flush() { if (SB_FS && sb_buf.length) { const t = sb_buf.join(''); sb_buf = []; sb_buflen = 0; let b = Buffer.from(t, 'utf8'), o = 0; while (o < b.length) { try { o += SB_FS.writeSync(1, b, o); } catch (e) { if (e.code !== 'EAGAIN') throw e; } } } }
function sb_errln(t) { if (SB_WEB) { const e = document.getElementById('spork-console'); if (e) e.append(document.createTextNode(t + '\n')); console.error(t); } else { sb_flush(); try { SB_FS.writeSync(2, t + '\n'); } catch (e) {} } }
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
function sb_cp(x) {
  if (x === null || typeof x !== 'object') return x;
  if (Array.isArray(x)) return x.map(sb_cp);
  if (x instanceof Map) { const n = new Map(); for (const [k, v] of x) n.set(k, sb_cp(v)); return n; }
  if (x.sbCopy) return x.sbCopy();
  return x;
}
const sb_cps = s => Array.from(s);
let sb_bs = '', sb_bb = true;
const sb_bmp = s => s === sb_bs ? sb_bb : (sb_bs = s, sb_bb = !/[\ud800-\udfff]/.test(s));
const sb_cpn = s => sb_bmp(s) ? s.length : Array.from(s).length;
function sb_idx(b, i) {
  // atajo: contador numérico de un bucle sobre un array
  if (typeof i === 'number' && i >= 0 && i < b.length && Array.isArray(b)) return b[i];
  if (Array.isArray(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); return b[Number(i)]; }
  if (typeof b === 'string') { if (sb_bmp(b)) { if (i < 0n || i >= BigInt(b.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); return b[Number(i)]; } const c = sb_cps(b); if (i < 0n || i >= BigInt(c.length)) throw new SbError('índice ' + i + ' fuera de rango (len ' + c.length + ')'); return c[Number(i)]; }
  if (b instanceof Map) { if (!b.has(i)) throw new SbError('la clave ' + sb_show(i) + ' no existe en el diccionario'); return b.get(i); }
  throw new SbError('no se puede indexar');
}
const sb_iter = x => typeof x === 'string' ? (sb_bmp(x) ? x.split('') : sb_cps(x)) : x instanceof Map ? [...x.keys()] : x.slice();
const sb_sqrt = x => Math.sqrt(Number(x)), sb_abs = x => typeof x === 'bigint' ? (x < 0n ? -x : x) : Math.abs(x), sb_n = x => Number(x);
let sb_args = [];
function sb_done(code) { sb_flush(); if (code !== 0 && !SB_WEB) process.exit(code); }
function sb_frames(st) { const r = []; for (const l of String(st).split('\n')) { const m = /([^\s()@]+):(\d+):\d+\)?\s*$/.exec(l); if (m) r.push([m[1], +m[2]]); } return r; }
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
const nat_text_from_base64 = s => { const t = s.trim(), q = t.replace(/=+$/, ''); if (!/^[A-Za-z0-9+/]*={0,2}$/.test(t)) throw new SbError('base64 no válido'); const b = atob(q.length % 4 === 1 ? q.slice(0, -1) : q); return new TextDecoder('utf-8', { ignoreBOM: true }).decode(Uint8Array.from(b, c => c.charCodeAt(0))); };
const nat_time_millis = () => BigInt(Date.now()), nat_time_now = () => Date.now() / 1000;
function nat_time_sleep(s) { sb_flush(); const end = Date.now() + Number(s) * 1000; if (typeof SharedArrayBuffer !== 'undefined' && !SB_WEB) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, Math.max(0, end - Date.now())); } else while (Date.now() < end); }
function ui_wait(ms) { nat_time_sleep(Number(ms) / 1000); }
function sb_asset(u) {
  const A = typeof SB_ASSETS === 'object' ? SB_ASSETS : null;
  if (!A || typeof u !== 'string') return u;
  if (A[u]) return A[u];
  for (const p of ['assets/', 'assets/img/', 'img/', 'assets/sound/', 'sound/', 'assets/snd/', 'snd/']) if (A[p + u]) return A[p + u];
  return u;
}
function sb_ck53(r) { if (r > 9007199254740991 || r < -9007199254740991) sb_ovf(); return r + 0; }
function sb_ovf() { throw new SbError('int fuera del rango de int53'); }
function sb_ovfl(l) { const e = new SbError('int fuera del rango de int53'); e.sbLine = l; return e; }
function sb_oob(b, i) { throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
function sb_idiv(a, b) { if (b === 0) throw new SbError('división por cero'); return (a - a % b) / b + 0; }
function sb_irem(a, b) { if (b === 0) throw new SbError('división por cero'); return a % b + 0; }
function sb_at53(b, i) {
  if (Array.isArray(b)) { if (i >= 0 && i < b.length) return b[i]; throw new SbError('índice ' + i + ' fuera de rango (len ' + b.length + ')'); }
  if (b instanceof Map) { if (!b.has(i)) throw new SbError('la clave ' + (typeof i === 'number' ? String(i) : sb_show(i)) + ' no existe en el diccionario'); return b.get(i); }
  return sb_idx(b, BigInt(i));
}
const sb_len53 = x => typeof x === 'string' ? sb_cpn(x) : x instanceof Map ? x.size : x.length;
function sb_num(x) {
  if (typeof x === 'bigint') return sb_ck53(Number(x));
  if (Array.isArray(x)) return x.map(sb_num);
  if (x instanceof Map) return new Map([...x].map(([k, v]) => [sb_num(k), sb_num(v)]));
  return x;
}
const sbui = (() => {
  const __sba = typeof sb_asset === 'function' ? sb_asset : (u => u);   // en la ventana de `spk run` no está runtime.js: la ruta se usa tal cual
  const BR = typeof SporkBridge !== 'undefined' ? SporkBridge : null;   // en Android, Kotlin recibe los eventos y guarda el estado
  const S = { id: 1, layout: [], clicked: new Set(), texts: new Map(), keys: new Set(), mx: 0, my: 0, theme: 'dark', cmode: false, cx: 0, cy: 0, dirty: false, bg2: null, key: '' };
  let rc = null, lfont = '';   // rc: rectángulo del lienzo en caché (getBoundingClientRect fuerza layout en cada movimiento); lfont: última fuente puesta
  const rect = () => rc || (rc = cv.getBoundingClientRect());
  const cv = document.getElementById('spk-canvas'), layer = document.getElementById('spk-ui-layer');
  let ctx = cv.getContext('2d'), svg = null;   // svg: modo vectorial (`window(..., svg)`)
  // tamaño que ve el programa; el lienzo puede tener S.res veces más píxeles para que al agrandar no se vea borroso
  const LW = () => S.fixed ? S.fixed.w : cv.width, LH = () => S.fixed ? S.fixed.h : cv.height;
  let ops = null, replay = () => false;   // dibujos desde el último ui.clear, para repetirlos al cambiar de resolución
  const sharp = k => {
    if (svg) return;
    const f = S.fixed, res = Math.max(1, Math.min(4, Math.floor(Math.sqrt(16e6 / (f.w * f.h))), Math.ceil(k * (window.devicePixelRatio || 1) - 0.01)));
    if (res === S.res) return;
    const old = document.createElement('canvas'); old.width = cv.width; old.height = cv.height; old.getContext('2d').drawImage(cv, 0, 0);
    cv.width = f.w * res; cv.height = f.h * res; ctx.setTransform(res, 0, 0, res, 0, 0); S.res = res; lfont = '';
    if (!replay()) ctx.drawImage(old, 0, 0, f.w, f.h);
  };
  const resize = () => { if (S.fixed) return center(); const w = Math.max(1, innerWidth), h = Math.max(1, innerHeight); if (cv.width === w && cv.height === h) return;
    const old = document.createElement('canvas'); old.width = cv.width; old.height = cv.height; old.getContext('2d').drawImage(cv, 0, 0);
    cv.width = w; cv.height = h; lfont = ''; rc = null;
    if (svg) { svg.setAttribute('width', w); svg.setAttribute('height', h); } else ctx.drawImage(old, 0, 0); };
  // con ui_window(t, w, h) el lienzo tiene ese tamaño fijo y queda centrado en la página (como la ventana nativa)
  // si la pantalla es más pequeña que el lienzo (móvil), se reduce para que quepa entero; en la ventana de spkui, además,
  // crece al estirarla (sin deformar). En un navegador normal no se agranda (k ≤ 1)
  // En el WebView de Android el viewport "crece" hasta el ancho del lienzo (innerWidth = 800), así que se limita con screen.width/height
  const center = () => { rc = null; const f = S.fixed; if (!f) return; document.documentElement.style.overflow = 'hidden'; document.body.style.overflow = 'hidden';
    const W = Math.min(innerWidth, screen.width || innerWidth), H = Math.min(innerHeight, screen.height || innerHeight);
    const k = S.k = Math.min(typeof window.spkui_emit === 'function' || window.SB_NATIVE ? Infinity : 1, W / f.w, H / f.h) || 1;
    const l = Math.max(0, (W - f.w * k) / 2) + 'px', t = Math.max(0, (H - f.h * k) / 2) + 'px';
    for (const el of svg ? [cv, layer, svg] : [cv, layer]) { el.style.left = l; el.style.top = t; el.style.width = f.w + 'px'; el.style.height = f.h + 'px'; el.style.transformOrigin = '0 0'; el.style.transform = k !== 1 ? 'scale(' + k + ')' : ''; }
    // el SVG se agranda con viewBox (no con transform) para que se vea nítido en cualquier WebView
    if (svg) { svg.setAttribute('viewBox', '0 0 ' + f.w + ' ' + f.h); svg.setAttribute('width', f.w * k); svg.setAttribute('height', f.h * k); svg.style.width = f.w * k + 'px'; svg.style.height = f.h * k + 'px'; svg.style.transform = ''; }
    placeLayer(); sharp(k); };
  // con `center` los controles se desplazan en bloque junto con lo dibujado
  // el color de ui.clear cubre también lo que sobra alrededor de la ventana
  const margins = c => { S.bg = c; for (const e of [document.documentElement, document.body]) e.style.setProperty('background', c, 'important'); };
  const placeLayer = () => { const k = S.fixed ? S.k || 1 : 1; layer.style.transform = (k !== 1 ? 'scale(' + k + ') ' : '') + (S.cx || S.cy ? 'translate(' + S.cx + 'px,' + S.cy + 'px)' : ''); };
  // con ui.row/col/grid manda el diseño automático: la página ocupa la ventana en vez de tener tamaño fijo
  const fluid = () => !!layer.querySelector(':scope > [id^="box_"]');
  const unfix = () => {
    if (!S.fixed) return;
    S.fixed = null; S.k = 1; S.res = 1; rc = null; lfont = '';
    for (const el of svg ? [cv, layer, svg] : [cv, layer]) { el.style.left = el.style.top = '0'; el.style.width = el.style.height = el.style.transform = ''; }
    layer.style.width = layer.style.height = '100%';
    if (svg) svg.removeAttribute('viewBox');
    if (!svg) ctx.setTransform(1, 0, 0, 1, 0, 0);
    resize(); replay();
  };
  resize(); addEventListener('resize', resize); addEventListener('scroll', () => { rc = null; }, true);
  const KEYMAP = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', ' ': 'space' };
  const typing = e => e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT');
  addEventListener('keydown', e => { if (typing(e) || e.repeat) return; { const k = KEYMAP[e.key] || e.key.toLowerCase(); if (BR) BR.key(k, 1); else S.keys.add(k); } if (e.key.startsWith('Arrow') || e.key === ' ') e.preventDefault(); }, true);
  addEventListener('keyup', e => { if (typing(e)) return; { const k = KEYMAP[e.key] || e.key.toLowerCase(); if (BR) BR.key(k, 0); else S.keys.delete(k); } }, true);
  // ratón y táctil: la tecla `mouse` está pulsada mientras haya un dedo o un botón apretado (key_down("mouse"))
  const pos = e => { const r = rect(); S.mx = (e.clientX - r.left) / (S.k || 1) - S.cx; S.my = (e.clientY - r.top) / (S.k || 1) - S.cy; if (BR) BR.mouse(S.mx, S.my); };
  const onCtrl = e => e.target && e.target.closest && e.target.closest('.spk-ctrl');
  addEventListener('pointermove', pos, true);
  addEventListener('pointerdown', e => { if (onCtrl(e)) return; pos(e); if (BR) BR.key('mouse', 1); else S.keys.add('mouse'); }, true);
  const up = () => { if (BR) BR.key('mouse', 0); else S.keys.delete('mouse'); };
  addEventListener('pointerup', up, true); addEventListener('pointercancel', up, true);
  // ui.font: familia para el texto dibujado (si no existe, monoespaciada) y para los controles
  let family = '', ST = null;
  const fontOf = (size, name) => size + 'px ' + (name ? '"' + name + '", ' : '') + 'monospace';
  const setFont = f => { if (f !== lfont) ctx.font = lfont = f; };
  if (BR) setTimeout(() => BR.ready(), 0);
  const api = {
    S,
    window(t, w, h) { document.title = t; w = Number(w); h = Number(h); if (w > 0 && h > 0 && !fluid()) { S.fixed = { w, h }; cv.width = w; cv.height = h; S.res = 1; ops = []; lfont = ''; if (svg) { svg.setAttribute('width', w); svg.setAttribute('height', h); } center(); } },
    wait: ms => new Promise(r => setTimeout(r, Math.max(0, Number(ms)))),
    // con ventana de tamaño fijo, el color de ui.clear cubre también lo que sobre alrededor
    clear(c) { ST = null; ctx.fillStyle = c; ctx.fillRect(0, 0, LW(), LH()); if (S.fixed && S.bg !== c) margins(c); },
    rect(x, y, w, h, c) { ctx.fillStyle = c; ctx.fillRect(Number(x), Number(y), Number(w), Number(h)); },
    circle(x, y, r, c) { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(Number(x), Number(y), Number(r), 0, 6.2832); ctx.fill(); },
    line(x1, y1, x2, y2, c) { ctx.strokeStyle = c; ctx.beginPath(); ctx.moveTo(Number(x1), Number(y1)); ctx.lineTo(Number(x2), Number(y2)); ctx.stroke(); },
    // figura con estilo (módulos draw y ui): 0 = rectángulo, 1 = elipse (centro, ancho, alto), 2 = línea; "" = sin relleno / sin borde
    shape(k, x, y, w, h, f, s, g) {
      k = Number(k); x = Number(x); y = Number(y); w = Number(w); h = Number(h); g = Number(g);
      const fill = k !== 2 && f, stroke = s && g > 0;
      if (svg) return ctx.shape(k, x, y, w, h, fill || 'none', stroke ? s : 'none', g);
      ctx.beginPath();
      if (k === 0) ctx.rect(x, y, w, h);
      else if (k === 1) ctx.ellipse(x, y, Math.abs(w) / 2, Math.abs(h) / 2, 0, 0, 6.2832);
      else { ctx.moveTo(x, y); ctx.lineTo(w, h); }
      if (fill) { ctx.fillStyle = f; ctx.fill(); }
      if (stroke) { ctx.strokeStyle = s; ctx.lineWidth = g; if (k === 2) ctx.lineCap = 'round'; ctx.stroke(); ctx.lineWidth = 1; ctx.lineCap = 'butt'; }
    },
    text(x, y, t, c, size, fam) { ctx.fillStyle = c; setFont(fontOf(size ?? 16, fam ?? family)); ctx.fillText(t, Number(x), Number(y)); },
    textCenter(y, t, size, c, fam) { ctx.fillStyle = c; setFont(fontOf(Number(size), fam ?? family)); ctx.fillText(t, Math.round((LW() - ctx.measureText(t).width) / 2 - S.cx), Number(y)); },
    font(n) {
      family = String(n).replace(/[^\p{L}\p{N} _-]/gu, '');
      let st = document.getElementById('spk-font');
      if (!st) { st = document.createElement('style'); st.id = 'spk-font'; document.head.appendChild(st); }
      const css = family ? '#spk-ui-layer .spk-ctrl{font-family:"' + family + '",system-ui,sans-serif !important}' : '';
      if (st.textContent !== css) st.textContent = css;
    },
    keyDown: k => S.keys.has(k),
  };
  // se apunta cada dibujo; ui.clear empieza la lista de nuevo (con la fuente que haya puesta)
  const raw = {};
  for (const n of ['clear', 'rect', 'circle', 'line', 'shape', 'text', 'textCenter', 'font', 'stack', 'stackText', 'stackImage', 'stackSpace', 'stackUi', 'stackEnd', 'sprite', 'spriteEx', 'image']) {
    const f = raw[n] = api[n];
    api[n] = (...a) => {
      if (S.cmode) {   // con `center` solo se apunta; se pinta todo junto, ya centrado, en el siguiente fotograma
        if (n === 'clear') { S.bg2 = a[0]; ops = [['font', [family]]]; if (S.fixed && S.bg !== a[0]) margins(a[0]); }
        else { if (n === 'font') f(...a); ops.push([n, a]); if (ops.length > 5000) ops.shift(); }
        S.dirty = true; return;
      }
      if (n === 'clear') ops = svg ? null : [['font', [family]]];
      if (ops) { if (ops.length < 5000) ops.push([n, a]); else ops = null; }   // sin ui.clear no se guarda sin límite
      return f(...a);
    };
  }
  replay = () => {
    if (S.cmode) { S.dirty = true; return false; }
    if (!ops) return false;
    const st = ST, fam = family;
    for (const [n, a] of ops) raw[n](...a);
    ST = st; if (family !== fam) raw.font(fam);
    return true;
  };
  return api;
})();
const ui_window = (t, w, h) => sbui.window(t, w, h);
ui_wait = ms => { sb_flush(); return sbui.wait(ms); };
const ui_draw_clear = c => sbui.clear(c), ui_draw_text = (x, y, t, c) => sbui.text(x, y, t, c), ui_draw_text_size = (x, y, t, s, c) => sbui.text(x, y, t, c, Number(s));
const ui_key_down = k => sbui.keyDown(k), ui_mouse_x = () => BigInt(Math.round(sbui.S.mx)), ui_mouse_y = () => BigInt(Math.round(sbui.S.my));
nat_time_sleep = ms => { sb_flush(); return sbui.wait(Number(ms) * 1000); };
// ---- programa ----
const sb_p0 = new Error().stack;
const sb_map = [2, 0, 22, 1000007, 56, 1000044, 57, 1000045, 58, 1000046, 61, 1000049, 62, 1000050, 63, 1000051, 66, 1000055, 69, 1000063, 72, 1000066, 73, 1000067, 74, 1000068, 77, 1000071, 78, 1000072, 79, 1000073, 82, 1000076, 83, 1000077, 84, 1000078, 87, 1000084, 92, 2000006, 119, 2000035, 120, 2000036, 121, 2000037, 124, 2000041, 125, 2000042, 126, 2000043, 129, 2000046, 130, 2000047, 131, 2000048, 134, 2000050, 137, 2000052, 140, 2000054, 143, 2000056, 146, 2000058, 149, 2000060, 150, 2000061, 151, 2000062, 154, 8000024, 155, 8000025, 158, 8000026, 159, 8000027, 160, 8000028, 161, 8000029, 162, 8000030, 169, 8000031, 172, 8000032, 175, 8000033, 176, 8000034, 180, 60, 181, 61, 184, 64, 185, 65, 187, 67, 190, 72, 191, 73, 192, 74, 193, 75, 194, 76, 195, 77, 196, 79, 197, 80, 204, 3000004, 205, 3000005, 206, 3000006, 207, 3000007, 208, 8000018, 209, 11, 210, 12, 211, 13, 212, 14, 213, 15, 214, 16, 216, 20, 217, 21, 218, 22, 219, 25, 220, 26, 221, 27, 225, 31, 226, 32, 227, 33, 228, 34, 229, 35, 230, 36, 231, 37, 232, 38, 233, 39, 234, 40, 242, 46, 244, 48, 245, 49, 246, 50, 247, 51, 248, 52, 249, 53, 251, 56, 252, 83, 253, 84, 254, 85, 255, 86, 257, 88, 260, 92, 261, 94, 263, 96, 271, 99, 272, 100, 273, 101, 274, 102];
class Pieza {
  constructor(cuerpo, x, y, z) {
    this.cuerpo = cuerpo;
    this.x = x;
    this.y = y;
    this.z = z;
  }
  sbShow() { return "Pieza { " + "cuerpo: " + sb_show(BigInt(this.cuerpo)) + ", " + "x: " + sb_show(this.x) + ", " + "y: " + sb_show(this.y) + ", " + "z: " + sb_show(this.z) + " }"; }
  sbFields() { return [["cuerpo", this.cuerpo], ["x", this.x], ["y", this.y], ["z", this.z]]; }
  sbCopy() { return new Pieza(sb_cp(this.cuerpo), sb_cp(this.x), sb_cp(this.y), sb_cp(this.z)); }
}
let estilo__relleno = "";
let estilo__borde = "";
let estilo__grosor = 0;
let estilo__pila = "";
let game__last_ms = 0;
let piezas = [];
let bolas = [];
let tiros = 0;
function b3d__inicia() {
    window.b3d = (() => {
      const estilo = document.createElement('style')
      estilo.textContent = 'body{margin:0;background:#04060c;overflow:hidden} #c3d{position:fixed;inset:0;touch-action:none} #spk-canvas,#spork-console,#spk-ui-layer{position:relative;z-index:1;pointer-events:none;background:transparent} #spk-ui-layer *{pointer-events:auto}'
      const lienzo = document.createElement('canvas'); lienzo.id = 'c3d'
      document.head.appendChild(estilo); document.body.prepend(lienzo)
      const r = new THREE.WebGLRenderer({ canvas: lienzo, antialias: true })
      const escena = new THREE.Scene(), cam = new THREE.PerspectiveCamera(60, 1, 0.1, 500), objs = []
      cam.position.set(0, 2, 6); cam.lookAt(0, 0, 0)
      const sol = new THREE.DirectionalLight(0xffffff, 1.8); sol.position.set(3, 5, 4)
      escena.add(sol, new THREE.AmbientLight(0xffffff, 0.7))
      const ajusta = () => { r.setPixelRatio(Math.min(devicePixelRatio, 2)); r.setSize(innerWidth, innerHeight); cam.aspect = innerWidth / innerHeight; cam.updateProjectionMatrix() }
      addEventListener('resize', ajusta); ajusta()
      let toques = 0, lado = 0
      const rayo = new THREE.Raycaster(), dedo = new THREE.Vector2()
      lienzo.addEventListener('pointerdown', e => { dedo.set(e.clientX / innerWidth * 2 - 1, 1 - e.clientY / innerHeight * 2); toques++; lado = e.clientX < innerWidth / 2 ? -1 : 1 })
      for (const n of ['pointerup', 'pointercancel', 'blur']) addEventListener(n, () => lado = 0)
      r.setAnimationLoop(() => r.render(escena, cam))
      const nuevo = (geo, color) => { const m = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ color })); escena.add(m); return objs.push(m) - 1 }
      return {
        caja: color => nuevo(new THREE.BoxGeometry(1, 1, 1), color),
        esfera: color => nuevo(new THREE.SphereGeometry(0.6, 32, 16), color),
        pon: (id, x, y, z) => objs[id].position.set(x, y, z),
        gira: (id, x, y) => { objs[id].rotation.x += x; objs[id].rotation.y += y },
        escala: (id, x, y, z) => objs[id].scale.set(x, y, z),
        toque: () => toques > 0 ? (toques--, 1) : 0,
        lado: () => lado,
        orienta: (id, q) => objs[id].quaternion.set(q.x, q.y, q.z, q.w),
        camara: (x, y, z, mx, my, mz) => { cam.position.set(x, y, z); cam.lookAt(mx, my, mz); cam.updateMatrixWorld() },
        enPlano: z => { rayo.setFromCamera(dedo, cam); const o = rayo.ray.origin, d = rayo.ray.direction; return o.clone().addScaledVector(d, (z - o.z) / d.z) }
      }
    })()
    
}
function b3d__caja(color) {
  let id = 0;
   id = b3d.caja(color) 
  return id;
}
function b3d__esfera(color) {
  let id = 0;
   id = b3d.esfera(color) 
  return id;
}
function b3d__escala(id, x, y, z) {
   b3d.escala(id, x, y, z) 
}
function b3d__camara(x, y, z, mx, my, mz) {
   b3d.camara(x, y, z, mx, my, mz) 
}
function b3d__toque_x(z) {
  let v = 0.0;
   v = b3d.enPlano(z).x 
  return v;
}
function b3d__toque_y(z) {
  let v = 0.0;
   v = b3d.enPlano(z).y 
  return v;
}
function b3d__toque() {
  let n = 0;
   n = b3d.toque() 
  return (n === 1);
}
function b3d__borra() {
      const c = document.getElementById('spk-canvas')
      if (c) { const x = c.getContext('2d'); x.save(); x.setTransform(1, 0, 0, 1, 0, 0); x.clearRect(0, 0, c.width, c.height); x.restore() }
    
}
function fisica3d__inicia() {
    window.fisica3d = { listo: false }
    import('https://unpkg.com/cannon-es@0.20.0/dist/cannon-es.js').then(C => {
      const mundo = new C.World({ gravity: new C.Vec3(0, -9.82, 0), allowSleep: true })
      mundo.solver.iterations = 20
      mundo.defaultContactMaterial.friction = 0.5
      mundo.defaultContactMaterial.restitution = 0.1
      const cuerpos = [], unidos = []
      const nuevo = (forma, masa, x, y, z) => {
        const b = new C.Body({ mass: masa, shape: forma, position: new C.Vec3(x, y, z), sleepSpeedLimit: 0.2, sleepTimeLimit: 0.5 })
        mundo.addBody(b); return cuerpos.push(b) - 1
      }
      const copia = ([c, f]) => { const p = cuerpos[c].position; b3d.pon(f, p.x, p.y, p.z); b3d.orienta(f, cuerpos[c].quaternion) }
      Object.assign(window.fisica3d, {
        caja: (x, y, z, w, h, d, masa) => nuevo(new C.Box(new C.Vec3(w / 2, h / 2, d / 2)), masa, x, y, z),
        bola: (x, y, z, r, masa) => nuevo(new C.Sphere(r), masa, x, y, z),
        une: (c, f) => { unidos.push([c, f]); copia([c, f]) },
        pon: (id, x, y, z) => { const b = cuerpos[id]; b.position.set(x, y, z); b.quaternion.set(0, 0, 0, 1); b.velocity.setZero(); b.angularVelocity.setZero(); b.wakeUp() },
        duerme: id => cuerpos[id].sleep(),
        lanza: (id, x, y, z) => { cuerpos.forEach(b => b.wakeUp()); cuerpos[id].velocity.set(x, y, z) },
        py: id => cuerpos[id].position.y,
        paso: () => { mundo.step(1 / 60); unidos.forEach(copia) },
        listo: true
      })
    })
    
}
function fisica3d__listo() {
  let v = false;
   v = window.fisica3d.listo 
  return v;
}
function fisica3d__caja(x, y, z, ancho, alto, fondo, masa) {
  let id = 0;
   id = fisica3d.caja(x, y, z, ancho, alto, fondo, masa) 
  return id;
}
function fisica3d__bola(x, y, z, radio, masa) {
  let id = 0;
   id = fisica3d.bola(x, y, z, radio, masa) 
  return id;
}
function fisica3d__une(cuerpo, figura) {
   fisica3d.une(cuerpo, figura) 
}
function fisica3d__pon(id, x, y, z) {
   fisica3d.pon(id, x, y, z) 
}
function fisica3d__duerme(id) {
   fisica3d.duerme(id) 
}
function fisica3d__lanza(id, vx, vy, vz) {
   fisica3d.lanza(id, vx, vy, vz) 
}
function fisica3d__paso() {
   fisica3d.paso() 
}
function fisica3d__pos_y(id) {
  let v = 0.0;
   v = fisica3d.py(id) 
  return v;
}
async function game__frame(fps) {
  let f = fps;
  if ((f < 1)) {
    f = 1;
  }
  const target = sb_idiv(1000, f);
  (await ui_wait(BigInt(target)));
  const now = sb_num(nat_time_millis());
  let dt = target;
  if ((game__last_ms > 0)) {
    {
      const sb_t = now - game__last_ms;
      if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov8000030;
      dt = sb_t;
    }
  }
  if ((dt > 100)) {
    dt = 100;
  }
  if ((dt < 1)) {
    dt = 1;
  }
  game__last_ms = now;
  return dt;
}
function monta() {
  for (let p of sb_iter(piezas)) {
    fisica3d__pon(p.cuerpo, p.x, p.y, p.z);
    fisica3d__duerme(p.cuerpo);
  }
  for (let i = 0, sb_e1 = 8; i < sb_e1; i++) {
    fisica3d__pon((i >= 0 && i < bolas.length || sb_oob(bolas, i), bolas[i]), (i * 2.0), (-40.0), 0.0);
    fisica3d__duerme((i >= 0 && i < bolas.length || sb_oob(bolas, i), bolas[i]));
  }
  tiros = 0;
}
function dispara(tx, ty) {
  const b = sb_at53(bolas, sb_irem(tiros, 8));
  const dx = tx;
  const dy = (ty - 3.0);
  const dz = (0.0 - 8.0);
  const t = (sb_sqrt((((dx * dx) + (dy * dy)) + (dz * dz))) / 18.0);
  fisica3d__pon(b, 0.0, 3.0, 8.0);
  fisica3d__lanza(b, (dx / t), ((dy / t) + (4.91 * t)), (dz / t));
  {
    const sb_t = tiros + 1;
    if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov80;
    tiros = sb_t;
  }
}
async function sb_top() {
  estilo__relleno = "rgb(255,255,255)";
  estilo__borde = "rgb(0,0,0)";
  estilo__grosor = 1;
  estilo__pila = "";
  game__last_ms = 0;
  b3d__inicia();
  b3d__camara(0.0, 4.5, 11.0, 0.0, 2.0, 0.0);
  fisica3d__inicia();
  while ((!fisica3d__listo())) {
    ui_draw_text(BigInt(16), BigInt(28), "Cargando la física...", "white");
    (await ui_wait(BigInt(100)));
  }
  const suelo = b3d__caja("#1b2745");
  b3d__escala(suelo, 16.0, 1.0, 12.0);
  fisica3d__une(fisica3d__caja(0.0, (-0.5), 0.0, 16.0, 1.0, 12.0, 0.0), suelo);
  const colores = ["#ff4d5a", "#ffb02e", "#3fd0ff"];
  piezas = [];
  let n = 0;
  for (let fila = 0, sb_e2 = 5; fila < sb_e2; fila++) {
    for (let col = 0, sb_e3 = 4; col < sb_e3; col++) {
      for (let hondo = 0, sb_e4 = 2; hondo < sb_e4; hondo++) {
        const x = (col - 1.5);
        const y = (fila + 0.5);
        const z = (hondo - 0.5);
        const cuerpo = fisica3d__caja(x, y, z, 1.0, 1.0, 1.0, 1.0);
        const figura = b3d__caja(sb_at53(colores, sb_irem(n, 3)));
        b3d__escala(figura, 0.95, 0.95, 0.95);
        fisica3d__une(cuerpo, figura);
        fisica3d__duerme(cuerpo);
        piezas.push(new Pieza(cuerpo, x, y, z));
        {
          const sb_t = n + 1;
          if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov40;
          n = sb_t;
        }
      }
    }
  }
  bolas = [];
  for (let i = 0, sb_e5 = 8; i < sb_e5; i++) {
    const cuerpo = fisica3d__bola((i * 2.0), (-40.0), 0.0, 0.45, 4.0);
    const figura = b3d__esfera("white");
    b3d__escala(figura, 0.75, 0.75, 0.75);
    fisica3d__une(cuerpo, figura);
    fisica3d__duerme(cuerpo);
    bolas.push(cuerpo);
  }
  tiros = 0;
  while (true) {
    if (b3d__toque()) {
      if ((((sb_num(ui_mouse_x()) < 150) && (sb_num(ui_mouse_y()) > 40)) && (sb_num(ui_mouse_y()) < 80))) {
        monta();
      } else {
        dispara(b3d__toque_x(0.0), b3d__toque_y(0.0));
      }
    }
    fisica3d__paso();
    let caidas = 0;
    for (let p of sb_iter(piezas)) {
      if ((fisica3d__pos_y(p.cuerpo) < (p.y - 0.5))) {
        {
          const sb_t = caidas + 1;
          if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov96;
          caidas = sb_t;
        }
      }
    }
    b3d__borra();
    ui_draw_text(BigInt(16), BigInt(28), ((((("Derribadas " + sb_str(BigInt(caidas))) + "/") + sb_str(BigInt(sb_len53(piezas)))) + "   Tiros ") + sb_str(BigInt(tiros))), "white");
    ui_draw_text(BigInt(16), BigInt(64), "Reiniciar", "#ffb02e");
    (await game__frame(60));
  }
}
sb_lineNames.set(1000007, "línea 7 de b3d.sb");
sb_lineNames.set(1000044, "línea 44 de b3d.sb");
sb_lineNames.set(1000045, "línea 45 de b3d.sb");
sb_lineNames.set(1000046, "línea 46 de b3d.sb");
sb_lineNames.set(1000049, "línea 49 de b3d.sb");
sb_lineNames.set(1000050, "línea 50 de b3d.sb");
sb_lineNames.set(1000051, "línea 51 de b3d.sb");
sb_lineNames.set(1000055, "línea 55 de b3d.sb");
sb_lineNames.set(1000063, "línea 63 de b3d.sb");
sb_lineNames.set(1000066, "línea 66 de b3d.sb");
sb_lineNames.set(1000067, "línea 67 de b3d.sb");
sb_lineNames.set(1000068, "línea 68 de b3d.sb");
sb_lineNames.set(1000071, "línea 71 de b3d.sb");
sb_lineNames.set(1000072, "línea 72 de b3d.sb");
sb_lineNames.set(1000073, "línea 73 de b3d.sb");
sb_lineNames.set(1000076, "línea 76 de b3d.sb");
sb_lineNames.set(1000077, "línea 77 de b3d.sb");
sb_lineNames.set(1000078, "línea 78 de b3d.sb");
sb_lineNames.set(1000084, "línea 84 de b3d.sb");
sb_lineNames.set(2000006, "línea 6 de fisica3d.sb");
sb_lineNames.set(2000035, "línea 35 de fisica3d.sb");
sb_lineNames.set(2000036, "línea 36 de fisica3d.sb");
sb_lineNames.set(2000037, "línea 37 de fisica3d.sb");
sb_lineNames.set(2000041, "línea 41 de fisica3d.sb");
sb_lineNames.set(2000042, "línea 42 de fisica3d.sb");
sb_lineNames.set(2000043, "línea 43 de fisica3d.sb");
sb_lineNames.set(2000046, "línea 46 de fisica3d.sb");
sb_lineNames.set(2000047, "línea 47 de fisica3d.sb");
sb_lineNames.set(2000048, "línea 48 de fisica3d.sb");
sb_lineNames.set(2000050, "línea 50 de fisica3d.sb");
sb_lineNames.set(2000052, "línea 52 de fisica3d.sb");
sb_lineNames.set(2000054, "línea 54 de fisica3d.sb");
sb_lineNames.set(2000056, "línea 56 de fisica3d.sb");
sb_lineNames.set(2000058, "línea 58 de fisica3d.sb");
sb_lineNames.set(2000060, "línea 60 de fisica3d.sb");
sb_lineNames.set(2000061, "línea 61 de fisica3d.sb");
sb_lineNames.set(2000062, "línea 62 de fisica3d.sb");
sb_lineNames.set(3000004, "línea 4 de estilo.sb");
sb_lineNames.set(3000005, "línea 5 de estilo.sb");
sb_lineNames.set(3000006, "línea 6 de estilo.sb");
sb_lineNames.set(3000007, "línea 7 de estilo.sb");
sb_lineNames.set(8000018, "línea 18 de game.sb");
sb_lineNames.set(8000024, "línea 24 de game.sb");
sb_lineNames.set(8000025, "línea 25 de game.sb");
sb_lineNames.set(8000026, "línea 26 de game.sb");
sb_lineNames.set(8000027, "línea 27 de game.sb");
sb_lineNames.set(8000028, "línea 28 de game.sb");
sb_lineNames.set(8000029, "línea 29 de game.sb");
sb_lineNames.set(8000030, "línea 30 de game.sb");
sb_lineNames.set(8000031, "línea 31 de game.sb");
sb_lineNames.set(8000032, "línea 32 de game.sb");
sb_lineNames.set(8000033, "línea 33 de game.sb");
sb_lineNames.set(8000034, "línea 34 de game.sb");
const sb_ov40 = sb_ovfl(40);
const sb_ov80 = sb_ovfl(80);
const sb_ov96 = sb_ovfl(96);
const sb_ov8000030 = sb_ovfl(8000030);
sb_args = [];
sb_run(async () => { await sb_top(); });
