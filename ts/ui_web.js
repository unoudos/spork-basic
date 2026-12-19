// ---- UI para el navegador (lo añade `spk html` cuando el programa usa ventana, dibujo o widgets) ----
// Mismo comportamiento que la ventana nativa: lienzo + capa de controles; ui_clicked / ui_get_text / ui_value leen el estado.
// `//@si grupo` … `//@fin` (siempre sangrados): `spk html` quita los grupos que el programa no usa (ver `ui_parts` en emit_ts.rs).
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
  const PIX = new Map();   // ui.pixels: un lienzo aparte por id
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
  // tema de los controles según el color de fondo (ui.clear): fondo claro → tema claro, oscuro → oscuro; no pisa un ui.theme("light"/"dark") explícito
  const autoTheme = c => {
    if (S.themeSet || S.lastClear === c) return; S.lastClear = c;
    try {
      const t = document.createElement('canvas').getContext('2d'); t.fillStyle = '#000'; t.fillStyle = c; const v = t.fillStyle;
      let r, g, b; if (v[0] === '#') { r = parseInt(v.slice(1, 3), 16); g = parseInt(v.slice(3, 5), 16); b = parseInt(v.slice(5, 7), 16); } else { const m = v.match(/[\d.]+/g); if (!m) return; r = +m[0]; g = +m[1]; b = +m[2]; }
      const name = (0.299 * r + 0.587 * g + 0.114 * b) > 150 ? 'light' : 'dark';
      for (const e of [document.documentElement, document.body]) { e.classList.remove('sz-dark', 'sz-light'); e.classList.add('sz-' + name); e.setAttribute('data-theme', name); }
    } catch (e) {}
  };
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
  //@si widgets
  const put = (id, v) => { if (BR) BR.input(id, String(v)); else S.texts.set(id, String(v)); };
  const box = (id, tag, text, parent) => {
    const p = (text || '8|1').split('|'), el = document.createElement('div');
    if (document.getElementById('box_' + id)) return;
    el.id = 'box_' + id; el.style.cssText = 'box-sizing:border-box;pointer-events:none;min-width:0;min-height:0;gap:' + p[0] + 'px;';
    if (tag === 'grid') { el.style.display = 'grid'; el.style.gridTemplateColumns = 'repeat(' + p[1] + ', minmax(0, 1fr))'; el.style.alignItems = 'center'; }
    else { el.style.display = 'flex'; el.style.flexDirection = tag === 'col' ? 'column' : 'row'; el.style.alignItems = tag === 'col' ? 'stretch' : 'center'; }
    if (parent) document.getElementById('box_' + parent).appendChild(el);
    else { el.style.position = 'absolute'; el.style.left = '0'; el.style.top = '0'; el.style.width = '100%'; el.style.height = '100%'; el.style.padding = '8px'; layer.appendChild(el); unfix(); }
  };
  const place = (el, x, y, w, h, parent, grow) => {
    if (!parent) { el.style.left = x + 'px'; el.style.top = y + 'px'; el.style.width = w + 'px'; el.style.height = h + 'px'; return; }
    el.style.position = 'relative'; el.style.width = w > 0 ? w + 'px' : ''; el.style.height = h > 0 ? h + 'px' : '';
    if (grow && !(w > 0)) { el.style.flex = '1 1 auto'; el.style.minWidth = '0'; }
  };
  const add = (id, tag, x, y, w, h, text, parent) => {
    if (tag === 'row' || tag === 'col' || tag === 'grid') return box(id, tag, text, parent);
    const host = parent ? document.getElementById('box_' + parent) : layer;
    const old = document.getElementById('ctrl_' + id);
    if (old) { const b = old.parentElement && old.parentElement.tagName === 'LABEL' ? old.parentElement : old; place(b, x, y, w, h, parent, tag === 'input' || tag === 'textarea' || tag === 'select' || tag === 'slider'); return; }
    if (tag === 'checkbox' || tag === 'select' || tag === 'slider') {
      const wrap = document.createElement('label'); wrap.className = 'spk-label spk-ctrl'; wrap.style.gap = '8px'; let el;
      if (tag === 'checkbox') { el = document.createElement('input'); el.type = 'checkbox'; const sp = document.createElement('span'); sp.textContent = text; wrap.append(el, sp); el.onchange = () => put(id, el.checked ? '1' : '0'); }
      else if (tag === 'select') { el = document.createElement('select'); el.className = 'sz-select'; el.style.cssText = 'width:100%'; text.split('|').forEach(o => { const op = document.createElement('option'); op.value = o; op.textContent = o; el.appendChild(op); }); wrap.appendChild(el); el.onchange = () => put(id, el.value); }
      else { const p = text.split('|'); el = document.createElement('input'); el.type = 'range'; el.min = p[0]; el.max = p[1]; el.value = p[2]; el.style.width = '100%'; wrap.appendChild(el); el.oninput = () => put(id, el.value); }
      el.id = 'ctrl_' + id; host.appendChild(wrap); place(wrap, x, y, w, h, parent, tag !== 'checkbox'); return;
    }
    let el;
    if (tag === 'button') { el = document.createElement('button'); el.className = 'sz-btn sz-btn-filled spk-btn spk-ctrl'; el.onclick = () => { if (BR) BR.click(id); else S.clicked.add(id); }; }
    else if (tag === 'input') { el = document.createElement('input'); el.className = 'sz-input spk-input spk-ctrl'; el.oninput = () => put(id, el.value); }
    else if (tag === 'textarea') { el = document.createElement('textarea'); el.className = 'sz-textarea spk-input spk-ctrl'; el.oninput = () => put(id, el.value); }
    else { el = document.createElement('div'); el.className = 'spk-label spk-ctrl'; }
    el.id = 'ctrl_' + id; host.appendChild(el); place(el, x, y, w, h, parent, tag === 'input' || tag === 'textarea');
    if (tag === 'input' || tag === 'textarea') el.value = text || ''; else el.innerText = text || '';
  };
  //@fin
  //@si props
  // cámara y micrófono (ui.camera / ui.mic): una etiqueta pasa a ser visor o medidor de nivel
  const av = (id, el, kind, v) => {
    if (el.__stop) { el.__stop(); el.__stop = null; }
    el.textContent = ''; put(id, '0');   // ui.value(id): cámara 0/1, micrófono 0..100
    if (!v) return;
    let off = false, stream = null, timer = 0, ac = null, wake = null;
    el.__stop = () => { off = true; clearInterval(timer); if (stream) stream.getTracks().forEach(t => t.stop()); if (ac) ac.close().catch(() => {}); if (wake) removeEventListener('pointerdown', wake, true); };
    const fail = e => { if (!off) el.textContent = (kind === 'camera' ? 'Sin cámara: ' : 'Sin micrófono: ') + ((e && e.message) || e); };
    const md = navigator.mediaDevices;
    if (!md || !md.getUserMedia) return fail('la página tiene que ser https, localhost o la ventana de spk');
    md.getUserMedia(kind === 'camera' ? { video: { facingMode: v } } : { audio: true }).then(s => {
      if (off) { s.getTracks().forEach(t => t.stop()); return; }
      stream = s;
      if (kind === 'camera') {
        const video = document.createElement('video'); video.autoplay = true; video.muted = true; video.playsInline = true;
        video.style.cssText = 'width:100%;height:100%;object-fit:contain;background:#000';
        video.srcObject = s; el.appendChild(video); video.play().catch(() => {}); put(id, '1'); return;
      }
      const track = document.createElement('div'), bar = document.createElement('div');
      track.style.cssText = 'width:100%;height:100%;min-height:8px;background:#8884;border-radius:6px;overflow:hidden';
      bar.style.cssText = 'width:0;height:100%;background:#3fbf6f'; track.appendChild(bar); el.appendChild(track);
      const AC = window.AudioContext || window.webkitAudioContext; ac = new AC();
      const an = ac.createAnalyser(); an.fftSize = 1024; ac.createMediaStreamSource(s).connect(an);
      wake = () => { if (ac.state === 'suspended') ac.resume(); }; wake(); addEventListener('pointerdown', wake, true);   // el navegador puede pedir un toque
      const data = new Uint8Array(an.fftSize); let last = 0;
      timer = setInterval(() => {
        an.getByteTimeDomainData(data); let sum = 0; for (const d of data) sum += (d - 128) * (d - 128);
        const level = Math.min(100, Math.round(Math.sqrt(sum / data.length) / 128 * 300));
        bar.style.width = level + '%'; if (level !== last) { last = level; put(id, String(level)); }
      }, 80);
    }).catch(fail);
  };
  //@fin
  //@si widgets
  const create = (tag, x, y, w, h, text, fid) => {
    const id = fid !== undefined ? Number(fid) : S.id++;
    const init = tag === 'checkbox' ? '0' : tag === 'select' ? text.split('|')[0] : tag === 'slider' ? (text.split('|')[2] ?? '0') : (tag === 'input' || tag === 'textarea') ? text : null;
    if (init !== null) S.texts.set(id, init);
    add(id, tag, Number(x), Number(y), Number(w), Number(h), text, S.layout.length ? S.layout[S.layout.length - 1] : 0);
    return BigInt(id);
  };
  //@fin
  //@si images
  const imgs = new Map(), img = u => {
    const key = typeof SB_FILES !== 'undefined' && SB_FILES.get(u) || __sba(u);   // lo bajado con net.download está en memoria
    let i = imgs.get(key);
    if (!i) {
      // si no está junto a la página, se prueba en assets/img/ y en img/
      i = new Image(); const alt = key !== u || /^(?:[a-z]+:|\/|assets\/|img\/)/i.test(u) ? [] : ['assets/img/' + u, 'img/' + u];
      i.onerror = () => { const n = alt.shift(); if (n) i.src = n; };
      i.addEventListener('load', () => { S.dirty = true; });
      i.src = key; imgs.set(key, i);
    }
    return i;
  };
  //@fin
  //@si sound
  let audio = null, actx = null;
  //@fin
  // ui.font: familia para el texto dibujado (si no existe, monoespaciada) y para los controles
  let family = '', ST = null;
  const fontOf = (size, name) => size + 'px ' + (name ? '"' + name + '", ' : '') + 'monospace';
  const setFont = f => { if (f !== lfont) ctx.font = lfont = f; };
  //@si stack
  // columna automática (ui.stack): se apuntan los elementos y al cerrar se miden y se centran
  const layoutStack = () => {
    const gap = ST.gap, W = LW(), H = LH(), maxW = Math.max(40, W - 16), rows = [];
    for (const m of ST.items) {
      if (m[0] === 'text') {
        const [, t, size, c, name] = m; setFont(fontOf(size, name));
        const lines = [''];   // si no cabe, se parte por palabras
        for (const word of t.split(' ')) { const cur = lines[lines.length - 1], next = cur ? cur + ' ' + word : word; if (cur && ctx.measureText(next).width > maxW) lines.push(word); else lines[lines.length - 1] = next; }
        const lh = Math.round(size * 1.3);
        rows.push({ h: lh * lines.length, draw: y => { ctx.fillStyle = c; setFont(fontOf(size, name)); lines.forEach((l, i) => ctx.fillText(l, Math.round((W - ctx.measureText(l).width) / 2 - S.cx), y + i * lh + size - S.cy)); } });
      } else if (m[0] === 'image') {   // las imágenes seguidas comparten fila
        let row = rows[rows.length - 1];
        if (!row || !row.imgs || row.w + gap + m[2] > maxW) { row = { h: 0, w: -gap, imgs: [] }; rows.push(row); }
        row.imgs.push(m); row.w += gap + m[2]; row.h = Math.max(row.h, m[3]);
      } else if (m[0] === 'space') rows.push({ h: m[1], draw: () => {} });
      else {
        const el = document.getElementById('ctrl_' + m[1]); if (!el) continue;
        const b = el.parentElement && el.parentElement.tagName === 'LABEL' ? el.parentElement : el;
        b.dataset.stack = '1';
        rows.push({ h: b.offsetHeight, draw: y => { b.style.position = 'absolute'; b.style.left = Math.round((W - b.offsetWidth) / 2 - S.cx) + 'px'; b.style.top = Math.round(y - S.cy) + 'px'; } });
      }
    }
    let y = Math.max(0, Math.round((H - rows.reduce((s, r) => s + r.h, 0) - gap * Math.max(0, rows.length - 1)) / 2));
    for (const r of rows) {
      if (r.imgs) {
        let x = Math.round((W - r.w) / 2 - S.cx);
        for (const [, u, w, h] of r.imgs) { const i = img(u), px = x, py = y + Math.round((r.h - h) / 2) - S.cy, d = () => { if (i.naturalWidth) ctx.drawImage(i, px, py, w, h); }; if (i.complete) d(); else i.addEventListener('load', d, { once: true }); x += w + gap; }
      } else r.draw(y);
      y += r.h + gap;
    }
    ST = null;
  };
  //@fin
  //@si vista
  // modo SVG: un «ctx» con las mismas funciones del lienzo que dibuja elementos vectoriales. Tras ui.clear se
  // reutilizan los del fotograma anterior (sin parpadeo) y los que sobren se quitan antes de pintar
  const svgContext = el => {
    const NS = 'http://www.w3.org/2000/svg', measure = document.createElement('canvas').getContext('2d');
    let at = 0, pending = false, tf = '', path = null;
    const saved = [];
    const sweep = () => { pending = false; while (el.childNodes.length > at) el.lastChild.remove(); };
    const set = (n, attrs) => { for (const k in attrs) { const v = String(attrs[k]); if (n.getAttribute(k) !== v) n.setAttribute(k, v); } return n; };
    const node = (tag, attrs) => {
      if (at >= 20000) { el.firstChild.remove(); at--; }   // sin ui.clear no se acumula sin límite
      let n = el.childNodes[at];
      if (!n || n.localName !== tag) { const m = document.createElementNS(NS, tag); if (n) el.replaceChild(m, n); else el.appendChild(m); n = m; }
      at++;
      return set(n, attrs);
    };
    const opaque = c => !/^(rgba|hsla|transparent)|^#([0-9a-f]{4}|[0-9a-f]{8})$/i.test(String(c).trim());
    const box = (x, y, w, h) => ({ x: Math.min(x, x + w), y: Math.min(y, y + h), width: Math.abs(w), height: Math.abs(h) });
    return {
      fillStyle: '#000', strokeStyle: '#000', font: '10px monospace',
      clearRect() { at = 0; if (!pending) { pending = true; requestAnimationFrame(sweep); } },
      fillRect(x, y, w, h) {
        if (!tf && x <= 0 && y <= 0 && x + w >= LW() && y + h >= LH() && opaque(this.fillStyle)) { at = 0; if (!pending) { pending = true; requestAnimationFrame(sweep); } }
        node('rect', { ...box(x, y, w, h), fill: this.fillStyle, transform: tf });
      },
      beginPath() { path = { d: '', arc: null }; },
      arc(x, y, r) { path.arc = [x, y, r]; },
      moveTo(x, y) { path.d += 'M' + x + ' ' + y; },
      lineTo(x, y) { path.d += 'L' + x + ' ' + y; },
      fill() { if (path && path.arc) node('circle', { cx: path.arc[0], cy: path.arc[1], r: Math.max(0, path.arc[2]), fill: this.fillStyle, transform: tf }); },
      stroke() { if (path) node('path', { d: path.d, stroke: this.strokeStyle, 'stroke-width': 1, fill: 'none', transform: tf }); },
      fillText(t, x, y) {
        const n = node('text', { x, y, fill: this.fillStyle, transform: tf, style: 'white-space:pre;font:' + this.font });
        if (n.textContent !== String(t)) n.textContent = t;
      },
      measureText(t) { measure.font = this.font; return measure.measureText(t); },
      drawImage(i, ...a) {
        if (!i.naturalWidth) return;
        if (a.length < 8) {
          const [x, y, w = i.naturalWidth, h = i.naturalHeight] = a;
          node('image', { href: i.src, ...box(x, y, w, h), preserveAspectRatio: 'none', transform: tf });
        } else {   // trozo de una hoja de sprites: un <svg> interior que recorta
          const [sx, sy, sw, sh, x, y, w, h] = a, g = node('g', { transform: tf });
          const s = g.firstChild || g.appendChild(document.createElementNS(NS, 'svg'));
          set(s, { ...box(x, y, w, h), viewBox: [sx, sy, sw, sh].join(' '), preserveAspectRatio: 'none' });
          const m = s.firstChild || s.appendChild(document.createElementNS(NS, 'image'));
          set(m, { href: i.src, width: i.naturalWidth, height: i.naturalHeight });
        }
      },
      shape(k, x, y, w, h, fill, stroke, g) {
        const a = { fill, stroke, 'stroke-width': g, transform: tf };
        if (k === 0) node('rect', { ...box(x, y, w, h), ...a });
        else if (k === 1) node('ellipse', { cx: x, cy: y, rx: Math.abs(w) / 2, ry: Math.abs(h) / 2, ...a });
        else node('line', { x1: x, y1: y, x2: w, y2: h, 'stroke-linecap': 'round', ...a });
      },
      save() { saved.push(tf); }, restore() { tf = saved.pop() ?? ''; },
      translate(x, y) { tf += 'translate(' + x + ' ' + y + ')'; },
      rotate(r) { tf += 'rotate(' + r * 180 / Math.PI + ')'; },
      scale(x, y) { tf += 'scale(' + x + ' ' + y + ')'; },
    };
  };
  const toSvg = () => {
    if (svg) return;
    svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.id = 'spk-svg';
    svg.setAttribute('width', LW()); svg.setAttribute('height', LH());
    svg.style.cssText = 'position:absolute;left:0;top:0;z-index:1;display:block;overflow:hidden;touch-action:none;user-select:none';
    cv.after(svg); cv.style.visibility = 'hidden';
    ctx = svgContext(svg); lfont = ''; if (!S.cmode) ops = null; else S.dirty = true;
    if (S.fixed) center();
  };
  //@fin
  if (BR) setTimeout(() => BR.ready(), 0);
  const api = {
    S,
    //@si widgets
    create, add,
    //@fin
    window(t, w, h) { document.title = t; w = Number(w); h = Number(h); if (w > 0 && h > 0 && !fluid()) { S.fixed = { w, h }; cv.width = w; cv.height = h; S.res = 1; ops = []; lfont = ''; if (svg) { svg.setAttribute('width', w); svg.setAttribute('height', h); } center(); } },
    wait: ms => new Promise(r => setTimeout(r, Math.max(0, Number(ms)))),
    // con ventana de tamaño fijo, el color de ui.clear cubre también lo que sobre alrededor
    clear(c) { ST = null; autoTheme(c); ctx.fillStyle = c; ctx.fillRect(0, 0, LW(), LH()); if (S.fixed && S.bg !== c) margins(c); },
    rect(x, y, w, h, c) { ctx.fillStyle = c; ctx.fillRect(Number(x), Number(y), Number(w), Number(h)); },
    // buffer de píxeles (ui.pixels): se escribe por filas (RGB en base64) y se dibuja ampliado k veces, sin suavizar
    pixels(id, x, y, w, h, k, row, b64) {
      id = Number(id); w = Number(w); h = Number(h);
      let b = PIX.get(id);
      if (!b || b.w !== w || b.h !== h) { const c = document.createElement('canvas'); c.width = w; c.height = h; b = { c, g: c.getContext('2d'), w, h }; PIX.set(id, b); }
      b.x = Number(x); b.y = Number(y); b.k = Math.max(1, Number(k) || 1);
      if (b64) {
        const t = atob(b64), n = Math.floor(t.length / (3 * w));
        if (n > 0) { const im = b.g.createImageData(w, n); for (let i = 0, j = 0; i < w * n; i++) { im.data[j++] = t.charCodeAt(i * 3); im.data[j++] = t.charCodeAt(i * 3 + 1); im.data[j++] = t.charCodeAt(i * 3 + 2); im.data[j++] = 255; } b.g.putImageData(im, 0, Number(row)); }
      }
      api.pixdraw(id);
    },
    pixdraw(id) { const b = PIX.get(Number(id)); if (!b) return; const sm = ctx.imageSmoothingEnabled; ctx.imageSmoothingEnabled = false; ctx.drawImage(b.c, b.x, b.y, b.w * b.k, b.h * b.k); ctx.imageSmoothingEnabled = sm; },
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
    //@si media
    // foto, música o vídeo (ui.open / ui.media). Con ancho o alto 0 ocupa la ventana; `name` da el tipo; url '' los quita
    media(url, name, x, y, w, h) {
      if (!url) { for (const e of layer.querySelectorAll('.spk-media')) e.remove(); return; }
      x = Number(x); y = Number(y); w = Number(w); h = Number(h);
      const full = !(w > 0 && h > 0), pos = full ? 'full' : [x, y, w, h].join(',');
      const old = layer.querySelector('.spk-media[data-pos="' + pos + '"]');
      if (old) { if (old.dataset.url === url) return; old.remove(); }
      const ext = String(name || url).split(/[?#]/)[0].split('.').pop().toLowerCase();
      const tag = /^(png|jpe?g|gif|webp|bmp|svg)$/.test(ext) ? 'img' : /^(mp4|m4v|webm|ogv|mov|mkv)$/.test(ext) ? 'video' : 'audio';
      const box = document.createElement('div'), m = document.createElement(tag);
      box.className = 'spk-media spk-ctrl'; box.dataset.pos = pos; box.dataset.url = url;
      box.style.cssText = 'position:absolute;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:12px;overflow:hidden;'
        + (full ? 'left:0;top:0;width:100%;height:100%;background:#000;color:#eee' : 'left:' + x + 'px;top:' + y + 'px;width:' + w + 'px;height:' + h + 'px' + (tag === 'audio' ? ';background:#222;color:#eee;border-radius:8px' : ''));
      if (tag === 'audio') {
        const t = document.createElement('div'); t.textContent = String(name || url).split('/').pop(); box.appendChild(t);
        m.style.width = '90%';
      } else m.style.cssText = 'width:100%;height:100%;object-fit:contain;min-height:0';
      if (tag !== 'img') { m.controls = true; m.autoplay = true; }
      m.onerror = () => { box.textContent = 'No puedo abrir ' + (name || url) + ' (formato o códec no admitido)'; };
      m.src = __sba(url); box.appendChild(m); layer.appendChild(box);
    },
    //@fin
    text(x, y, t, c, size, fam) { ctx.fillStyle = c; setFont(fontOf(size ?? 16, fam ?? family)); ctx.fillText(t, Number(x), Number(y)); },
    textCenter(y, t, size, c, fam) { ctx.fillStyle = c; setFont(fontOf(Number(size), fam ?? family)); ctx.fillText(t, Math.round((LW() - ctx.measureText(t).width) / 2 - S.cx), Number(y)); },
    font(n) {
      family = String(n).replace(/[^\p{L}\p{N} _-]/gu, '');
      let st = document.getElementById('spk-font');
      if (!st) { st = document.createElement('style'); st.id = 'spk-font'; document.head.appendChild(st); }
      const css = family ? '#spk-ui-layer .spk-ctrl{font-family:"' + family + '",system-ui,sans-serif !important}' : '';
      if (st.textContent !== css) st.textContent = css;
    },
    //@si stack
    stack(gap) { ST = { gap: Number(gap), items: [] }; },
    stackText(t, size, c, fam) { if (ST) ST.items.push(['text', String(t), Number(size), c, fam ?? family]); },
    stackImage(u, w, h) { if (ST) ST.items.push(['image', u, Number(w), Number(h)]); },
    stackSpace(h) { if (ST) ST.items.push(['space', Number(h)]); },
    stackUi(id) { if (ST) ST.items.push(['ui', Number(id)]); },
    stackEnd() { if (ST) layoutStack(); },
    //@fin
    //@si images
    sprite(u, sx, sy, sw, sh, x, y, w, h) { const i = img(u), f = () => { if (i.naturalWidth) ctx.drawImage(i, Number(sx), Number(sy), Number(sw), Number(sh), Number(x), Number(y), Number(w), Number(h)); }; if (i.complete) f(); else i.addEventListener('load', f, { once: true }); },
    spriteEx(u, sx, sy, sw, sh, x, y, w, h, a, f) { const i = img(u), fl = Number(f), d = () => { if (!i.naturalWidth) return; ctx.save(); ctx.translate(Number(x) + Number(w) / 2, Number(y) + Number(h) / 2); ctx.rotate(Number(a) * Math.PI / 180); ctx.scale(fl & 1 ? -1 : 1, fl & 2 ? -1 : 1); ctx.drawImage(i, Number(sx), Number(sy), Number(sw), Number(sh), -Number(w) / 2, -Number(h) / 2, Number(w), Number(h)); ctx.restore(); }; if (i.complete) d(); else i.addEventListener('load', d, { once: true }); },
    //@fin
    //@si sound
    tone(hz, ms) { try { const AC = window.AudioContext || window.webkitAudioContext; actx = actx || new AC(); const o = actx.createOscillator(), g = actx.createGain(); o.type = 'square'; o.frequency.value = Number(hz); g.gain.value = 0.08; o.connect(g); g.connect(actx.destination); o.start(); o.stop(actx.currentTime + Math.max(1, Number(ms)) / 1000); } catch (e) { console.error(e); } },
    //@fin
    //@si images
    image(u, x, y, w, h) { const i = img(u), f = () => { if (i.naturalWidth) w === undefined ? ctx.drawImage(i, Number(x), Number(y)) : ctx.drawImage(i, Number(x), Number(y), Number(w), Number(h)); }; if (i.complete) f(); else i.addEventListener('load', f, { once: true }); },
    //@fin
    //@si widgets
    box(kind, gap, cols, fid) { const tag = kind === 0n ? 'row' : kind === 1n ? 'col' : 'grid'; const id = Number(create(tag, 0, 0, 0, 0, Math.max(Number(gap), 0) + '|' + Math.max(Number(cols), 1), fid)); S.layout.push(id); return BigInt(id); },
    end() { if (!S.layout.pop()) throw new SbError('ui.end(): no hay ningún contenedor abierto'); },
    setText(id, t) { if (!BR) S.texts.set(Number(id), t); const el = document.getElementById('ctrl_' + id); if (!el) return; if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.tagName === 'SELECT') el.value = t; else el.innerText = t; },
    //@fin
    //@si props
    set(id, prop, v) { const el = document.getElementById('ctrl_' + id); if (!el) return; const box = el.parentElement && el.parentElement.tagName === 'LABEL' ? el.parentElement : el; const on = v === 'true' || v === '1' || v === 'True', px = x => v + 'px'; switch (String(prop).toLowerCase()) { case 'camera': av(Number(id), el, 'camera', v); break; case 'mic': av(Number(id), el, 'mic', v); break; case 'enabled': el.disabled = !on; el.style.opacity = on ? '' : '0.5'; el.style.pointerEvents = on ? '' : 'none'; break; case 'visible': box.style.display = on ? '' : 'none'; break; case 'left': box.style.left = px(); break; case 'top': box.style.top = px(); break; case 'width': box.style.width = px(); break; case 'height': box.style.height = px(); break; case 'backcolor': box.style.setProperty('background', v, 'important'); break; case 'forecolor': box.style.setProperty('color', v, 'important'); break; case 'fontsize': box.style.fontSize = px(); break; case 'variant': el.classList.toggle('sz-btn-outlined', v === 'outlined'); el.classList.toggle('sz-btn-filled', v !== 'outlined'); break; case 'bold': box.style.fontWeight = on ? '700' : ''; break; case 'group': el.name = 'spk-g-' + v; break; case 'kind': if (v === 'radio') { el.type = 'radio'; el.name = el.name && el.name !== 'spk-radios' ? el.name : 'spk-radios'; if (!el.__rd) { el.__rd = 1; el.addEventListener('change', () => { if (!el.checked) return; document.querySelectorAll('input[type=radio]').forEach(o => { if (o.name !== el.name) return; if (o !== el) { o.checked = false; o.dispatchEvent(new Event('change')); } }); }); } } else if (v === 'switch') { if (!document.getElementById('spk-sw-css')) { const st = document.createElement('style'); st.id = 'spk-sw-css'; st.textContent = '.spk-switch{appearance:none;-webkit-appearance:none;width:40px!important;height:22px!important;border-radius:11px;background:#8a8f98;position:relative;cursor:pointer;transition:background .15s;flex:none}.spk-switch:checked{background:#6750a4}.spk-switch::after{content:"";position:absolute;top:2px;left:2px;width:18px;height:18px;border-radius:50%;background:#fff;transition:left .15s}.spk-switch:checked::after{left:20px}'; document.head.appendChild(st); } el.classList.add('spk-switch'); } else if (v === 'number') el.type = 'number'; else if (v === 'password') { el.type = 'password'; el.autocomplete = 'off'; } break; case 'align': box.style.justifyContent = v; box.style.textAlign = v; break; case 'value': el.value = v; if (!BR) S.texts.set(Number(id), el.value); break; case 'checked': el.checked = on; if (!BR) S.texts.set(Number(id), on ? '1' : '0'); break; } },
    //@fin
    //@si widgets
    getText: id => S.texts.get(Number(id)) ?? '',
    clicked(id) { id = Number(id); const r = S.clicked.has(id); S.clicked.delete(id); return r; },
    checked: id => S.texts.get(Number(id)) === '1',
    value(id) { const n = parseInt((S.texts.get(Number(id)) ?? '').trim(), 10); return Number.isNaN(n) ? 0n : BigInt(n); },
    //@fin
    //@si theme
    theme(n) { if (typeof n === 'string' && (n.startsWith('bg:') || n.startsWith('image:'))) { const c = n.startsWith('bg:') ? n.slice(3) : '', im = n.startsWith('image:') ? __sba(n.slice(6)) : ''; for (const e of [document.documentElement, document.body]) { if (c) e.style.setProperty('background-color', c, 'important'); if (im) { e.style.setProperty('background-image', 'url("' + im.replace(/\\/g, '/').replace(/"/g, '%22') + '")', 'important'); e.style.setProperty('background-size', 'cover', 'important'); e.style.setProperty('background-position', 'center', 'important'); e.style.setProperty('background-repeat', 'no-repeat', 'important'); } } return; } if (typeof n === 'string' && n.startsWith('primary:')) { document.documentElement.style.setProperty('--sz-primary', n.slice(8)); return; } if (n === 'center') return centerMode(); if (n === 'svg') return toSvg(); if (n === 'estandar' || n === 'verde' || n === 'azul' || n === 'ambar' || n === 'azulado') { for (const h of [document.documentElement, document.body]) { h.style.removeProperty('--sz-primary'); if (n === 'estandar') h.removeAttribute('data-accent'); else h.setAttribute('data-accent', n); } return; } S.themeSet = true; S.theme = n === 'light' ? 'light' : 'dark'; for (const e of [document.documentElement, document.body]) { e.classList.remove('sz-dark', 'sz-light'); e.classList.add('sz-' + S.theme); e.setAttribute('data-theme', S.theme); } },
    //@fin
    keyDown: k => S.keys.has(k),
    //@si sound
    play(u, loop, vol) { try { if (loop && audio) audio.pause(); const a = new Audio(__sba(u)); a.loop = !!loop; a.volume = vol ?? 1; a.play(); if (loop) audio = a; } catch (e) { console.error(e); } },
    stop() { if (audio) { audio.pause(); audio = null; } },
    //@fin
  };
  // se apunta cada dibujo; ui.clear empieza la lista de nuevo (con la fuente que haya puesta)
  const raw = {};
  for (const n of ['clear', 'rect', 'circle', 'line', 'shape', 'text', 'textCenter', 'font', 'stack', 'stackText', 'stackImage', 'stackSpace', 'stackUi', 'stackEnd', 'sprite', 'spriteEx', 'image', 'pixdraw']) {
    const f = raw[n] = api[n];
    api[n] = (...a) => {
      if (S.cmode) {   // con `center` solo se apunta; se pinta todo junto, ya centrado, en el siguiente fotograma
        if (n === 'clear') { S.bg2 = a[0]; autoTheme(a[0]); ops = [['font', [family]]]; if (S.fixed && S.bg !== a[0]) margins(a[0]); }
        else { if (n === 'font') f(...a); if (n === 'pixdraw') { const i = ops.findIndex(o => o[0] === 'pixdraw' && o[1][0] === a[0]); if (i >= 0) ops.splice(i, 1); } ops.push([n, a]); if (ops.length > 5000) ops.shift(); }
        S.dirty = true; return;
      }
      if (n === 'clear') ops = svg ? null : [['font', [family]]];
      if (ops) {
        if (n === 'pixdraw') { const i = ops.findIndex(o => o[0] === 'pixdraw' && o[1][0] === a[0]); if (i >= 0) ops.splice(i, 1); }
        if (ops.length < 5000) ops.push([n, a]); else ops = null;
      }   // sin ui.clear no se guarda sin límite
      return f(...a);
    };
  }
  //@si vista
  const bounds = () => {
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    const grow = (x, y, w, h) => { x = Number(x); y = Number(y); x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + Number(w)); y1 = Math.max(y1, y + Number(h)); };
    for (const [n, a] of ops) {
      if (n === 'rect') grow(a[0], a[1], a[2], a[3]);
      else if (n === 'circle') grow(Number(a[0]) - Number(a[2]), Number(a[1]) - Number(a[2]), 2 * Number(a[2]), 2 * Number(a[2]));
      else if (n === 'shape') { const k = Number(a[0]), x = Number(a[1]), y = Number(a[2]), w = Number(a[3]), h = Number(a[4]);
        if (k === 0) grow(x, y, w, h); else if (k === 1) grow(x - w / 2, y - h / 2, w, h); else grow(Math.min(x, w), Math.min(y, h), Math.abs(w - x), Math.abs(h - y)); }
      else if (n === 'line') grow(Math.min(Number(a[0]), Number(a[2])), Math.min(Number(a[1]), Number(a[3])), Math.abs(Number(a[2]) - Number(a[0])), Math.abs(Number(a[3]) - Number(a[1])));
      else if (n === 'text') { const size = Number(a[4] ?? 16); ctx.font = fontOf(size, a[5] ?? family); grow(a[0], Number(a[1]) - size, ctx.measureText(a[2]).width, size * 1.25); }
      else if (n === 'textCenter') { y0 = Math.min(y0, Number(a[0]) - Number(a[2])); y1 = Math.max(y1, Number(a[0]) + Number(a[2]) / 4); }   // ya va centrado a lo ancho
      else if (n === 'image') { const i = img(a[0]); if (a[3] !== undefined) grow(a[1], a[2], a[3], a[4]); else if (i.naturalWidth) grow(a[1], a[2], i.naturalWidth, i.naturalHeight); }
      else if (n === 'sprite' || n === 'spriteEx') grow(a[5], a[6], a[7], a[8]);
      else if (n === 'pixdraw') { const q = PIX.get(Number(a[0])); if (q) grow(q.x, q.y, q.w * q.k, q.h * q.k); }
    }
    for (const e of layer.querySelectorAll(':scope > .spk-ctrl')) if (e.offsetWidth && !e.dataset.stack) grow(e.offsetLeft, e.offsetTop, e.offsetWidth, e.offsetHeight);
    lfont = '';
    if (y1 < y0) return null;
    if (x1 < x0) { x0 = 0; x1 = LW(); }
    return [x0, y0, x1 - x0, y1 - y0];
  };
  const renderCentered = () => {
    const W = LW(), H = LH(), b = fluid() ? null : bounds();
    const shift = (lo, size, room) => size <= room ? Math.round((room - size) / 2 - lo) : 0;   // si no cabe, no se mueve
    const dx = b ? shift(b[0], b[2], W) : 0, dy = b ? shift(b[1], b[3], H) : 0;
    const key = dx + ',' + dy + ',' + W + ',' + H;
    if (!S.dirty && key === S.key) return;
    S.dirty = false; S.key = key; S.cx = dx; S.cy = dy;
    if (S.bg2) { ctx.fillStyle = S.bg2; ctx.fillRect(0, 0, W, H); } else ctx.clearRect(0, 0, W, H);
    ctx.save(); ctx.translate(dx, dy); lfont = '';
    const st = ST, fam = family; ST = null;
    for (const [n, a] of ops) raw[n](...a);
    ST = st; if (family !== fam) raw.font(fam);
    ctx.restore(); lfont = '';
    placeLayer();
  };
  const centerMode = () => {
    if (S.cmode) return;
    S.cmode = true; S.dirty = true; ops = ops || [];
    const tick = () => { try { renderCentered(); } catch (e) { console.error(e); } requestAnimationFrame(tick); };
    requestAnimationFrame(tick);
  };
  //@fin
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
// builtins del lenguaje (las llama el código generado)
const ui_window = (t, w, h) => sbui.window(t, w, h);
ui_wait = ms => { sb_flush(); return sbui.wait(ms); };
const ui_draw_clear = c => sbui.clear(c), ui_draw_text = (x, y, t, c) => sbui.text(x, y, t, c), ui_draw_text_size = (x, y, t, s, c) => sbui.text(x, y, t, c, Number(s));
const ui_draw_text_center = (y, t, s, c) => sbui.textCenter(y, t, s, c), ui_ui_font = n => sbui.font(n);
const ui_draw_stack = g => sbui.stack(g), ui_draw_stack_text = (t, s, c) => sbui.stackText(t, s, c), ui_draw_stack_image = (p, w, h) => sbui.stackImage(p, w, h);
const ui_draw_stack_space = h => sbui.stackSpace(h), ui_draw_stack_ui = id => sbui.stackUi(id), ui_draw_stack_end = () => sbui.stackEnd();
const ui_draw_circle = (x, y, r, c) => sbui.circle(x, y, r, c), ui_draw_rect = (x, y, w, h, c) => sbui.rect(x, y, w, h, c), ui_draw_line = (a, b, c2, d, c) => sbui.line(a, b, c2, d, c);
const ui_draw_shape = (k, x, y, w, h, f, s, g) => sbui.shape(k, x, y, w, h, f, s, g);
const ui_ui_media = (p, x, y, w, h) => sbui.media(p, p, x, y, w, h);
const ui_draw_image = (p, x, y) => sbui.image(p, x, y), ui_draw_image_size = (p, x, y, w, h) => sbui.image(p, x, y, w, h);
const ui_draw_sprite_ex = (p, sx, sy, sw, sh, x, y, w, h, a, f) => sbui.spriteEx(p, sx, sy, sw, sh, x, y, w, h, a, f), ui_play_tone = (hz, ms) => sbui.tone(hz, ms);
const ui_draw_sprite = (p, sx, sy, sw, sh, x, y, w, h) => sbui.sprite(p, sx, sy, sw, sh, x, y, w, h);
const ui_ui_button = (x, y, w, h, t) => sbui.create('button', x, y, w, h, t), ui_ui_textbox = (x, y, w, h) => sbui.create('input', x, y, w, h, ''), ui_ui_textarea = (x, y, w, h) => sbui.create('textarea', x, y, w, h, '');
const ui_ui_label = (x, y, w, h, t) => sbui.create('label', x, y, w, h, t), ui_ui_checkbox = (x, y, w, h, t) => sbui.create('checkbox', x, y, w, h, t), ui_ui_select = (x, y, w, h, o) => sbui.create('select', x, y, w, h, o);
const ui_ui_slider = (x, y, w, h, mn, mx, v) => sbui.create('slider', x, y, w, h, mn + '|' + mx + '|' + v);
const ui_ui_box = (k, g, c) => sbui.box(k, g, c), ui_ui_end = () => sbui.end();
const ui_ui_set_text = (id, t) => sbui.setText(id, t), ui_ui_get_text = id => sbui.getText(id), ui_ui_set = (id, p, v) => sbui.set(id, p, v), ui_ui_clicked = id => sbui.clicked(id), ui_ui_checked = id => sbui.checked(id), ui_ui_value = id => sbui.value(id), ui_ui_theme = n => sbui.theme(n);
const ui_key_down = k => sbui.keyDown(k), ui_mouse_x = () => BigInt(Math.round(sbui.S.mx)), ui_mouse_y = () => BigInt(Math.round(sbui.S.my));
const ui_play_sound = p => sbui.play(p, false), ui_play_sound_loop = p => sbui.play(p, true, 1), ui_play_sound_loop_volume = (p, v) => sbui.play(p, true, Number(v) / 100), ui_stop_sound = () => sbui.stop();
nat_time_sleep = ms => { sb_flush(); return sbui.wait(Number(ms) * 1000); };
