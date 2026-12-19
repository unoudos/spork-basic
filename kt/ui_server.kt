
// ── ui.web_serve: el propio móvil es el servidor (HTTP + WebSocket) de la página para la wifi ──
// Sirve los ficheros de una carpeta de assets y reenvía mensajes entre los jugadores de una sala.
// El protocolo es el mismo que el de servidor.ts de Spk3d: la página no nota la diferencia.
object SbServidor {
    private class Cliente(val s: java.net.Socket) {
        var id = 0; var sala = ""; var nombre = ""; var coche = ""
        val cola = java.util.concurrent.LinkedBlockingQueue<ByteArray>(400)     // si un móvil va lento, se le descartan mensajes sin frenar a los demás
        fun envia(o: org.json.JSONObject) { cola.offer(trama(1, o.toString().toByteArray())) }
    }
    private class Sala(val cod: String, val max: Int) { val jugadores = LinkedHashMap<Int, Cliente>(); var host = 0; var empezada = false }
    private val salas = HashMap<String, Sala>()
    private var siguiente = 1
    private var puertoAbierto = 0

    fun arranca(carpeta: String, puerto: Int): String {
        if (puertoAbierto == 0) {
            val srv = try { java.net.ServerSocket(puerto) } catch (e: Exception) { System.err.println("ui.web_serve: no puedo abrir el puerto $puerto (${e.message})"); return "" }
            puertoAbierto = puerto
            val base = carpeta.trim('/')
            kotlin.concurrent.thread(isDaemon = true) { while (true) { val s = try { srv.accept() } catch (e: Exception) { break }; kotlin.concurrent.thread(isDaemon = true) { atiende(s, base) } } }
        }
        return "${ip()}:$puertoAbierto"
    }

    private fun ip(): String {
        val redes = java.net.NetworkInterface.getNetworkInterfaces().toList().filter { it.isUp && !it.isLoopback }
            .sortedBy { if (it.name.startsWith("wlan") || it.name.startsWith("ap") || it.name.startsWith("swlan")) 0 else 1 }
        for (r in redes) for (a in r.inetAddresses) if (a is java.net.Inet4Address && a.isSiteLocalAddress) return a.hostAddress ?: continue
        return "127.0.0.1"
    }

    private fun linea(i: java.io.InputStream): String {
        val b = StringBuilder()
        while (true) { val c = i.read(); if (c < 0 || c == '\n'.code) break; if (c != '\r'.code) b.append(c.toChar()); if (b.length > 8000) break }
        return b.toString()
    }

    private fun atiende(s: java.net.Socket, base: String) {
        try {
            s.soTimeout = 15000
            val e = java.io.BufferedInputStream(s.getInputStream()); val o = s.getOutputStream()
            val pide = linea(e).split(' ')
            if (pide.size < 2 || pide[0] != "GET") return
            val cab = HashMap<String, String>()
            while (cab.size < 100) { val l = linea(e); if (l.isEmpty()) break; val p = l.indexOf(':'); if (p > 0) cab[l.substring(0, p).trim().lowercase()] = l.substring(p + 1).trim() }
            var ruta = java.net.URLDecoder.decode(pide[1].substringBefore('?').replace("+", "%2B"), "UTF-8")
            if (ruta == "/ws") { val k = cab["sec-websocket-key"] ?: return; charla(s, e, o, k); return }
            if (ruta.endsWith("/")) ruta += "index.html"
            val datos = if (ruta.split('/').any { it == ".." } || '\\' in ruta) null else SbUi.webFile?.invoke(base + ruta)
            if (datos == null) { o.write("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".toByteArray()); return }
            o.write("HTTP/1.1 200 OK\r\nContent-Type: ${tipo(ruta)}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n".toByteArray())
            datos.use { it.copyTo(o, 65536) }; o.flush()
        } catch (x: Exception) {
        } finally { try { s.close() } catch (x: Exception) {} }
    }

    private fun tipo(r: String) = when (r.substringAfterLast('.').lowercase()) {
        "html", "htm" -> "text/html; charset=utf-8"; "js", "mjs" -> "text/javascript; charset=utf-8"; "css" -> "text/css; charset=utf-8"
        "json" -> "application/json; charset=utf-8"; "png" -> "image/png"; "jpg", "jpeg" -> "image/jpeg"; "svg" -> "image/svg+xml"; "gif" -> "image/gif"; "webp" -> "image/webp"
        "mp3" -> "audio/mpeg"; "ogg" -> "audio/ogg"; "wav" -> "audio/wav"; "wasm" -> "application/wasm"; "glb" -> "model/gltf-binary"; "gltf" -> "model/gltf+json"; "txt" -> "text/plain; charset=utf-8"
        else -> "application/octet-stream"
    }

    private fun trama(op: Int, d: ByteArray): ByteArray {
        val b = java.io.ByteArrayOutputStream(d.size + 10); b.write(0x80 or op)
        if (d.size < 126) b.write(d.size) else if (d.size < 65536) { b.write(126); b.write(d.size shr 8); b.write(d.size and 255) }
        else { b.write(127); val l = d.size.toLong(); for (i in 7 downTo 0) b.write(((l shr (8 * i)) and 255).toInt()) }
        b.write(d); return b.toByteArray()
    }

    private fun charla(s: java.net.Socket, e: java.io.InputStream, o: java.io.OutputStream, clave: String) {
        val acepta = java.util.Base64.getEncoder().encodeToString(java.security.MessageDigest.getInstance("SHA-1").digest((clave + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").toByteArray()))
        o.write("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: $acepta\r\n\r\n".toByteArray()); o.flush()
        s.soTimeout = 0; s.tcpNoDelay = true
        val c = Cliente(s)
        val escribe = kotlin.concurrent.thread(isDaemon = true) { try { while (true) { o.write(c.cola.take()); o.flush() } } catch (x: Exception) {} }
        val junta = java.io.ByteArrayOutputStream()
        fun byte(): Int { val x = e.read(); if (x < 0) throw java.io.EOFException(); return x }
        try {
            while (true) {
                val b0 = byte(); val b1 = byte(); var n = (b1 and 127).toLong()
                if (n == 126L) n = ((byte() shl 8) or byte()).toLong() else if (n == 127L) { n = 0; for (i in 0 until 8) n = (n shl 8) or byte().toLong() }
                if (n < 0 || n + junta.size() > 262144) break
                val masc = if (b1 and 128 != 0) IntArray(4) { byte() } else null
                val d = ByteArray(n.toInt()); var p = 0
                while (p < d.size) { val r = e.read(d, p, d.size - p); if (r < 0) throw java.io.EOFException(); p += r }
                if (masc != null) for (i in d.indices) d[i] = (d[i].toInt() xor masc[i and 3]).toByte()
                val op = b0 and 15
                if (op == 8) break
                if (op == 9) { c.cola.offer(trama(10, d)); continue }
                if (op > 2) continue
                junta.write(d)
                if (b0 and 128 != 0) { val txt = String(junta.toByteArray(), Charsets.UTF_8); junta.reset(); try { mensaje(c, org.json.JSONObject(txt)) } catch (x: org.json.JSONException) {} }
            }
        } catch (x: Exception) {
        } finally { fuera(c); escribe.interrupt() }
    }

    private fun obj(vararg p: Pair<String, Any?>) = org.json.JSONObject().also { for ((k, v) in p) it.put(k, v) }
    private fun lista(s: Sala) = org.json.JSONArray().also { a -> for ((id, c) in s.jugadores) a.put(obj("id" to id, "nombre" to c.nombre, "coche" to c.coche)) }
    private fun todos(s: Sala, m: org.json.JSONObject, menos: Int = -1) { for ((id, c) in s.jugadores) if (id != menos) c.envia(m) }
    private fun candidato(s: Sala, menos: Int = -1) = s.jugadores.entries.firstOrNull { it.key != menos && it.value.coche != "mirar" }?.key ?: 0     // quien mira no puede ser anfitrión

    @Synchronized private fun mensaje(c: Cliente, m: org.json.JSONObject) {
        val t = m.optString("t")
        if (t == "hola") {
            if (c.sala.isNotEmpty()) return
            val cod = m.optString("sala").trim().uppercase().take(12).ifEmpty { "SALA" }
            val s = salas.getOrPut(cod) { Sala(cod, m.optInt("max", 6).coerceIn(2, 12)) }
            if (s.empezada) return c.envia(obj("t" to "error", "msg" to "La carrera de esta sala ya ha empezado"))
            if (s.jugadores.size >= s.max) return c.envia(obj("t" to "error", "msg" to "Sala llena (máx. ${s.max})"))
            c.id = siguiente++; c.sala = cod; c.nombre = m.optString("nombre").ifEmpty { "Jugador" }.take(14)
            c.coche = m.optString("coche").takeIf { it.matches(Regex("[a-z0-9-]{1,24}")) } ?: ""
            s.jugadores[c.id] = c
            val nuevo = s.host == 0 && c.coche != "mirar"; if (nuevo) s.host = c.id
            c.envia(obj("t" to "bienvenida", "id" to c.id, "host" to s.host, "sala" to cod, "jugadores" to lista(s)))
            todos(s, obj("t" to "entra", "id" to c.id, "nombre" to c.nombre, "coche" to c.coche), c.id)
            if (nuevo) todos(s, obj("t" to "host", "id" to s.host), c.id)
            return
        }
        val s = salas[c.sala] ?: return
        when {
            t == "empieza" && c.id == s.host && !s.empezada -> {
                s.empezada = true
                val orden = org.json.JSONArray().also { a -> for (id in s.jugadores.keys) a.put(id) }
                todos(s, obj("t" to "empieza", "orden" to orden, "ias" to m.optInt("ias").coerceIn(0, 6)))
            }
            t == "lobby" && c.id == s.host -> {
                s.empezada = false
                val r = obj("t" to "lobby", "jugadores" to lista(s))
                m.optString("mapa").takeIf { it.matches(Regex("[a-z0-9_]{1,24}")) }?.let { r.put("mapa", it) }
                todos(s, r)
            }
            t == "cede" && c.id == s.host -> { val otro = candidato(s, c.id); if (otro != 0) { s.host = otro; todos(s, obj("t" to "host", "id" to otro)) } }
            t == "est" || t == "ev" || t == "ia" -> todos(s, m.put("de", c.id), c.id)
        }
    }

    @Synchronized private fun fuera(c: Cliente) {
        val s = salas[c.sala] ?: return
        if (s.jugadores.remove(c.id) == null) return
        if (s.jugadores.isEmpty()) { salas.remove(s.cod); return }
        todos(s, obj("t" to "sale", "id" to c.id))
        if (s.host == c.id) { s.host = candidato(s); todos(s, obj("t" to "host", "id" to s.host)) }
    }
}

fun sbui_ui_web_serve(folder: String, port: Long): String = SbServidor.arranca(folder, port.toInt())
