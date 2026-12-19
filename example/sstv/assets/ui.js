// Interfaz común: solo DOM, micrófono y altavoz. Todo el DSP está en spork-basic (dsp.sb y app.sb).
// SSTV(envia) crea la pantalla; envia(nombre, texto) manda una orden y .recibe(lista) pinta las respuestas.
window.SSTV = function (envia) {
  // misma pantalla que la versión JS original
  document.body.style.cssText = "margin:0;background:#16181d";
  const caja = document.createElement("div");
  caja.innerHTML = `
<div style="padding:18px;background:#16181d;color:#e8e8e8;font-family:Arial,sans-serif;min-height:100vh;box-sizing:border-box;">
        <h2 id="estado" style="margin:0 0 4px;">🖼️ SSTV por micrófono</h2>
        <div style="color:#8a93a0;font-size:13px;margin-bottom:12px;">Televisión de barrido lento: imágenes en sonido · acerca el micro al altavoz</div>

        <select id="modo" style="width:100%;padding:10px;border-radius:8px;background:#262a33;color:#e8e8e8;border:0;font-size:14px;margin-bottom:10px;"></select>

        <div style="display:flex;gap:10px;margin-bottom:10px;">
          <button id="escuchar" style="flex:1;padding:12px;border:0;border-radius:8px;background:#22c55e;color:#fff;font-size:15px;">Escuchar</button>
          <button id="probar"     style="flex:1;padding:12px;border:0;border-radius:8px;background:#3b82f6;color:#fff;font-size:15px;">Probar sin micro</button>
        </div>

        <canvas id="img" width="320" height="256" style="width:100%;background:#0e1014;border-radius:6px;display:block;"></canvas>
        <div id="progreso" style="font-size:12px;color:#8a93a0;margin:6px 0 6px;">Sin imagen todavía</div>
        <button id="guardar" style="width:100%;padding:10px;border:0;border-radius:8px;background:#0ea5e9;color:#fff;font-size:14px;margin-bottom:8px;">💾 Guardar imagen (PNG)</button>
        <div id="galeria" style="display:flex;flex-wrap:wrap;gap:6px;margin-bottom:10px;"></div>

        <button id="emitir" style="width:100%;padding:10px;border:0;border-radius:8px;background:#6b7280;color:#fff;font-size:14px;margin-bottom:14px;">🔊 Emitir imagen de prueba por el altavoz</button>

        <div style="display:flex;gap:12px;align-items:center;">
          <div style="flex:1;">
            <div style="font-size:12px;color:#8a93a0;">Nivel</div>
            <div style="background:#262a33;border-radius:4px;height:10px;margin-top:3px;"><div id="nivel" style="height:10px;width:0%;background:#eab308;border-radius:4px;"></div></div>
          </div>
          <div style="flex:1;font-size:13px;line-height:1.5;">Frecuencia: <b id="fq">–</b> Hz<br>En banda SSTV: <b id="banda">–</b></div>
        </div>

        <div id="diag" style="font-size:11px;color:#8a93a0;margin-top:6px;min-height:14px;"></div>

        <div style="font-size:12px;color:#8a93a0;margin-top:10px;">Espectrograma (0–3 kHz) · sync 1200 · negro 1500 · blanco 2300</div>
        <div style="position:relative;margin-top:3px;">
          <canvas id="espectro" width="420" height="120" style="width:100%;height:120px;background:#0e1014;border-radius:6px;display:block;"></canvas>
          <div style="position:absolute;left:0;right:0;top:60%;border-top:1px dashed rgba(244,114,182,.55);font-size:10px;color:#f472b6;line-height:10px;">&nbsp;1200</div>
          <div style="position:absolute;left:0;right:0;top:50%;border-top:1px dashed rgba(148,163,184,.55);font-size:10px;color:#94a3b8;line-height:10px;">&nbsp;1500</div>
          <div style="position:absolute;left:0;right:0;top:23.3%;border-top:1px dashed rgba(250,250,250,.55);font-size:10px;color:#fafafa;line-height:10px;">&nbsp;2300</div>
        </div>

        <pre id="log" style="margin-top:12px;font-size:11px;color:#9aa3af;background:#0e1014;padding:10px;border-radius:6px;white-space:pre-wrap;word-break:break-all;"></pre>
      </div>`;
  document.body.appendChild(caja);

  const el = id => document.getElementById(id);
  const img = el("img"), ix = img.getContext("2d"), esp = el("espectro"), ex = esp.getContext("2d");
  let modos = [], actual = null, filas = 0, sinGuardar = false;
  let ctx = null, flujo = null, proc = null, bloques = 0;
  let sonido = [], reloj = null;

  const log = t => { el("log").textContent += new Date().toISOString().slice(11, 23) + "  " + t + "\n"; };
  const pon = (id, t) => { el(id).textContent = t; };
  const lienzo = (w, h) => { img.width = w; img.height = h; ix.fillStyle = "#0e1014"; ix.fillRect(0, 0, w, h); };
  lienzo(320, 256);
  ex.fillStyle = "#0e1014"; ex.fillRect(0, 0, esp.width, esp.height);

  async function guardarPng(cv, nombre) {
    const url = cv.toDataURL("image/png"), vs = window.__spkui;
    try {
      if (vs && vs.dialog && vs.writeFile) {
        const ruta = await vs.dialog({ kind: "save", title: "Guardar imagen SSTV", name: nombre, filter: ["png"] });
        if (!ruta) return;
        await vs.writeFile(ruta, url.split(",")[1], "base64");
        return log("💾 guardada: " + ruta);
      }
      const a = document.createElement("a"); a.href = url; a.download = nombre;
      document.body.appendChild(a); a.click(); a.remove();
      log("💾 descarga: " + nombre);
    } catch (e) { log("❌ guardar: " + e); }
  }
  const nombrePng = extra => "sstv_" + (actual ? actual.n.replace(/[^A-Za-z0-9]+/g, "") : "img") + extra + "_" + new Date().toISOString().slice(11, 19).replace(/:/g, "") + ".png";
  function aGaleria(etiqueta) {
    if (!filas) return;
    const c = document.createElement("canvas"); c.width = img.width; c.height = img.height;
    c.getContext("2d").drawImage(img, 0, 0);
    c.title = etiqueta + " · clic para guardar";
    c.style.cssText = "width:96px;border-radius:4px;background:#0e1014;cursor:pointer";
    const nombre = nombrePng(etiqueta === "completa" ? "" : "_parcial");
    c.onclick = () => guardarPng(c, nombre);
    el("galeria").insertBefore(c, el("galeria").firstChild);
    sinGuardar = false;
  }

  const color = t => { const c = v => Math.max(0, Math.min(1, v)) * 255; return [c((t - 0.45) * 2.2), c((t - 0.2) * 1.8), c(t * 2.5 - (t > 0.7 ? (t - 0.7) * 5 : 0))]; };
  function medidores(m) {
    el("nivel").style.width = m.nivel + "%";
    pon("fq", m.f < 0 ? "–" : m.f);
    pon("diag", m.diag ? "Sync: " + m.diag : "");
    const b = el("banda");
    b.textContent = m.banda < 0 ? "–" : m.banda + (m.banda >= 80 ? " % ✔" : " % ✗ no parece SSTV");
    b.style.color = m.banda < 0 ? "#e8e8e8" : m.banda >= 80 ? "#86efac" : "#fca5a5";
    if (!m.col.length) return;
    ex.drawImage(esp, -1, 0);
    const col = ex.createImageData(1, esp.height);
    m.col.forEach((v, y) => col.data.set([...color(v / 255), 255], y * 4));
    ex.putImageData(col, esp.width - 1, 0);
  }

  function reproduce() {
    const AC = window.AudioContext || window.webkitAudioContext, c = new AC();
    const buf = c.createBuffer(1, sonido.length, 24000), d = buf.getChannelData(0);
    for (let i = 0; i < sonido.length; i++) d[i] = sonido[i] / 32767;
    const s = c.createBufferSource(); s.buffer = buf; s.connect(c.destination); s.onended = () => c.close(); s.start();
    log("emitiendo " + Math.round(sonido.length / 24000) + " s");
    sonido = [];
  }

  function imagenPrueba() {
    const k = Number(el("modo").value), m = modos[k < 0 ? 5 : k], w = m.w, h = m.h;
    const c = document.createElement("canvas"); c.width = w; c.height = h;
    const g = c.getContext("2d");
    ["#ffffff", "#ffff00", "#00ffff", "#00ff00", "#ff00ff", "#ff0000", "#0000ff", "#000000"].forEach((col, i) => { g.fillStyle = col; g.fillRect(i * w / 8, 0, w / 8 + 1, h * 0.25); });
    const gr = g.createLinearGradient(0, 0, w, 0); gr.addColorStop(0, "#000000"); gr.addColorStop(1, "#ffffff");
    g.fillStyle = gr; g.fillRect(0, h * 0.25, w, h * 0.12);
    g.fillStyle = "#1e3a8a"; g.fillRect(0, h * 0.37, w, h * 0.63);
    g.fillStyle = "#f59e0b"; g.beginPath(); g.arc(w * 0.8, h * 0.72, h * 0.15, 0, 2 * Math.PI); g.fill();
    g.fillStyle = "#ffffff"; g.textBaseline = "middle";
    g.font = "bold " + Math.round(h * 0.16) + "px Arial"; g.fillText("SPORK", w * 0.05, h * 0.55);
    g.font = Math.round(h * 0.075) + "px Arial"; g.fillText(m.n + " · SSTV", w * 0.05, h * 0.78);
    return g.getImageData(0, 0, w, h).data.filter((v, i) => i % 4 !== 3).join(",");
  }

  function recibe(lista) {
    for (const m of lista) {
      if (m.t === "modos") {
        if (modos.length) continue;
        modos = m.lista; clearInterval(reloj);
        el("modo").add(new Option("Modo: automático (detecta el código VIS)", "-1"));
        modos.forEach((x, i) => el("modo").add(new Option(x.n + " · " + x.w + "×" + x.h, String(i))));
      } else if (m.t === "log") log(m.s);
      else if (m.t === "modo") {
        if (sinGuardar) aGaleria("incompleta");
        actual = m; filas = 0; lienzo(m.w, m.h); log("modo " + m.n + " · " + m.w + "×" + m.h);
        pon("estado", "📡 " + m.n + " (" + m.w + "×" + m.h + ")"); pon("progreso", "Recibiendo…");
      } else if (m.t === "fila") {
        const d = ix.createImageData(img.width, 1);
        for (let x = 0; x < img.width; x++) d.data.set([m.px[x * 3], m.px[x * 3 + 1], m.px[x * 3 + 2], 255], x * 4);
        ix.putImageData(d, 0, m.y);
        filas++; sinGuardar = true;
        if (actual && m.y % 4 === 0) pon("progreso", actual.n + " · línea " + (m.y + 1) + " de " + actual.h);
      } else if (m.t === "fin") {
        pon("estado", "✔ Imagen completa (" + (actual ? actual.n : "") + ")"); pon("progreso", "Terminada · " + m.lineas + " líneas");
        log("imagen completa"); aGaleria("completa");
      } else if (m.t === "aborta") {
        pon("estado", "⚠ Señal perdida"); pon("progreso", "La imagen quedó incompleta (" + filas + " líneas) · guardada en la galería");
        aGaleria("incompleta");
      } else if (m.t === "medidores") medidores(m);
      else if (m.t === "audio") { for (const v of m.v) sonido.push(v); if (m.fin) reproduce(); }
    }
  }

  function parar() {
    if (proc) proc.disconnect();
    if (flujo) flujo.getTracks().forEach(t => t.stop());
    if (ctx) ctx.close();
    proc = flujo = ctx = null;
    pon("estado", "⏸ Parado"); pon("escuchar", "Escuchar"); el("nivel").style.width = "0";
  }
  async function escuchar() {
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) return pon("estado", "❌ micrófono no disponible");
    try {
      flujo = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false, channelCount: 1 } });
    } catch (e) {
      log("getUserMedia (sin procesado): " + e);
      if (e.name === "NotAllowedError" || e.name === "SecurityError") return pon("estado", "❌ permiso de micrófono denegado");
      try {
        flujo = await navigator.mediaDevices.getUserMedia({ audio: true });
        log("⚠ micrófono abierto con los ajustes por defecto: la decodificación puede fallar");
      } catch (e2) {
        log("getUserMedia (por defecto): " + e2);
        return pon("estado", "❌ no se puede abrir el micrófono");
      }
    }
    const AC = window.AudioContext || window.webkitAudioContext;
    ctx = new AC();
    await Promise.race([ctx.resume(), new Promise(ok => setTimeout(ok, 1500))]);
    envia("iniciar", ctx.sampleRate + "," + el("modo").value);
    const fuente = ctx.createMediaStreamSource(flujo);
    proc = ctx.createScriptProcessor(4096, 1, 1);
    bloques = 0;
    proc.onaudioprocess = e => {
      const x = e.inputBuffer.getChannelData(0), v = new Array(x.length);
      for (let i = 0; i < x.length; i++) v[i] = Math.round(Math.max(-1, Math.min(1, x[i])) * 32767);
      if (!bloques++) log("primer bloque de audio: " + x.length + " muestras · rms " + Math.sqrt(x.reduce((s, a) => s + a * a, 0) / x.length).toFixed(5));
      envia("audio", v.join(","));
    };
    setTimeout(() => { if (ctx && !bloques) log("⚠ no llega audio del micrófono"); }, 2500);
    fuente.connect(proc); proc.connect(ctx.destination);
    const elegido = modos[Number(el("modo").value)];
    pon("estado", elegido ? "👂 Escuchando (" + elegido.n + ", sin VIS)…" : "👂 Escuchando… esperando una señal SSTV"); pon("escuchar", "Parar");
    log("micrófono a " + ctx.sampleRate + " Hz");
  }

  el("escuchar").onclick = () => ctx ? parar() : escuchar();
  el("probar").onclick = () => { if (ctx) parar(); pon("estado", "⏳ Probando…"); if (modos.length) envia("prueba", el("modo").value + ";" + imagenPrueba()); };
  el("emitir").onclick = () => { sonido = []; if (modos.length) envia("emitir", el("modo").value + ";" + imagenPrueba()); };
  el("guardar").onclick = () => guardarPng(img, nombrePng(""));
  el("modo").onchange = () => { if (ctx) envia("forzar", el("modo").value); };

  // la página puede estar lista antes que el puente con spk: se insiste hasta recibir la lista de modos
  reloj = setInterval(() => envia("listo", ""), 300);
  return { recibe };
};
