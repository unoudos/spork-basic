// MainActivity.kt — plantilla para `#@kt-and` con ventana: la ventana es de spkui (libspkui.so), no un WebView propio.
// spkui sirve la página y los assets en http://127.0.0.1:PUERTO/ (fetch sin CORS); el programa (sbMain) corre en Kotlin.
package app.spork

import android.annotation.SuppressLint
import android.content.pm.ActivityInfo
import android.os.Bundle
import android.system.Os
import android.util.Log
import android.view.View
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import java.io.File

// lo que antes inyectaba el WebViewClient va ahora dentro de cada página
private const val SPORK_SCRIPT = "<script>window.spork=window.spork||{send:function(n,d){SporkBridge.web(String(n),JSON.stringify(d===undefined?null:d))}};addEventListener('load',function(){SporkBridge.loaded(location.href)});</script>"

class MainActivity : WryActivity() {
    private var wv: WebView? = null
    private var started = false

    // Puente JS -> Kotlin: el estado (clics, textos, teclas, ratón) vive en SbUi
    inner class SporkBridge {
        @JavascriptInterface fun key(k: String, d: Int) = SbUi.onKey(k, d == 1)
        @JavascriptInterface fun mouse(x: Double, y: Double) = SbUi.onMouse(x, y)
        @JavascriptInterface fun input(id: Int, t: String) = SbUi.onInput(id.toLong(), t)
        @JavascriptInterface fun click(id: Int) = SbUi.onClick(id.toLong())
        @JavascriptInterface fun ready() = SbUi.onReady()
        @JavascriptInterface fun web(n: String, d: String) = SbUi.onWeb(n, d)
        @JavascriptInterface fun loaded(url: String) = runOnUiThread { pageLoaded(url) }
    }

    override fun onCreate(b: Bundle?) {
        prepare()                       // antes de super: ahí arranca spkui
        super.onCreate(b)
        SbDevice.install(this)
    }

    // spkui sirve ficheros de una carpeta: se sacan del APK la página y los assets
    private fun prepare() {
        val dir = File(filesDir, "spk")
        dir.deleteRecursively()
        dir.mkdirs()
        if (!assets.list("assets").isNullOrEmpty()) copy("assets", File(dir, "assets"))
        for (f in assets.list("") ?: emptyArray()) if (isHtv(f)) copy(f, File(dir, f))   // las que van junto al .sb
        File(dir, "index.html").writeText(inject(SbUi.page()))
        Os.setenv("SPKUI_DIR", dir.absolutePath, true)
    }

    private fun copy(path: String, to: File) {
        val children = assets.list(path) ?: return
        if (children.isNotEmpty()) {
            to.mkdirs()
            for (c in children) copy("$path/$c", File(to, c))
            return
        }
        try {
            // spkui solo sirve como página los .html: un .htv/.htx se guarda además con esa extensión, sin su cabecera
            if (isHtv(path))
                File(to.path + ".html").writeText(inject(body(assets.open(path).bufferedReader().use { it.readText() })))
            else if (path.endsWith(".html", true) || path.endsWith(".htm", true))
                to.writeText(inject(assets.open(path).bufferedReader().use { it.readText() }))
            else assets.open(path).use { i -> to.outputStream().use { i.copyTo(it) } }
        } catch (e: java.io.IOException) { Log.w("spork", "no puedo copiar $path: ${e.message}") }
    }

    private fun isHtv(p: String) = p.endsWith(".htv", true) || p.endsWith(".htx", true)

    // quita la cabecera `title: …` / `width: …` que puede llevar un .htv, hasta la primera línea vacía
    private fun body(text: String): String {
        val t = text.replace("\r\n", "\n")
        val first = t.substringBefore('\n').trim()
        val end = t.indexOf("\n\n")
        if (first.startsWith("<") || !first.contains(':') || end < 0 || t.substring(0, end).contains('<')) return text
        return t.substring(end + 2)
    }

    private fun inject(html: String): String {
        val at = Regex("<head(\\s[^>]*)?>", RegexOption.IGNORE_CASE).find(html)
            ?: Regex("<!doctype[^>]*>", RegexOption.IGNORE_CASE).find(html)
        val i = if (at == null) 0 else at.range.last + 1
        return html.substring(0, i) + SPORK_SCRIPT + html.substring(i)
    }

    // spkui ya ha creado el WebView y todavía no ha cargado la página
    @SuppressLint("SetJavaScriptEnabled")
    override fun onWebViewCreate(webView: WebView) {
        wv = webView
        webView.settings.javaScriptEnabled = true
        webView.settings.domStorageEnabled = true
        webView.settings.mediaPlaybackRequiresUserGesture = false
        webView.addJavascriptInterface(SporkBridge(), "SporkBridge")
        SbUi.exec = { js -> runOnUiThread { webView.evaluateJavascript(js, null) } }
        SbUi.webFile = { p -> try { applicationContext.assets.open(p) } catch (e: java.io.IOException) { null } }
        SbUi.webOpener = { path, w, h -> runOnUiThread { openPage(path, w > h) } }
        sb_hook = { t -> Log.i("spork", t.trimEnd('\n')) }
        webView.setBackgroundColor(0xFF000000.toInt())
        webView.setOnApplyWindowInsetsListener { v, ins ->
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                val i = ins.getInsets(android.view.WindowInsets.Type.systemBars() or android.view.WindowInsets.Type.displayCutout())
                v.setPadding(i.left, i.top, i.right, i.bottom)
            }
            ins
        }
    }

    private fun pageLoaded(url: String) {
        if (!started) {                 // la primera es la de spkui: de ella sale la dirección del servidor
            started = true
            val u = android.net.Uri.parse(url)
            SbUi.assetBase = "${u.scheme}://${u.authority}/"
            Thread { sbMain() }.start()
        } else if (SbUi.webMode && url.startsWith(SbUi.assetBase) && url != SbUi.assetBase) {
            SbUi.onWebLoaded()
        }
    }

    // una página propia (un juego, por ejemplo): pantalla completa, sin apagarse y apaisada si es más ancha que alta
    private fun openPage(path: String, landscape: Boolean) {
        requestedOrientation = if (path.startsWith("/")) ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED   // generada: como esté el móvil
            else if (landscape) ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE else ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        fullScreen()
        // la página se sirve como https desde el APK: sin esto no puede abrir `ws://` contra un PC de la wifi
        val wv = this.wv ?: return
        wv.settings.mixedContentMode = android.webkit.WebSettings.MIXED_CONTENT_ALWAYS_ALLOW
        wv.requestFocus()                                  // para que lleguen el teclado y el mando
        // una ruta completa es una página generada por el programa: se copia a la carpeta que sirve spkui
        var page = if (isHtv(path)) "$path.html" else path
        if (path.startsWith("/")) {
            val dest = File(filesDir, "spk/generada/" + File(path).name)
            dest.parentFile?.mkdirs()
            dest.writeText(inject(File(path).readText()))
            page = "generada/" + dest.name
        }
        wv.loadUrl(SbUi.assetBase + android.net.Uri.encode(page, "/"))
    }

    @Suppress("DEPRECATION")
    private fun fullScreen() {
        wv?.setOnApplyWindowInsetsListener(null)
        wv?.setPadding(0, 0, 0, 0)
        window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or View.SYSTEM_UI_FLAG_FULLSCREEN or
            View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
            View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        if (android.os.Build.VERSION.SDK_INT >= 28)
            window.attributes = window.attributes.apply { layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES }
    }
    override fun onWindowFocusChanged(focus: Boolean) { super.onWindowFocusChanged(focus); if (focus && SbUi.webMode) fullScreen() }

    // en segundo plano, «atrás» no cierra: el programa sigue
    @Deprecated("Deprecated in Java")
    @Suppress("DEPRECATION")
    override fun onBackPressed() { if (SbOs.inBackground) moveTaskToBack(true) else super.onBackPressed() }

    override fun onPause() { SbUi.paused = true; wv?.onPause(); super.onPause() }
    override fun onResume() { super.onResume(); wv?.onResume(); SbUi.paused = false }
}
