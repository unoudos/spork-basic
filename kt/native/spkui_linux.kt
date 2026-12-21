import kotlinx.cinterop.*
import platform.posix.*

actual val spkui_isWindows = false
actual fun spkui_libName() = "libspkui.so"
actual fun spkui_loadLib(path: String): COpaquePointer? = dlopen(path, RTLD_NOW)
actual fun spkui_symbol(lib: COpaquePointer, name: String): COpaquePointer? = dlsym(lib, name)
