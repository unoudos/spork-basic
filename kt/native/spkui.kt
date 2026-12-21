import kotlinx.cinterop.*

/**
 * spkui — ventanas de escritorio con HTML/CSS/JS desde Kotlin/Native (WebView del sistema, sin JVM ni Electron).
 *
 * ```
 * Spkui.onMessage { name, data -> Spkui.eval("document.title = 'recibido'") }
 * Spkui.run("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>", "Demo", 400, 300)
 * ```
 *
 * `run` bloquea hasta que se cierra la ventana y debe llamarse desde el hilo principal. Desde la página,
 * `spkui_emit(nombre, datos)` llega al manejador de [onMessage] (datos = JSON como texto).
 * La librería (spkui.dll / libspkui.so) se carga en tiempo de ejecución: no hace falta el .lib para compilar.
 */
object Spkui {
    const val DEVTOOLS = 1
    const val FRAMELESS = 2
    const val ALWAYS_ON_TOP = 4
    const val NO_DMABUF = 8

    private class Api(
        val version: CPointer<CFunction<() -> CPointer<ByteVar>?>>,
        val setCallback: CPointer<CFunction<(MsgCb?, COpaquePointer?) -> Unit>>,
        val eval: CPointer<CFunction<(CPointer<ByteVar>?) -> Int>>,
        val close: CPointer<CFunction<() -> Int>>,
        val run: CPointer<CFunction<(CPointer<ByteVar>?, CPointer<ByteVar>?, UInt, UInt, CPointer<ByteVar>?, UInt) -> Int>>,
    )

    private var api: Api? = null
    var handler: ((String, String) -> Unit)? = null

    /** Busca la librería: SPKUI_DLL, junto al programa, ./lib, ../target/release (desarrollo) o C:\spork (Windows). */
    fun find(): String {
        val name = spkui_libName()
        val cands = mutableListOf<String>()
        platform.posix.getenv("SPKUI_DLL")?.toKString()?.takeIf { it.isNotEmpty() }?.let { cands += it }
        for (d in listOf(".", "lib", "..", "../target/release", "../../target/release")) cands += "$d/$name"
        if (spkui_isWindows) { cands += "C:\\spork\\$name"; cands += "C:\\spork_studio\\$name" }
        for (c in cands) if (spkui_fileExists(c)) return c
        return name   // sin ruta: que lo resuelva el sistema (PATH / LD_LIBRARY_PATH)
    }

    private fun api(): Api {
        api?.let { return it }
        val path = find()
        val lib = spkui_loadLib(path) ?: error("No pude cargar $path; define SPKUI_DLL=ruta de la librería")
        fun <T : CFunction<*>> sym(n: String): CPointer<T> =
            spkui_symbol(lib, n)?.reinterpret() ?: error("A $path le falta la función $n")
        return Api(sym("spkui_version"), sym("spkui_set_message_callback"), sym("spkui_eval"), sym("spkui_close"), sym("spkui_run_html"))
            .also { api = it }
    }

    fun version(): String = api().version.invoke()?.toKString() ?: ""

    /** Registra (o quita, con null) el manejador de los `spkui_emit(nombre, datos)` de la página. */
    fun onMessage(h: ((name: String, data: String) -> Unit)?) {
        val a = api()
        handler = h
        a.setCallback.invoke(if (h == null) null else staticCFunction(::spkui_dispatch), null)
    }

    /** Ejecuta JS en la página; seguro desde cualquier hilo. Devuelve 0 si salió bien. */
    fun eval(js: String): Int = memScoped { api().eval.invoke(js.cstr.ptr) }

    /** Pide cerrar la ventana (hace volver a [run]). */
    fun close(): Int = api().close.invoke()

    /** Abre la ventana y NO vuelve hasta que se cierra. */
    fun run(html: String, title: String, width: Int, height: Int, baseDir: String = ".", flags: Int = 0): Int = memScoped {
        api().run.invoke(html.cstr.ptr, title.cstr.ptr, width.toUInt(), height.toUInt(), baseDir.cstr.ptr, flags.toUInt())
    }
}

private typealias MsgCb = CPointer<CFunction<(CPointer<ByteVar>?, CPointer<ByteVar>?, COpaquePointer?) -> Unit>>

private fun spkui_dispatch(name: CPointer<ByteVar>?, data: CPointer<ByteVar>?, user: COpaquePointer?) {
    Spkui.handler?.invoke(name?.toKString() ?: "", data?.toKString() ?: "")
}

private fun spkui_fileExists(path: String): Boolean {
    val f = platform.posix.fopen(path, "rb") ?: return false
    platform.posix.fclose(f)
    return true
}

// --- lo que cambia según el sistema (actual en mingwX64Main / linuxX64Main) ---
expect val spkui_isWindows: Boolean
expect fun spkui_libName(): String
expect fun spkui_loadLib(path: String): COpaquePointer?
expect fun spkui_symbol(lib: COpaquePointer, name: String): COpaquePointer?
