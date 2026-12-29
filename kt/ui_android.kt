// ---- Ventana en Android: el programa corre en Kotlin y controla un WebView (como el Spork antiguo) ----
// La Activity (MainActivity.kt) crea el WebView, instala SporkBridge y asigna SbUi.exec; aquí no hay nada de android.*
object SbUi {
    val clicked: MutableSet<Long> = java.util.concurrent.ConcurrentHashMap.newKeySet()
    val texts = java.util.concurrent.ConcurrentHashMap<Long, String>()
    val keys: MutableSet<String> = java.util.concurrent.ConcurrentHashMap.newKeySet()
    @Volatile var mx = 0L
    @Volatile var my = 0L
    @Volatile var paused = false
    @Volatile var exec: ((String) -> Unit)? = null
    private val ready = java.util.concurrent.CountDownLatch(1)
    private val buf = StringBuilder()
    private var nid = 1L
    private val stack = ArrayList<Long>()
    private var timer: Thread? = null
    fun onReady() { ready.countDown() }
    fun onKey(k: String, down: Boolean) { if (down) keys.add(k) else keys.remove(k) }
    fun onMouse(x: Double, y: Double) { mx = x.toLong(); my = y.toLong() }
    fun onInput(id: Long, t: String) { texts[id] = t }
    fun onClick(id: Long) { clicked.add(id) }

    // ---- página propia (ui.web): la abre la Activity; `spork.send` llega a `onWeb` ----
    @Volatile var webOpener: ((String, Long, Long) -> Unit)? = null
    @Volatile var webFile: ((String) -> java.io.InputStream?)? = null     // lee un fichero empaquetado (lo pone la Activity); para ui.web_serve
    @Volatile var webMode = false
    private var webLoaded = false
    private val webPending = mutableListOf<String>()      // ui.js antes de que la página haya cargado
    val webMsgs = java.util.concurrent.ConcurrentLinkedQueue<String>()
    fun onWeb(n: String, d: String) { if (webMsgs.size < 10000) webMsgs.add("{\"d\":$d,\"n\":${sb_jq(n)}}") }
    @Synchronized fun webStart() { webMode = true; webLoaded = false; webPending.clear() }
    @Synchronized fun webJs(code: String) { if (webLoaded) exec?.invoke(code) else webPending.add(code) }
    @Synchronized fun onWebLoaded() { webLoaded = true; for (c in webPending) exec?.invoke(c); webPending.clear() }
    fun page(): String = String(java.util.Base64.getDecoder().decode(sb_page_b64()), Charsets.UTF_8)
    // los dibujos salen por fotogramas completos: el temporizador solo manda lo ya "confirmado" (sbui_wait marca el final del fotograma),
    // así nunca se ve un clear sin el resto. Si el programa se queda quieto 50 ms se manda todo lo pendiente.
    private var committed = 0
    private var lastJs = 0L
    @Volatile var opener: ((String, Long, Long) -> Unit)? = null   // escritorio: abre la ventana (spkui) en un proceso aparte
    @Volatile var assetBase = "https://appassets.androidplatform.net/assets/"
    @Synchronized fun js(s: String) { buf.append(s).append(';'); lastJs = System.nanoTime(); if (buf.length > 60000) { committed = buf.length; flushNow() } }
    @Synchronized fun commit() { committed = buf.length }
    @Synchronized fun flushNow() {
        if (committed == 0 && buf.isNotEmpty() && System.nanoTime() - lastJs > 50_000_000L) committed = buf.length
        if (committed == 0) return
        ready.await()
        val s = buf.substring(0, committed); buf.delete(0, committed); committed = 0
        exec?.invoke(s)
    }
    fun start() {
        if (timer != null) return
        opener?.invoke("spk", 800L, 600L)
        timer = Thread { while (true) { try { Thread.sleep(8); flushNow() } catch (e: Exception) { } } }.also { it.isDaemon = true; it.start() }
    }
    @Synchronized fun newId(): Long = nid++
    @Synchronized fun push(id: Long) { stack.add(id) }
    @Synchronized fun pop() { if (stack.isEmpty()) throw SbError("ui.end(): no hay ningún contenedor abierto"); stack.removeAt(stack.size - 1) }
    fun create(tag: String, x: Long, y: Long, w: Long, h: Long, text: String): Long {
        start()
        val id = newId()
        when (tag) {
            "checkbox" -> texts[id] = "0"
            "select" -> texts[id] = text.split("|")[0]
            "slider" -> texts[id] = text.split("|").getOrElse(2) { "0" }
            "input", "textarea" -> texts[id] = text
        }
        js("sbui.create(${sb_jq(tag)},$x,$y,$w,$h,${sb_jq(text)},$id)")
        return id
    }
}
fun sb_jq(s: String): String {
    val b = StringBuilder("\"")
    for (c in s) when {
        c == '"' -> b.append("\\\""); c == '\\' -> b.append("\\\\"); c == '\n' -> b.append("\\n"); c == '\r' -> b.append("\\r")
        c == '\u2028' -> b.append("\\u2028"); c == '\u2029' -> b.append("\\u2029"); c == '<' -> b.append("\\u003c")
        c.code < 32 -> b.append(String.format("\\u%04x", c.code)); else -> b.append(c)
    }
    return b.append('"').toString()
}
fun sbui_ui_web(path: String, title: String, w: Long, h: Long) {
    val p = path.replace('\\', '/').removePrefix("./")
    val low = p.lowercase()
    // una página que el propio programa acaba de escribir (ruta completa, como las de `plt`)
    val generada = p.startsWith("/") && low.endsWith(".html") && java.io.File(p).isFile
    val htv = low.endsWith(".htv") || low.endsWith(".htx")   // también valen junto al .sb
    if (!htv && !low.endsWith(".html") && !low.endsWith(".htm")) throw SbError("ui.web: en Android se abren páginas .html, .htv o .htx (recibido '$path')")
    if (!generada && (p.contains("..") || (!p.startsWith("assets/") && !(htv && !p.contains("/"))))) throw SbError("ui.web: en Android la página tiene que estar en la carpeta assets/ del programa (recibido '$path')")
    val open = SbUi.webOpener ?: throw SbError("ui.web: esta MainActivity.kt es antigua; bórrala y vuelve a generar con `spk run`")
    SbUi.webStart()
    open(p, w, h)
}
fun sbui_ui_js(code: String) { SbUi.webJs(code) }
fun sbui_ui_web_next(): String = SbUi.webMsgs.poll() ?: ""
fun sbui_window(t: String, w: Long, h: Long) { SbUi.opener?.invoke(t, w, h); SbUi.start(); SbUi.js("sbui.window(${sb_jq(t)},$w,$h)") }
private var sb_paceNext = -1L
private val sb_isAndroid = System.getProperty("java.vm.name") == "Dalvik"
fun sbui_wait(ms: Long) {
    SbUi.start(); SbUi.commit(); SbUi.flushNow()
    while (SbUi.paused && !SbOs.inBackground) Thread.sleep(100)   // app en segundo plano: el programa se detiene aquí
    // ritmo con objetivos absolutos (sueño + espera corta): Thread.sleep se redondea a ~15 ms en Windows y da tirones
    // wait(16) = un fotograma a 60 Hz (16,667 ms), no 16 ms: con 16 se adelanta 1 fotograma cada ~25 y se nota un micro-tirón
    val step = when (ms) { 16L -> 16_666_667L; 33L -> 33_333_333L; else -> maxOf(0L, ms) * 1_000_000L }
    val now = System.nanoTime()
    val target = if (sb_paceNext >= 0 && now < sb_paceNext + step * 4) sb_paceNext + step else now + step
    while (true) {
        val left = target - System.nanoTime()
        if (left <= 0) break
        // en Android parkNanos es preciso: girar con yield() ocuparía un núcleo entero y ahoga el emulador
        if (sb_isAndroid) java.util.concurrent.locks.LockSupport.parkNanos(left)
        else if (left > 20_000_000L) Thread.sleep((left - 18_000_000L) / 1_000_000L) else Thread.yield()
    }
    sb_paceNext = target
}
fun sbui_draw_clear(c: String) { SbUi.start(); SbUi.js("sbui.clear(${sb_jq(c)})") }
fun sbui_draw_text(x: Long, y: Long, t: String, c: String) { SbUi.js("sbui.text($x,$y,${sb_jq(t)},${sb_jq(c)})") }
fun sbui_draw_text_size(x: Long, y: Long, t: String, s: Long, c: String) { SbUi.js("sbui.text($x,$y,${sb_jq(t)},${sb_jq(c)},$s)") }
fun sbui_draw_text_center(y: Long, t: String, s: Long, c: String) { SbUi.js("sbui.textCenter($y,${sb_jq(t)},$s,${sb_jq(c)})") }
fun sbui_ui_font(n: String) { SbUi.js("sbui.font(${sb_jq(n)})") }
fun sbui_draw_stack(gap: Long) { SbUi.js("sbui.stack($gap)") }
fun sbui_draw_stack_text(t: String, s: Long, c: String) { SbUi.js("sbui.stackText(${sb_jq(t)},$s,${sb_jq(c)})") }
fun sbui_draw_stack_image(p: String, w: Long, h: Long) { SbUi.js("sbui.stackImage(${sb_jq(sb_asset_url(p))},$w,$h)") }
fun sbui_draw_stack_space(h: Long) { SbUi.js("sbui.stackSpace($h)") }
fun sbui_draw_stack_ui(id: Long) { SbUi.js("sbui.stackUi($id)") }
fun sbui_draw_stack_end() { SbUi.js("sbui.stackEnd()") }
fun sbui_draw_circle(x: Long, y: Long, r: Long, c: String) { SbUi.js("sbui.circle($x,$y,$r,${sb_jq(c)})") }
fun sbui_draw_rect(x: Long, y: Long, w: Long, h: Long, c: String) { SbUi.js("sbui.rect($x,$y,$w,$h,${sb_jq(c)})") }
fun sbui_draw_line(a: Long, b: Long, c2: Long, d: Long, c: String) { SbUi.js("sbui.line($a,$b,$c2,$d,${sb_jq(c)})") }
fun sbui_draw_shape(k: Long, x: Long, y: Long, w: Long, h: Long, f: String, s: String, g: Long) { SbUi.js("sbui.shape($k,$x,$y,$w,$h,${sb_jq(f)},${sb_jq(s)},$g)") }
fun sbui_ui_media(p: String, x: Long, y: Long, w: Long, h: Long) { SbUi.js(if (p.isEmpty()) "sbui.media('')" else "sbui.media(${sb_jq(sb_asset_url(p))},${sb_jq(p)},$x,$y,$w,$h)") }
fun sb_asset_url(p: String): String = if (p.startsWith("http") || p.startsWith("data:") || p.startsWith("file:")) p else SbUi.assetBase + p.removePrefix("./")
fun sbui_draw_image(p: String, x: Long, y: Long) { SbUi.js("sbui.image(${sb_jq(sb_asset_url(p))},$x,$y)") }
fun sbui_draw_sprite(p: String, sx: Long, sy: Long, sw: Long, sh: Long, x: Long, y: Long, w: Long, h: Long) { SbUi.js("sbui.sprite(${sb_jq(sb_asset_url(p))},$sx,$sy,$sw,$sh,$x,$y,$w,$h)") }
fun sbui_draw_sprite_ex(p: String, sx: Long, sy: Long, sw: Long, sh: Long, x: Long, y: Long, w: Long, h: Long, a: Long, f: Long) { SbUi.js("sbui.spriteEx(${sb_jq(sb_asset_url(p))},$sx,$sy,$sw,$sh,$x,$y,$w,$h,$a,$f)") }
fun sbui_play_tone(hz: Long, ms: Long) { SbUi.js("sbui.tone($hz,$ms)") }
fun sbui_draw_image_size(p: String, x: Long, y: Long, w: Long, h: Long) { SbUi.js("sbui.image(${sb_jq(sb_asset_url(p))},$x,$y,$w,$h)") }
fun sbui_ui_button(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.create("button", x, y, w, h, t)
fun sbui_ui_textbox(x: Long, y: Long, w: Long, h: Long): Long = SbUi.create("input", x, y, w, h, "")
fun sbui_ui_textarea(x: Long, y: Long, w: Long, h: Long): Long = SbUi.create("textarea", x, y, w, h, "")
fun sbui_ui_label(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.create("label", x, y, w, h, t)
fun sbui_ui_checkbox(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.create("checkbox", x, y, w, h, t)
fun sbui_ui_select(x: Long, y: Long, w: Long, h: Long, o: String): Long = SbUi.create("select", x, y, w, h, o)
fun sbui_ui_slider(x: Long, y: Long, w: Long, h: Long, mn: Long, mx: Long, v: Long): Long = SbUi.create("slider", x, y, w, h, "$mn|$mx|$v").also { sb_ranges[it] = mn to mx }
fun sbui_ui_box(kind: Long, gap: Long, cols: Long): Long {
    SbUi.start()
    val id = SbUi.newId()
    SbUi.js("sbui.box(${if (kind == 0L) "0n" else if (kind == 1L) "1n" else "2n"},${maxOf(gap, 0L)},${maxOf(cols, 1L)},$id)")
    SbUi.push(id); return id
}
fun sbui_ui_end() { SbUi.pop(); SbUi.js("sbui.end()") }
fun sbui_ui_set_text(id: Long, t: String) { SbUi.texts[id] = t; SbUi.js("sbui.setText($id,${sb_jq(t)})") }
private val sb_ranges = java.util.concurrent.ConcurrentHashMap<Long, Pair<Long, Long>>()
fun sbui_ui_set(id: Long, prop: String, v: String) {
    // lo que cambia el programa no vuelve como evento: se apunta aquí para poder leerlo enseguida
    when (prop.lowercase()) {
        "checked" -> SbUi.texts[id] = if (v == "true" || v == "1" || v == "True") "1" else "0"
        "value" -> { val r = sb_ranges[id]; val n = v.trim().toDoubleOrNull(); SbUi.texts[id] = if (r != null && n != null) n.toLong().coerceIn(r.first, maxOf(r.first, r.second)).toString() else v }
    }
    SbUi.js("sbui.set($id,${sb_jq(prop)},${sb_jq(v)})")
}
fun sbui_ui_get_text(id: Long): String = SbUi.texts[id] ?: ""
fun sbui_ui_clicked(id: Long): Boolean = SbUi.clicked.remove(id)
fun sbui_ui_checked(id: Long): Boolean = SbUi.texts[id] == "1"
fun sbui_ui_value(id: Long): Long = (SbUi.texts[id] ?: "").trim().toLongOrNull() ?: 0L
fun sbui_ui_theme(n: String) { SbUi.js("sbui.theme(${sb_jq(n)})") }
fun sbui_key_down(k: String): Boolean = SbUi.keys.contains(k)
fun sbui_mouse_x(): Long = SbUi.mx
fun sbui_mouse_y(): Long = SbUi.my
fun sbui_play_sound(p: String) { SbUi.js("sbui.play(${sb_jq(sb_asset_url(p))},false)") }
fun sbui_play_sound_loop(p: String) { SbUi.js("sbui.play(${sb_jq(sb_asset_url(p))},true,1)") }
fun sbui_play_sound_loop_volume(p: String, v: Long) { SbUi.js("sbui.play(${sb_jq(sb_asset_url(p))},true,${v / 100.0})") }
fun sbui_stop_sound() { SbUi.js("sbui.stop()") }
