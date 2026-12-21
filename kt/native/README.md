# kt/native — Kotlin/Native sin JVM (experimental, `spk ktn`)

`spk ktn programa.sb [-o carpeta]` genera un proyecto Gradle (mingwX64 + linuxX64) con:
- `runtime_native.kt` + `native_compat.kt` (+ `actual_*.kt`): el runtime de `kt/runtime.kt` portado (lo genera `gen_runtime.py`).
- `SbUi.kt`: la capa `ui.*` (generada por `gen_ui.py` a partir de `kt/ui_android.kt`; mismo protocolo JS `sbui.*`).
- `spkui.kt`, `spkui_*.kt`, `host_native.kt`: binding de spkui cargado en tiempo de ejecución (spkui.dll / libspkui.so) y anfitrión: la ventana corre en el hilo principal y el programa en un Worker.

No hay en nativo: HTTP/sockets, `ui.web`/`ui.js`/`ui.web_serve`. La biblioteca spkui debe estar junto al exe o en `SPKUI_DLL`.
