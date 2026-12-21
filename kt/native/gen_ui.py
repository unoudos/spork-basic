import re
R='/home/claude/unoudos/spork-basic/'
src=open(R+'kt/ui_android.kt',encoding='utf-8').read()
i=src.index('fun sbui_draw_clear')
tail=src[i:]
tail=tail.replace('java.util.concurrent.ConcurrentHashMap<Long, Pair<Long, Long>>()','HashMap<Long, Pair<Long, Long>>()')
head=r'''// ---- Ventana en Kotlin/Native (#@kt-native): spkui se carga como librería (spkui.dll / libspkui.so) y el programa corre en un Worker ----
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
'''
open(R+'kt/ui_native.kt','w',encoding='utf-8').write(head+tail)
print(len(head+tail))
