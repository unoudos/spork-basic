// MainActivity.kt — plantilla para `#@kt-and compose`: la ventana la pinta Jetpack Compose (SbUi.kt) y el programa (sbMain) corre en un hilo.
package app.spork

import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.compose.setContent

class MainActivity : ComponentActivity() {
    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        SbDevice.install(this)
        // en segundo plano, «atrás» no cierra: el programa sigue
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                if (SbOs.inBackground) { moveTaskToBack(true); return }
                isEnabled = false
                onBackPressedDispatcher.onBackPressed()
                isEnabled = true
            }
        })
        sb_hook = { t -> Log.i("spork", t.trimEnd('\n')) }
        setContent { SbScreen() }
        // Android puede recrear la Activity: el programa solo se arranca una vez
        if (!SbUi.started) {
            SbUi.started = true
            Thread { sbMain(); SbUi.commit() }.start()
        }
    }

    override fun onPause() { SbUi.paused = true; super.onPause() }
    override fun onResume() { super.onResume(); SbUi.paused = false }
}
