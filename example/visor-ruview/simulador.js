// Generado por `spk js`. No lo edites a mano. Ejecutar: node archivo.js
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
const sb_p0 = new Error().stack;
const sb_map = [2, 0, 3, 4, 4, 6];
function sb_top() {
  const puerto = 3001n;
    let evento = "quieto", tick = 0, x = 10, y = 10, desde = 0;
  
    function mensaje() {
      tick++;
      const t = tick / 10, hay = evento !== "nadie", anda = evento === "camina";
      if (anda) { x = 10 + 7 * Math.sin(t * 0.7); y = 10 + 6 * Math.cos(t * 0.5); }
      const golpe = evento === "cae" && tick - desde < 8;
      const mov = golpe ? 1 : anda ? 0.7 : evento === "quieto" ? 0.1 : 0.02;
      const resp = evento === "quieto" || (evento === "cae" && !golpe) ? Math.sin(t * 1.6) : 0;
      const amplitude = Array.from({ length: 56 }, (_, i) => 15 + 5 * Math.sin(i * 0.1 + t * 0.3) + (Math.random() - 0.5) * 8 * mov + 0.6 * resp);
      const values = Array.from({ length: 400 }, (_, i) => {
        const d = (i % 20 - x) ** 2 + (Math.floor(i / 20) - y) ** 2;
        return (hay ? Math.exp(-d / 8) : 0) + Math.random() * 0.08;
      });
      return { type: "sensing_update", source: "simulador", tick, timestamp: Date.now() / 1000, demo_event: evento,
        nodes: [{ node_id: 1, amplitude, subcarrier_count: 56 }],
        features: { mean_rssi: -40 + (Math.random() - 0.5) * 6 * mov + resp * 0.4, variance: mov * 4 + Math.random() * 0.2,
          motion_band_power: mov * 10 + Math.random() * 0.3, breathing_band_power: Math.abs(resp) },
        classification: { motion_level: !hay ? "absent" : golpe ? "active" : anda ? "present_moving" : "present_still", presence: hay, confidence: 0.9 },
        signal_field: { grid_size: [20, 1, 20], values } };
    }
  
    const server = Bun.serve({
      hostname: "127.0.0.1",
      port: Number(puerto),
      fetch(req, s) { return s.upgrade(req) ? undefined : new Response("Simulador de RuView: conecta por WebSocket\n"); },
      websocket: {
        open(ws) { ws.subscribe("datos"); },
        message(ws, texto) {
          try {
            const orden = JSON.parse(texto).evento;
            if (["nadie", "quieto", "camina", "cae"].includes(orden)) { evento = orden; desde = tick; console.log("evento:", evento); }
          } catch (e) {}
        }
      }
    });
    setInterval(() => server.publish("datos", JSON.stringify(mensaje())), 100);
    console.log("Simulador en ws://localhost:" + server.port + "/ws/sensing (Ctrl+C para salir)");
}
sb_args = process.argv.slice(2);
sb_run(() => { sb_top(); });
