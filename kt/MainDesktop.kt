// Main.kt — plantilla para `#@kt compose`: ventana de Compose en el PC, con el mismo SbUi.kt que en Android.
package app.spork

import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState

fun main(args: Array<String>) {
    Thread { sbMain(args); SbUi.commit() }.apply { isDaemon = true }.start()
    // la ventana se crea cuando el programa ya ha dicho su tamaño (o tras 2 s si no llama a `window`)
    val limit = System.currentTimeMillis() + 2000
    while (!SbUi.sized && System.currentTimeMillis() < limit) Thread.sleep(10)
    application {
        // se deja sitio para la barra de título
        val state = rememberWindowState(size = DpSize((SbUi.winW + 16).toInt().dp, (SbUi.winH + 40).toInt().dp))
        Window(onCloseRequest = ::exitApplication, state = state, title = SbUi.title) { SbScreen() }
    }
}
