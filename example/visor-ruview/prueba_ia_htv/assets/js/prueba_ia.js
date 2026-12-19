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
// ---- programa ----
const sb_p0=new Error().stack;
const sb_map=[2,0,3,4,4,6,5,15];
function sb_top() {
const clases = ["nadie", "quieto", "camina", "cae"];
const ejemplos = [[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [1.0, 0.7, 0.2], [1.0, 0.5, 1.0]];
const consola = document.getElementById("spork-console");
if (consola) consola.remove();
const salida = document.getElementById("salida");
async function probar() {
const x = tf.tensor2d(ejemplos);
const y = tf.tensor2d([[1,0,0,0], [0,1,0,0], [0,0,1,0], [0,0,0,1]]);
const red = tf.sequential();
red.add(tf.layers.dense({ inputShape: [3], units: 12, activation: "relu" }));
red.add(tf.layers.dense({ units: 4, activation: "softmax" }));
red.compile({ optimizer: tf.train.adam(0.05), loss: "categoricalCrossentropy" });
salida.textContent = "Entrenando...";
await red.fit(x, y, { epochs: 200, verbose: 0 });
const p = await red.predict(x).array();
salida.textContent = p.map((fila, i) => {
const m = fila.indexOf(Math.max(...fila));
return "ejemplo " + clases[i] + " -> " + clases[m] + " (" + Math.round(fila[m] * 100) + " %)";
}).join("\n");
tf.dispose([x, y]);
red.dispose();
}
const s = document.createElement("script");
s.src = "assets/tf.min.js";
s.onload = () => probar().catch(e => salida.textContent = "Error: " + e.message);
s.onerror = () => salida.textContent = "No encuentro assets/tf.min.js";
document.head.appendChild(s);
}
sb_args = [];
sb_run(() => { sb_top(); });
