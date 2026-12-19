// Generado por spk (#@html). No lo edites a mano.
const SB_WEB = typeof document !== 'undefined';
const SB_FS = (!SB_WEB && typeof require !== 'undefined') ? require('fs') : null;
const SB_MIN = -(2n ** 63n), SB_MAX = 2n ** 63n - 1n;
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
function sb_ck(r) { if (r > SB_MAX || r < SB_MIN) throw new SbError('desbordamiento de int'); return r; }
function sb_add(a, b) { return typeof a === 'bigint' && typeof b === 'bigint' ? sb_ck(a + b) : typeof a === 'string' ? a + b : Number(a) + Number(b); }
function sb_sub(a, b) { return typeof a === 'bigint' && typeof b === 'bigint' ? sb_ck(a - b) : Number(a) - Number(b); }
function sb_div(a, b) { if (typeof a === 'bigint' && typeof b === 'bigint') { if (b === 0n) throw new SbError('división por cero'); return sb_ck(a / b); } return Number(a) / Number(b); }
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
const nat_math_sqrt = Math.sqrt, nat_math_abs = Math.abs, nat_math_sin = Math.sin, nat_math_cos = Math.cos, nat_math_tan = Math.tan;
const nat_math_trunc = Math.trunc, nat_math_cbrt = Math.cbrt, nat_math_pow = Math.pow, nat_math_atan2 = Math.atan2, nat_math_hypot = Math.hypot;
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
    theme(n) { if (typeof n === 'string' && (n.startsWith('bg:') || n.startsWith('image:'))) { const c = n.startsWith('bg:') ? n.slice(3) : '', im = n.startsWith('image:') ? __sba(n.slice(6)) : ''; for (const e of [document.documentElement, document.body]) { if (c) e.style.setProperty('background-color', c, 'important'); if (im) { e.style.setProperty('background-image', 'url("' + im.replace(/\\/g, '/').replace(/"/g, '%22') + '")', 'important'); e.style.setProperty('background-size', 'cover', 'important'); e.style.setProperty('background-position', 'center', 'important'); e.style.setProperty('background-repeat', 'no-repeat', 'important'); } } return; } if (n === 'center') return centerMode(); if (n === 'svg') return toSvg(); S.theme = n === 'light' ? 'light' : 'dark'; document.documentElement.setAttribute('data-theme', S.theme); },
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
const ui_draw_shape = (k, x, y, w, h, f, s, g) => sbui.shape(k, x, y, w, h, f, s, g);
const ui_ui_set_text = (id, t) => sbui.setText(id, t), ui_ui_get_text = id => sbui.getText(id), ui_ui_set = (id, p, v) => sbui.set(id, p, v), ui_ui_clicked = id => sbui.clicked(id), ui_ui_checked = id => sbui.checked(id), ui_ui_value = id => sbui.value(id), ui_ui_theme = n => sbui.theme(n);
nat_time_sleep = ms => { sb_flush(); return sbui.wait(Number(ms) * 1000); };
// ---- programa ----
const sb_p0 = new Error().stack;
const sb_map = [2, 0, 17, 1000009, 20, 1000014, 23, 1000015, 26, 1000016, 29, 1000032, 32, 2000024, 35, 2000032, 38, 2000036, 41, 2000043, 44, 5000024, 45, 5000025, 48, 5000026, 49, 5000027, 50, 5000028, 51, 5000029, 52, 5000030, 55, 5000031, 58, 5000032, 61, 5000033, 62, 5000034, 65, 5000038, 68, 3, 69, 4, 70, 18, 71, 19, 72, 21, 73, 22, 74, 23, 75, 24, 76, 26, 78, 28, 79, 29, 80, 30, 81, 31, 82, 32, 83, 35, 84, 36, 85, 37, 86, 38, 87, 39, 88, 41, 89, 42, 90, 43, 93, 5, 94, 6, 98, 30, 110, 1000004, 111, 1000005, 112, 1000006, 113, 1000007, 114, 5000018, 115, 8000011, 116, 8000012, 117, 8000013, 118, 11, 119, 12, 120, 13, 121, 14, 122, 15, 123, 17];
let estilo__relleno = "";
let estilo__borde = "";
let estilo__grosor = 0n;
let estilo__pila = "";
let game__last_ms = 0n;
let math__PI = 0;
let math__TAU = 0;
let math__E = 0;
let SEEDS = 0n;
let GOLD = 0;
let CX = 0;
let CY = 0;
let ESC = 0;
let t = 0;
function estilo__color(r, g, b) {
  return sb_add(sb_add(sb_add(sb_add(sb_add(sb_add("rgb(", sb_str(r)), ","), sb_str(g)), ","), sb_str(b)), ")");
}
function estilo__fill(c) {
  estilo__relleno = c;
}
function estilo__stroke(c) {
  estilo__borde = c;
}
function estilo__weight(w) {
  estilo__grosor = w;
}
function estilo__ellipse(x, y, w, h) {
  ui_draw_shape(1n, x, y, w, h, estilo__relleno, estilo__borde, estilo__grosor);
}
function draw__no_fill() {
  estilo__fill("");
}
function draw__stroke(r, g, b) {
  estilo__stroke(estilo__color(r, g, b));
}
function draw__stroke_weight(w) {
  estilo__weight(w);
}
function draw__circle(x, y, diametro) {
  estilo__ellipse(x, y, diametro, diametro);
}
async function game__frame(fps) {
  let f = fps;
  if ((f < 1n)) {
    f = 1n;
  }
  const target = sb_div(1000n, f);
  (await ui_wait(target));
  const now = nat_time_millis();
  let dt = target;
  if ((game__last_ms > 0n)) {
    dt = sb_sub(now, game__last_ms);
  }
  if ((dt > 100n)) {
    dt = 100n;
  }
  if ((dt < 1n)) {
    dt = 1n;
  }
  game__last_ms = sb_cp(now);
  return dt;
}
function game__secs(dt) {
  return (sb_float(dt) / 1000.0);
}
async function sb_main() {
  ui_window("Semilla", 800n, 800n);
  ui_ui_theme("light");
  draw__no_fill();
  draw__stroke_weight(1n);
  while (true) {
    const dt = (await game__frame(60n));
    t = (t + game__secs(dt));
    const k = (0.5 + (0.5 * nat_math_sin(sb_n((t * 0.4)))));
    ui_draw_clear("black");
    for (let i = 0, sb_e1 = Number(SEEDS); i < sb_e1; i++) {
      const fi = (sb_float(i) * 1.0);
      const r = (sb_sqrt((fi / 1200.0)) * (1.0 + (0.04 * k)));
      const e = __g_1(((5.0 * t) - (fi / 60.0)), 0.0, 1.0);
      const R = (r + ((1.6 - r) * nat_math_pow(sb_n((1.0 - e)), sb_n(2.0))));
      const a = ((fi * GOLD) + (3.0 * (1.0 - e)));
      const h = (r + (0.05 * t));
      const rojo = sb_int((127.0 + (127.0 * nat_math_cos(sb_n((6.28318 * h))))));
      const verde = sb_int((127.0 + (127.0 * nat_math_cos(sb_n((6.28318 * (h - 0.33333)))))));
      const azul = sb_int((127.0 + (127.0 * nat_math_cos(sb_n((6.28318 * (h - 0.66667)))))));
      draw__stroke(rojo, verde, azul);
      const x = (CX + ((ESC * R) * nat_math_cos(sb_n(a))));
      const y = (CY + ((ESC * R) * nat_math_sin(sb_n(a))));
      draw__circle(sb_int(x), sb_int(y), 12n);
    }
  }
  while (true) {
    (await ui_wait(10n));
  }
}
function __g_1(a0, a1, a2) {
  const x = a0;
  const lo = a1;
  const hi = a2;
  if ((x < lo)) {
    return lo;
  }
  if ((x > hi)) {
    return hi;
  }
  return x;
}
function sb_top() {
  estilo__relleno = "rgb(255,255,255)";
  estilo__borde = "rgb(0,0,0)";
  estilo__grosor = 1n;
  estilo__pila = "";
  game__last_ms = 0n;
  math__PI = 3.141592653589793;
  math__TAU = 6.283185307179586;
  math__E = 2.718281828459045;
  SEEDS = 1200n;
  GOLD = 2.39996;
  CX = 400.0;
  CY = 400.0;
  ESC = 380.0;
  t = 0.0;
}
sb_lineNames.set(1000004, "línea 4 de estilo.sb");
sb_lineNames.set(1000005, "línea 5 de estilo.sb");
sb_lineNames.set(1000006, "línea 6 de estilo.sb");
sb_lineNames.set(1000007, "línea 7 de estilo.sb");
sb_lineNames.set(1000009, "línea 9 de estilo.sb");
sb_lineNames.set(1000014, "línea 14 de estilo.sb");
sb_lineNames.set(1000015, "línea 15 de estilo.sb");
sb_lineNames.set(1000016, "línea 16 de estilo.sb");
sb_lineNames.set(1000032, "línea 32 de estilo.sb");
sb_lineNames.set(2000024, "línea 24 de draw.sb");
sb_lineNames.set(2000032, "línea 32 de draw.sb");
sb_lineNames.set(2000036, "línea 36 de draw.sb");
sb_lineNames.set(2000043, "línea 43 de draw.sb");
sb_lineNames.set(5000018, "línea 18 de game.sb");
sb_lineNames.set(5000024, "línea 24 de game.sb");
sb_lineNames.set(5000025, "línea 25 de game.sb");
sb_lineNames.set(5000026, "línea 26 de game.sb");
sb_lineNames.set(5000027, "línea 27 de game.sb");
sb_lineNames.set(5000028, "línea 28 de game.sb");
sb_lineNames.set(5000029, "línea 29 de game.sb");
sb_lineNames.set(5000030, "línea 30 de game.sb");
sb_lineNames.set(5000031, "línea 31 de game.sb");
sb_lineNames.set(5000032, "línea 32 de game.sb");
sb_lineNames.set(5000033, "línea 33 de game.sb");
sb_lineNames.set(5000034, "línea 34 de game.sb");
sb_lineNames.set(5000038, "línea 38 de game.sb");
sb_lineNames.set(8000011, "línea 11 de math.sb");
sb_lineNames.set(8000012, "línea 12 de math.sb");
sb_lineNames.set(8000013, "línea 13 de math.sb");
sb_args = [];
sb_run(async () => { sb_top(); await sb_main(); });
