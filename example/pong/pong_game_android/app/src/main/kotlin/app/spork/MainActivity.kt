// MainActivity.kt — plantilla para `#@kt-and` con ventana: Kotlin controla el WebView, el programa (sbMain) corre en un hilo.
// Añade al proyecto Android: este fichero + el .kt generado. assets/ del proyecto se sirve en https://appassets.androidplatform.net/assets/
// (dependencia gradle: androidx.webkit:webkit para WebViewAssetLoader).
package app.spork

import android.annotation.SuppressLint
import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.WebViewAssetLoader

class MainActivity : Activity() {
    private lateinit var wv: WebView

    // Puente JS -> Kotlin: el estado (clics, textos, teclas, ratón) vive en SbUi
    inner class SporkBridge {
        @JavascriptInterface fun key(k: String, d: Int) = SbUi.onKey(k, d == 1)
        @JavascriptInterface fun mouse(x: Double, y: Double) = SbUi.onMouse(x, y)
        @JavascriptInterface fun input(id: Int, t: String) = SbUi.onInput(id.toLong(), t)
        @JavascriptInterface fun click(id: Int) = SbUi.onClick(id.toLong())
        @JavascriptInterface fun ready() = SbUi.onReady()
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        wv = WebView(this)
        wv.settings.javaScriptEnabled = true
        wv.settings.domStorageEnabled = true
        wv.settings.mediaPlaybackRequiresUserGesture = false
        val loader = WebViewAssetLoader.Builder().addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this)).build()
        wv.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(v: WebView, r: WebResourceRequest): WebResourceResponse? = loader.shouldInterceptRequest(r.url)
        }
        wv.addJavascriptInterface(SporkBridge(), "SporkBridge")
        SbUi.exec = { js -> runOnUiThread { wv.evaluateJavascript(js, null) } }
        sb_hook = { t -> Log.i("spork", t.trimEnd('\n')) }
        // Android 15 dibuja bajo las barras del sistema: se deja el margen para que no tapen el juego
        wv.setBackgroundColor(0xFF000000.toInt())
        wv.setOnApplyWindowInsetsListener { v, ins ->
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                val i = ins.getInsets(android.view.WindowInsets.Type.systemBars() or android.view.WindowInsets.Type.displayCutout())
                v.setPadding(i.left, i.top, i.right, i.bottom)
            }
            ins
        }
        setContentView(wv)
        wv.loadDataWithBaseURL("https://appassets.androidplatform.net/", SbUi.page(), "text/html", "utf-8", null)
        Thread { sbMain() }.start()
    }

    override fun onPause() { SbUi.paused = true; wv.onPause(); super.onPause() }
    override fun onResume() { super.onResume(); wv.onResume(); SbUi.paused = false }

    override fun onBackPressed() { if (wv.canGoBack()) wv.goBack() else super.onBackPressed() }
}
