// ---- compatibilidad Kotlin/Native para el runtime de spk (sustituye lo que en JVM venía de java.*) ----
import kotlinx.cinterop.*
import platform.posix.*

// --- Math / System / Character mínimos con los nombres de Java para no tocar el runtime ---
object Math {
    fun floor(x: Double) = kotlin.math.floor(x)
    fun abs(x: Double) = kotlin.math.abs(x)
    fun max(a: Long, b: Long) = kotlin.math.max(a, b)
    fun rint(x: Double) = kotlin.math.round(x)   // redondeo a par, como Math.rint
}
object System {
    fun arraycopy(s: DoubleArray, sp: Int, d: DoubleArray, dp: Int, n: Int) { s.copyInto(d, dp, sp, sp + n) }
    fun arraycopy(s: LongArray, sp: Int, d: LongArray, dp: Int, n: Int) { s.copyInto(d, dp, sp, sp + n) }
}
object Character {
    fun isLowSurrogate(c: Char) = c.isLowSurrogate()
    fun toChars(cp: Int): CharArray = if (cp < 0x10000) charArrayOf(cp.toChar()) else { val v = cp - 0x10000; charArrayOf((0xD800 + (v shr 10)).toChar(), (0xDC00 + (v and 0x3FF)).toChar()) }
}

// --- puntos de código (UTF-16 → Unicode) ---
fun String.codePointCount(b: Int, e: Int): Int { var n = 0; var i = b; while (i < e) { i += if (this[i].isHighSurrogate() && i + 1 < e && this[i + 1].isLowSurrogate()) 2 else 1; n++ }; return n }
fun String.offsetByCodePoints(idx: Int, n: Int): Int { var i = idx; var k = n; while (k > 0 && i < length) { i += if (this[i].isHighSurrogate() && i + 1 < length && this[i + 1].isLowSurrogate()) 2 else 1; k-- }; return i }
fun String.codePointAt(i: Int): Int { val c = this[i]; return if (c.isHighSurrogate() && i + 1 < length && this[i + 1].isLowSurrogate()) 0x10000 + ((c.code - 0xD800) shl 10) + (this[i + 1].code - 0xDC00) else c.code }
fun StringBuilder.appendCodePoint(cp: Int): StringBuilder { for (c in Character.toChars(cp)) append(c); return this }
fun String(cs: CharArray): String = cs.concatToString()

// --- String.format mínimo: %d %x %X %s %f con banderas 0, ancho y precisión; %% ---
fun String.format(vararg a: Any?): String {
    val o = StringBuilder(); var i = 0; var k = 0
    while (i < length) {
        val c = this[i]
        if (c != '%') { o.append(c); i++; continue }
        i++; if (i >= length) break
        if (this[i] == '%') { o.append('%'); i++; continue }
        var zero = false; var width = 0; var prec = -1
        if (this[i] == '0') { zero = true; i++ }
        while (i < length && this[i].isDigit()) { width = width * 10 + (this[i] - '0'); i++ }
        if (i < length && this[i] == '.') { i++; prec = 0; while (i < length && this[i].isDigit()) { prec = prec * 10 + (this[i] - '0'); i++ } }
        val conv = this[i]; i++
        val v = a.getOrNull(k++)
        var s = when (conv) {
            'd' -> (v as Number).toLong().toString()
            'x' -> (v as Number).toLong().toULong().toString(16)
            'X' -> (v as Number).toLong().toULong().toString(16).uppercase()
            'f' -> sb_fixed((v as Number).toDouble(), if (prec < 0) 6 else prec)
            else -> v.toString()
        }
        if (s.length < width) { val neg = zero && s.startsWith("-"); val body = if (neg) s.substring(1) else s; s = (if (neg) "-" else "") + (if (zero) "0" else " ").repeat(width - s.length) + body }
        o.append(s)
    }
    return o.toString()
}

// --- números: decimal exacto con la C (igual que BigDecimal.setScale(HALF_EVEN) para valores representables) ---
fun sb_fixed(x: Double, d: Int): String = memScoped {
    val buf = allocArray<ByteVar>(400)
    snprintf(buf, 400.convert(), "%.*f", d, x)
    buf.toKString()
}
/** BigDecimal(texto).toPlainString() para el texto de Double.toString ("1.0E-5" -> "0.000010"). */
fun sb_plain(s: String): String {
    var neg = false; var t = s
    if (t.startsWith("-")) { neg = true; t = t.substring(1) }
    val ei = t.indexOfFirst { it == 'E' || it == 'e' }
    val exp = if (ei >= 0) t.substring(ei + 1).toInt() else 0
    val m = if (ei >= 0) t.substring(0, ei) else t
    val dot = m.indexOf('.')
    val frac = if (dot >= 0) m.length - dot - 1 else 0
    val digits = m.replace(".", "").trimStart('0').ifEmpty { "0" }
    val scale = frac - exp
    val r = if (scale <= 0) digits + "0".repeat(-scale)
    else if (digits.length > scale) digits.substring(0, digits.length - scale) + "." + digits.substring(digits.length - scale)
    else "0." + "0".repeat(scale - digits.length) + digits
    return (if (neg) "-" else "") + r
}
/** Redondea a 15 cifras significativas sobre el valor binario exacto (= BigDecimal(f).round(MathContext(15, HALF_EVEN))). */
fun sb_round15(f: Double): Double = memScoped {
    val buf = allocArray<ByteVar>(64)
    snprintf(buf, 64.convert(), "%.14e", f)
    buf.toKString().toDouble()
}

// --- bytes/archivos con la C ---
fun sb_wr(p: String, bytes: ByteArray, append: Boolean = false) {
    val f = fopen(p, if (append) "ab" else "wb") ?: throw sb_errno("escribir", p)
    if (bytes.isNotEmpty()) bytes.usePinned { fwrite(it.addressOf(0), 1.convert(), bytes.size.convert(), f) }
    fclose(f)
}
fun sb_errno(what: String, p: String): SbError {
    val why = when (errno) { ENOENT -> "no existe"; EACCES, EPERM -> "permiso denegado"; EEXIST -> "ya existe"; else -> strerror(errno)?.toKString() ?: "error" }
    return SbError("no puedo $what '$p': $why")
}
fun sb_rd(p: String): ByteArray {
    val f = fopen(p, "rb") ?: throw sb_errno("leer", p)
    try {
        fseek(f, 0, SEEK_END); val n = ftell(f).toInt(); fseek(f, 0, SEEK_SET)
        if (n < 0) throw SbError("no puedo leer '$p': error")
        val b = ByteArray(n); if (n > 0) { val r = b.usePinned { fread(it.addressOf(0), 1.convert(), n.convert(), f) }.toInt(); if (r != n) throw SbError("no puedo leer '$p': error") }
        return b
    } finally { fclose(f) }
}
fun sb_isdir(p: String): Boolean { val d = opendir(p) ?: return false; closedir(d); return true }
fun sb_exists(p: String): Boolean { val f = fopen(p, "rb"); if (f != null) { fclose(f); return true }; return sb_isdir(p) }
fun sb_listdir(p: String): MutableList<String> {
    val d = opendir(p) ?: throw sb_errno("listar", p)
    val r = ArrayList<String>()
    while (true) { val e = readdir(d) ?: break; val n = e.pointed.d_name.toKString(); if (n != "." && n != "..") r.add(n) }
    closedir(d); r.sort(); return r
}
fun sb_readbytes(p: String, start: Long, n: Long): List<Long> {
    val all = sb_rd(p); if (start >= all.size) return ArrayList()
    val e = kotlin.math.min(all.size.toLong(), start + n).toInt()
    val r = SbLA(e - start.toInt()); for (i in start.toInt() until e) r.addL((all[i].toInt() and 0xff).toLong()); return r
}
fun sb_readall(f: CPointer<FILE>): String {
    val o = StringBuilder(); val buf = ByteArray(4096)
    while (true) { val n = buf.usePinned { fread(it.addressOf(0), 1.convert(), 4096.convert(), f) }.toInt(); if (n <= 0) break; o.append(buf.decodeToString(0, n)) }
    return o.toString()
}

// --- tiempo ---
class SbDT(val year: Int, val monthValue: Int, val dayOfMonth: Int, val hour: Int, val minute: Int, val second: Int, val dayOfYear: Int, val dow: Int)
fun sb_days(y: Int, m: Int, d: Int): Long { val yy = if (m <= 2) y - 1 else y; val era = (if (yy >= 0) yy else yy - 399) / 400; val yoe = yy - era * 400; val doy = (153 * (m + (if (m > 2) -3 else 9)) + 2) / 5 + d - 1; val doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; return era.toLong() * 146097 + doe - 719468 }
fun sb_leap(y: Int) = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
fun sb_dim(y: Int, m: Int) = when (m) { 2 -> if (sb_leap(y)) 29 else 28; 4, 6, 9, 11 -> 30; else -> 31 }
fun sb_utc(t: Long): SbDT {
    val days = Math.floorDivL(t, 86400L); val sod = (t - days * 86400L).toInt()
    val z = days + 719468; val era = (if (z >= 0) z else z - 146096) / 146097; val doe = (z - era * 146097).toInt()
    val yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; var y = yoe + era.toInt() * 400
    val doy = doe - (365 * yoe + yoe / 4 - yoe / 100); val mp = (5 * doy + 2) / 153; val d = doy - (153 * mp + 2) / 5 + 1; val m = if (mp < 10) mp + 3 else mp - 9
    if (m <= 2) y++
    val yday = (days - sb_days(y, 1, 1)).toInt() + 1
    val dow = (((days + 3) % 7 + 7) % 7).toInt() + 1   // 1970-01-01 fue jueves (4)
    return SbDT(y, m, d, sod / 3600, sod % 3600 / 60, sod % 60, yday, dow)
}
fun Math.floorDivL(a: Long, b: Long): Long { var q = a / b; if ((a % b != 0L) && ((a < 0) != (b < 0))) q--; return q }
fun sb_local(t: Long): SbDT = memScoped {
    val tt = alloc<time_tVar>(); tt.value = t.convert()
    val tm = localtime(tt.ptr)?.pointed ?: return@memScoped sb_utc(t)
    SbDT(tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec, tm.tm_yday + 1, if (tm.tm_wday == 0) 7 else tm.tm_wday)
}
fun sb_mklocal(y: Int, mo: Int, d: Int, h: Int, mi: Int, s: Int): Long = memScoped {
    val tm = alloc<tm>(); tm.tm_year = y - 1900; tm.tm_mon = mo - 1; tm.tm_mday = d; tm.tm_hour = h; tm.tm_min = mi; tm.tm_sec = s; tm.tm_isdst = -1
    mktime(tm.ptr).toLong()
}
val sb_dayNames = listOf("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday")
val sb_monNames = listOf("January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December")

// --- salida ---
class SbPS(val err: Boolean) {
    private val buf = StringBuilder()
    fun print(s: String) { buf.append(s); if (err || buf.length > 65536) flush() }
    fun print(c: Char) { buf.append(c) }
    fun println(s: String) { buf.append(s).append('\n'); if (err) flush() }
    fun flush() {
        if (buf.isEmpty()) return
        val b = buf.toString().encodeToByteArray(); buf.clear()
        b.usePinned { fwrite(it.addressOf(0), 1.convert(), b.size.convert(), sb_std(err)) }
        fflush(sb_std(err))
    }
}

// --- lo que cambia según el sistema (actual en linuxX64Main / mingwX64Main) ---
expect fun sb_std(err: Boolean): CPointer<FILE>?
expect fun sb_sleep_ms(ms: Long)
expect fun sb_mkdir(p: String): Int
expect fun sb_chdir(p: String): Int
expect fun sb_popen(cmd: String): CPointer<FILE>?
expect fun sb_pclose(f: CPointer<FILE>): Int
expect fun sb_system_code(r: Int): Long
expect fun sb_setenv(k: String, v: String)
expect fun sb_system(c: String): Long
