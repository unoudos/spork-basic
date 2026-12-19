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
const sb_map=[2,0,3,4,4,28];
function sb_top() {
const direccion = "ws://localhost:3001/ws/sensing";
const consola = document.getElementById("spork-console");
if (consola) consola.remove();
const el = id => document.getElementById(id);
el("url").value = direccion;
window.SPK3D = { assets: "assets/spk3d/" };
const nombres = { absent: "Nadie", present_still: "Presente, quieto", present_moving: "En movimiento", active: "Muy activo" };
const velocidad = { present_still: 0, present_moving: 60, active: 150 };
let ws = null, ultimo = null, escrito = "";
function aviso(texto, color) { el("origen").textContent = texto; el("origen").style.background = color; }
function recibe(m) {
if (!m || m.type !== "sensing_update") return;
ultimo = m;
const real = m.source === "esp32" || m.source === "wifi";
aviso((real ? "REAL · " : "NO REAL · ") + m.source, real ? "#1f7a4d" : "#8a5a00");
}
function conecta() {
if (ws) { ws.onclose = null; ws.onmessage = null; ws.close(); ws = null; }
ultimo = null;
aviso("conectando...", "#444");
try { ws = new WebSocket(el("url").value); }
catch (e) { aviso("dirección no válida", "#8a2f2f"); return; }
ws.onmessage = e => { try { recibe(JSON.parse(e.data)); } catch (err) { console.warn("mensaje no válido", err); } };
ws.onclose = () => { ws = null; aviso("sin servidor", "#8a2f2f"); };
}
function boton(evento) {
if (ws && ws.readyState === 1) { ws.send(JSON.stringify({ evento })); return; }
const nivel = { nadie: "absent", quieto: "present_still", camina: "present_moving", cae: "present_still" }[evento];
aviso("NO REAL · manual", "#8a5a00");
ultimo = { type: "sensing_update", source: "manual", demo_event: evento, classification: { motion_level: nivel, presence: evento !== "nadie" } };
}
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
function mide() {
pintor.setSize(innerWidth, innerHeight, false);
camara.aspect = innerWidth / innerHeight;
camara.updateProjectionMatrix();
}
addEventListener("resize", mide);
mide();
let antes = performance.now(), campoVisto = null, destino = { x: 0, z: 0 }, estaba = false;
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
figura.anima(dt, { vel, suelo: true, muerto: cae });
const texto = !figura.listo ? "cargando..." : !m ? "esperando datos" : cae ? "¡Caída! (demo)" : nombres[c.motion_level] || "—";
if (texto !== escrito) el("estado").textContent = escrito = texto;
pintor.render(escena, camara);
requestAnimationFrame(cuadro);
}
requestAnimationFrame(cuadro);
window.figura = figura;
}
el("conectar").onclick = conecta;
document.querySelectorAll("button[data-e]").forEach(b => b.onclick = () => boton(b.dataset.e));
const guion = document.createElement("script");
guion.src = "assets/figura.bundle.js";
guion.onload = () => { try { arranca(); conecta(); } catch (e) { el("estado").textContent = "Error: " + e.message; console.error(e); } };
guion.onerror = () => el("estado").textContent = "No encuentro assets/figura.bundle.js";
document.head.appendChild(guion);
}
sb_args = [];
sb_run(() => { sb_top(); });
