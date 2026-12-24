import kotlinx.cinterop.*
import platform.posix.*

actual fun sb_std(err: Boolean): CPointer<FILE>? = if (err) stderr else stdout
actual fun sb_sleep_ms(ms: Long) { usleep((ms * 1000).convert()) }
actual fun sb_mkdir(p: String): Int = mkdir(p, 0x1FFu.convert())
actual fun sb_chdir(p: String): Int = chdir(p)
// iOS no deja lanzar otros programas
actual fun sb_popen(cmd: String): CPointer<FILE>? = null
actual fun sb_pclose(f: CPointer<FILE>): Int = -1
actual fun sb_system_code(r: Int): Long = -1L
actual fun sb_system(c: String): Long = -1L
actual fun sb_setenv(k: String, v: String) { setenv(k, v, 1) }
