import kotlinx.cinterop.*
import platform.posix.*

actual fun sb_std(err: Boolean): CPointer<FILE>? = if (err) stderr else stdout
actual fun sb_sleep_ms(ms: Long) { usleep((ms * 1000).convert()) }
actual fun sb_mkdir(p: String): Int = mkdir(p, 0x1FFu)
actual fun sb_chdir(p: String): Int = chdir(p)
actual fun sb_popen(cmd: String): CPointer<FILE>? = popen(cmd, "r")
actual fun sb_pclose(f: CPointer<FILE>): Int = pclose(f)
actual fun sb_system_code(r: Int): Long = if (r == -1) -1L else ((r shr 8) and 0xff).toLong()
actual fun sb_setenv(k: String, v: String) { setenv(k, v, 1) }
