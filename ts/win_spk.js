
// ---- adaptador de spk run: traduce lo que envía Rust a llamadas de sbui ----
const WIN_W = __WIN_W__, WIN_H = __WIN_H__;
if (WIN_W > 0 && WIN_H > 0) sbui.window(document.title, WIN_W, WIN_H);
// medidas y rueda para el programa: ui.value(-1) ancho, (-2) alto, (-3) rueda y (-4) desplazamiento lateral
// (Mayús+rueda), los dos acumulados en píxeles
(() => {
  let rueda = 0, lado = 0;
  const medidas = () => { SporkBridge.input(-1, String(innerWidth)); SporkBridge.input(-2, String(innerHeight)); };
  addEventListener('resize', medidas); setInterval(medidas, 500); medidas();
  addEventListener('wheel', e => {
    if (e.ctrlKey) return;
    const u = e.deltaMode === 1 ? 16 : 1;
    if (e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) { lado += Math.round((e.deltaX || e.deltaY) * u); SporkBridge.input(-4, String(lado)); }
    else { rueda += Math.round(e.deltaY * u); SporkBridge.input(-3, String(rueda)); }
  }, { passive: true });
})();
// archivos soltados en la ventana: ui.get_text(-5) da "número|y|ruta" (la ruta la manda spkui; solo Windows)
(() => {
  let n = 0;
  window.__spkuiDrop = (rutas, x, y) => { if (rutas.length) SporkBridge.input(-5, ++n + '|' + Math.round(y) + '|' + rutas[0]); };
})();
window.__drawNow = cmds => {
  for (const m of cmds) {
    try {
      const a = m.slice(1);
      switch (m[0]) {
        case 'clear': sbui.clear(a[0]); break;
        case 'rect': sbui.rect(...a); break;
        case 'circle': sbui.circle(...a); break;
        case 'line': sbui.line(...a); break;
        case 'shape': sbui.shape(...a); break;
        case 'text': sbui.text(a[0], a[1], a[2], a[3], 16, a[4]); break;
        case 'textsize': sbui.text(a[0], a[1], a[2], a[4], a[3], a[5]); break;
        case 'textcenter': sbui.textCenter(...a); break;
        case 'image': case 'imagesize': sbui.image(...a); break;
        case 'pixels': sbui.pixels(...a); break;
        case 'sprite': sbui.sprite(...a); break;
        case 'spriteex': sbui.spriteEx(...a); break;
        case 'stack': sbui.stack(a[0]); break;
        case 'stacktext': sbui.stackText(...a); break;
        case 'stackimage': sbui.stackImage(...a); break;
        case 'stackspace': sbui.stackSpace(a[0]); break;
        case 'stackui': sbui.stackUi(a[0]); break;
        case 'stackend': sbui.stackEnd(); break;
      }
    } catch (e) { console.error(e); }
  }
};
window.__media = (n, name, x, y, w, h) => sbui.media('http://127.0.0.1:__FRAME_PORT__/media/' + n, name, x, y, w, h);
window.__uiAdd = (id, tag, x, y, w, h, text, parent) => sbui.add(id, tag, x, y, w, h, text, parent || 0);
window.__uiSet = (id, prop, v) => sbui.set(id, prop, v);
window.__uiSetText = (id, t) => sbui.setText(id, t);
window.__setFont = name => sbui.font(name);
window.__setCenter = () => sbui.theme('center');
window.__setSvg = () => sbui.theme('svg');
// fondo de la ventana: ui_theme("bg:#rrggbb") y ui_theme("image:fondo.png") (los emite `window ... back/image`)
window.__setBg = (c, img) => { if (c) sbui.theme('bg:' + c); if (img) sbui.theme('image:' + img); };
window.__playTone = (hz, ms) => sbui.tone(hz, ms);
window.__playSound = p => sbui.play(p, false);
window.__playSoundLoop = p => sbui.play(p, true, 1);
window.__playSoundLoopVolume = (p, v) => sbui.play(p, true, v);
window.__stopSound = () => sbui.stop();
window.__setTheme = function(name) {
      try { if (window.Ui && typeof Ui.theme === 'function') Ui.theme(name === 'light' ? 'light' : 'dark'); } catch (e) { console.error(e); }
      const cls = (name === 'light') ? 'sz-light' : 'sz-dark';
      for (const e of [document.documentElement, document.body]) {
        e.classList.remove('sz-dark', 'sz-light');
        e.classList.add(cls);
        e.setAttribute('data-theme', name === 'light' ? 'light' : 'dark');
      }
    };
window.__setAccent = function(n) {
  for (const h of [document.documentElement, document.body]) { h.style.removeProperty('--sz-primary'); if (n && n !== 'estandar') h.setAttribute('data-accent', n); else h.removeAttribute('data-accent'); }
};
document.documentElement.classList.add('sz-dark');
(function () {
  let pending = null;
  const frame = () => {
    if (pending !== null) {
      const p = pending; pending = null;
      try { window.__drawNow(eval('[' + p + ']')); } catch (e) { console.error(e); }
    }
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  const es = new EventSource('http://127.0.0.1:__FRAME_PORT__/');
  es.onmessage = ev => {
    const d = ev.data;
    pending = (pending !== null && d.indexOf("['clear'") !== 0) ? pending + ',' + d : d;
  };
})();
  </script>
</body>
</html>
