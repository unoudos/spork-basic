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
function sb_idiv(a, b) { if (b === 0) throw new SbError('división por cero'); return (a - a % b) / b + 0; }
function sb_irem(a, b) { if (b === 0) throw new SbError('división por cero'); return a % b + 0; }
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
nat_time_sleep = ms => { sb_flush(); return sbui.wait(Number(ms) * 1000); };
// ---- programa ----
const sb_p0 = new Error().stack;
const sb_map = [2, 0, 8, 6000024, 9, 6000025, 12, 6000026, 13, 6000027, 14, 6000028, 15, 6000029, 16, 6000030, 23, 6000031, 26, 6000032, 29, 6000033, 30, 6000034, 33, 59, 36, 60, 39, 61, 42, 62, 45, 63, 48, 64, 49, 65, 52, 66, 55, 67, 57, 69, 60, 70, 63, 71, 66, 75, 69, 76, 72, 77, 75, 78, 78, 79, 81, 80, 84, 81, 87, 82, 90, 85, 93, 86, 96, 87, 99, 4000004, 100, 4000005, 101, 4000006, 102, 4000007, 103, 6000018, 104, 11, 147, 89, 148, 98, 150, 100, 152, 102, 153, 104, 154, 105, 155, 106, 156, 107, 157, 108, 158, 109, 159, 110, 160, 111, 161, 112, 162, 113, 169, 115, 174, 116, 177, 117, 180, 120, 189, 121, 190, 122, 193, 123, 202, 125, 203, 126];
let estilo__relleno = "";
let estilo__borde = "";
let estilo__grosor = 0;
let estilo__pila = "";
let game__last_ms = 0;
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
      if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov6000030;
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
function zona(fila, col) {
  if ((fila < 5)) {
    return 0;
  }
  if ((fila < 10)) {
    return 1;
  }
  if ((((fila >= 27) && (fila < 44)) && ((col === 10) || (col === 11)))) {
    return 0;
  }
  if ((fila < 31)) {
    return 2;
  }
  if ((fila < 45)) {
    return 3;
  }
  if ((fila < 55)) {
    if ((col < 6)) {
      return 7;
    }
    if ((col > 15)) {
      return 0;
    }
    return 4;
  }
  if ((fila < 60)) {
    return 5;
  }
  if ((fila < 69)) {
    return 6;
  }
  return 7;
}
function nombre(z) {
  if ((z === 0)) {
    return "Números: del 1 al 10, nucleótidos del ADN y población";
  }
  if ((z === 1)) {
    return "Hidrógeno, carbono, nitrógeno, oxígeno y fósforo";
  }
  if ((z === 2)) {
    return "Fórmulas de los azúcares y bases del ADN";
  }
  if ((z === 3)) {
    return "La doble hélice del ADN";
  }
  if ((z === 4)) {
    return "Una persona";
  }
  if ((z === 5)) {
    return "El sistema solar, con la Tierra destacada";
  }
  if ((z === 6)) {
    return "El radiotelescopio de Arecibo";
  }
  return "Medidas: altura de la persona y tamaño de la antena";
}
function crear(bits, zonas) {
   arecibo.crear(bits, zonas) 
}
function pinta(t, luz, reloj) {
   arecibo.pinta(t, luz, reloj) 
}
function texto(s) {
   arecibo.texto(s) 
}
async function sb_top() {
  estilo__relleno = "rgb(255,255,255)";
  estilo__borde = "rgb(0,0,0)";
  estilo__grosor = 1;
  estilo__pila = "";
  game__last_ms = 0;
    const lienzo = document.getElementById('c3d')
    const r = new THREE.WebGLRenderer({ canvas: lienzo, antialias: true })
    const escena = new THREE.Scene(), cam = new THREE.PerspectiveCamera(45, 1, 0.1, 500), grupo = new THREE.Group()
    escena.add(grupo)
    const sol = new THREE.DirectionalLight(0xffffff, 1.6); sol.position.set(3, 4, 8)
    escena.add(sol, new THREE.AmbientLight(0xffffff, 0.9))
    const colores = [0xffffff, 0xb46bff, 0x3ddc6a, 0x3b9dff, 0xff4d4d, 0xffd23f, 0x8f7bff, 0x4fe3e3]
    let cubos, datos = []
    const aux = new THREE.Object3D(), col = new THREE.Color()
    const ajusta = () => { r.setPixelRatio(Math.min(devicePixelRatio, 2)); r.setSize(innerWidth, innerHeight); cam.aspect = innerWidth / innerHeight; cam.updateProjectionMatrix()
      const t = Math.tan(cam.fov * Math.PI / 360); cam.position.z = Math.max(80 / (2 * t), 28 / (2 * t * cam.aspect)) }
    addEventListener('resize', ajusta); ajusta()
    let x0 = null, movido = 0
    window.pulsado = false
    lienzo.onpointerdown = e => { x0 = e.clientX; movido = 0 }
    addEventListener('pointermove', e => { if (x0 === null) return; grupo.rotation.y += (e.clientX - x0) * 0.01; movido += Math.abs(e.clientX - x0); x0 = e.clientX })
    addEventListener('pointerup', () => { if (x0 !== null && movido < 6) window.pulsado = true; x0 = null })
    window.arecibo = {
      crear(bits, zonas) {
        cubos = new THREE.InstancedMesh(new THREE.BoxGeometry(0.85, 0.85, 0.85), new THREE.MeshStandardMaterial(), bits.length)
        for (let i = 0; i < bits.length; i++) {
          const u = Math.random() * 6.283, v = Math.acos(2 * Math.random() - 1), d = 20 + Math.random() * 40
          datos.push({ uno: bits[i] === '1', zona: +zonas[i], fin: [i % 23 - 11, 36 - Math.floor(i / 23), 0],
            ini: [d * Math.sin(v) * Math.cos(u), d * Math.sin(v) * Math.sin(u), d * Math.cos(v)], giro: Math.random() * 6 })
        }
        grupo.add(cubos)
      },
      pinta(t, luz, reloj) {
        const s = t * t * (3 - 2 * t)
        datos.forEach((c, i) => {
          aux.position.set(...c.ini.map((a, k) => a + (c.fin[k] - a) * s))
          aux.rotation.set((1 - s) * (c.giro + reloj), (1 - s) * (c.giro + reloj * 0.7), 0)
          const e = c.uno ? 1 : 0.18 * (1 - s) + 0.1
          aux.scale.setScalar(e); aux.updateMatrix(); cubos.setMatrixAt(i, aux.matrix)
          col.set(c.uno ? colores[c.zona] : 0x334466)
          if (luz >= 0 && c.zona !== luz) col.multiplyScalar(0.12)
          cubos.setColorAt(i, col)
        })
        cubos.instanceMatrix.needsUpdate = true; cubos.instanceColor.needsUpdate = true
        r.render(escena, cam)
      },
      texto(s) { document.getElementById('nombre').textContent = s }
    }
  let bits = ((((((("00000010101010000000000001010000010100000001001000100010001001011001010101010101010100100100000000000000000000000000000000000001100000000000000000001101000000000000000000011010000000000000000001010100000000000000000011111000000000" + "00000000000000000000000110000111000110000110001000000000000011001000011010001100011000011010111110111110111110111110000000000000000000000000010000000000000000010000000000000000000000000000100000000000000000111111000000000000011111") + "00000000000000000000000110000110000111000110001000000010000000001000011010000110001110011010111110111110111110111110000000000000000000000000010000001100000000010000000000011000000000000000100000110000000000111111000001100000011111") + "00000000001100000000000001000000001000000001000001000000110000000100000001100001100000010000000000110001000011000000000000000110011000000000000011000100001100000000011000011000000100000001000000100000000100000100000001100000000100") + "01000000001100000000100010000000001000000010000010000000100000001000000010000000000001100000000011000000001100000000010001110101100000000000100000001000000000000001000001111100000000000010000101110100101101100000010011100100111111") + "10111000011100000110111000000000101000001110110010000001010000011111100100000010100000110000001000001101100000000000000000000000000000000000111000001000000000000001110101000101010101010011100000000010101010000000000000000101000000") + "00000000111110000000000000000111111111000000000000111000000011100000000011000000000001100000001101000000000101100000110011000000011001100001000101000001010001000010001001000100100010000000010001010001000000000000100001000010000000") + "000001000000000100000000000000100101000000000001111001111101001111000");
  let zonas = "";
  for (let i = 0, sb_e1 = 1679; i < sb_e1; i++) {
    zonas = (zonas + sb_str(BigInt(zona(sb_idiv(i, 23), sb_irem(i, 23)))));
  }
  crear(bits, zonas);
  let t = 0.0;
  let reloj = 0.0;
  let formar = 0;
  let quieto = 0;
  let luz = (0 - 1);
  while (true) {
    let clic = 0;
     if (window.pulsado) { clic = 1; window.pulsado = false } 
    reloj = (reloj + 0.01);
    if (((clic === 1) || (((formar === 0) && (reloj > 2.0)) && (reloj < 2.01)))) {
      {
        const sb_t = 1 - formar;
        if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov113;
        formar = sb_t;
      }
    }
    if ((formar === 1)) {
      t = (t + 0.008);
    } else {
      t = (t - 0.012);
    }
    if ((t > 1.0)) {
      t = 1.0;
    }
    if ((t < 0.0)) {
      t = 0.0;
    }
    if ((t === 1.0)) {
      {
        const sb_t = quieto + 1;
        if (sb_t > 9007199254740991 || sb_t < -9007199254740991) throw sb_ov120;
        quieto = sb_t;
      }
    } else {
      quieto = 0;
    }
    luz = (0 - 1);
    if ((quieto > 180)) {
      luz = sb_irem(sb_idiv((quieto - 180 <= 9007199254740991 && quieto - 180 >= -9007199254740991 || sb_ovf(), quieto - 180), 150), 8);
    }
    if ((luz >= 0)) {
      texto(nombre(luz));
    } else {
      if ((formar === 0)) {
        texto("Toca para formar el mensaje");
      } else {
        texto("Mensaje de Arecibo, 1974");
      }
    }
    pinta(t, luz, reloj);
    (await game__frame(60));
  }
}
sb_lineNames.set(4000004, "línea 4 de estilo.sb");
sb_lineNames.set(4000005, "línea 5 de estilo.sb");
sb_lineNames.set(4000006, "línea 6 de estilo.sb");
sb_lineNames.set(4000007, "línea 7 de estilo.sb");
sb_lineNames.set(6000018, "línea 18 de game.sb");
sb_lineNames.set(6000024, "línea 24 de game.sb");
sb_lineNames.set(6000025, "línea 25 de game.sb");
sb_lineNames.set(6000026, "línea 26 de game.sb");
sb_lineNames.set(6000027, "línea 27 de game.sb");
sb_lineNames.set(6000028, "línea 28 de game.sb");
sb_lineNames.set(6000029, "línea 29 de game.sb");
sb_lineNames.set(6000030, "línea 30 de game.sb");
sb_lineNames.set(6000031, "línea 31 de game.sb");
sb_lineNames.set(6000032, "línea 32 de game.sb");
sb_lineNames.set(6000033, "línea 33 de game.sb");
sb_lineNames.set(6000034, "línea 34 de game.sb");
const sb_ov113 = sb_ovfl(113);
const sb_ov120 = sb_ovfl(120);
const sb_ov6000030 = sb_ovfl(6000030);
sb_args = [];
sb_run(async () => { await sb_top(); });
