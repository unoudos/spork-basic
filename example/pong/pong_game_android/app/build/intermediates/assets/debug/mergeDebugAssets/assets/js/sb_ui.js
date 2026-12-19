// ---- UI para el navegador (lo añade `spk html` cuando el programa usa ventana, dibujo o widgets) ----
// Mismo comportamiento que la ventana nativa: lienzo + capa de controles; ui_clicked / ui_get_text / ui_value leen el estado.
const sbui = (() => {
  const BR = typeof SporkBridge !== 'undefined' ? SporkBridge : null;   // en Android, Kotlin recibe los eventos y guarda el estado
  const S = { id: 1, layout: [], clicked: new Set(), texts: new Map(), keys: new Set(), mx: 0, my: 0, theme: 'dark', loop: null };
  const cv = document.getElementById('spk-canvas'), ctx = cv.getContext('2d'), layer = document.getElementById('spk-ui-layer');
  const resize = () => { if (S.fixed) return center(); const w = Math.max(1, innerWidth), h = Math.max(1, innerHeight); if (cv.width === w && cv.height === h) return;
    const old = document.createElement('canvas'); old.width = cv.width; old.height = cv.height; old.getContext('2d').drawImage(cv, 0, 0);
    cv.width = w; cv.height = h; ctx.drawImage(old, 0, 0); };
  // con ui_window(t, w, h) el lienzo tiene ese tamaño fijo y queda centrado en la página (como la ventana nativa)
  const center = () => { const f = S.fixed; if (!f) return; const l = Math.max(0, (innerWidth - f.w) / 2) + 'px', t = Math.max(0, (innerHeight - f.h) / 2) + 'px';
    for (const el of [cv, layer]) { el.style.left = l; el.style.top = t; el.style.width = f.w + 'px'; el.style.height = f.h + 'px'; } };
  resize(); addEventListener('resize', resize);
  const KEYMAP = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', ' ': 'space' };
  const typing = e => e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT');
  addEventListener('keydown', e => { if (typing(e) || e.repeat) return; { const k = KEYMAP[e.key] || e.key.toLowerCase(); if (BR) BR.key(k, 1); else S.keys.add(k); } if (e.key.startsWith('Arrow') || e.key === ' ') e.preventDefault(); }, true);
  addEventListener('keyup', e => { if (typing(e)) return; { const k = KEYMAP[e.key] || e.key.toLowerCase(); if (BR) BR.key(k, 0); else S.keys.delete(k); } }, true);
  addEventListener('mousemove', e => { const r = cv.getBoundingClientRect(); S.mx = e.clientX - r.left; S.my = e.clientY - r.top; if (BR) BR.mouse(S.mx, S.my); }, true);
  // ratón y táctil: la tecla `mouse` está pulsada mientras haya un dedo o un botón apretado (key_down("mouse"))
  const pos = e => { const r = cv.getBoundingClientRect(); S.mx = e.clientX - r.left; S.my = e.clientY - r.top; if (BR) BR.mouse(S.mx, S.my); };
  const onCtrl = e => e.target && e.target.closest && e.target.closest('.spk-ctrl');
  addEventListener('pointermove', pos, true);
  addEventListener('pointerdown', e => { if (onCtrl(e)) return; pos(e); if (BR) BR.key('mouse', 1); else S.keys.add('mouse'); }, true);
  const up = () => { if (BR) BR.key('mouse', 0); else S.keys.delete('mouse'); };
  addEventListener('pointerup', up, true); addEventListener('pointercancel', up, true);
  const put = (id, v) => { if (BR) BR.input(id, String(v)); else S.texts.set(id, String(v)); };
  const box = (id, tag, text, parent) => {
    const p = (text || '8|1').split('|'), el = document.createElement('div');
    el.id = 'box_' + id; el.style.cssText = 'box-sizing:border-box;pointer-events:none;min-width:0;min-height:0;gap:' + p[0] + 'px;';
    if (tag === 'grid') { el.style.display = 'grid'; el.style.gridTemplateColumns = 'repeat(' + p[1] + ', minmax(0, 1fr))'; el.style.alignItems = 'center'; }
    else { el.style.display = 'flex'; el.style.flexDirection = tag === 'col' ? 'column' : 'row'; el.style.alignItems = tag === 'col' ? 'stretch' : 'center'; }
    if (parent) document.getElementById('box_' + parent).appendChild(el);
    else { el.style.position = 'absolute'; el.style.left = '0'; el.style.top = '0'; el.style.width = '100%'; el.style.height = '100%'; el.style.padding = '8px'; layer.appendChild(el); }
  };
  const place = (el, x, y, w, h, parent, grow) => {
    if (!parent) { el.style.left = x + 'px'; el.style.top = y + 'px'; el.style.width = w + 'px'; el.style.height = h + 'px'; return; }
    el.style.position = 'relative'; el.style.width = w > 0 ? w + 'px' : ''; el.style.height = h > 0 ? h + 'px' : '';
    if (grow && !(w > 0)) { el.style.flex = '1 1 auto'; el.style.minWidth = '0'; }
  };
  const add = (id, tag, x, y, w, h, text, parent) => {
    if (tag === 'row' || tag === 'col' || tag === 'grid') return box(id, tag, text, parent);
    const host = parent ? document.getElementById('box_' + parent) : layer;
    if (tag === 'checkbox' || tag === 'select' || tag === 'slider') {
      const wrap = document.createElement('label'); wrap.className = 'spk-label spk-ctrl'; wrap.style.gap = '8px'; let el;
      if (tag === 'checkbox') { el = document.createElement('input'); el.type = 'checkbox'; const sp = document.createElement('span'); sp.textContent = text; wrap.append(el, sp); el.onchange = () => put(id, el.checked ? '1' : '0'); }
      else if (tag === 'select') { el = document.createElement('select'); el.style.cssText = 'width:100%'; text.split('|').forEach(o => { const op = document.createElement('option'); op.value = o; op.textContent = o; el.appendChild(op); }); wrap.appendChild(el); el.onchange = () => put(id, el.value); }
      else { const p = text.split('|'); el = document.createElement('input'); el.type = 'range'; el.min = p[0]; el.max = p[1]; el.value = p[2]; el.style.width = '100%'; wrap.appendChild(el); el.oninput = () => put(id, el.value); }
      el.id = 'ctrl_' + id; host.appendChild(wrap); place(wrap, x, y, w, h, parent, tag !== 'checkbox'); return;
    }
    let el;
    if (tag === 'button') { el = document.createElement('button'); el.className = 'spk-btn spk-ctrl'; el.onclick = () => { if (BR) BR.click(id); else S.clicked.add(id); }; }
    else if (tag === 'input') { el = document.createElement('input'); el.className = 'spk-input spk-ctrl'; el.oninput = () => put(id, el.value); }
    else if (tag === 'textarea') { el = document.createElement('textarea'); el.className = 'spk-input spk-ctrl'; el.oninput = () => put(id, el.value); }
    else { el = document.createElement('div'); el.className = 'spk-label spk-ctrl'; }
    el.id = 'ctrl_' + id; host.appendChild(el); place(el, x, y, w, h, parent, tag === 'input' || tag === 'textarea');
    if (tag === 'input' || tag === 'textarea') el.value = text || ''; else el.innerText = text || '';
  };
  const create = (tag, x, y, w, h, text, fid) => {
    const id = fid !== undefined ? Number(fid) : S.id++;
    const init = tag === 'checkbox' ? '0' : tag === 'select' ? text.split('|')[0] : tag === 'slider' ? (text.split('|')[2] ?? '0') : (tag === 'input' || tag === 'textarea') ? text : null;
    if (init !== null) S.texts.set(id, init);
    add(id, tag, Number(x), Number(y), Number(w), Number(h), text, S.layout.length ? S.layout[S.layout.length - 1] : 0);
    return BigInt(id);
  };
  const imgs = new Map(), img = u => {
    let i = imgs.get(u);
    if (!i) {
      // si no está junto a la página, se prueba en assets/img/ y en img/
      i = new Image(); const alt = /^(?:[a-z]+:|\/|assets\/|img\/)/i.test(u) ? [] : ['assets/img/' + u, 'img/' + u];
      i.onerror = () => { const n = alt.shift(); if (n) i.src = n; };
      i.src = u; imgs.set(u, i);
    }
    return i;
  };
  let audio = null, actx = null;
  if (BR) setTimeout(() => BR.ready(), 0);
  return {
    S, create, add,
    window(t, w, h) { document.title = t; w = Number(w); h = Number(h); if (!BR && w > 0 && h > 0) { S.fixed = { w, h }; cv.width = w; cv.height = h; center(); } },
    wait: ms => new Promise(r => setTimeout(r, Math.max(0, Number(ms)))),
    clear(c) { ctx.fillStyle = c; ctx.fillRect(0, 0, cv.width, cv.height); },
    rect(x, y, w, h, c) { ctx.fillStyle = c; ctx.fillRect(Number(x), Number(y), Number(w), Number(h)); },
    circle(x, y, r, c) { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(Number(x), Number(y), Number(r), 0, 6.2832); ctx.fill(); },
    line(x1, y1, x2, y2, c) { ctx.strokeStyle = c; ctx.beginPath(); ctx.moveTo(Number(x1), Number(y1)); ctx.lineTo(Number(x2), Number(y2)); ctx.stroke(); },
    text(x, y, t, c, size) { ctx.fillStyle = c; ctx.font = (size ?? 16) + 'px monospace'; ctx.fillText(t, Number(x), Number(y)); },
    sprite(u, sx, sy, sw, sh, x, y, w, h) { const i = img(u), f = () => ctx.drawImage(i, Number(sx), Number(sy), Number(sw), Number(sh), Number(x), Number(y), Number(w), Number(h)); if (i.complete) f(); else i.addEventListener('load', f, { once: true }); },
    spriteEx(u, sx, sy, sw, sh, x, y, w, h, a, f) { const i = img(u), fl = Number(f), d = () => { ctx.save(); ctx.translate(Number(x) + Number(w) / 2, Number(y) + Number(h) / 2); ctx.rotate(Number(a) * Math.PI / 180); ctx.scale(fl & 1 ? -1 : 1, fl & 2 ? -1 : 1); ctx.drawImage(i, Number(sx), Number(sy), Number(sw), Number(sh), -Number(w) / 2, -Number(h) / 2, Number(w), Number(h)); ctx.restore(); }; if (i.complete) d(); else i.addEventListener('load', d, { once: true }); },
    tone(hz, ms) { try { const AC = window.AudioContext || window.webkitAudioContext; actx = actx || new AC(); const o = actx.createOscillator(), g = actx.createGain(); o.type = 'square'; o.frequency.value = Number(hz); g.gain.value = 0.08; o.connect(g); g.connect(actx.destination); o.start(); o.stop(actx.currentTime + Math.max(1, Number(ms)) / 1000); } catch (e) { console.error(e); } },
    image(u, x, y, w, h) { const i = img(u), f = () => w === undefined ? ctx.drawImage(i, Number(x), Number(y)) : ctx.drawImage(i, Number(x), Number(y), Number(w), Number(h)); if (i.complete) f(); else i.addEventListener('load', f, { once: true }); },
    box(kind, gap, cols, fid) { const tag = kind === 0n ? 'row' : kind === 1n ? 'col' : 'grid'; const id = Number(create(tag, 0, 0, 0, 0, Math.max(Number(gap), 0) + '|' + Math.max(Number(cols), 1), fid)); S.layout.push(id); return BigInt(id); },
    end() { if (!S.layout.pop()) throw new SbError('ui.end(): no hay ningún contenedor abierto'); },
    setText(id, t) { if (!BR) S.texts.set(Number(id), t); const el = document.getElementById('ctrl_' + id); if (!el) return; if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') el.value = t; else el.innerText = t; },
    getText: id => S.texts.get(Number(id)) ?? '',
    clicked(id) { id = Number(id); const r = S.clicked.has(id); S.clicked.delete(id); return r; },
    checked: id => S.texts.get(Number(id)) === '1',
    value(id) { const n = parseInt((S.texts.get(Number(id)) ?? '').trim(), 10); return Number.isNaN(n) ? 0n : BigInt(n); },
    theme(n) { S.theme = n === 'light' ? 'light' : 'dark'; document.documentElement.setAttribute('data-theme', S.theme); },
    keyDown: k => S.keys.has(k),
    play(u, loop, vol) { try { if (loop && audio) audio.pause(); const a = new Audio(u); a.loop = !!loop; a.volume = vol ?? 1; a.play(); if (loop) audio = a; } catch (e) { console.error(e); } },
    stop() { if (audio) { audio.pause(); audio = null; } },
  };
})();
// builtins del lenguaje (las llama el código generado)
const ui_window = (t, w, h) => sbui.window(t, w, h);
ui_wait = ms => { sb_flush(); return sbui.wait(ms); };
const ui_draw_clear = c => sbui.clear(c), ui_draw_text = (x, y, t, c) => sbui.text(x, y, t, c), ui_draw_text_size = (x, y, t, s, c) => sbui.text(x, y, t, c, Number(s));
const ui_draw_circle = (x, y, r, c) => sbui.circle(x, y, r, c), ui_draw_rect = (x, y, w, h, c) => sbui.rect(x, y, w, h, c), ui_draw_line = (a, b, c2, d, c) => sbui.line(a, b, c2, d, c);
const ui_draw_image = (p, x, y) => sbui.image(p, x, y), ui_draw_image_size = (p, x, y, w, h) => sbui.image(p, x, y, w, h);
const ui_draw_sprite_ex = (p, sx, sy, sw, sh, x, y, w, h, a, f) => sbui.spriteEx(p, sx, sy, sw, sh, x, y, w, h, a, f), ui_play_tone = (hz, ms) => sbui.tone(hz, ms);
const ui_draw_sprite = (p, sx, sy, sw, sh, x, y, w, h) => sbui.sprite(p, sx, sy, sw, sh, x, y, w, h);
const ui_ui_button = (x, y, w, h, t) => sbui.create('button', x, y, w, h, t), ui_ui_textbox = (x, y, w, h) => sbui.create('input', x, y, w, h, ''), ui_ui_textarea = (x, y, w, h) => sbui.create('textarea', x, y, w, h, '');
const ui_ui_label = (x, y, w, h, t) => sbui.create('label', x, y, w, h, t), ui_ui_checkbox = (x, y, w, h, t) => sbui.create('checkbox', x, y, w, h, t), ui_ui_select = (x, y, w, h, o) => sbui.create('select', x, y, w, h, o);
const ui_ui_slider = (x, y, w, h, mn, mx, v) => sbui.create('slider', x, y, w, h, mn + '|' + mx + '|' + v);
const ui_ui_box = (k, g, c) => sbui.box(k, g, c), ui_ui_end = () => sbui.end();
const ui_ui_set_text = (id, t) => sbui.setText(id, t), ui_ui_get_text = id => sbui.getText(id), ui_ui_clicked = id => sbui.clicked(id), ui_ui_checked = id => sbui.checked(id), ui_ui_value = id => sbui.value(id), ui_ui_theme = n => sbui.theme(n);
const ui_key_down = k => sbui.keyDown(k), ui_mouse_x = () => BigInt(sbui.S.mx), ui_mouse_y = () => BigInt(sbui.S.my);
const ui_play_sound = p => sbui.play(p, false), ui_play_sound_loop = p => sbui.play(p, true, 1), ui_play_sound_loop_volume = (p, v) => sbui.play(p, true, Number(v) / 100), ui_stop_sound = () => sbui.stop();
nat_time_sleep = ms => { sb_flush(); return sbui.wait(Number(ms) * 1000); };
