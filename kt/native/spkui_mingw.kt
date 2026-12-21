import kotlinx.cinterop.*
import platform.windows.*

actual val spkui_isWindows = true
actual fun spkui_libName() = "spkui.dll"
actual fun spkui_loadLib(path: String): COpaquePointer? = LoadLibraryA(path)
actual fun spkui_symbol(lib: COpaquePointer, name: String): COpaquePointer? =
    GetProcAddress(lib.reinterpret<HINSTANCE__>(), name)
