// ---- Anfitrión de ventana para #@kt-native ----
// spkui.run bloquea y exige el hilo principal: el programa de sb corre en un Worker y la ventana en el principal.
// Los eventos de la página (spkui_emit) llegan aquí y se reparten en SbUi.on*; el JS del programa sale por Spkui.eval.
import kotlin.concurrent.AtomicInt
import kotlin.native.concurrent.Worker
import kotlinx.cinterop.toKString

object SbNativeHost {
    private val doneA = AtomicInt(0)
    fun eval(js: String) { Spkui.eval(js) }

    fun launch(body: () -> Unit) {
        val w = Worker.start()
        w.executeAfter(0L) { try { body() } finally { doneA.value = 1 } }
        // el programa pide ventana con su primera llamada a ui.*; si termina sin pedirla, no hay nada que abrir
        while (!SbUi.wanted) { if (doneA.value == 1) { sb_flush(); return }; sb_sleep_ms(2) }
        val dir = platform.posix.getenv("SPK_ASSET_DIR")?.toKString()?.takeIf { it.isNotEmpty() } ?: "."
        val flags = if (platform.posix.getenv("SPK_DEVTOOLS") != null) Spkui.DEVTOOLS else 0
        try {
            Spkui.onMessage { n, d -> handle(n, d) }
            val html = page()
            Spkui.run(html, SbUi.title, SbUi.winW.toInt(), SbUi.winH.toInt(), dir, flags)
        } catch (e: Throwable) {
            sb_flush(); sb_errln("Error abriendo la ventana: " + (e.message ?: e.toString())); platform.posix.exit(1)
        }
        sb_flush(); platform.posix.exit(0)   // se cerró la ventana
    }

    @OptIn(kotlin.io.encoding.ExperimentalEncodingApi::class)
    private fun page(): String {
        val shim = "<script>window.SporkBridge={key:function(k,d){spkui_emit('hk',{k:k,d:d})},mouse:function(x,y){spkui_emit('hm',{x:x,y:y})}," +
            "input:function(i,t){spkui_emit('hi',{id:i,t:t})},click:function(i){spkui_emit('hc',{id:i})},ready:function(){spkui_emit('hr',{})}};</script>"
        return kotlin.io.encoding.Base64.decode(sb_page_b64()).decodeToString().replaceFirst("<head>", "<head>$shim")
    }

    private fun handle(n: String, d: String) {
        when (n) {
            "hr" -> SbUi.onReady()
            "hk" -> SbUi.onKey(jstr(d, "k"), jnum(d, "d") == 1.0)
            "hm" -> SbUi.onMouse(jnum(d, "x"), jnum(d, "y"))
            "hi" -> SbUi.onInput(jnum(d, "id").toLong(), jstr(d, "t"))
            "hc" -> SbUi.onClick(jnum(d, "id").toLong())
        }
    }
    private fun jnum(j: String, k: String): Double {
        val i = j.indexOf("\"$k\":"); if (i < 0) return 0.0
        var e = i + k.length + 3; val s = e
        while (e < j.length && j[e] != ',' && j[e] != '}') e++
        return j.substring(s, e).trim().toDoubleOrNull() ?: 0.0
    }
    private fun jstr(j: String, k: String): String {
        val i = j.indexOf("\"$k\":"); if (i < 0) return ""
        var p = i + k.length + 3
        while (p < j.length && j[p] == ' ') p++
        if (p >= j.length || j[p] != '"') { var e = p; while (e < j.length && j[e] != ',' && j[e] != '}') e++; return j.substring(p, e).trim() }
        val b = StringBuilder(); p++
        while (p < j.length && j[p] != '"') {
            val c = j[p]
            if (c == '\\' && p + 1 < j.length) {
                p++
                when (val x = j[p]) {
                    'n' -> b.append('\n'); 't' -> b.append('\t'); 'r' -> b.append('\r'); 'b' -> b.append('\b'); 'f' -> b.append('\u000c')
                    'u' -> { b.append(j.substring(p + 1, p + 5).toInt(16).toChar()); p += 4 }
                    else -> b.append(x)
                }
            } else b.append(c)
            p++
        }
        return b.toString()
    }
}
