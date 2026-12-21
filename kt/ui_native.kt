// ---- Ventana en Kotlin/Native (#@kt-native): spkui se carga como librería (spkui.dll / libspkui.so) y el programa corre en un Worker ----
// Mismo protocolo JS que ui_android.kt / ui_desktop.kt (sbui.*); los eventos vuelven por `spkui_emit(nombre, datos)`.
// GENERADO por knrt/gen_ui.py a partir de ui_android.kt (la parte sbui_* es idéntica): no lo edites a mano.
import kotlin.concurrent.AtomicInt
import kotlin.concurrent.AtomicLong

fun sb_nano(): Long = sb_t0.elapsedNow().inWholeNanoseconds
object SbLk {
    private val a = AtomicInt(0)
    fun <T> run(f: () -> T): T { while (!a.compareAndSet(0, 1)) sb_sleep_ms(0); try { return f() } finally { a.value = 0 } }
}
object SbUi {
    val clickedS = HashSet<Long>()
    val textsM = HashMap<Long, String>()
    val keysS = HashSet<String>()
    class Clicked(val s: HashSet<Long>) { fun remove(id: Long): Boolean = SbLk.run { s.remove(id) } }
    class Texts(val m: HashMap<Long, String>) {
        operator fun get(id: Long): String? = SbLk.run { m[id] }
        operator fun set(id: Long, v: String) { SbLk.run { m[id] = v } }
    }
    class Keys(val s: HashSet<String>) { fun contains(k: String): Boolean = SbLk.run { s.contains(k) } }
    val clicked = Clicked(clickedS)
    val texts = Texts(textsM)
    val keys = Keys(keysS)
    private val mxA = AtomicLong(0); private val myA = AtomicLong(0)
    val mx: Long get() = mxA.value
    val my: Long get() = myA.value
    private val readyA = AtomicInt(0)
    val paused = false
    private val buf = StringBuilder()
    private var nid = 1L
    private val stack = ArrayList<Long>()
    // la ventana que pide el programa: la abre el hilo principal (spkui.run bloquea y exige ser el principal)
    var title = "spk"; var winW = 800L; var winH = 600L
    private val wantA = AtomicInt(0)
    val wanted: Boolean get() = wantA.value == 1
    var assetBase = ""
    fun onReady() { readyA.value = 1 }
    fun onKey(k: String, down: Boolean) { SbLk.run { if (down) keysS.add(k) else keysS.remove(k) } }
    fun onMouse(x: Double, y: Double) { mxA.value = x.toLong(); myA.value = y.toLong() }
    fun onInput(id: Long, t: String) { texts[id] = t }
    fun onClick(id: Long) { SbLk.run { clickedS.add(id) } }
    private var committed = 0
    private var lastJs = 0L
    fun js(s: String) { SbLk.run { buf.append(s).append(';'); lastJs = sb_nano(); if (buf.length > 60000) committed = buf.length }; if (committed > 0) flushNow() }
    fun commit() { SbLk.run { committed = buf.length } }
    fun flushNow() {
        val pend = SbLk.run {
            if (committed == 0 && buf.isNotEmpty() && sb_nano() - lastJs > 50_000_000L) committed = buf.length
            committed
        }
        if (pend == 0) return
        var n = 0
        while (readyA.value == 0) { sb_sleep_ms(2); if (++n > 15000) throw SbError("la ventana de spkui no llegó a abrirse") }
        val s = SbLk.run { val x = buf.substring(0, committed); buf.deleteRange(0, committed); committed = 0; x }
        SbNativeHost.eval(s)
    }
    fun start() { wantA.value = 1 }
    fun newId(): Long = SbLk.run { nid++ }
    fun push(id: Long) { SbLk.run { stack.add(id) } }
    fun pop() { SbLk.run { if (stack.isEmpty()) throw SbError("ui.end(): no hay ningún contenedor abierto"); stack.removeAt(stack.size - 1) } }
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
        c.code < 32 -> b.append("\\u" + c.code.toString(16).padStart(4, '0')); else -> b.append(c)
    }
    return b.append('"').toString()
}
fun sbui_ui_web(path: String, title: String, w: Long, h: Long) { throw SbError("ui.web no está en #@kt-native") }
fun sbui_ui_js(code: String) { throw SbError("ui.js no está en #@kt-native") }
fun sbui_ui_web_next(): String = ""
fun sbui_window(t: String, w: Long, h: Long) { SbUi.title = t; SbUi.winW = w; SbUi.winH = h; SbUi.start(); SbUi.js("sbui.window(${sb_jq(t)},$w,$h)") }
private var sb_paceNext = -1L
fun sbui_wait(ms: Long) {
    SbUi.start(); SbUi.commit(); SbUi.flushNow()
    val step = when (ms) { 16L -> 16_666_667L; 33L -> 33_333_333L; else -> maxOf(0L, ms) * 1_000_000L }
    val now = sb_nano()
    val target = if (sb_paceNext >= 0 && now < sb_paceNext + step * 4) sb_paceNext + step else now + step
    while (true) {
        val left = target - sb_nano()
        if (left <= 0) break
        if (left > 3_000_000L) sb_sleep_ms((left - 2_000_000L) / 1_000_000L) else sb_sleep_ms(0)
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
private val sb_ranges = HashMap<Long, Pair<Long, Long>>()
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
