// ---- runtime de spk para Kotlin (lo añade `spk kt`; no lo edites en el archivo generado) ----
import kotlin.math.*

class SbError(msg: String, val noLine: Boolean = false) : Exception(msg)
var sb_line = 0
interface SbStruct { fun sbShow(): String; fun sbCopy(): SbStruct; fun sbFields(): List<Pair<String, Any?>> }
class SbExit(val code: Int) : Throwable()

val sb_out = java.io.PrintStream(java.io.BufferedOutputStream(java.io.FileOutputStream(java.io.FileDescriptor.out), 1 shl 16), false, "UTF-8")
val sb_err = java.io.PrintStream(java.io.FileOutputStream(java.io.FileDescriptor.err), true, "UTF-8")
/** Salida alternativa (Android: logcat o un TextView). Si está asignada, print y los errores van aquí en vez de a la consola. */
var sb_hook: ((String) -> Unit)? = null
fun sb_errln(t: String) { val h = sb_hook; if (h != null) h(t + "\n") else sb_err.println(t) }
fun sb_flush() { sb_out.flush() }
fun sb_unsupported(what: String): Nothing = throw SbError("'$what' no está disponible en el destino Kotlin")

fun sb_fmt(f: Double): String {
    if (f.isNaN()) return "NaN"
    if (f.isInfinite()) return if (f > 0) "inf" else "-inf"
    val r = java.math.BigDecimal(f).round(java.math.MathContext(15, java.math.RoundingMode.HALF_EVEN)).toDouble()
    if (r == Math.rint(r) && abs(r) < 1e15) return (if (r == 0.0 && 1.0 / r < 0) "-0" else r.toLong().toString()) + ".0"
    return java.math.BigDecimal(java.lang.Double.toString(r)).toPlainString()
}
fun sb_show(v: Any?, top: Boolean = false): String = when (v) {
    null -> ""
    is Long -> v.toString()
    is Double -> sb_fmt(v)
    is Boolean -> v.toString()
    is String -> if (top) v else "\"" + v + "\""
    is List<*> -> v.joinToString(", ", "[", "]") { sb_show(it) }
    is Map<*, *> -> v.entries.joinToString(", ", "{", "}") { sb_show(it.key) + ": " + sb_show(it.value) }
    is SbJ -> sb_jtext(v)
    is SbStruct -> v.sbShow()
    is Function<*> -> "<fn>"
    else -> v.toString()
}
fun sb_str(v: Any?): String = sb_show(v, true)
fun sb_print(vararg a: Any?) { val t = a.joinToString(" ") { sb_show(it, true) }; val h = sb_hook; if (h != null) h(t + "\n") else { sb_out.print(t); sb_out.print('\n') } }

@Suppress("UNCHECKED_CAST")
fun <T> sb_cp(x: T): T = when (x) {
    is SbStruct -> x.sbCopy() as T
    is SbDA -> x.copy() as T
    is SbLA -> x.copy() as T
    is List<*> -> { val n = ArrayList<Any?>(x.size); for (e in x) n.add(sb_cp(e)); n as T }
    is Map<*, *> -> { val n = LinkedHashMap<Any?, Any?>(); for ((k, v) in x) n[k] = sb_cp(v); n as T }
    else -> x
}

fun sb_add(a: Long, b: Long): Long { val r = a + b; if (((a xor r) and (b xor r)) < 0) throw SbError("desbordamiento de int"); return r }
fun sb_add(a: Double, b: Double): Double = a + b
fun sb_add(a: String, b: String): String = a + b
fun sb_sub(a: Long, b: Long): Long { val r = a - b; if (((a xor b) and (a xor r)) < 0) throw SbError("desbordamiento de int"); return r }
fun sb_sub(a: Double, b: Double): Double = a - b
fun sb_mul(a: Long, b: Long): Long { try { return Math.multiplyExact(a, b) } catch (e: ArithmeticException) { throw SbError("desbordamiento de int") } }
fun sb_mul(a: Double, b: Double): Double = a * b
fun sb_div(a: Long, b: Long): Long { if (b == 0L) throw SbError("división por cero"); if (a == Long.MIN_VALUE && b == -1L) throw SbError("desbordamiento de int"); return a / b }
fun sb_div(a: Double, b: Double): Double = a / b
fun sb_rem(a: Long, b: Long): Long { if (b == 0L) throw SbError("división por cero"); if (b == -1L) { if (a == Long.MIN_VALUE) throw SbError("desbordamiento de int"); return 0L }; return a % b }
fun sb_neg(a: Long): Long { if (a == Long.MIN_VALUE) throw SbError("desbordamiento de int", true); return -a }
fun sb_neg(a: Double): Double = -a

fun sb_len(s: String): Long = s.codePointCount(0, s.length).toLong()
fun sb_len(a: List<*>): Long = a.size.toLong()
fun sb_len(m: Map<*, *>): Long = m.size.toLong()

@JvmName("sb_idx_d") fun sb_idx(a: List<Double>, i: Long): Double { if (a is SbDA) { if (i < 0 || i >= a.n) throw SbError("índice $i fuera de rango (len ${a.n})"); return a.a[i.toInt()] }; if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); return a[i.toInt()] }
@JvmName("sb_idx_l") fun sb_idx(a: List<Long>, i: Long): Long { if (a is SbLA) { if (i < 0 || i >= a.n) throw SbError("índice $i fuera de rango (len ${a.n})"); return a.a[i.toInt()] }; if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); return a[i.toInt()] }
fun <T> sb_idx(a: List<T>, i: Long): T { if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); return a[i.toInt()] }
@Suppress("UNCHECKED_CAST")
fun <K, V> sb_idx(m: Map<K, V>, k: K): V { val v = m[k]; if (v == null && !m.containsKey(k)) throw SbError("la clave ${sb_show(k)} no existe en el diccionario"); return v as V }
fun sb_idx(s: String, i: Long): String {
    val n = s.codePointCount(0, s.length)
    if (i < 0 || i >= n) throw SbError("índice $i fuera de rango (len $n)")
    val a = s.offsetByCodePoints(0, i.toInt()); return s.substring(a, s.offsetByCodePoints(a, 1))
}
@JvmName("sb_set_d") fun sb_set(a: MutableList<Double>, i: Long, v: Double) { if (a is SbDA) { if (i < 0 || i >= a.n) throw SbError("índice $i fuera de rango (len ${a.n})"); a.a[i.toInt()] = v; return }; if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); a[i.toInt()] = v }
@JvmName("sb_set_l") fun sb_set(a: MutableList<Long>, i: Long, v: Long) { if (a is SbLA) { if (i < 0 || i >= a.n) throw SbError("índice $i fuera de rango (len ${a.n})"); a.a[i.toInt()] = v; return }; if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); a[i.toInt()] = v }
fun <T> sb_set(a: MutableList<T>, i: Long, v: T) { if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); a[i.toInt()] = v }
fun <K, V> sb_set(m: MutableMap<K, V>, k: K, v: V) { m[k] = v }

fun <T> sb_iter(a: List<T>): List<T> = ArrayList(a)
@JvmName("sb_iterd") fun sb_iterd(a: List<Double>): DoubleArray = if (a is SbDA) a.a.copyOf(a.n) else a.toDoubleArray()
@JvmName("sb_iterl") fun sb_iterl(a: List<Long>): LongArray = if (a is SbLA) a.a.copyOf(a.n) else a.toLongArray()
fun <K, V> sb_iter(m: Map<K, V>): List<K> = ArrayList(m.keys)
fun sb_iter(s: String): List<String> { val r = ArrayList<String>(); var i = 0; while (i < s.length) { val j = s.offsetByCodePoints(i, 1); r.add(s.substring(i, j)); i = j }; return r }

@JvmName("sb_push_d") fun sb_push(a: List<Double>, x: Double): MutableList<Double> { val n = SbDA(a.size + 1); n.addAll(a); n.addD(x); return n }
@JvmName("sb_push_l") fun sb_push(a: List<Long>, x: Long): MutableList<Long> { val n = SbLA(a.size + 1); n.addAll(a); n.addL(x); return n }
fun <T> sb_app(a: MutableList<T>, x: T) { a.add(x) }
@JvmName("sb_app_d") fun sb_app(a: MutableList<Double>, x: Double) { if (a is SbDA) a.addD(x) else a.add(x) }
@JvmName("sb_app_l") fun sb_app(a: MutableList<Long>, x: Long) { if (a is SbLA) a.addL(x) else a.add(x) }
fun <T> sb_push(a: List<T>, x: T): MutableList<T> { val n = ArrayList<T>(a.size + 1); n.addAll(a); n.add(x); return n }
fun <K, V> sb_has(m: Map<K, V>, k: K): Boolean = m.containsKey(k)
fun <K, V> sb_keys(m: Map<K, V>): MutableList<K> = ArrayList(m.keys)
fun <K, V> sb_values(m: Map<K, V>): MutableList<V> = ArrayList(m.values)
fun <K, V> sb_remove(m: Map<K, V>, k: K): MutableMap<K, V> { val n = LinkedHashMap(m); n.remove(k); return n }
fun <K, V> sb_get(m: Map<K, V>, k: K, d: V): V = if (m.containsKey(k)) m[k] as V else d

fun sb_substr(s: String, st: Long, n: Long): String {
    val total = s.codePointCount(0, s.length).toLong()
    val a = min(max(st, 0L), total); val e = min(a + max(n, 0L), total)
    val i0 = s.offsetByCodePoints(0, a.toInt()); return s.substring(i0, s.offsetByCodePoints(i0, (e - a).toInt()))
}
fun sb_upper(s: String) = s.uppercase()
fun sb_lower(s: String) = s.lowercase()
fun sb_trim(s: String) = s.trim()
fun sb_find(s: String, sub: String): Long { val i = s.indexOf(sub); return if (i < 0) -1L else s.codePointCount(0, i).toLong() }
fun sb_contains(s: String, sub: String) = s.contains(sub)
fun sb_starts_with(s: String, p: String) = s.startsWith(p)
fun sb_ends_with(s: String, p: String) = s.endsWith(p)
fun sb_replace(s: String, f: String, t: String) = if (f.isEmpty()) s else s.replace(f, t)
fun sb_split(s: String, sep: String): MutableList<String> = if (sep.isEmpty()) ArrayList(sb_iter(s)) else ArrayList(s.split(sep))
fun sb_join(a: List<String>, sep: String): String = a.joinToString(sep)
fun sb_repeat(s: String, n: Long): String {
    if (n < 0) throw SbError("repeat: el número de veces no puede ser negativo")
    if (s.toByteArray().size.toLong() * n > 1_000_000_000L) throw SbError("repeat: resultado demasiado grande")
    return s.repeat(n.toInt())
}
fun sb_chr(n: Long): String { if (n < 0 || n > 0x10FFFF || (n in 0xD800..0xDFFF)) throw SbError("chr: $n no es un carácter Unicode válido"); return String(Character.toChars(n.toInt())) }
fun sb_ord(s: String): Long { if (s.isEmpty()) throw SbError("ord: el string está vacío"); return s.codePointAt(0).toLong() }

fun sb_int(x: Long): Long = x
fun sb_int(x: Double): Long = x.toLong()
fun sb_int(x: Boolean): Long = if (x) 1L else 0L
fun sb_int(x: String): Long = x.trim().toLongOrNull() ?: throw SbError("'$x' no es un int")
fun sb_float(x: Long): Double = x.toDouble()
fun sb_float(x: Double): Double = x
fun sb_float(x: Boolean): Double = if (x) 1.0 else 0.0
fun sb_float(x: String): Double = x.trim().toDoubleOrNull() ?: throw SbError("'$x' no es un float")
fun sb_sqrt(x: Double): Double = sqrt(x)
fun sb_abs(x: Long): Long = abs(x)
fun sb_abs(x: Double): Double = abs(x)
fun sb_n(x: Long): Double = x.toDouble()
fun sb_n(x: Double): Double = x

val sb_rng = java.util.Random()
fun sb_random(n: Long): Long = if (n <= 0L) 0L else (sb_rng.nextDouble() * n).toLong()
fun sb_input(p: String = ""): String { sb_out.print(p); sb_out.flush(); return readLine() ?: "" }
fun sb_exit(code: Long): Nothing { throw SbExit(code.toInt()) }

fun sb_run(body: () -> Unit) {
    var code = 0
    val t = Thread(null, {
        try { body() }
        catch (e: SbExit) { code = e.code }
        catch (e: SbError) { sb_flush(); sb_errln("Error de ejecución: " + (if (e.noLine) "" else sb_at(sb_line) + ": ") + e.message); code = 1 }
        catch (e: StackOverflowError) { sb_flush(); sb_errln("Error de ejecución: desbordamiento de pila"); code = 1 }
    }, "sb", 256L * 1024 * 1024)
    t.start(); t.join(); sb_flush()
    nat_os_gps_stop(); if (SbOs.inBackground) nat_os_background(false)
    if (code != 0) System.exit(code)
}

// ---- funciones nativas (módulos) ----
fun nat_err_fail(m: String): Nothing = throw SbError(m)
fun nat_math_sqrt(x: Double) = sqrt(x); fun nat_math_abs(x: Double) = abs(x)
fun nat_math_sin(x: Double) = sin(x); fun nat_math_cos(x: Double) = cos(x); fun nat_math_tan(x: Double) = tan(x)
fun nat_math_asin(x: Double) = asin(x); fun nat_math_acos(x: Double) = acos(x); fun nat_math_atan(x: Double) = atan(x)
fun nat_math_sinh(x: Double) = sinh(x); fun nat_math_cosh(x: Double) = cosh(x); fun nat_math_tanh(x: Double) = tanh(x)
fun nat_math_exp(x: Double) = exp(x); fun nat_math_log(x: Double) = ln(x); fun nat_math_log2(x: Double) = log2(x); fun nat_math_log10(x: Double) = log10(x)
fun nat_math_floor(x: Double) = floor(x); fun nat_math_ceil(x: Double) = ceil(x)
fun nat_math_round(x: Double) = if (x.isNaN() || x.isInfinite()) x else (if (x < 0) -floor(-x + 0.5) else floor(x + 0.5))
fun nat_math_trunc(x: Double) = truncate(x); fun nat_math_cbrt(x: Double) = cbrt(x)
fun nat_math_pow(x: Double, y: Double) = x.pow(y); fun nat_math_atan2(y: Double, x: Double) = atan2(y, x)
fun nat_math_min(a: Double, b: Double) = min(a, b); fun nat_math_max(a: Double, b: Double) = max(a, b); fun nat_math_hypot(a: Double, b: Double) = hypot(a, b)

fun sb_pad(s: String, w: Long, c: String, left: Boolean, center: Boolean): String {
    val n = sb_len(s); val pad = w - n; if (pad <= 0 || c.isEmpty()) return s
    val fill = { k: Long -> val cp = c.codePointAt(0); val sbd = StringBuilder(); for (i in 0 until k) sbd.appendCodePoint(cp); sbd.toString() }
    return if (center) fill(pad / 2) + s + fill(pad - pad / 2) else if (left) fill(pad) + s else s + fill(pad)
}
fun nat_text_pad_left(s: String, w: Long, c: String) = sb_pad(s, w, c, true, false)
fun nat_text_pad_right(s: String, w: Long, c: String) = sb_pad(s, w, c, false, false)
fun nat_text_center(s: String, w: Long, c: String) = sb_pad(s, w, c, false, true)
fun nat_text_trim_left(s: String) = s.trimStart(); fun nat_text_trim_right(s: String) = s.trimEnd()
fun nat_text_reverse(s: String): String = sb_iter(s).reversed().joinToString("")
fun nat_text_count(s: String, sub: String): Long { if (sub.isEmpty()) return 0L; var c = 0L; var i = s.indexOf(sub); while (i >= 0) { c++; i = s.indexOf(sub, i + sub.length) }; return c }
fun nat_text_index_of(s: String, sub: String, from: Long): Long {
    val start = s.offsetByCodePoints(0, min(max(from, 0L), sb_len(s)).toInt())
    val i = s.indexOf(sub, start); return if (i < 0) -1L else s.codePointCount(0, i).toLong()
}
fun nat_text_last_index_of(s: String, sub: String): Long { val i = s.lastIndexOf(sub); return if (i < 0) -1L else s.codePointCount(0, i).toLong() }
fun nat_text_lines(s: String): MutableList<String> = ArrayList(s.lines().let { if (it.isNotEmpty() && it.last().isEmpty()) it.dropLast(1) else it }.map { it.removeSuffix("\r") })
fun nat_text_words(s: String): MutableList<String> = ArrayList(s.trim().split(Regex("\\s+")).filter { it.isNotEmpty() })
fun nat_text_capitalize(s: String): String = if (s.isEmpty()) s else sb_iter(s).let { it[0].uppercase() + it.drop(1).joinToString("").lowercase() }
fun nat_text_title(s: String): String = s.split(" ").joinToString(" ") { nat_text_capitalize(it) }
fun nat_text_is_int(s: String) = s.trim().toLongOrNull() != null
fun nat_text_is_float(s: String) = s.trim().toDoubleOrNull()?.let { it.isFinite() } ?: false
fun nat_text_is_blank(s: String) = s.trim().isEmpty()
fun nat_text_is_alpha(s: String) = s.isNotEmpty() && s.all { it.isLetter() }
fun nat_text_is_digit(s: String) = s.isNotEmpty() && s.all { it in '0'..'9' }
fun nat_text_left(s: String, n: Long): String = sb_substr(s, 0, n)
fun nat_text_right(s: String, n: Long): String { val l = sb_len(s); return sb_substr(s, max(l - max(n, 0L), 0L), l) }
fun nat_text_strip_prefix(s: String, p: String) = s.removePrefix(p)
fun nat_text_strip_suffix(s: String, p: String) = s.removeSuffix(p)
fun nat_text_replace_first(s: String, f: String, t: String) = if (f.isEmpty()) s else s.replaceFirst(f, t)
fun nat_text_fixed(x: Double, d: Long): String = java.math.BigDecimal(x).setScale(min(max(d, 0L), 30L).toInt(), java.math.RoundingMode.HALF_EVEN).toPlainString()
fun nat_text_hex(n: Long): String = java.lang.Long.toHexString(n)
fun nat_text_bin(n: Long): String = java.lang.Long.toBinaryString(n)
fun nat_text_from_hex(s: String): Long = s.trim().removePrefix("0x").toLongOrNull(16) ?: throw SbError("'$s' no es un número hexadecimal")
fun nat_text_from_bin(s: String): Long = s.trim().removePrefix("0b").toLongOrNull(2) ?: throw SbError("'$s' no es un número binario")
fun nat_text_format(f: String, args: List<String>): String {
    val sbd = StringBuilder(); var i = 0; var k = 0
    while (i < f.length) {
        val c = f[i]
        if (c == '{' && i + 1 < f.length && f[i + 1] == '{') { sbd.append('{'); i += 2 }
        else if (c == '}' && i + 1 < f.length && f[i + 1] == '}') { sbd.append('}'); i += 2 }
        else if (c == '{' && i + 1 < f.length && f[i + 1] == '}') { if (k >= args.size) throw SbError("text.format: faltan argumentos para los {}"); sbd.append(args[k++]); i += 2 }
        else { sbd.append(c); i++ }
    }
    return sbd.toString()
}

fun nat_os_platform(): String { val n = System.getProperty("os.name").lowercase(); return if (n.contains("win")) "windows" else if (n.contains("mac")) "macos" else "linux" }
fun nat_os_cwd(): String = System.getProperty("user.dir")
val sb_env = HashMap<String, String>()
fun nat_os_env(n: String): String = sb_env[n] ?: System.getenv(n) ?: ""
fun nat_os_has_env(n: String): Boolean = sb_env.containsKey(n) || System.getenv(n) != null
fun nat_os_exit(c: Long): Nothing = sb_exit(c)
val sb_args = ArrayList<String>()
// móvil: lo rellena SbDevice.kt en Android; en el PC no hay GPS, vibración ni segundo plano
object SbOs {
    var gpsStart: (() -> Boolean)? = null
    var gpsStop: (() -> Unit)? = null
    var vibrate: ((Long) -> Unit)? = null
    var background: ((Boolean) -> Boolean)? = null
    @Volatile var inBackground = false
    val points = java.util.concurrent.ConcurrentLinkedQueue<String>()
}
fun nat_os_gps_start(): Boolean = SbOs.gpsStart?.invoke() ?: false
fun nat_os_gps_next(): String = SbOs.points.poll() ?: ""
fun nat_os_gps_stop() { SbOs.gpsStop?.invoke() }
fun nat_os_vibrate(ms: Long) { SbOs.vibrate?.invoke(ms) }
fun nat_os_background(on: Boolean): Boolean = SbOs.background?.invoke(on) ?: false
fun nat_os_args(): MutableList<String> = ArrayList(sb_args)

fun nat_time_millis(): Long = System.currentTimeMillis()
fun nat_time_now(): Double = System.currentTimeMillis() / 1000.0
fun nat_time_clock(): Double = System.nanoTime() / 1e9
fun nat_time_sleep(s: Double) { sb_flush(); Thread.sleep((s * 1000).toLong()) }

fun nat_fs_exists(p: String): Boolean = java.io.File(p).exists()
fun nat_fs_is_dir(p: String): Boolean = java.io.File(p).isDirectory

fun <K, V> sb_dict(vararg p: Pair<K, V>): MutableMap<K, V> { val m = LinkedHashMap<K, V>(); for ((k, v) in p) m[k] = v; return m }

// ---- time (resto) ----
fun sb_stamp(t: Double): java.time.Instant { if (!t.isFinite()) throw SbError("fecha no válida"); val s = Math.floor(t); return java.time.Instant.ofEpochSecond(s.toLong(), ((t - s) * 1e9).toLong()) }
fun sb_parts(d: java.time.ZonedDateTime): MutableList<Long> = mutableListOf(d.year.toLong(), d.monthValue.toLong(), d.dayOfMonth.toLong(), d.hour.toLong(), d.minute.toLong(), d.second.toLong(), d.dayOfWeek.value.toLong())
fun nat_time_local(t: Double) = sb_parts(sb_stamp(t).atZone(java.time.ZoneId.systemDefault()))
fun nat_time_utc(t: Double) = sb_parts(sb_stamp(t).atZone(java.time.ZoneOffset.UTC))
fun sb_strftime(d: java.time.ZonedDateTime, f: String): String {
    val o = StringBuilder(); var i = 0
    val en = java.util.Locale.ENGLISH
    while (i < f.length) {
        val c = f[i]
        if (c != '%') { o.append(c); i++; continue }
        i++; if (i >= f.length) throw SbError("formato de fecha no válido: '$f'")
        when (f[i]) {
            'Y' -> o.append(d.year); 'y' -> o.append("%02d".format(d.year % 100)); 'm' -> o.append("%02d".format(d.monthValue))
            'd' -> o.append("%02d".format(d.dayOfMonth)); 'e' -> o.append("%2d".format(d.dayOfMonth)); 'H' -> o.append("%02d".format(d.hour))
            'M' -> o.append("%02d".format(d.minute)); 'S' -> o.append("%02d".format(d.second)); 'j' -> o.append("%03d".format(d.dayOfYear))
            'I' -> o.append("%02d".format(if (d.hour % 12 == 0) 12 else d.hour % 12)); 'p' -> o.append(if (d.hour < 12) "AM" else "PM")
            'a' -> o.append(d.dayOfWeek.getDisplayName(java.time.format.TextStyle.SHORT, en)); 'A' -> o.append(d.dayOfWeek.getDisplayName(java.time.format.TextStyle.FULL, en))
            'b' -> o.append(d.month.getDisplayName(java.time.format.TextStyle.SHORT, en)); 'B' -> o.append(d.month.getDisplayName(java.time.format.TextStyle.FULL, en))
            'F' -> o.append("%04d-%02d-%02d".format(d.year, d.monthValue, d.dayOfMonth)); 'T' -> o.append("%02d:%02d:%02d".format(d.hour, d.minute, d.second))
            'u' -> o.append(d.dayOfWeek.value); '%' -> o.append('%')
            else -> throw SbError("formato de fecha no válido: '$f'")
        }
        i++
    }
    return o.toString()
}
fun nat_time_format(t: Double, f: String) = sb_strftime(sb_stamp(t).atZone(java.time.ZoneId.systemDefault()), f)
fun nat_time_format_utc(t: Double, f: String) = sb_strftime(sb_stamp(t).atZone(java.time.ZoneOffset.UTC), f)
fun sb_make(y: Long, mo: Long, d: Long, h: Long, mi: Long, s: Long, z: java.time.ZoneId): Double {
    try { return java.time.ZonedDateTime.of(java.time.LocalDateTime.of(y.toInt(), mo.toInt(), d.toInt(), h.toInt(), mi.toInt(), s.toInt()), z).toEpochSecond().toDouble() }
    catch (e: java.time.DateTimeException) { throw SbError("fecha u hora no válida") }
}
fun nat_time_make(y: Long, mo: Long, d: Long, h: Long, mi: Long, s: Long) = sb_make(y, mo, d, h, mi, s, java.time.ZoneId.systemDefault())
fun nat_time_make_utc(y: Long, mo: Long, d: Long, h: Long, mi: Long, s: Long) = sb_make(y, mo, d, h, mi, s, java.time.ZoneOffset.UTC)

// ---- re ----
fun sb_rxmsg(m: String): String = when {
    m.startsWith("Unclosed group") -> "unclosed group"
    m.startsWith("Unclosed character class") -> "unclosed character class"
    m.startsWith("Unmatched closing") -> "unopened group"
    m.startsWith("Dangling meta") -> "repetition operator missing expression"
    m.startsWith("Illegal repetition") -> "repetition operator missing expression"
    else -> m.lowercase()
}
fun sb_rx(p: String): Regex = try { Regex(p) } catch (e: Exception) { throw SbError("expresión regular no válida '" + p + "': error: " + sb_rxmsg((e.message ?: "").lines().first())) }
fun nat_re_is_match(p: String, s: String): Boolean = sb_rx(p).containsMatchIn(s)
fun nat_re_pos(p: String, s: String): Long { val m = sb_rx(p).find(s) ?: return -1L; return s.codePointCount(0, m.range.first).toLong() }
fun nat_re_find(p: String, s: String): String = sb_rx(p).find(s)?.value ?: ""
fun nat_re_groups(p: String, s: String): MutableList<String> { val m = sb_rx(p).find(s) ?: return mutableListOf(); return m.groups.map { it?.value ?: "" }.toMutableList() }
fun nat_re_find_all(p: String, s: String): MutableList<String> = sb_rx(p).findAll(s).map { it.value }.toMutableList()
fun sb_rrepl(r: String): String = r.replace("\\", "\\\\")
fun nat_re_replace(p: String, s: String, r: String): String = sb_rx(p).replace(s, r)
fun nat_re_replace_first(p: String, s: String, r: String): String = sb_rx(p).replaceFirst(s, r)
fun nat_re_split(p: String, s: String): MutableList<String> = sb_rx(p).split(s).toMutableList()
fun nat_re_escape(s: String): String { val o = StringBuilder(); for (c in s) { if ("\\.+*?()|[]{}^$#&-~ ".indexOf(c) >= 0) o.append('\\'); o.append(c) }; return o.toString() }

// ---- text / os / net (resto) ----
fun nat_text_base64(s: String): String = java.util.Base64.getEncoder().encodeToString(s.toByteArray(Charsets.UTF_8))
fun nat_text_from_base64(s: String): String = try { String(java.util.Base64.getDecoder().decode(s.trim()), Charsets.UTF_8) } catch (e: Exception) { throw SbError("base64 no válido") }
fun nat_net_encode(s: String): String { val o = StringBuilder(); for (b in s.toByteArray(Charsets.UTF_8)) { val c = b.toInt() and 0xff; if (c.toChar().isLetterOrDigit() && c < 128 || "-_.~".indexOf(c.toChar()) >= 0) o.append(c.toChar()) else o.append("%%%02X".format(c)) }; return o.toString() }
fun nat_os_set_env(n: String, v: String) { if (n.isEmpty() || n.contains('=') || n.contains('\u0000') || v.contains('\u0000')) throw SbError("nombre de variable no válido"); sb_env[n] = v }
fun nat_os_run(c: String): Long { sb_flush(); val w = System.getProperty("os.name").lowercase().contains("win"); val pb = ProcessBuilder(if (w) listOf("cmd", "/c", c) else listOf("sh", "-c", c)).inheritIO(); pb.environment().putAll(sb_env); return pb.start().waitFor().toLong() }
fun nat_os_output(c: String): String { val w = System.getProperty("os.name").lowercase().contains("win"); val pb = ProcessBuilder(if (w) listOf("cmd", "/c", c) else listOf("sh", "-c", c)); pb.environment().putAll(sb_env); pb.redirectError(ProcessBuilder.Redirect.INHERIT); val p = pb.start(); p.outputStream.close(); val t = p.inputStream.readBytes().toString(Charsets.UTF_8); p.waitFor(); return t }

// ---- fs ----
fun sb_ioerr(what: String, p: String, e: Exception): SbError {
    val why = when (e) { is java.io.FileNotFoundException, is java.nio.file.NoSuchFileException -> if ((e.message ?: "").contains("denied", true) || (e.message ?: "").contains("Permission", true)) "permiso denegado" else "no existe"
        is java.nio.file.AccessDeniedException -> "permiso denegado"; is java.nio.file.FileAlreadyExistsException -> "ya existe"; else -> e.message ?: "error" }
    return SbError("no puedo $what '$p': $why")
}
fun sb_rd(p: String): ByteArray { try { return java.nio.file.Files.readAllBytes(java.nio.file.Paths.get(p)) } catch (e: Exception) { throw sb_ioerr("leer", p, e) } }
fun nat_fs_read(p: String): String = String(sb_rd(p), Charsets.UTF_8)
fun nat_fs_lines(p: String): MutableList<String> = nat_fs_read(p).lines().toMutableList().also { if (it.isNotEmpty() && it.last().isEmpty()) it.removeAt(it.size - 1) }
fun nat_fs_write(p: String, t: String) { try { java.nio.file.Files.write(java.nio.file.Paths.get(p), t.toByteArray(Charsets.UTF_8)) } catch (e: Exception) { throw sb_ioerr("escribir", p, e) } }
fun nat_fs_append(p: String, t: String) { try { java.nio.file.Files.write(java.nio.file.Paths.get(p), t.toByteArray(Charsets.UTF_8), java.nio.file.StandardOpenOption.CREATE, java.nio.file.StandardOpenOption.APPEND) } catch (e: Exception) { throw sb_ioerr("escribir", p, e) } }
fun nat_fs_size(p: String): Long { try { return java.nio.file.Files.size(java.nio.file.Paths.get(p)) } catch (e: Exception) { throw sb_ioerr("leer", p, e) } }
fun nat_fs_remove(p: String) { try { java.nio.file.Files.delete(java.nio.file.Paths.get(p)) } catch (e: Exception) { throw sb_ioerr("borrar", p, e) } }
fun nat_fs_mkdir(p: String) { try { java.nio.file.Files.createDirectories(java.nio.file.Paths.get(p)) } catch (e: Exception) { throw sb_ioerr("crear la carpeta", p, e) } }
fun nat_fs_read_bytes(p: String, start: Long, n: Long): MutableList<Long> {
    if (start < 0 || n < 0) throw SbError("fs.read_bytes: inicio y cuantos no pueden ser negativos")
    try {
        java.io.RandomAccessFile(p, "r").use { f ->
            val len = f.length()
            if (start >= len) return ArrayList()
            f.seek(start)
            val buf = ByteArray(minOf(n, len - start).toInt())
            f.readFully(buf)
            val r = SbLA(buf.size)
            for (b in buf) r.addL((b.toInt() and 0xff).toLong())
            return r
        }
    } catch (e: SbError) { throw e } catch (e: Exception) { throw sb_ioerr("leer", p, e) }
}
// ---- fs: escribir bytes y PNG (mismo algoritmo que native.rs: deflate sin comprimir, así el PNG sale idéntico) ----
fun sb_clamp_bytes(b: List<Long>): ByteArray = ByteArray(b.size) { i -> b[i].coerceIn(0L, 255L).toByte() }
fun sb_crc32(d: ByteArray): Int { var c = -1; for (x in d) { c = c xor (x.toInt() and 0xff); for (k in 0 until 8) c = if (c and 1 != 0) (0xEDB88320.toInt() xor (c ushr 1)) else (c ushr 1) }; return c.inv() }
class SbBuf(cap: Int) {
    var a = ByteArray(if (cap < 16) 16 else cap); var n = 0
    fun grow(k: Int) { if (n + k > a.size) a = a.copyOf(maxOf(a.size * 2, n + k)) }
    fun b(v: Int) { grow(1); a[n++] = v.toByte() }
    fun be32(v: Int) { b(v ushr 24); b(v ushr 16); b(v ushr 8); b(v) }
    fun le16(v: Int) { b(v); b(v ushr 8) }
    fun put(s: ByteArray, from: Int, len: Int) { grow(len); s.copyInto(a, n, from, from + len); n += len }
    fun bytes(): ByteArray = a.copyOf(n)
}
fun sb_png_rgb(w: Int, h: Int, rgb: ByteArray): ByteArray {
    val raw = SbBuf(h * (w * 3 + 1)); for (y in 0 until h) { raw.b(0); raw.put(rgb, y * w * 3, w * 3) }
    val r = raw.bytes(); val z = SbBuf(r.size + r.size / 65535 * 5 + 16)
    z.b(0x78); z.b(0x01)
    var i = 0; val n = r.size
    while (i < n) { val l = minOf(n - i, 65535); z.b(if (i + l >= n) 1 else 0); z.le16(l); z.le16(l.inv() and 0xffff); z.put(r, i, l); i += l }
    var a = 1; var bb = 0; for (x in r) { a = (a + (x.toInt() and 0xff)) % 65521; bb = (bb + a) % 65521 }
    z.be32((bb shl 16) or a)
    val out = SbBuf(z.n + 100); for (x in intArrayOf(0x89, 'P'.code, 'N'.code, 'G'.code, 0x0D, 0x0A, 0x1A, 0x0A)) out.b(x)
    fun chunk(tipo: String, d: ByteArray) { out.be32(d.size); val t = ByteArray(4 + d.size); for (k in 0 until 4) t[k] = tipo[k].code.toByte(); d.copyInto(t, 4); out.put(t, 0, t.size); out.be32(sb_crc32(t)) }
    val ih = SbBuf(13); ih.be32(w); ih.be32(h); for (x in intArrayOf(8, 2, 0, 0, 0)) ih.b(x)
    chunk("IHDR", ih.bytes()); chunk("IDAT", z.bytes()); chunk("IEND", ByteArray(0))
    return out.bytes()
}
fun nat_fs_write_bytes(p: String, b: List<Long>) { try { java.nio.file.Files.write(java.nio.file.Paths.get(p), sb_clamp_bytes(b)) } catch (e: Exception) { throw sb_ioerr("escribir", p, e) } }
fun nat_fs_write_png(p: String, w: Long, h: Long, b: List<Long>) {
    val ww = maxOf(w, 0L); val hh = maxOf(h, 0L)
    if (ww == 0L || hh == 0L || b.size.toLong() != ww * hh * 3) throw SbError("fs.write_png: se esperaban ${ww * hh * 3} valores (ancho × alto × 3) y llegaron ${b.size}")
    try { java.nio.file.Files.write(java.nio.file.Paths.get(p), sb_png_rgb(ww.toInt(), hh.toInt(), sb_clamp_bytes(b))) } catch (e: Exception) { throw sb_ioerr("escribir", p, e) }
}
fun nat_fs_list(p: String): MutableList<String> { try { java.nio.file.Files.list(java.nio.file.Paths.get(p)).use { st -> return st.map { it.fileName.toString() }.sorted().collect(java.util.stream.Collectors.toList()).toMutableList() } } catch (e: Exception) { throw sb_ioerr("listar", p, e) } }
fun nat_os_chdir(p: String) { if (!java.io.File(p).isDirectory) throw SbError("no puedo entrar en '$p': no existe"); System.setProperty("user.dir", java.io.File(p).absolutePath) }
val sb_lineNames = HashMap<Int, String>()
fun sb_at(l: Int): String = sb_lineNames[l] ?: "línea $l"

// ---- json ----
fun sb_jnum(i: Long, f: Double) = f == kotlin.math.floor(f) && f >= -9.223372036854775808E18 && f < 9.223372036854775808E18 && f.toLong() == i
class SbJ(val v: Any?) {
    // como en spk: en un object no cuenta el orden (lo hace Map) y 1 == 1.0
    override fun equals(other: Any?): Boolean {
        if (other !is SbJ) return false
        val a = v; val b = other.v
        return when {
            a is Long && b is Double -> sb_jnum(a, b)
            a is Double && b is Long -> sb_jnum(b, a)
            a is Double && b is Double -> a == b
            else -> a == b
        }
    }
    override fun hashCode() = when (val a = v) { is Long -> (a.toDouble() + 0.0).hashCode(); is Double -> (a + 0.0).hashCode(); else -> a.hashCode() }
    fun kind(): String = when (v) { null -> "null"; is Boolean -> "bool"; is Long, is Double -> "number"; is String -> "string"; is List<*> -> "array"; else -> "object" }
}
@Suppress("UNCHECKED_CAST") fun sb_jmap(j: SbJ) = j.v as Map<String, SbJ>
@Suppress("UNCHECKED_CAST") fun sb_jlist(j: SbJ) = j.v as List<SbJ>
class SbJP(val s: String) {
    var i = 0; var depth = 0
    fun err(m: String): Nothing {
        var line = 1; var col = 1; var k = 0
        while (k < i && k < s.length) { if (s[k] == '\n') { line++; col = 1 } else col++; k++ }
        throw SbError("JSON no válido (texto: línea $line, columna $col): $m")
    }
    fun ws() { while (i < s.length && (s[i] == ' ' || s[i] == '\t' || s[i] == '\n' || s[i] == '\r')) i++ }
    fun lit(w: String, v: Any?): SbJ { if (s.startsWith(w, i)) { i += w.length; return SbJ(v) }; err("valor no reconocido") }
    fun value(): SbJ {
        ws(); if (i >= s.length) err("el texto termina antes de tiempo")
        when (s[i]) {
            'n' -> return lit("null", null); 't' -> return lit("true", true); 'f' -> return lit("false", false)
            '"' -> return SbJ(str())
            '[' -> {
                if (++depth > 512) err("demasiado anidado"); i++
                val v = ArrayList<SbJ>(); ws()
                if (i < s.length && s[i] == ']') { i++; depth--; return SbJ(v) }
                while (true) { v.add(value()); ws(); if (i < s.length && s[i] == ',') i++ else if (i < s.length && s[i] == ']') { i++; break } else err("se esperaba ',' o ']'") }
                depth--; return SbJ(v)
            }
            '{' -> {
                if (++depth > 512) err("demasiado anidado"); i++
                val o = LinkedHashMap<String, SbJ>(); ws()
                if (i < s.length && s[i] == '}') { i++; depth--; return SbJ(o) }
                while (true) {
                    ws(); if (i >= s.length || s[i] != '"') err("se esperaba el nombre de una clave entre comillas")
                    val k = str(); ws(); if (i >= s.length || s[i] != ':') err("se esperaba ':'"); i++
                    o[k] = value(); ws()
                    if (i < s.length && s[i] == ',') i++ else if (i < s.length && s[i] == '}') { i++; break } else err("se esperaba ',' o '}'")
                }
                depth--; return SbJ(o)
            }
            else -> if (s[i] == '-' || s[i] in '0'..'9') return num() else err("valor no reconocido")
        }
    }
    fun num(): SbJ {
        val st = i; var fl = false
        if (s[i] == '-') i++
        while (i < s.length) { val c = s[i]; if (c in '0'..'9') {} else if (c == '.' || c == 'e' || c == 'E' || c == '+' || c == '-') fl = true else break; i++ }
        val t = s.substring(st, i)
        if (!fl) { t.toLongOrNull()?.let { return SbJ(it) } }
        val d = t.toDoubleOrNull(); if (d != null && d.isFinite()) return SbJ(d)
        i = st; err("número no válido")
    }
    fun hex4(): Int { if (i + 4 > s.length) err("secuencia \\u incompleta"); val n = s.substring(i, i + 4).toIntOrNull(16) ?: err("secuencia \\u no válida"); i += 4; return n }
    fun str(): String {
        i++; val o = StringBuilder()
        while (true) {
            if (i >= s.length) err("texto sin cerrar (falta '\"')")
            val c = s[i++]
            if (c == '"') break
            if (c == '\\') {
                if (i >= s.length) err("texto sin cerrar")
                when (val e = s[i++]) {
                    '"' -> o.append('"'); '\\' -> o.append('\\'); '/' -> o.append('/'); 'b' -> o.append('\b'); 'f' -> o.append('\u000c')
                    'n' -> o.append('\n'); 'r' -> o.append('\r'); 't' -> o.append('\t')
                    'u' -> o.append(hex4().toChar())
                    else -> { i--; err("escape no válido en el texto") }
                }
            } else if (c < ' ') { i--; err("carácter de control sin escapar en el texto") } else o.append(c)
        }
        return o.toString()
    }
}
fun sb_jesc(s: String, o: StringBuilder) {
    o.append('"')
    for (c in s) when (c) { '"' -> o.append("\\\""); '\\' -> o.append("\\\\"); '\n' -> o.append("\\n"); '\r' -> o.append("\\r"); '\t' -> o.append("\\t"); '\b' -> o.append("\\b"); '\u000c' -> o.append("\\f")
        else -> if (c < ' ') o.append("\\u%04x".format(c.code)) else o.append(c) }
    o.append('"')
}
fun sb_jw(j: SbJ, pretty: Boolean, ind: Int, o: StringBuilder) {
    fun nl(n: Int) { if (pretty) { o.append('\n'); repeat(n) { o.append("  ") } } }
    when (val v = j.v) {
        null -> o.append("null"); is Boolean -> o.append(v.toString()); is Long -> o.append(v.toString())
        is Double -> o.append(if (v == Math.floor(v) && Math.abs(v) < 1e15) "%.1f".format(v) else java.math.BigDecimal(java.lang.Double.toString(v)).toPlainString().let { if (v.toString().contains('E')) v.toString() else it })
        is String -> sb_jesc(v, o)
        is List<*> -> if (v.isEmpty()) o.append("[]") else { o.append('['); var f = true; for (x in v) { if (!f) o.append(','); f = false; nl(ind + 1); sb_jw(x as SbJ, pretty, ind + 1, o) }; nl(ind); o.append(']') }
        is Map<*, *> -> if (v.isEmpty()) o.append("{}") else { o.append('{'); var f = true; for ((k, x) in v) { if (!f) o.append(','); f = false; nl(ind + 1); sb_jesc(k as String, o); o.append(':'); if (pretty) o.append(' '); sb_jw(x as SbJ, pretty, ind + 1, o) }; nl(ind); o.append('}') }
    }
}
fun sb_jtext(j: SbJ, pretty: Boolean = false): String { val o = StringBuilder(); sb_jw(j, pretty, 0, o); return o.toString() }
fun sb_jof(v: Any?): SbJ = when (v) {
    null, Unit -> SbJ(null); is Long -> SbJ(v); is Boolean -> SbJ(v); is String -> SbJ(v)
    is Double -> { if (!v.isFinite()) throw SbError("json: NaN e infinito no existen en JSON"); SbJ(v) }
    is SbJ -> v
    is List<*> -> SbJ(v.map { sb_jof(it) })
    is Map<*, *> -> { val o = LinkedHashMap<String, SbJ>(); for ((k, x) in v) o[when (k) { is String -> k; is Long -> k.toString(); else -> throw SbError("json: clave no válida") }] = sb_jof(x); SbJ(o) }
    is SbStruct -> { val o = LinkedHashMap<String, SbJ>(); for ((k, x) in v.sbFields()) o[k] = sb_jof(x); SbJ(o) }
    else -> throw SbError("json: una función no se puede convertir")
}
fun sb_idx(j: SbJ, k: Any?): SbJ {
    val v = j.v
    if (v is Map<*, *> && k is String) return sb_jmap(j)[k] ?: throw SbError("la clave \"$k\" no existe en el objeto JSON")
    if (v is List<*> && k is Long) { if (k < 0 || k >= v.size) throw SbError("índice $k fuera de rango (len ${v.size})"); return v[k.toInt()] as SbJ }
    throw SbError("un ${j.kind()} JSON no se puede indexar con un " + (if (k is String) "texto" else "número"))
}
fun sb_iter(j: SbJ): List<SbJ> = when (j.v) { is List<*> -> sb_jlist(j).toList(); is Map<*, *> -> sb_jmap(j).values.toList(); else -> throw SbError("no se puede recorrer un ${j.kind()} JSON") }
fun sb_len(j: SbJ): Long = nat_json_len(j)
fun nat_json_parse(t: String): SbJ { val p = SbJP(t); val v = p.value(); p.ws(); if (p.i < t.length) p.err("hay texto después del valor"); return v }
fun nat_json_encode(x: Any?): String = sb_jtext(sb_jof(x))
fun nat_json_pretty(x: Any?): String = sb_jtext(sb_jof(x), true)
fun nat_json_of(x: Any?): SbJ = sb_jof(x)
fun nat_json_kind(j: SbJ): String = j.kind()
fun nat_json_len(j: SbJ): Long = when (val v = j.v) { is List<*> -> v.size.toLong(); is Map<*, *> -> v.size.toLong(); is String -> v.codePointCount(0, v.length).toLong(); else -> throw SbError("json.len: un ${j.kind()} no tiene longitud") }
fun nat_json_keys(j: SbJ): MutableList<String> = if (j.v is Map<*, *>) ArrayList(sb_jmap(j).keys) else throw SbError("json.keys: se esperaba un object y es un ${j.kind()}")
fun nat_json_items(j: SbJ): MutableList<SbJ> = when (j.v) { is List<*> -> ArrayList(sb_jlist(j)); is Map<*, *> -> ArrayList(sb_jmap(j).values); else -> throw SbError("json.items: se esperaba un array u object y es un ${j.kind()}") }
fun nat_json_has(j: SbJ, k: String): Boolean = j.v is Map<*, *> && sb_jmap(j).containsKey(k)
fun nat_json_get(j: SbJ, k: String): SbJ = if (j.v is Map<*, *>) (sb_jmap(j)[k] ?: SbJ(null)) else SbJ(null)
fun nat_json_to_str(j: SbJ): String = if (j.v is String) j.v else sb_jtext(j)
fun nat_json_to_int(j: SbJ): Long = when (val v = j.v) { is Long -> v; is Double -> if (v == Math.floor(v) && Math.abs(v) < 9.2e18) v.toLong() else throw SbError("json.to_int: no es un entero (tiene decimales)"); else -> throw SbError("json.to_int: no es un entero (es un ${j.kind()})") }
fun nat_json_to_float(j: SbJ): Double = when (val v = j.v) { is Long -> v.toDouble(); is Double -> v; else -> throw SbError("json.to_float: no es un número (es un ${j.kind()})") }
fun nat_json_to_bool(j: SbJ): Boolean = (j.v as? Boolean) ?: throw SbError("json.to_bool: no es un bool (es un ${j.kind()})")
fun nat_json_set(j: SbJ, k: String, x: SbJ): SbJ { val o = when (j.v) { is Map<*, *> -> LinkedHashMap(sb_jmap(j)); null -> LinkedHashMap(); else -> throw SbError("json.set: se esperaba un object y es un ${j.kind()}") }; o[k] = x; return SbJ(o) }
fun nat_json_push(j: SbJ, x: SbJ): SbJ { val a = when (j.v) { is List<*> -> ArrayList(sb_jlist(j)); null -> ArrayList(); else -> throw SbError("json.push: se esperaba un array y es un ${j.kind()}") }; a.add(x); return SbJ(a) }
fun nat_json_read(p: String): SbJ { val t = String(sb_rd(p), Charsets.UTF_8); try { return nat_json_parse(t) } catch (e: SbError) { throw SbError("$p: ${e.message}") } }
fun nat_json_write(p: String, x: Any?) { try { java.nio.file.Files.write(java.nio.file.Paths.get(p), (sb_jtext(sb_jof(x), true) + "\n").toByteArray(Charsets.UTF_8)) } catch (e: Exception) { throw SbError("no puedo escribir '$p': ${e.message}") } }

// ---- xml: cada elemento es {"name", "attrs", "text", "children"} ----
class SbXP(val s: String) {
    var i = 0; var depth = 0
    fun err(m: String): Nothing {
        var line = 1; var col = 1; var k = 0
        while (k < i && k < s.length) { if (s[k] == '\n') { line++; col = 1 } else if (!Character.isLowSurrogate(s[k])) col++; k++ }
        throw SbError("XML no válido (texto: línea $line, columna $col): $m")
    }
    fun starts(w: String) = s.startsWith(w, i)
    fun end() = i >= s.length
    fun cur(): Char = if (i < s.length) s[i] else '\u0000'
    fun ws() { while (i < s.length && (s[i] == ' ' || s[i] == '\t' || s[i] == '\n' || s[i] == '\r' || s[i] == '\u000c')) i++ }
    fun skipTo(e: String, what: String) { val p = s.indexOf(e, i); if (p < 0) err("$what sin cerrar"); i = p + e.length }
    private fun isName(c: Char) = c.code >= 128 || c.isLetterOrDigit() || c == '_' || c == ':' || c == '-' || c == '.'
    fun name(): String { val st = i; while (i < s.length && isName(s[i])) i++; if (st == i) err("se esperaba un nombre"); return s.substring(st, i) }
    fun entities(t: String): String {
        if (t.indexOf('&') < 0) return t
        val o = StringBuilder(); var from = 0
        while (true) {
            val p = t.indexOf('&', from); if (p < 0) break
            o.append(t, from, p)
            val q = t.indexOf(';', p + 1); if (q < 0) err("'&' sin ';' (usa &amp;)")
            val ent = t.substring(p + 1, q)
            when (ent) {
                "lt" -> o.append('<'); "gt" -> o.append('>'); "amp" -> o.append('&'); "quot" -> o.append('"'); "apos" -> o.append('\'')
                else -> {
                    if (!ent.startsWith("#")) err("entidad desconocida '&$ent;'")
                    val n = if (ent.startsWith("#x") || ent.startsWith("#X")) ent.substring(2).toIntOrNull(16) else ent.substring(1).toIntOrNull()
                    if (n != null && n in 0..0x10FFFF && n !in 0xD800..0xDFFF) o.appendCodePoint(n) else o.append('�')
                }
            }
            from = q + 1
        }
        o.append(t, from, t.length)
        return o.toString()
    }
    private fun make(name: String, attrs: LinkedHashMap<String, SbJ>, text: String, kids: List<SbJ>): SbJ {
        val o = LinkedHashMap<String, SbJ>()
        o["name"] = SbJ(name); o["attrs"] = SbJ(attrs); o["text"] = SbJ(text); o["children"] = SbJ(kids)
        return SbJ(o)
    }
    fun element(): SbJ {
        if (++depth > 512) err("demasiado anidado")
        i++
        val name = name()
        val attrs = LinkedHashMap<String, SbJ>()
        while (true) {
            ws()
            if (end()) err("etiqueta sin cerrar")
            if (cur() == '/') { if (!starts("/>")) err("se esperaba '>' tras '/'"); i += 2; depth--; return make(name, attrs, "", ArrayList()) }
            if (cur() == '>') { i++; break }
            val k = name(); ws()
            if (cur() != '=') err("se esperaba '=' después del atributo")
            i++; ws()
            val q = cur(); if (q != '"' && q != '\'') err("el valor del atributo va entre comillas")
            i++; val st = i
            while (!end() && s[i] != q) i++
            if (end()) err("atributo sin cerrar")
            val v = entities(s.substring(st, i)); i++
            if (attrs.containsKey(k)) err("atributo '$k' repetido")
            attrs[k] = SbJ(v)
        }
        val text = StringBuilder(); val kids = ArrayList<SbJ>()
        while (true) {
            if (end()) err("falta cerrar <$name>")
            if (starts("</")) {
                i += 2; val close = name(); ws()
                if (cur() != '>') err("se esperaba '>'")
                i++
                if (close != name) err("</$close> no coincide con <$name>")
                break
            } else if (starts("<!--")) { i += 4; skipTo("-->", "comentario") }
            else if (starts("<![CDATA[")) { i += 9; val st = i; skipTo("]]>", "CDATA"); text.append(s, st, i - 3) }
            else if (starts("<?")) { i += 2; skipTo("?>", "instrucción") }
            else if (cur() == '<') kids.add(element())
            else { val st = i; while (!end() && s[i] != '<') i++; text.append(entities(s.substring(st, i))) }
        }
        depth--
        return make(name, attrs, text.toString().trim(), kids)
    }
}
fun nat_xml_parse(t: String): SbJ {
    val p = SbXP(t)
    if (t.startsWith("﻿")) p.i = 1
    while (true) {
        p.ws()
        if (p.starts("<?")) { p.i += 2; p.skipTo("?>", "instrucción") }
        else if (p.starts("<!--")) { p.i += 4; p.skipTo("-->", "comentario") }
        else if (p.starts("<!")) {
            var depth = 0
            while (!p.end()) { val c = p.cur(); if (c == '[') depth++ else if (c == ']') depth-- else if (c == '>' && depth <= 0) break; p.i++ }
            if (p.end()) p.err("DOCTYPE sin cerrar")
            p.i++
        } else break
    }
    if (p.cur() != '<') p.err("se esperaba un elemento raíz '<...>'")
    val root = p.element()
    while (true) { p.ws(); if (p.starts("<!--")) { p.i += 4; p.skipTo("-->", "comentario") } else if (p.starts("<?")) { p.i += 2; p.skipTo("?>", "instrucción") } else break }
    if (!p.end()) p.err("hay texto después del elemento raíz")
    return root
}
fun nat_xml_read(p: String): SbJ { val t = String(sb_rd(p), Charsets.UTF_8); try { return nat_xml_parse(t) } catch (e: SbError) { throw SbError("$p: ${e.message}") } }
fun sb_xesc(s: String, attr: Boolean): String { val r = s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"); return if (attr) r.replace("\"", "&quot;") else r }
fun sb_xw(v: SbJ, pretty: Boolean, ind: Int, o: StringBuilder) {
    val name = nat_json_get(v, "name").v as? String ?: throw SbError("xml.encode: cada elemento necesita un \"name\" de texto")
    fun pad(n: Int) { if (pretty) repeat(n) { o.append("  ") } }
    fun nl() { if (pretty) o.append('\n') }
    pad(ind); o.append('<').append(name)
    val at = nat_json_get(v, "attrs")
    if (at.v is Map<*, *>) for ((k, x) in sb_jmap(at)) o.append(' ').append(k).append("=\"").append(sb_xesc(nat_json_to_str(x), true)).append('"')
    val text = nat_json_get(v, "text").v as? String ?: ""
    val ch = nat_json_get(v, "children")
    val kids = if (ch.v is List<*>) sb_jlist(ch) else emptyList()
    if (text.isEmpty() && kids.isEmpty()) { o.append("/>"); nl(); return }
    o.append('>')
    if (kids.isEmpty()) o.append(sb_xesc(text, false))
    else {
        nl()
        if (text.isNotEmpty()) { pad(ind + 1); o.append(sb_xesc(text, false)); nl() }
        for (k in kids) sb_xw(k, pretty, ind + 1, o)
        pad(ind)
    }
    o.append("</").append(name).append('>'); nl()
}
fun nat_xml_encode(j: SbJ): String { val o = StringBuilder(); sb_xw(j, false, 0, o); return o.toString() }
fun nat_xml_pretty(j: SbJ): String { val o = StringBuilder(); sb_xw(j, true, 0, o); return o.toString() }
fun nat_xml_write(p: String, j: SbJ) { try { java.nio.file.Files.write(java.nio.file.Paths.get(p), ("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n" + nat_xml_pretty(j)).toByteArray(Charsets.UTF_8)) } catch (e: Exception) { throw SbError("no puedo escribir '$p': ${e.message}") } }

// ---- net: HTTP ----
var sb_net_timeout = 30L
fun nat_net_timeout(n: Long) { sb_net_timeout = Math.max(1L, n) }
fun sb_http(url: String, method: String, headers: Map<String, String>, body: String?): java.net.HttpURLConnection {
    try {
        if (!url.startsWith("http://") && !url.startsWith("https://")) throw java.net.MalformedURLException()
        val c = java.net.URL(url).openConnection() as java.net.HttpURLConnection
        c.requestMethod = method; c.connectTimeout = (sb_net_timeout * 1000).toInt(); c.readTimeout = (sb_net_timeout * 1000).toInt()
        c.setRequestProperty("User-Agent", "spk/0.1")
        for ((k, v) in headers) c.setRequestProperty(k, v)
        if (body != null) { c.doOutput = true; c.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) } }
        c.responseCode
        return c
    } catch (e: java.net.MalformedURLException) { throw SbError("no puedo acceder a '$url': dirección no válida (usa http:// o https://)")
    } catch (e: java.net.UnknownHostException) { throw SbError("no puedo acceder a '$url': no encuentro el servidor (¿hay conexión?)")
    } catch (e: java.net.SocketTimeoutException) { throw SbError("no puedo acceder a '$url': tiempo de espera agotado")
    } catch (e: java.net.ConnectException) { throw SbError("no puedo acceder a '$url': no puedo conectar")
    } catch (e: java.io.IOException) { throw SbError("no puedo acceder a '$url': ${e.message}") }
}
fun sb_http_ok(url: String, c: java.net.HttpURLConnection): java.net.HttpURLConnection { if (c.responseCode >= 400) throw SbError("'$url' respondió con error HTTP ${c.responseCode}"); return c }
fun nat_net_get(u: String): String = String(sb_http_ok(u, sb_http(u, "GET", mapOf(), null)).inputStream.readBytes(), Charsets.UTF_8)
fun nat_net_get_h(u: String, h: String): String {
    val i = h.indexOf(':'); if (i < 0) throw SbError("net.get_h: la cabecera debe ser 'Nombre: valor'")
    return String(sb_http_ok(u, sb_http(u, "GET", mapOf(h.substring(0, i).trim() to h.substring(i + 1).trim()), null)).inputStream.readBytes(), Charsets.UTF_8)
}
fun nat_net_post(u: String, body: String, ct: String): String = String(sb_http_ok(u, sb_http(u, "POST", mapOf("Content-Type" to (if (ct.isEmpty()) "text/plain; charset=utf-8" else ct)), body)).inputStream.readBytes(), Charsets.UTF_8)
fun nat_net_status(u: String): Long = sb_http(u, "GET", mapOf(), null).responseCode.toLong()
fun nat_net_download(u: String, p: String): Long { val b = sb_http_ok(u, sb_http(u, "GET", mapOf(), null)).inputStream.readBytes(); try { java.nio.file.Files.write(java.nio.file.Paths.get(p), b) } catch (e: Exception) { throw sb_ioerr("escribir", p, e) }; return b.size.toLong() }

// ---- net: sockets TCP con manejador entero ----
class SbConn(val sock: java.net.Socket?, val server: java.net.ServerSocket?) {
    val buf = java.io.ByteArrayOutputStream(); var pos = 0; var eof = false
    val pending = ArrayList<java.net.Socket>()
    fun avail() = buf.size() - pos
}
val sb_conns = HashMap<Long, SbConn>(); var sb_next = 1L
fun sb_addc(c: SbConn): Long { val id = sb_next++; sb_conns[id] = c; return id }
fun sb_conn(h: Long): SbConn = sb_conns[h] ?: throw SbError("la conexión $h no existe o ya está cerrada")
fun sb_ioe(what: String, e: Exception): SbError {
    val why = when (e) {
        is java.net.SocketTimeoutException -> "tiempo de espera agotado"
        is java.net.ConnectException -> "conexión rechazada (¿está el servidor en marcha?)"
        is java.net.BindException -> "el puerto ya está en uso"
        is java.net.SocketException -> if ((e.message ?: "").contains("reset", true) || (e.message ?: "").contains("closed", true) || (e.message ?: "").contains("pipe", true) || (e.message ?: "").contains("abort", true)) "la conexión se ha cerrado" else (e.message ?: "error")
        else -> e.message ?: "error" }
    return SbError("$what: $why")
}
fun nat_net_connect(host: String, port: Long): Long {
    val addr = "$host:$port"
    val ips = try { java.net.InetAddress.getAllByName(host) } catch (e: Exception) { throw SbError("no encuentro '$host': ${e.message}") }
    var last: Exception? = null
    for (ip in ips) { try { val s = java.net.Socket(); s.connect(java.net.InetSocketAddress(ip, port.toInt()), 10000); s.tcpNoDelay = true; return sb_addc(SbConn(s, null)) } catch (e: Exception) { last = e } }
    throw sb_ioe("no puedo conectar con $addr", last ?: java.io.IOException("no existe"))
}
fun nat_net_listen(port: Long): Long {
    if (port < 0 || port > 65535) throw SbError("puerto $port no válido (0 a 65535)")
    try { return sb_addc(SbConn(null, java.net.ServerSocket(port.toInt()))) } catch (e: Exception) { throw sb_ioe("no puedo escuchar en el puerto $port", e) }
}
fun nat_net_accept(h: Long): Long {
    val c = sb_conn(h); val sv = c.server ?: throw SbError("accept necesita un servidor creado con net.listen")
    if (c.pending.isNotEmpty()) { val s = c.pending.removeAt(c.pending.size - 1); s.tcpNoDelay = true; return sb_addc(SbConn(s, null)) }
    try { sb_flush(); val s = sv.accept(); s.tcpNoDelay = true; return sb_addc(SbConn(s, null)) } catch (e: Exception) { throw sb_ioe("accept", e) }
}
fun sb_fill(c: SbConn, max: Int): Boolean {   // lee algo del socket al buffer; false si eof
    val s = c.sock ?: throw SbError("no se puede leer de un servidor: usa accept")
    val tmp = ByteArray(Math.max(max, 1))
    val n = try { s.getInputStream().read(tmp) } catch (e: Exception) { throw sb_ioe("error leyendo", e) }
    if (n < 0) { c.eof = true; return false }
    c.buf.write(tmp, 0, n); return true
}
fun sb_take(c: SbConn, n: Int): ByteArray { val all = c.buf.toByteArray(); val k = Math.min(n, all.size - c.pos); val r = all.copyOfRange(c.pos, c.pos + k); c.pos += k; if (c.pos == all.size) { c.buf.reset(); c.pos = 0 }; return r }
fun sb_raw(c: SbConn, max: Long): ByteArray { val m = Math.min(Math.max(max, 1L), 1L shl 24).toInt(); if (c.avail() == 0) { if (!sb_fill(c, m)) return ByteArray(0) }; return sb_take(c, m) }
fun nat_net_recv(h: Long, max: Long): String = String(sb_raw(sb_conn(h), max), Charsets.UTF_8)
fun nat_net_recv_bytes(h: Long, max: Long): MutableList<Long> { val b = sb_raw(sb_conn(h), max); val r = SbLA(b.size); for (x in b) r.addL((x.toInt() and 0xff).toLong()); return r }
fun nat_net_recv_line(h: Long): String {
    val c = sb_conn(h)
    while (true) {
        val all = c.buf.toByteArray(); var p = -1
        for (i in c.pos until all.size) if (all[i] == '\n'.code.toByte()) { p = i; break }
        if (p >= 0) { var line = all.copyOfRange(c.pos, p); c.pos = p + 1; if (c.pos == all.size) { c.buf.reset(); c.pos = 0 }; if (line.isNotEmpty() && line.last() == '\r'.code.toByte()) line = line.copyOf(line.size - 1); return String(line, Charsets.UTF_8) }
        if (!sb_fill(c, 4096)) { return String(sb_take(c, Int.MAX_VALUE), Charsets.UTF_8) }
    }
}
fun sb_send(h: Long, d: ByteArray) { val c = sb_conn(h); val s = c.sock ?: throw SbError("no se puede enviar por un servidor: usa accept"); try { s.getOutputStream().write(d); s.getOutputStream().flush() } catch (e: Exception) { throw sb_ioe("error enviando", e) } }
fun nat_net_send(h: Long, t: String) { sb_send(h, t.toByteArray(Charsets.UTF_8)) }
fun nat_net_send_bytes(h: Long, b: List<Long>) { sb_send(h, ByteArray(b.size) { i -> val v = b[i]; if (v < 0 || v > 255) throw SbError("los bytes deben ser int entre 0 y 255"); v.toByte() }) }
fun nat_net_eof(h: Long): Boolean { val c = sb_conn(h); return c.eof && c.avail() == 0 }
fun nat_net_timeout_conn(h: Long, ms: Long) { val c = sb_conn(h); val s = c.sock ?: throw SbError("un servidor (listen) no admite timeout; usa uno en la conexión"); s.soTimeout = if (ms <= 0) 0 else ms.toInt() }
fun nat_net_close(h: Long) { val c = sb_conns.remove(h) ?: return; try { c.sock?.close(); c.server?.close(); c.pending.forEach { it.close() } } catch (e: Exception) {} }
fun nat_net_port(h: Long): Long { val c = sb_conn(h); return (c.server?.localPort ?: c.sock?.localPort ?: 0).toLong() }
fun nat_net_peer(h: Long): String { val c = sb_conn(h); val s = c.sock ?: throw SbError("peer necesita una conexión"); return (s.remoteSocketAddress as java.net.InetSocketAddress).let { it.address.hostAddress + ":" + it.port } }
fun nat_net_ready(h: Long, ms: Long): Boolean {
    val c = sb_conn(h); val end = System.currentTimeMillis() + Math.max(ms, 0L)
    while (true) {
        if (c.avail() > 0 || c.eof || c.pending.isNotEmpty()) return true
        if (c.server != null) { val old = c.server.soTimeout; try { c.server.soTimeout = 2; c.pending.add(c.server.accept()); return true } catch (e: java.net.SocketTimeoutException) {} finally { c.server.soTimeout = old } }
        else { val s = c.sock!!; if (s.getInputStream().available() > 0) return true
            val old = s.soTimeout; try { s.soTimeout = 2; val b = s.getInputStream().read(); if (b < 0) { c.eof = true; return true }; c.buf.write(b); return true } catch (e: java.net.SocketTimeoutException) {} finally { s.soTimeout = old } }
        if (System.currentTimeMillis() >= end) return false
    }
}

// ── Arrays primitivos: `[float]` y `[int]` se guardan en DoubleArray/LongArray (sin cajas) ──
// Siguen siendo MutableList<Double>/<Long>, así que todo el runtime genérico los acepta; sb_idx/sb_set/sb_app/for tienen camino rápido.
class SbDA(cap: Int = 8) : java.util.AbstractList<Double>(), java.util.RandomAccess {
    @JvmField var a = DoubleArray(if (cap < 4) 4 else cap)
    @JvmField var n = 0
    override val size: Int get() = n
    override fun get(index: Int): Double { if (index < 0 || index >= n) throw IndexOutOfBoundsException(); return a[index] }
    override fun set(index: Int, element: Double): Double { if (index < 0 || index >= n) throw IndexOutOfBoundsException(); val o = a[index]; a[index] = element; return o }
    fun addD(x: Double) { if (n == a.size) a = a.copyOf(n * 2); a[n++] = x }
    override fun add(element: Double): Boolean { addD(element); return true }
    override fun add(index: Int, element: Double) { if (index < 0 || index > n) throw IndexOutOfBoundsException(); addD(0.0); System.arraycopy(a, index, a, index + 1, n - 1 - index); a[index] = element }
    override fun removeAt(index: Int): Double { if (index < 0 || index >= n) throw IndexOutOfBoundsException(); val o = a[index]; System.arraycopy(a, index + 1, a, index, n - index - 1); n--; return o }
    fun copy(): SbDA { val r = SbDA(n); System.arraycopy(a, 0, r.a, 0, n); r.n = n; return r }
}
class SbLA(cap: Int = 8) : java.util.AbstractList<Long>(), java.util.RandomAccess {
    @JvmField var a = LongArray(if (cap < 4) 4 else cap)
    @JvmField var n = 0
    override val size: Int get() = n
    override fun get(index: Int): Long { if (index < 0 || index >= n) throw IndexOutOfBoundsException(); return a[index] }
    override fun set(index: Int, element: Long): Long { if (index < 0 || index >= n) throw IndexOutOfBoundsException(); val o = a[index]; a[index] = element; return o }
    fun addL(x: Long) { if (n == a.size) a = a.copyOf(n * 2); a[n++] = x }
    override fun add(element: Long): Boolean { addL(element); return true }
    override fun add(index: Int, element: Long) { if (index < 0 || index > n) throw IndexOutOfBoundsException(); addL(0L); System.arraycopy(a, index, a, index + 1, n - 1 - index); a[index] = element }
    override fun removeAt(index: Int): Long { if (index < 0 || index >= n) throw IndexOutOfBoundsException(); val o = a[index]; System.arraycopy(a, index + 1, a, index, n - index - 1); n--; return o }
    fun copy(): SbLA { val r = SbLA(n); System.arraycopy(a, 0, r.a, 0, n); r.n = n; return r }
}
fun sb_dl(vararg x: Double): SbDA { val r = SbDA(x.size); for (v in x) r.addD(v); return r }
fun sb_ll(vararg x: Long): SbLA { val r = SbLA(x.size); for (v in x) r.addL(v); return r }
