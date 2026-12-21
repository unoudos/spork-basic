import kotlinx.cinterop.*
import platform.posix.*
import platform.windows.Sleep

actual fun sb_std(err: Boolean): CPointer<FILE>? = if (err) stderr else stdout
actual fun sb_sleep_ms(ms: Long) { Sleep(ms.toUInt()) }
actual fun sb_mkdir(p: String): Int = mkdir(p)
actual fun sb_chdir(p: String): Int = chdir(p)
actual fun sb_popen(cmd: String): CPointer<FILE>? = _popen(cmd, "r")
actual fun sb_pclose(f: CPointer<FILE>): Int = _pclose(f)
actual fun sb_system_code(r: Int): Long = r.toLong()
actual fun sb_setenv(k: String, v: String) { _putenv_s(k, v) }
