// ---- Ventana en el escritorio (JVM): la ventana la abre `spk __window` (spkui) como proceso hijo ----
// Protocolo por tuberías: el programa escribe una línea por lote de JS (cadena JSON) en la entrada del hijo;
// el hijo escribe en su salida una línea por evento: port\t<n> · ready · key\t<k>\t<0|1> · mouse\t<x>\t<y> · input\t<id>\t<json> · click\t<id>
object SbHost {
    @Volatile var proc: Process? = null
    private val portLatch = java.util.concurrent.CountDownLatch(1)
    @Synchronized fun open(t: String, w: Long, h: Long) {
        if (proc != null) return
        val exe = System.getenv("SPK_EXE") ?: "spk"
        val pb = ProcessBuilder(exe, "__window", t, w.toString(), h.toString())
        pb.redirectError(ProcessBuilder.Redirect.INHERIT)
        val p = try { pb.start() } catch (e: Exception) { throw SbError("no puedo abrir la ventana: no encuentro `spk` (define SPK_EXE con su ruta): " + e.message) }
        proc = p
        Runtime.getRuntime().addShutdownHook(Thread { try { p.destroy() } catch (e: Exception) { } })
        val o = p.outputStream
        SbUi.exec = { js -> try { o.write((sb_jq(js) + "\n").toByteArray(Charsets.UTF_8)); o.flush() } catch (e: Exception) { } }
        Thread {
            try { p.inputStream.bufferedReader(Charsets.UTF_8).forEachLine { handle(it) } } catch (e: Exception) { }
            sb_flush(); Runtime.getRuntime().halt(0)   // se cerró la ventana
        }.also { it.isDaemon = true; it.start() }
        portLatch.await(10, java.util.concurrent.TimeUnit.SECONDS)
    }
    private fun handle(l: String) {
        val p = l.split('\t')
        when (p[0]) {
            "port" -> { SbUi.assetBase = "http://127.0.0.1:" + p[1] + "/assets/"; portLatch.countDown() }
            "ready" -> SbUi.onReady()
            "key" -> SbUi.onKey(p[1], p[2] == "1")
            "mouse" -> SbUi.onMouse(p[1].toDouble(), p[2].toDouble())
            "input" -> SbUi.onInput(p[1].toLong(), unjson(p.drop(2).joinToString("\t")))
            "click" -> SbUi.onClick(p[1].toLong())
        }
    }
    private fun unjson(s: String): String {
        if (s.length < 2 || s[0] != '"') return s
        val b = StringBuilder(); var i = 1
        while (i < s.length - 1) {
            val c = s[i]
            if (c == '\\' && i + 1 < s.length - 1) {
                i++
                when (val d = s[i]) {
                    'n' -> b.append('\n'); 't' -> b.append('\t'); 'r' -> b.append('\r'); 'b' -> b.append('\b'); 'f' -> b.append('\u000c')
                    'u' -> { b.append(s.substring(i + 1, i + 5).toInt(16).toChar()); i += 4 }
                    else -> b.append(d)
                }
            } else b.append(c)
            i++
        }
        return b.toString()
    }
    /** el programa terminó: la ventana sigue abierta hasta que se cierre */
    fun waitClose() { val p = proc; if (p != null) { try { p.waitFor() } catch (e: Exception) { } } }
}
val sb_host_init = run { SbUi.opener = { t, w, h -> SbHost.open(t, w, h) } }
