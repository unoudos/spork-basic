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
const sb_map=[2,0,3,4,4,45];
function sb_top() {
const direccion = "ws://localhost:3001/ws/sensing";
const consola = document.getElementById("spork-console");
if (consola) consola.remove();
const el = id => document.getElementById(id);
el("url").value = direccion;
window.SPK3D = { assets: "assets/spk3d/" };
const nombres = { absent: "Nadie", present_still: "Presente, quieto", present_moving: "En movimiento", active: "Muy activo" };
const velocidad = { present_still: 0, present_moving: 60, active: 150 };
const historia = [];
let ultimo = null;
let primera = true, ws = null, reloj = null, evento = "quieto", tick = 0, x = 10, y = 10, desde = 0;
function linea(id, valores) {
const c = el(id), g = c.getContext("2d");
g.clearRect(0, 0, c.width, c.height);
if (valores.length < 2) return;
const min = Math.min(...valores), rango = Math.max(...valores) - min || 1;
g.strokeStyle = "#7aa2ff"; g.lineWidth = 2; g.beginPath();
valores.forEach((v, i) => g.lineTo(i * c.width / (valores.length - 1), c.height - 4 - (v - min) / rango * (c.height - 8)));
g.stroke();
}
function mapa(campo) {
const c = el("mapa"), g = c.getContext("2d");
g.clearRect(0, 0, c.width, c.height);
if (!campo || !campo.values) return;
const ancho = campo.grid_size[0], alto = campo.grid_size[2], max = Math.max(...campo.values, 0.001);
campo.values.forEach((v, i) => {
const n = Math.max(0, v / max);
g.fillStyle = "hsl(" + (240 - 240 * n) + ",80%," + (12 + 45 * n) + "%)";
g.fillRect((i % ancho) * c.width / ancho, Math.floor(i / ancho) * c.height / alto, c.width / ancho - 1, c.height / alto - 1);
});
}
function pinta(m) {
if (!m || m.type !== "sensing_update") return;
ultimo = m;
const real = m.source === "esp32" || m.source === "wifi";
el("origen").textContent = real ? "REAL · " + m.source : "NO REAL · " + m.source;
el("origen").style.background = real ? "#1f7a4d" : "#8a5a00";
const c = m.classification || {}, f = m.features || {}, nodo = (m.nodes || [])[0] || {};
el("estado").textContent = m.demo_event === "cae" ? "¡Caída! (demo)" : nombres[c.motion_level] || c.motion_level || "—";
el("confianza").textContent = "confianza " + Math.round((c.confidence || 0) * 100) + " %";
const filas = [["Nodos", (m.nodes || []).length], ["RSSI medio", f.mean_rssi], ["Varianza", f.variance],
["Banda de movimiento", f.motion_band_power], ["Banda de respiración", f.breathing_band_power]];
el("datos").replaceChildren(...filas.map(([k, v]) => {
const tr = document.createElement("tr");
for (const t of [k, typeof v === "number" ? +v.toFixed(2) : "—"]) { const td = document.createElement("td"); td.textContent = t; tr.appendChild(td); }
return tr;
}));
if (typeof f.mean_rssi === "number") { historia.push(f.mean_rssi); if (historia.length > 120) historia.shift(); }
linea("rssi", historia);
linea("sub", nodo.amplitude || []);
mapa(m.signal_field);
}
function inventa() {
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
pinta({ type: "sensing_update", source: "demo", tick, timestamp: Date.now() / 1000, demo_event: evento,
nodes: [{ node_id: 1, amplitude, subcarrier_count: 56 }],
features: { mean_rssi: -40 + (Math.random() - 0.5) * 6 * mov + resp * 0.4, variance: mov * 4 + Math.random() * 0.2,
motion_band_power: mov * 10 + Math.random() * 0.3, breathing_band_power: Math.abs(resp) },
classification: { motion_level: !hay ? "absent" : golpe ? "active" : anda ? "present_moving" : "present_still", presence: hay, confidence: 0.9 },
signal_field: { grid_size: [20, 1, 20], values } });
}
function para() {
clearInterval(reloj); reloj = null;
if (ws) { ws.onclose = null; ws.onmessage = null; ws.close(); ws = null; }
historia.length = 0;
ultimo = null;
el("demo").classList.remove("activo");
}
function demo() { para(); el("demo").classList.add("activo"); reloj = setInterval(inventa, 100); }
function centro(campo) {
if (!campo || !campo.values) return null;
const ancho = campo.grid_size[0], alto = campo.grid_size[2], max = Math.max(...campo.values);
let x = 0, z = 0, suma = 0;
campo.values.forEach((v, i) => {
const peso = v - max * 0.5;
if (peso > 0) { x += peso * (i % ancho); z += peso * Math.floor(i / ancho); suma += peso; }
});
if (!suma || max < 0.3) return null;
return { x: (x / suma / (ancho - 1) - 0.5) * 200, z: (z / suma / (alto - 1) - 0.5) * 200 };
}
function arranca() {
const { THREE, FiguraHumano } = window.Figura;
const lienzo = el("escena");
const pintor = new THREE.WebGLRenderer({ canvas: lienzo, antialias: true });
pintor.setPixelRatio(Math.min(devicePixelRatio, 2));
const escena = new THREE.Scene();
escena.background = new THREE.Color("#14141f");
const camara = new THREE.PerspectiveCamera(40, 1, 1, 2000);
camara.position.set(0, 140, 260);
camara.lookAt(0, 25, 0);
escena.add(new THREE.HemisphereLight(0xffffff, 0x303040, 2));
escena.add(new THREE.GridHelper(240, 12, 0x45456a, 0x2a2a40));
const calor = document.createElement("canvas");
calor.width = calor.height = 20;
const trazo = calor.getContext("2d");
const textura = new THREE.CanvasTexture(calor);
const suelo = new THREE.Mesh(new THREE.PlaneGeometry(220, 220), new THREE.MeshBasicMaterial({ map: textura, transparent: true, opacity: 0.45 }));
suelo.rotation.x = -Math.PI / 2;
suelo.position.y = -0.5;
escena.add(suelo);
const figura = new FiguraHumano({ color: "#4b7bd6", mujer: false, pelo: "corto hombre 2", arma: "ninguna", semilla: 0 });
figura.grupo.visible = false;
figura.grupo.rotation.y = Math.PI;
escena.add(figura.grupo);
let ancho = 0, alto = 0;
function mide() {
if (lienzo.clientWidth === ancho && lienzo.clientHeight === alto) return;
ancho = lienzo.clientWidth; alto = lienzo.clientHeight;
pintor.setSize(ancho, alto, false);
camara.aspect = ancho / alto;
camara.zoom = Math.min(1, camara.aspect / 1.5);   // en un panel estrecho se aleja para que quepa todo el suelo
camara.updateProjectionMatrix();
}
let antes = performance.now(), campoVisto = null, destino = { x: 0, z: 0 }, estaba = false, escrito = "";
function cuadro(ahora) {
const dt = Math.min(0.05, Math.max(0.001, (ahora - antes) / 1000));
antes = ahora;
const m = ultimo, c = (m && m.classification) || {};
const hay = !!c.presence, cae = !!m && m.demo_event === "cae";
const campo = m && m.signal_field;
if (campo && campo !== campoVisto) {
campoVisto = campo;
const max = Math.max(...campo.values, 0.5);
campo.values.forEach((v, i) => {
const n = Math.max(0, v / max);
trazo.fillStyle = "hsl(" + (240 - 240 * n) + ",80%," + (8 + 45 * n) + "%)";
trazo.fillRect(i % 20, Math.floor(i / 20), 1, 1);
});
textura.needsUpdate = true;
destino = centro(campo) || destino;
}
const p = figura.grupo.position;
if (hay && !estaba) { p.x = destino.x; p.z = destino.z; }
estaba = hay;
let vel = 0;
const dx = destino.x - p.x, dz = destino.z - p.z, dist = Math.hypot(dx, dz);
const tope = cae ? 0 : velocidad[c.motion_level] || 0;
if (hay && tope && dist > 1) {
const paso = Math.min(tope, dist * 3) * dt;
p.x += dx / dist * paso;
p.z += dz / dist * paso;
vel = paso / dt;
const giro = Math.atan2(-dx, -dz) - figura.grupo.rotation.y;
figura.grupo.rotation.y += Math.atan2(Math.sin(giro), Math.cos(giro)) * Math.min(1, dt * 8);
}
figura.grupo.visible = hay && figura.listo;
if (!cae && figura.muerto && figura.act && figura.act.Death01) figura.act.Death01.stop();
figura.anima(dt, { vel, suelo: true, muerto: cae });
const texto = figura.listo ? "La figura representa el estado detectado, no la postura real." : "cargando figura...";
if (texto !== escrito) el("aviso3d").textContent = escrito = texto;
mide();
pintor.render(escena, camara);
requestAnimationFrame(cuadro);
}
requestAnimationFrame(cuadro);
window.figura = figura;
}
const guion = document.createElement("script");
guion.src = "assets/figura.bundle.js";
guion.onload = () => { try { arranca(); } catch (e) { el("aviso3d").textContent = "Error: " + e.message; console.error(e); } };
guion.onerror = () => el("aviso3d").textContent = "No encuentro assets/figura.bundle.js";
document.head.appendChild(guion);
el("demo").onclick = demo;
el("conectar").onclick = () => {
para();
el("origen").textContent = "conectando..."; el("origen").style.background = "#444";
try { ws = new WebSocket(el("url").value); }
catch (e) { el("origen").textContent = "dirección no válida"; return; }
ws.onmessage = e => { try { pinta(JSON.parse(e.data)); } catch (err) { console.warn("mensaje no válido", err); } };
ws.onopen = () => primera = false;
ws.onclose = () => {
if (primera) { primera = false; demo(); return; }
el("origen").textContent = "desconectado"; el("origen").style.background = "#8a2f2f";
};
};
document.querySelectorAll("#botones button").forEach(b => b.onclick = () => {
if (ws && ws.readyState === 1) { ws.send(JSON.stringify({ evento: b.dataset.e })); return; }
if (!reloj) demo();
evento = b.dataset.e; desde = tick;
});
el("conectar").onclick();
}
sb_args = [];
sb_run(() => { sb_top(); });
