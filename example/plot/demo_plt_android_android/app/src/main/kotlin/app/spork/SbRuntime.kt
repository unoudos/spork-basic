package app.spork

// Generado por `spk kt`. No lo edites a mano.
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
// ---- Ventana en Android: el programa corre en Kotlin y controla un WebView (como el Spork antiguo) ----
// La Activity (MainActivity.kt) crea el WebView, instala SporkBridge y asigna SbUi.exec; aquí no hay nada de android.*
object SbUi {
    val clicked: MutableSet<Long> = java.util.concurrent.ConcurrentHashMap.newKeySet()
    val texts = java.util.concurrent.ConcurrentHashMap<Long, String>()
    val keys: MutableSet<String> = java.util.concurrent.ConcurrentHashMap.newKeySet()
    @Volatile var mx = 0L
    @Volatile var my = 0L
    @Volatile var paused = false
    @Volatile var exec: ((String) -> Unit)? = null
    private val ready = java.util.concurrent.CountDownLatch(1)
    private val buf = StringBuilder()
    private var nid = 1L
    private val stack = ArrayList<Long>()
    private var timer: Thread? = null
    fun onReady() { ready.countDown() }
    fun onKey(k: String, down: Boolean) { if (down) keys.add(k) else keys.remove(k) }
    fun onMouse(x: Double, y: Double) { mx = x.toLong(); my = y.toLong() }
    fun onInput(id: Long, t: String) { texts[id] = t }
    fun onClick(id: Long) { clicked.add(id) }

    // ---- página propia (ui.web): la abre la Activity; `spork.send` llega a `onWeb` ----
    @Volatile var webOpener: ((String, Long, Long) -> Unit)? = null
    @Volatile var webFile: ((String) -> java.io.InputStream?)? = null     // lee un fichero empaquetado (lo pone la Activity); para ui.web_serve
    @Volatile var webMode = false
    private var webLoaded = false
    private val webPending = mutableListOf<String>()      // ui.js antes de que la página haya cargado
    val webMsgs = java.util.concurrent.ConcurrentLinkedQueue<String>()
    fun onWeb(n: String, d: String) { if (webMsgs.size < 10000) webMsgs.add("{\"d\":$d,\"n\":${sb_jq(n)}}") }
    @Synchronized fun webStart() { webMode = true; webLoaded = false; webPending.clear() }
    @Synchronized fun webJs(code: String) { if (webLoaded) exec?.invoke(code) else webPending.add(code) }
    @Synchronized fun onWebLoaded() { webLoaded = true; for (c in webPending) exec?.invoke(c); webPending.clear() }
    fun page(): String = String(java.util.Base64.getDecoder().decode(sb_page_b64()), Charsets.UTF_8)
    // los dibujos salen por fotogramas completos: el temporizador solo manda lo ya "confirmado" (sbui_wait marca el final del fotograma),
    // así nunca se ve un clear sin el resto. Si el programa se queda quieto 50 ms se manda todo lo pendiente.
    private var committed = 0
    private var lastJs = 0L
    @Volatile var opener: ((String, Long, Long) -> Unit)? = null   // escritorio: abre la ventana (spkui) en un proceso aparte
    @Volatile var assetBase = "https://appassets.androidplatform.net/assets/"
    @Synchronized fun js(s: String) { buf.append(s).append(';'); lastJs = System.nanoTime(); if (buf.length > 60000) { committed = buf.length; flushNow() } }
    @Synchronized fun commit() { committed = buf.length }
    @Synchronized fun flushNow() {
        if (committed == 0 && buf.isNotEmpty() && System.nanoTime() - lastJs > 50_000_000L) committed = buf.length
        if (committed == 0) return
        ready.await()
        val s = buf.substring(0, committed); buf.delete(0, committed); committed = 0
        exec?.invoke(s)
    }
    fun start() {
        if (timer != null) return
        opener?.invoke("spk", 800L, 600L)
        timer = Thread { while (true) { try { Thread.sleep(8); flushNow() } catch (e: Exception) { } } }.also { it.isDaemon = true; it.start() }
    }
    @Synchronized fun newId(): Long = nid++
    @Synchronized fun push(id: Long) { stack.add(id) }
    @Synchronized fun pop() { if (stack.isEmpty()) throw SbError("ui.end(): no hay ningún contenedor abierto"); stack.removeAt(stack.size - 1) }
    fun create(tag: String, x: Long, y: Long, w: Long, h: Long, text: String): Long {
        start()
        val id = newId()
        when (tag) {
            "checkbox" -> texts[id] = "0"
            "select" -> texts[id] = text.split("|")[0]
            "slider" -> texts[id] = text.split("|").getOrElse(2) { "0" }
            "input", "textarea" -> texts[id] = text
        }
        js("sbui.create(${sb_jq(tag)},$x,$y,$w,$h,${sb_jq(text)},$id)")
        return id
    }
}
fun sb_jq(s: String): String {
    val b = StringBuilder("\"")
    for (c in s) when {
        c == '"' -> b.append("\\\""); c == '\\' -> b.append("\\\\"); c == '\n' -> b.append("\\n"); c == '\r' -> b.append("\\r")
        c == '\u2028' -> b.append("\\u2028"); c == '\u2029' -> b.append("\\u2029"); c == '<' -> b.append("\\u003c")
        c.code < 32 -> b.append(String.format("\\u%04x", c.code)); else -> b.append(c)
    }
    return b.append('"').toString()
}
fun sbui_ui_web(path: String, title: String, w: Long, h: Long) {
    val p = path.replace('\\', '/').removePrefix("./")
    val low = p.lowercase()
    // una página que el propio programa acaba de escribir (ruta completa, como las de `plt`)
    val generada = p.startsWith("/") && low.endsWith(".html") && java.io.File(p).isFile
    val htv = low.endsWith(".htv") || low.endsWith(".htx")   // también valen junto al .sb
    if (!htv && !low.endsWith(".html") && !low.endsWith(".htm")) throw SbError("ui.web: en Android se abren páginas .html, .htv o .htx (recibido '$path')")
    if (!generada && (p.contains("..") || (!p.startsWith("assets/") && !(htv && !p.contains("/"))))) throw SbError("ui.web: en Android la página tiene que estar en la carpeta assets/ del programa (recibido '$path')")
    val open = SbUi.webOpener ?: throw SbError("ui.web: esta MainActivity.kt es antigua; bórrala y vuelve a generar con `spk run`")
    SbUi.webStart()
    open(p, w, h)
}
fun sbui_ui_js(code: String) { SbUi.webJs(code) }
fun sbui_ui_web_next(): String = SbUi.webMsgs.poll() ?: ""
fun sbui_window(t: String, w: Long, h: Long) { SbUi.opener?.invoke(t, w, h); SbUi.start(); SbUi.js("sbui.window(${sb_jq(t)},$w,$h)") }
private var sb_paceNext = -1L
private val sb_isAndroid = System.getProperty("java.vm.name") == "Dalvik"
fun sbui_wait(ms: Long) {
    SbUi.start(); SbUi.commit(); SbUi.flushNow()
    while (SbUi.paused && !SbOs.inBackground) Thread.sleep(100)   // app en segundo plano: el programa se detiene aquí
    // ritmo con objetivos absolutos (sueño + espera corta): Thread.sleep se redondea a ~15 ms en Windows y da tirones
    // wait(16) = un fotograma a 60 Hz (16,667 ms), no 16 ms: con 16 se adelanta 1 fotograma cada ~25 y se nota un micro-tirón
    val step = when (ms) { 16L -> 16_666_667L; 33L -> 33_333_333L; else -> maxOf(0L, ms) * 1_000_000L }
    val now = System.nanoTime()
    val target = if (sb_paceNext >= 0 && now < sb_paceNext + step * 4) sb_paceNext + step else now + step
    while (true) {
        val left = target - System.nanoTime()
        if (left <= 0) break
        // en Android parkNanos es preciso: girar con yield() ocuparía un núcleo entero y ahoga el emulador
        if (sb_isAndroid) java.util.concurrent.locks.LockSupport.parkNanos(left)
        else if (left > 20_000_000L) Thread.sleep((left - 18_000_000L) / 1_000_000L) else Thread.yield()
    }
    sb_paceNext = target
}
fun sbui_draw_clear(c: String) { SbUi.start(); SbUi.js("sbui.clear(${sb_jq(c)})") }
fun sbui_draw_text(x: Long, y: Long, t: String, c: String) { SbUi.js("sbui.text($x,$y,${sb_jq(t)},${sb_jq(c)})") }
fun sbui_draw_text_size(x: Long, y: Long, t: String, s: Long, c: String) { SbUi.js("sbui.text($x,$y,${sb_jq(t)},${sb_jq(c)},$s)") }
fun sbui_draw_text_center(y: Long, t: String, s: Long, c: String) { SbUi.js("sbui.textCenter($y,${sb_jq(t)},$s,${sb_jq(c)})") }
fun sbui_ui_font(n: String) { SbUi.js("sbui.font(${sb_jq(n)})") }
fun sbui_draw_stack(gap: Long) { SbUi.js("sbui.stack($gap)") }
fun sbui_draw_stack_text(t: String, s: Long, c: String) { SbUi.js("sbui.stackText(${sb_jq(t)},$s,${sb_jq(c)})") }
fun sbui_draw_stack_image(p: String, w: Long, h: Long) { SbUi.js("sbui.stackImage(${sb_jq(sb_asset_url(p))},$w,$h)") }
fun sbui_draw_stack_space(h: Long) { SbUi.js("sbui.stackSpace($h)") }
fun sbui_draw_stack_ui(id: Long) { SbUi.js("sbui.stackUi($id)") }
fun sbui_draw_stack_end() { SbUi.js("sbui.stackEnd()") }
fun sbui_draw_circle(x: Long, y: Long, r: Long, c: String) { SbUi.js("sbui.circle($x,$y,$r,${sb_jq(c)})") }
fun sbui_draw_rect(x: Long, y: Long, w: Long, h: Long, c: String) { SbUi.js("sbui.rect($x,$y,$w,$h,${sb_jq(c)})") }
fun sbui_draw_line(a: Long, b: Long, c2: Long, d: Long, c: String) { SbUi.js("sbui.line($a,$b,$c2,$d,${sb_jq(c)})") }
fun sbui_draw_shape(k: Long, x: Long, y: Long, w: Long, h: Long, f: String, s: String, g: Long) { SbUi.js("sbui.shape($k,$x,$y,$w,$h,${sb_jq(f)},${sb_jq(s)},$g)") }
fun sbui_ui_media(p: String, x: Long, y: Long, w: Long, h: Long) { SbUi.js(if (p.isEmpty()) "sbui.media('')" else "sbui.media(${sb_jq(sb_asset_url(p))},${sb_jq(p)},$x,$y,$w,$h)") }
fun sb_asset_url(p: String): String = if (p.startsWith("http") || p.startsWith("data:") || p.startsWith("file:")) p else SbUi.assetBase + p.removePrefix("./")
fun sbui_draw_image(p: String, x: Long, y: Long) { SbUi.js("sbui.image(${sb_jq(sb_asset_url(p))},$x,$y)") }
fun sbui_draw_sprite(p: String, sx: Long, sy: Long, sw: Long, sh: Long, x: Long, y: Long, w: Long, h: Long) { SbUi.js("sbui.sprite(${sb_jq(sb_asset_url(p))},$sx,$sy,$sw,$sh,$x,$y,$w,$h)") }
fun sbui_draw_sprite_ex(p: String, sx: Long, sy: Long, sw: Long, sh: Long, x: Long, y: Long, w: Long, h: Long, a: Long, f: Long) { SbUi.js("sbui.spriteEx(${sb_jq(sb_asset_url(p))},$sx,$sy,$sw,$sh,$x,$y,$w,$h,$a,$f)") }
fun sbui_play_tone(hz: Long, ms: Long) { SbUi.js("sbui.tone($hz,$ms)") }
fun sbui_draw_image_size(p: String, x: Long, y: Long, w: Long, h: Long) { SbUi.js("sbui.image(${sb_jq(sb_asset_url(p))},$x,$y,$w,$h)") }
fun sbui_ui_button(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.create("button", x, y, w, h, t)
fun sbui_ui_textbox(x: Long, y: Long, w: Long, h: Long): Long = SbUi.create("input", x, y, w, h, "")
fun sbui_ui_textarea(x: Long, y: Long, w: Long, h: Long): Long = SbUi.create("textarea", x, y, w, h, "")
fun sbui_ui_label(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.create("label", x, y, w, h, t)
fun sbui_ui_checkbox(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.create("checkbox", x, y, w, h, t)
fun sbui_ui_select(x: Long, y: Long, w: Long, h: Long, o: String): Long = SbUi.create("select", x, y, w, h, o)
fun sbui_ui_slider(x: Long, y: Long, w: Long, h: Long, mn: Long, mx: Long, v: Long): Long = SbUi.create("slider", x, y, w, h, "$mn|$mx|$v").also { sb_ranges[it] = mn to mx }
fun sbui_ui_box(kind: Long, gap: Long, cols: Long): Long {
    SbUi.start()
    val id = SbUi.newId()
    SbUi.js("sbui.box(${if (kind == 0L) "0n" else if (kind == 1L) "1n" else "2n"},${maxOf(gap, 0L)},${maxOf(cols, 1L)},$id)")
    SbUi.push(id); return id
}
fun sbui_ui_end() { SbUi.pop(); SbUi.js("sbui.end()") }
fun sbui_ui_set_text(id: Long, t: String) { SbUi.texts[id] = t; SbUi.js("sbui.setText($id,${sb_jq(t)})") }
private val sb_ranges = java.util.concurrent.ConcurrentHashMap<Long, Pair<Long, Long>>()
fun sbui_ui_set(id: Long, prop: String, v: String) {
    // lo que cambia el programa no vuelve como evento: se apunta aquí para poder leerlo enseguida
    when (prop.lowercase()) {
        "checked" -> SbUi.texts[id] = if (v == "true" || v == "1" || v == "True") "1" else "0"
        "value" -> { val r = sb_ranges[id]; val n = v.trim().toDoubleOrNull(); SbUi.texts[id] = if (r != null && n != null) n.toLong().coerceIn(r.first, maxOf(r.first, r.second)).toString() else v }
    }
    SbUi.js("sbui.set($id,${sb_jq(prop)},${sb_jq(v)})")
}
fun sbui_ui_get_text(id: Long): String = SbUi.texts[id] ?: ""
fun sbui_ui_clicked(id: Long): Boolean = SbUi.clicked.remove(id)
fun sbui_ui_checked(id: Long): Boolean = SbUi.texts[id] == "1"
fun sbui_ui_value(id: Long): Long = (SbUi.texts[id] ?: "").trim().toLongOrNull() ?: 0L
fun sbui_ui_theme(n: String) { SbUi.js("sbui.theme(${sb_jq(n)})") }
fun sbui_key_down(k: String): Boolean = SbUi.keys.contains(k)
fun sbui_mouse_x(): Long = SbUi.mx
fun sbui_mouse_y(): Long = SbUi.my
fun sbui_play_sound(p: String) { SbUi.js("sbui.play(${sb_jq(sb_asset_url(p))},false)") }
fun sbui_play_sound_loop(p: String) { SbUi.js("sbui.play(${sb_jq(sb_asset_url(p))},true,1)") }
fun sbui_play_sound_loop_volume(p: String, v: Long) { SbUi.js("sbui.play(${sb_jq(sb_asset_url(p))},true,${v / 100.0})") }
fun sbui_stop_sound() { SbUi.js("sbui.stop()") }
fun sb_page_b64(): String = listOf(
    "PCFkb2N0eXBlIGh0bWw+CjxodG1sIGRhdGEtdGhlbWU9ImRhcmsiPjxoZWFkPjxtZXRhIGNoYXJzZXQ9InV0Zi04Ij48bWV0YSBuYW1lPSJ2aWV3cG9ydCIgY29udGVudD0id2lkdGg9ZGV2aWNlLXdpZHRoLGluaXRpYWwtc2NhbGU9MSI+PHRpdGxlPnNwb3JrPC90aXRsZT4KPHN0eWxlPmh0bWwsYm9keXttYXJnaW46MDtwYWRkaW5nOjA7d2lkdGg6MTAwJTtoZWlnaHQ6MTAwJTtvdmVyZmxvdzpoaWRkZW47Zm9udC1mYW1pbHk6c3lzdGVtLXVpLHNhbnMtc2VyaWZ9OnJvb3R7LS1iZzojMTIxMjEyOy0tZmc6I2VlZTstLXNmOiMxZTFlMWU7LS1wcjojNjc1MEE0fVtkYXRhLXRoZW1lPWxpZ2h0XXstLWJnOiNmYWZhZmE7LS1mZzojMjIyOy0tc2Y6I2ZmZjstLXByOiM2NzUwQTR9Ym9keXtiYWNrZ3JvdW5kOnZhcigtLWJnKTtjb2xvcjp2YXIoLS1mZyl9I3Nwb3JrLWNvbnNvbGV7bWFyZ2luOjA7cGFkZGluZzoxMnB4O2ZvbnQ6MTRweC8xLjQ1IHVpLW1vbm9zcGFjZSxDb25zb2xhcyxtb25vc3BhY2U7d2hpdGUtc3BhY2U6cHJlLXdyYXA7d29yZC1icmVhazpicmVhay13b3JkO2hlaWdodDoxMDAlO2JveC1zaXppbmc6Ym9yZGVyLWJveDtvdmVyZmxvdzphdXRvO2JhY2tncm91bmQ6IzEwMTQxODtjb2xvcjojZTZlNmU2fSNzcGstY2FudmFze3RvdWNoLWFjdGlvbjpub25lO3Bvc2l0aW9uOmFic29sdXRlO2xlZnQ6MDt0b3A6MDt6LWluZGV4OjE7ZGlzcGxheTpibG9ja30jc3BrLXVpLWxheWVye3Bvc2l0aW9uOmFic29sdXRlO2xlZnQ6MDt0b3A6MDt3aWR0aDoxMDAlO2hlaWdodDoxMDAlO3otaW5kZXg6MTA7cG9pbnRlci1ldmVudHM6bm9uZX0uc3BrLWN0cmx7cG9zaXRpb246YWJzb2x1dGU7cG9pbnRlci1ldmVudHM6YXV0bztib3gtc2l6aW5nOmJvcmRlci1ib3h9LnNway1idG57YmFja2dyb3VuZDp2YXIoLS1wcik7Y29sb3I6I2ZmZjtib3JkZXI6MDtib3JkZXItcmFkaXVzOjk5cHg7Zm9udC13ZWlnaHQ6NjAwO2N1cnNvcjpwb2ludGVyO3BhZGRpbmc6NnB4IDE2cHg7Zm9udC1zaXplOjE0cHh9LnNway1pbnB1dHtiYWNrZ3JvdW5kOnZhcigtLXNmKTtjb2xvcjp2YXIoLS1mZyk7Ym9yZGVyOjFweCBzb2xpZCAjODg4O2JvcmRlci1yYWRpdXM6OHB4O3BhZGRpbmc6NnB4IDEycHg7Zm9udDppbmhlcml0O2ZvbnQtc2l6ZToxNHB4O291dGxpbmU6bm9uZX0uc3BrLWxhYmVse2NvbG9yOnZhcigtLWZnKTtmb250LXdlaWdodDo1MDA7Zm9udC1zaXplOjE0cHg7ZGlzcGxheTpmbGV4O2FsaWduLWl0ZW1zOmNlbnRlcjt1c2VyLXNlbGVjdDpub25lfXNlbGVjdHtiYWNrZ3JvdW5kOnZhcigtLXNmKTtjb2xvcjp2YXIoLS1mZyk7Ym9yZGVyOjFweCBzb2xpZCAjODg4O2JvcmRlci1yYWRpdXM6OHB4O3BhZGRpbmc6NnB4fTwvc3R5bGU+PC9oZWFkPgo8Ym9keT48Y2FudmFzIGlkPSJzcGstY2FudmFzIiB3aWR0aD0iODAwIiBoZWlnaHQ9IjUwMCI+PC9jYW52YXM+PGRpdiBpZD0ic3BrLXVpLWxheWVyIj48L2Rpdj4KPHNjcmlwdD4KLy8gLS0tLSBVSSBwYXJhIGVsIG5hdmVnYWRvciAobG8gYcOxYWRlIGBzcGsgaHRtbGAgY3VhbmRvIGVsIHByb2dyYW1hIHVzYSB2ZW50YW5hLCBkaWJ1am8gbyB3aWRnZXRzKSAtLS0tCi8vIE1pc21vIGNvbXBvcnRhbWllbnRvIHF1ZSBsYSB2ZW50YW5hIG5hdGl2YTogbGllbnpvICsgY2FwYSBkZSBjb250cm9sZXM7IHVpX2NsaWNrZWQgLyB1aV9nZXRfdGV4dCAvIHVpX3ZhbHVlIGxlZW4gZWwgZXN0YWRvLgovLyBgLy9Ac2kgZ3J1cG9gIOKApiBgLy9AZmluYCAoc2llbXByZSBzYW5ncmFkb3MpOiBgc3BrIGh0bWxgIHF1aXRhIGxvcyBncnVwb3MgcXVlIGVsIHByb2dyYW1hIG5vIHVzYSAodmVyIGB1aV9wYXJ0c2AgZW4gZW1pdF90cy5ycykuCmNvbnN0IHNidWkgPSAoKCkgPT4gewogIGNvbnN0IF9fc2JhID0gdHlwZW9mIHNiX2Fzc2V0ID09PSAnZnVuY3Rpb24nID8gc2JfYXNzZXQgOiAodSA9PiB1KTsgICAvLyBlbiBsYSB2ZW50YW5hIGRlIGBzcGsgcnVuYCBubyBlc3TDoSBydW50aW1lLmpzOiBsYSBydXRhIHNlIHVzYSB0YWwgY3VhbAogIGNvbnN0IEJSID0gdHlwZW9mIFNwb3JrQnJpZGdlICE9PSAndW5kZWZpbmVkJyA/IFNwb3JrQnJpZGdlIDogbnVsbDsgICAvLyBlbiBBbmRyb2lkLCBLb3RsaW4gcmVjaWJlIGxvcyBldmVudG9zIHkgZ3VhcmRhIGVsIGVzdGFkbwogIGNvbnN0IFMgPSB7IGlkOiAxLCBsYXlvdXQ6IFtdLCBjbGlja2VkOiBuZXcgU2V0KCksIHRleHRzOiBuZXcgTWFwKCksIGtleXM6IG5ldyBTZXQoKSwgbXg6IDAsIG15OiAwLCB0aGVtZTogJ2RhcmsnLCBjbW9kZTogZmFsc2UsIGN4OiAwLCBjeTogMCwgZGlydHk6IGZhbHNlLCBiZzI6IG51bGwsIGtleTogJycgfTsKICBsZXQgcmMgPSBudWxsLCBsZm9udCA9ICcnOyAgIC8vIHJjOiByZWN0w6FuZ3VsbyBkZWwgbGllbnpvIGVuIGNhY2jDqSAoZ2V0Qm91bmRpbmdDbGllbnRSZWN0IGZ1ZXJ6YSBsYXlvdXQgZW4gY2FkYSBtb3ZpbWllbnRvKTsgbGZvbnQ6IMO6bHRpbWEgZnVlbnRlIHB1ZXN0YQogIGNvbnN0IHJlY3QgPSAoKSA9PiByYyB8fCAocmMgPSBjdi5nZXRCb3VuZGluZ0NsaWVudFJlY3QoKSk7CiAgY29uc3QgY3YgPSBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgnc3BrLWNhbnZhcycpLCBsYXllciA9IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCdzcGstdWktbGF5ZXInKTsKICBsZXQgY3R4ID0gY3YuZ2V0Q29udGV4dCgnMmQnKSwgc3ZnID0gbnVsbDsgICAvLyBzdmc6IG1vZG8gdmVjdG9yaWFsIChgd2luZG93KC4uLiwgc3ZnKWApCiAgLy8gdGFtYcOxbyBxdWUgdmUgZWwgcHJvZ3JhbWE7IGVsIGxpZW56byBwdWVkZSB0ZW5lciBTLnJlcyB2ZWNlcyBtw6FzIHDDrXhlbGVzIHBhcmEgcXVlIGFsIGFncmFuZGFyIG5vIHNlIHZlYSBib3Jyb3NvCiAgY29uc3QgTFcgPSAoKSA9PiBTLmZpeGVkID8gUy5maXhlZC53IDogY3Yud2lkdGgsIExIID0gKCkgPT4gUy5maXhlZCA/IFMuZml4ZWQuaCA6IGN2LmhlaWdodDsKICBjb25zdCBQSVggPSBuZXcgTWFwKCk7ICAgLy8gdWkucGl4ZWxzOiB1biBsaWVuem8gYXBhcnRlIHBvciBpZAogIGxldCBvcHMgPSBudWxsLCByZXBsYXkgPSAoKSA9PiBmYWxzZTsgICAvLyBkaWJ1am9zIGRlc2RlIGVsIMO6bHRpbW8gdWkuY2xlYXIsIHBhcmEgcmVwZXRpcmxvcyBhbCBjYW1iaWFyIGRlIHJlc29sdWNpw7NuCiAgY29uc3Qgc2hhcnAgPSBrID0+IHsKICAgIGlmIChzdmcpIHJldHVybjsKICAgIGNvbnN0IGYgPSBTLmZpeGVkLCByZXMgPSBNYXRoLm1heCgxLCBNYXRoLm1pbig0LCBNYXRoLmZsb29yKE1hdGguc3FydCgxNmU2IC8gKGYudyAqIGYuaCkpKSwgTWF0aC5jZWlsKGsgKiAod2luZG93LmRldmljZVBpeGVsUmF0aW8gfHwgMSkgLSAwLjAxKSkpOwogICAgaWYgKHJlcyA9PT0gUy5yZXMpIHJldHVybjsKICAgIGNvbnN0IG9sZCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2NhbnZhcycpOyBvbGQud2lkdGggPSBjdi53aWR0aDsgb2xkLmhlaWdodCA9IGN2LmhlaWdodDsgb2xkLmdldENvbnRleHQoJzJkJykuZHJhd0ltYWdlKGN2LCAwLCAwKTsKICAgIGN2LndpZHRoID0gZi53ICogcmVzOyBjdi5oZWlnaHQgPSBmLmggKiByZXM7IGN0eC5zZXRUcmFuc2Zvcm0ocmVzLCAwLCAwLCByZXMsIDAsIDApOyBTLnJlcyA9IHJlczsgbGZvbnQgPSAnJzsKICAgIGlmICghcmVwbGF5KCkpIGN0eC5kcmF3SW1hZ2Uob2xkLCAwLCAwLCBmLncsIGYuaCk7CiAgfTsKICBjb25zdCByZXNpemUgPSAoKSA9PiB7IGlmIChTLmZpeGVkKSByZXR1cm4gY2VudGVyKCk7IGNvbnN0IHcgPSBNYXRoLm1heCgxLCBpbm5lcldpZHRoKSwgaCA9IE1hdGgubWF4KDEsIGlubmVySGVpZ2h0KTsgaWYgKGN2LndpZHRoID09PSB3ICYmIGN2LmhlaWdodCA9PT0gaCkgcmV0dXJuOwogICAgY29uc3Qgb2xkID0gZG9jdW1lbnQuY3JlYXRlRWxlbWVudCgnY2FudmFzJyk7IG9sZC53aWR0aCA9IGN2LndpZHRoOyBvbGQuaGVpZ2h0ID0gY3YuaGVpZ2h0OyBvbGQuZ2V0Q29udGV4dCgnMmQnKS5kcmF3SW1hZ2UoY3YsIDAsIDApOwogICAgY3Yud2lkdGggPSB3OyBjdi5oZWlnaHQgPSBoOyBsZm9udCA9ICcnOyByYyA9IG51bGw7CiAgICBpZiAoc3ZnKSB7IHN2Zy5zZXRBdHRyaWJ1dGUoJ3dpZHRoJywgdyk7IHN2Zy5zZXRBdHRyaWJ1dGUoJ2hlaWdodCcsIGgpOyB9IGVsc2UgY3R4LmRyYXdJbWFnZShvbGQsIDAsIDApOyB9OwogIC8vIGNvbiB1aV93aW5kb3codCwgdywgaCkgZWwgbGllbnpvIHRpZW5lIGVzZSB0YW1hw7FvIGZpam8geSBxdWVkYSBjZW50cmFkbyBlbiBsYSBww6FnaW5hIChjb21vIGxhIHZlbnRhbmEgbmF0aXZhKQogIC8vIHNpIGxhIHBhbnRhbGxhIGVzIG3DoXMgcGVxdWXDsWEgcXVlIGVsIGxpZW56byAobcOzdmlsKSwgc2UgcmVkdWNlIHBhcmEgcXVlIHF1ZXBhIGVudGVybzsgZW4gbGEgdmVudGFuYSBkZSBzcGt1aSwgYWRlbcOhcywKICAvLyBjcmVjZSBhbCBlc3RpcmFybGEgKHNpbiBkZWZvcm1hcikuIEVuIHVuIG5hdmVnYWRvciBub3JtYWwgbm8gc2UgYWdyYW5kYSAoayDiiaQgMSkKICAvLyBFbiBlbCBXZWJWaWV3IGRlIEFuZHJvaWQgZWwgdmlld3BvcnQgImNyZWNlIiBoYXN0YSBlbCBhbmNobyBkZWwgbGllbnpvIChpbm5lcldpZHRoID0gODAwKSwgYXPDrSBxdWUgc2UgbGltaXRhIGNvbiBzY3JlZW4ud2lkdGgvaGVpZ2h0CiAgY29uc3QgY2VudGVyID0gKCkgPT4geyByYyA9IG51bGw7IGNvbnN0IGYgPSBTLmZpeGVkOyBpZiAoIWYpIHJldHVybjsgZG9jdW1lbnQuZG9jdW1lbnRFbGVtZW50LnN0eWxlLm92ZXJmbG93ID0gJ2hpZGRlbic7IGRvY3VtZW50LmJvZHkuc3R5bGUub3ZlcmZsb3cgPSAnaGlkZGVuJzsKICAgIGNvbnN0IFcgPSBNYXRoLm1pbihpbm5lcldpZHRoLCBzY3JlZW4ud2lkdGggfHwgaW5uZXJXaWR0aCksIEggPSBNYXRoLm1pbihpbm5lckhlaWdodCwgc2NyZWVuLmhlaWdodCB8fCBpbm5lckhlaWdodCk7CiAgICBjb25zdCBrID0gUy5rID0gTWF0aC5taW4odHlwZW9mIHdpbmRvdy5zcGt1aV9lbWl0ID09PSAnZnVuY3Rpb24nIHx8IHdpbmRvdy5TQl9OQVRJVkUgPyBJbmZpbml0eSA6IDEsIFcgLyBmLncsIEggLyBmLmgpIHx8IDE7CiAgICBjb25zdCBsID0gTWF0aC5tYXgoMCwgKFcgLSBmLncgKiBrKSAvIDIpICsgJ3B4JywgdCA9IE1hdGgubWF4KDAsIChIIC0gZi5oICogaykgLyAyKSArICdweCc7CiAgICBmb3IgKGNvbnN0IGVsIG9mIHN2ZyA/IFtjdiwgbGF5ZXIsIHN2Z10gOiBbY3YsIGxheWVyXSkgeyBlbC5zdHlsZS5sZWZ0ID0gbDsgZWwuc3R5bGUudG9wID0gdDsgZWwuc3R5bGUud2lkdGggPSBmLncgKyAncHgnOyBlbC5zdHlsZS5oZWlnaHQgPSBmLmggKyAncHgnOyBlbC5zdHlsZS50cmFuc2Zvcm1PcmlnaW4gPSAnMCAwJzsgZWwuc3R5bGUudHJhbnNmb3JtID0gayAhPT0gMSA/ICdzY2FsZSgnICsgayArICcpJyA6ICcnOyB9CiAgICAvLyBlbCBTVkcgc2UgYWdyYW5kYSBjb24gdmlld0JveCAobm8gY29uIHRyYW5zZm9ybSkgcGFyYSBxdWUgc2UgdmVhIG7DrXRpZG8gZW4gY3VhbHF1aWVyIFdlYlZpZXcKICAgIGlmIChzdmcpIHsgc3ZnLnNldEF0dHJpYnV0ZSgndmlld0JveCcsICcwIDAgJyArIGYudyArICcgJyArIGYuaCk7IHN2Zy5zZXRBdHRyaWJ1dGUoJ3dpZHRoJywgZi53ICogayk7IHN2Zy5zZXRBdHRyaWJ1dGUoJ2hlaWdodCcsIGYuaCAqIGspOyBzdmcuc3R5bGUud2lkdGggPSBmLncgKiBrICsgJ3B4Jzsgc3ZnLnN0eWxlLmhlaWdodCA9IGYuaCAqIGsgKyAncHgnOyBzdmcuc3R5bGUudHJhbnNmb3JtID0gJyc7IH0KICAgIHBsYWNlTGF5ZXIoKTsgc2hhcnAoayk7IH07CiAgLy8gY29uIGBjZW50ZXJgIGxvcyBjb250cm9sZXMgc2UgZGVzcGxhemFuIGVuIGJsb3F1ZSBqdW50byBjb24gbG8gZGlidWphZG8KICAvLyBlbCBjb2xvciBkZSB1aS5jbGVhciBjdWJyZSB0YW1iacOpbiBsbyBxdWUgc29icmEgYWxyZWRlZG9yIGRlIGxhIHZlbnRhbmEKICAvLyB0ZW1hIGRlIGxvcyBjb250cm9sZXMgc2Vnw7puIGVsIGNvbG9yIGRlIGZvbmRvICh1aS5jbGVhcik6IGZvbmRvIGNsYXJvIOKGkiB0",
    "ZW1hIGNsYXJvLCBvc2N1cm8g4oaSIG9zY3Vybzsgbm8gcGlzYSB1biB1aS50aGVtZSgibGlnaHQiLyJkYXJrIikgZXhwbMOtY2l0bwogIGNvbnN0IGF1dG9UaGVtZSA9IGMgPT4gewogICAgaWYgKFMudGhlbWVTZXQgfHwgUy5sYXN0Q2xlYXIgPT09IGMpIHJldHVybjsgUy5sYXN0Q2xlYXIgPSBjOwogICAgdHJ5IHsKICAgICAgY29uc3QgdCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2NhbnZhcycpLmdldENvbnRleHQoJzJkJyk7IHQuZmlsbFN0eWxlID0gJyMwMDAnOyB0LmZpbGxTdHlsZSA9IGM7IGNvbnN0IHYgPSB0LmZpbGxTdHlsZTsKICAgICAgbGV0IHIsIGcsIGI7IGlmICh2WzBdID09PSAnIycpIHsgciA9IHBhcnNlSW50KHYuc2xpY2UoMSwgMyksIDE2KTsgZyA9IHBhcnNlSW50KHYuc2xpY2UoMywgNSksIDE2KTsgYiA9IHBhcnNlSW50KHYuc2xpY2UoNSwgNyksIDE2KTsgfSBlbHNlIHsgY29uc3QgbSA9IHYubWF0Y2goL1tcZC5dKy9nKTsgaWYgKCFtKSByZXR1cm47IHIgPSArbVswXTsgZyA9ICttWzFdOyBiID0gK21bMl07IH0KICAgICAgY29uc3QgbmFtZSA9ICgwLjI5OSAqIHIgKyAwLjU4NyAqIGcgKyAwLjExNCAqIGIpID4gMTUwID8gJ2xpZ2h0JyA6ICdkYXJrJzsKICAgICAgZm9yIChjb25zdCBlIG9mIFtkb2N1bWVudC5kb2N1bWVudEVsZW1lbnQsIGRvY3VtZW50LmJvZHldKSB7IGUuY2xhc3NMaXN0LnJlbW92ZSgnc3otZGFyaycsICdzei1saWdodCcpOyBlLmNsYXNzTGlzdC5hZGQoJ3N6LScgKyBuYW1lKTsgZS5zZXRBdHRyaWJ1dGUoJ2RhdGEtdGhlbWUnLCBuYW1lKTsgfQogICAgfSBjYXRjaCAoZSkge30KICB9OwogIGNvbnN0IG1hcmdpbnMgPSBjID0+IHsgUy5iZyA9IGM7IGZvciAoY29uc3QgZSBvZiBbZG9jdW1lbnQuZG9jdW1lbnRFbGVtZW50LCBkb2N1bWVudC5ib2R5XSkgZS5zdHlsZS5zZXRQcm9wZXJ0eSgnYmFja2dyb3VuZCcsIGMsICdpbXBvcnRhbnQnKTsgfTsKICBjb25zdCBwbGFjZUxheWVyID0gKCkgPT4geyBjb25zdCBrID0gUy5maXhlZCA/IFMuayB8fCAxIDogMTsgbGF5ZXIuc3R5bGUudHJhbnNmb3JtID0gKGsgIT09IDEgPyAnc2NhbGUoJyArIGsgKyAnKSAnIDogJycpICsgKFMuY3ggfHwgUy5jeSA/ICd0cmFuc2xhdGUoJyArIFMuY3ggKyAncHgsJyArIFMuY3kgKyAncHgpJyA6ICcnKTsgfTsKICAvLyBjb24gdWkucm93L2NvbC9ncmlkIG1hbmRhIGVsIGRpc2XDsW8gYXV0b23DoXRpY286IGxhIHDDoWdpbmEgb2N1cGEgbGEgdmVudGFuYSBlbiB2ZXogZGUgdGVuZXIgdGFtYcOxbyBmaWpvCiAgY29uc3QgZmx1aWQgPSAoKSA9PiAhIWxheWVyLnF1ZXJ5U2VsZWN0b3IoJzpzY29wZSA+IFtpZF49ImJveF8iXScpOwogIGNvbnN0IHVuZml4ID0gKCkgPT4gewogICAgaWYgKCFTLmZpeGVkKSByZXR1cm47CiAgICBTLmZpeGVkID0gbnVsbDsgUy5rID0gMTsgUy5yZXMgPSAxOyByYyA9IG51bGw7IGxmb250ID0gJyc7CiAgICBmb3IgKGNvbnN0IGVsIG9mIHN2ZyA/IFtjdiwgbGF5ZXIsIHN2Z10gOiBbY3YsIGxheWVyXSkgeyBlbC5zdHlsZS5sZWZ0ID0gZWwuc3R5bGUudG9wID0gJzAnOyBlbC5zdHlsZS53aWR0aCA9IGVsLnN0eWxlLmhlaWdodCA9IGVsLnN0eWxlLnRyYW5zZm9ybSA9ICcnOyB9CiAgICBsYXllci5zdHlsZS53aWR0aCA9IGxheWVyLnN0eWxlLmhlaWdodCA9ICcxMDAlJzsKICAgIGlmIChzdmcpIHN2Zy5yZW1vdmVBdHRyaWJ1dGUoJ3ZpZXdCb3gnKTsKICAgIGlmICghc3ZnKSBjdHguc2V0VHJhbnNmb3JtKDEsIDAsIDAsIDEsIDAsIDApOwogICAgcmVzaXplKCk7IHJlcGxheSgpOwogIH07CiAgcmVzaXplKCk7IGFkZEV2ZW50TGlzdGVuZXIoJ3Jlc2l6ZScsIHJlc2l6ZSk7IGFkZEV2ZW50TGlzdGVuZXIoJ3Njcm9sbCcsICgpID0+IHsgcmMgPSBudWxsOyB9LCB0cnVlKTsKICBjb25zdCBLRVlNQVAgPSB7IEFycm93TGVmdDogJ2xlZnQnLCBBcnJvd1JpZ2h0OiAncmlnaHQnLCBBcnJvd1VwOiAndXAnLCBBcnJvd0Rvd246ICdkb3duJywgJyAnOiAnc3BhY2UnIH07CiAgY29uc3QgdHlwaW5nID0gZSA9PiBlLnRhcmdldCAmJiAoZS50YXJnZXQudGFnTmFtZSA9PT0gJ0lOUFVUJyB8fCBlLnRhcmdldC50YWdOYW1lID09PSAnVEVYVEFSRUEnIHx8IGUudGFyZ2V0LnRhZ05hbWUgPT09ICdTRUxFQ1QnKTsKICBhZGRFdmVudExpc3RlbmVyKCdrZXlkb3duJywgZSA9PiB7IGlmICh0eXBpbmcoZSkgfHwgZS5yZXBlYXQpIHJldHVybjsgeyBjb25zdCBrID0gS0VZTUFQW2Uua2V5XSB8fCBlLmtleS50b0xvd2VyQ2FzZSgpOyBpZiAoQlIpIEJSLmtleShrLCAxKTsgZWxzZSBTLmtleXMuYWRkKGspOyB9IGlmIChlLmtleS5zdGFydHNXaXRoKCdBcnJvdycpIHx8IGUua2V5ID09PSAnICcpIGUucHJldmVudERlZmF1bHQoKTsgfSwgdHJ1ZSk7CiAgYWRkRXZlbnRMaXN0ZW5lcigna2V5dXAnLCBlID0+IHsgaWYgKHR5cGluZyhlKSkgcmV0dXJuOyB7IGNvbnN0IGsgPSBLRVlNQVBbZS5rZXldIHx8IGUua2V5LnRvTG93ZXJDYXNlKCk7IGlmIChCUikgQlIua2V5KGssIDApOyBlbHNlIFMua2V5cy5kZWxldGUoayk7IH0gfSwgdHJ1ZSk7CiAgLy8gcmF0w7NuIHkgdMOhY3RpbDogbGEgdGVjbGEgYG1vdXNlYCBlc3TDoSBwdWxzYWRhIG1pZW50cmFzIGhheWEgdW4gZGVkbyBvIHVuIGJvdMOzbiBhcHJldGFkbyAoa2V5X2Rvd24oIm1vdXNlIikpCiAgY29uc3QgcG9zID0gZSA9PiB7IGNvbnN0IHIgPSByZWN0KCk7IFMubXggPSAoZS5jbGllbnRYIC0gci5sZWZ0KSAvIChTLmsgfHwgMSkgLSBTLmN4OyBTLm15ID0gKGUuY2xpZW50WSAtIHIudG9wKSAvIChTLmsgfHwgMSkgLSBTLmN5OyBpZiAoQlIpIEJSLm1vdXNlKFMubXgsIFMubXkpOyB9OwogIGNvbnN0IG9uQ3RybCA9IGUgPT4gZS50YXJnZXQgJiYgZS50YXJnZXQuY2xvc2VzdCAmJiBlLnRhcmdldC5jbG9zZXN0KCcuc3BrLWN0cmwnKTsKICBhZGRFdmVudExpc3RlbmVyKCdwb2ludGVybW92ZScsIHBvcywgdHJ1ZSk7CiAgYWRkRXZlbnRMaXN0ZW5lcigncG9pbnRlcmRvd24nLCBlID0+IHsgaWYgKG9uQ3RybChlKSkgcmV0dXJuOyBwb3MoZSk7IGlmIChCUikgQlIua2V5KCdtb3VzZScsIDEpOyBlbHNlIFMua2V5cy5hZGQoJ21vdXNlJyk7IH0sIHRydWUpOwogIGNvbnN0IHVwID0gKCkgPT4geyBpZiAoQlIpIEJSLmtleSgnbW91c2UnLCAwKTsgZWxzZSBTLmtleXMuZGVsZXRlKCdtb3VzZScpOyB9OwogIGFkZEV2ZW50TGlzdGVuZXIoJ3BvaW50ZXJ1cCcsIHVwLCB0cnVlKTsgYWRkRXZlbnRMaXN0ZW5lcigncG9pbnRlcmNhbmNlbCcsIHVwLCB0cnVlKTsKICAvL0BzaSB3aWRnZXRzCiAgY29uc3QgcHV0ID0gKGlkLCB2KSA9PiB7IGlmIChCUikgQlIuaW5wdXQoaWQsIFN0cmluZyh2KSk7IGVsc2UgUy50ZXh0cy5zZXQoaWQsIFN0cmluZyh2KSk7IH07CiAgY29uc3QgYm94ID0gKGlkLCB0YWcsIHRleHQsIHBhcmVudCkgPT4gewogICAgY29uc3QgcCA9ICh0ZXh0IHx8ICc4fDEnKS5zcGxpdCgnfCcpLCBlbCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2RpdicpOwogICAgaWYgKGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCdib3hfJyArIGlkKSkgcmV0dXJuOwogICAgZWwuaWQgPSAnYm94XycgKyBpZDsgZWwuc3R5bGUuY3NzVGV4dCA9ICdib3gtc2l6aW5nOmJvcmRlci1ib3g7cG9pbnRlci1ldmVudHM6bm9uZTttaW4td2lkdGg6MDttaW4taGVpZ2h0OjA7Z2FwOicgKyBwWzBdICsgJ3B4Oyc7CiAgICBpZiAodGFnID09PSAnZ3JpZCcpIHsgZWwuc3R5bGUuZGlzcGxheSA9ICdncmlkJzsgZWwuc3R5bGUuZ3JpZFRlbXBsYXRlQ29sdW1ucyA9ICdyZXBlYXQoJyArIHBbMV0gKyAnLCBtaW5tYXgoMCwgMWZyKSknOyBlbC5zdHlsZS5hbGlnbkl0ZW1zID0gJ2NlbnRlcic7IH0KICAgIGVsc2UgeyBlbC5zdHlsZS5kaXNwbGF5ID0gJ2ZsZXgnOyBlbC5zdHlsZS5mbGV4RGlyZWN0aW9uID0gdGFnID09PSAnY29sJyA/ICdjb2x1bW4nIDogJ3Jvdyc7IGVsLnN0eWxlLmFsaWduSXRlbXMgPSB0YWcgPT09ICdjb2wnID8gJ3N0cmV0Y2gnIDogJ2NlbnRlcic7IH0KICAgIGlmIChwYXJlbnQpIGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCdib3hfJyArIHBhcmVudCkuYXBwZW5kQ2hpbGQoZWwpOwogICAgZWxzZSB7IGVsLnN0eWxlLnBvc2l0aW9uID0gJ2Fic29sdXRlJzsgZWwuc3R5bGUubGVmdCA9ICcwJzsgZWwuc3R5bGUudG9wID0gJzAnOyBlbC5zdHlsZS53aWR0aCA9ICcxMDAlJzsgZWwuc3R5bGUuaGVpZ2h0ID0gJzEwMCUnOyBlbC5zdHlsZS5wYWRkaW5nID0gJzhweCc7IGxheWVyLmFwcGVuZENoaWxkKGVsKTsgdW5maXgoKTsgfQogIH07CiAgY29uc3QgcGxhY2UgPSAoZWwsIHgsIHksIHcsIGgsIHBhcmVudCwgZ3JvdykgPT4gewogICAgaWYgKCFwYXJlbnQpIHsgZWwuc3R5bGUubGVmdCA9IHggKyAncHgnOyBlbC5zdHlsZS50b3AgPSB5ICsgJ3B4JzsgZWwuc3R5bGUud2lkdGggPSB3ICsgJ3B4JzsgZWwuc3R5bGUuaGVpZ2h0ID0gaCArICdweCc7IHJldHVybjsgfQogICAgZWwuc3R5bGUucG9zaXRpb24gPSAncmVsYXRpdmUnOyBlbC5zdHlsZS53aWR0aCA9IHcgPiAwID8gdyArICdweCcgOiAnJzsgZWwuc3R5bGUuaGVpZ2h0ID0gaCA+IDAgPyBoICsgJ3B4JyA6ICcnOwogICAgaWYgKGdyb3cgJiYgISh3ID4gMCkpIHsgZWwuc3R5bGUuZmxleCA9ICcxIDEgYXV0byc7IGVsLnN0eWxlLm1pbldpZHRoID0gJzAnOyB9CiAgfTsKICBjb25zdCBhZGQgPSAoaWQsIHRhZywgeCwgeSwgdywgaCwgdGV4dCwgcGFyZW50KSA9PiB7CiAgICBpZiAodGFnID09PSAncm93JyB8fCB0YWcgPT09ICdjb2wnIHx8IHRhZyA9PT0gJ2dyaWQnKSByZXR1cm4gYm94KGlkLCB0YWcsIHRleHQsIHBhcmVudCk7CiAgICBjb25zdCBob3N0ID0gcGFyZW50ID8gZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoJ2JveF8nICsgcGFyZW50KSA6IGxheWVyOwogICAgY29uc3Qgb2xkID0gZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoJ2N0cmxfJyArIGlkKTsKICAgIGlmIChvbGQpIHsgY29uc3QgYiA9IG9sZC5wYXJlbnRFbGVtZW50ICYmIG9sZC5wYXJlbnRFbGVtZW50LnRhZ05hbWUgPT09ICdMQUJFTCcgPyBvbGQucGFyZW50RWxlbWVudCA6IG9sZDsgcGxhY2UoYiwgeCwgeSwgdywgaCwgcGFyZW50LCB0YWcgPT09ICdpbnB1dCcgfHwgdGFnID09PSAndGV4dGFyZWEnIHx8IHRhZyA9PT0gJ3NlbGVjdCcgfHwgdGFnID09PSAnc2xpZGVyJyk7IHJldHVybjsgfQogICAgaWYgKHRhZyA9PT0gJ2NoZWNrYm94JyB8fCB0YWcgPT09ICdzZWxlY3QnIHx8IHRhZyA9PT0gJ3NsaWRlcicpIHsKICAgICAgY29uc3Qgd3JhcCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2xhYmVsJyk7IHdyYXAuY2xhc3NOYW1lID0gJ3Nway1sYWJlbCBzcGstY3RybCc7IHdyYXAuc3R5bGUuZ2FwID0gJzhweCc7IGxldCBlbDsKICAgICAgaWYgKHRhZyA9PT0gJ2NoZWNrYm94JykgeyBlbCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2lucHV0Jyk7IGVsLnR5cGUgPSAnY2hlY2tib3gnOyBjb25zdCBzcCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ3NwYW4nKTsgc3AudGV4dENvbnRlbnQgPSB0ZXh0OyB3cmFwLmFwcGVuZChlbCwgc3ApOyBlbC5vbmNoYW5nZSA9ICgpID0+IHB1dChpZCwgZWwuY2hlY2tlZCA/ICcxJyA6ICcwJyk7IH0KICAgICAgZWxzZSBpZiAodGFnID09PSAnc2VsZWN0JykgeyBlbCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ3NlbGVjdCcpOyBlbC5jbGFzc05hbWUgPSAnc3otc2VsZWN0JzsgZWwuc3R5bGUuY3NzVGV4dCA9ICd3aWR0aDoxMDAlJzsgdGV4dC5zcGxpdCgnfCcpLmZvckVhY2gobyA9PiB7IGNvbnN0IG9wID0gZG9jdW1lbnQuY3JlYXRlRWxlbWVudCgnb3B0aW9uJyk7IG9wLnZhbHVlID0gbzsgb3AudGV4dENvbnRlbnQgPSBvOyBlbC5hcHBlbmRDaGlsZChvcCk7IH0pOyB3cmFwLmFwcGVuZENoaWxkKGVsKTsgZWwub25jaGFuZ2UgPSAoKSA9PiBwdXQoaWQsIGVsLnZhbHVlKTsgfQogICAgICBlbHNlIHsgY29uc3QgcCA9IHRleHQuc3BsaXQoJ3wnKTsgZWwgPSBkb2N1bWVudC5j",
    "cmVhdGVFbGVtZW50KCdpbnB1dCcpOyBlbC50eXBlID0gJ3JhbmdlJzsgZWwubWluID0gcFswXTsgZWwubWF4ID0gcFsxXTsgZWwudmFsdWUgPSBwWzJdOyBlbC5zdHlsZS53aWR0aCA9ICcxMDAlJzsgd3JhcC5hcHBlbmRDaGlsZChlbCk7IGVsLm9uaW5wdXQgPSAoKSA9PiBwdXQoaWQsIGVsLnZhbHVlKTsgfQogICAgICBlbC5pZCA9ICdjdHJsXycgKyBpZDsgaG9zdC5hcHBlbmRDaGlsZCh3cmFwKTsgcGxhY2Uod3JhcCwgeCwgeSwgdywgaCwgcGFyZW50LCB0YWcgIT09ICdjaGVja2JveCcpOyByZXR1cm47CiAgICB9CiAgICBsZXQgZWw7CiAgICBpZiAodGFnID09PSAnYnV0dG9uJykgeyBlbCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2J1dHRvbicpOyBlbC5jbGFzc05hbWUgPSAnc3otYnRuIHN6LWJ0bi1maWxsZWQgc3BrLWJ0biBzcGstY3RybCc7IGVsLm9uY2xpY2sgPSAoKSA9PiB7IGlmIChCUikgQlIuY2xpY2soaWQpOyBlbHNlIFMuY2xpY2tlZC5hZGQoaWQpOyB9OyB9CiAgICBlbHNlIGlmICh0YWcgPT09ICdpbnB1dCcpIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdpbnB1dCcpOyBlbC5jbGFzc05hbWUgPSAnc3otaW5wdXQgc3BrLWlucHV0IHNway1jdHJsJzsgZWwub25pbnB1dCA9ICgpID0+IHB1dChpZCwgZWwudmFsdWUpOyB9CiAgICBlbHNlIGlmICh0YWcgPT09ICd0ZXh0YXJlYScpIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCd0ZXh0YXJlYScpOyBlbC5jbGFzc05hbWUgPSAnc3otdGV4dGFyZWEgc3BrLWlucHV0IHNway1jdHJsJzsgZWwub25pbnB1dCA9ICgpID0+IHB1dChpZCwgZWwudmFsdWUpOyB9CiAgICBlbHNlIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdkaXYnKTsgZWwuY2xhc3NOYW1lID0gJ3Nway1sYWJlbCBzcGstY3RybCc7IH0KICAgIGVsLmlkID0gJ2N0cmxfJyArIGlkOyBob3N0LmFwcGVuZENoaWxkKGVsKTsgcGxhY2UoZWwsIHgsIHksIHcsIGgsIHBhcmVudCwgdGFnID09PSAnaW5wdXQnIHx8IHRhZyA9PT0gJ3RleHRhcmVhJyk7CiAgICBpZiAodGFnID09PSAnaW5wdXQnIHx8IHRhZyA9PT0gJ3RleHRhcmVhJykgZWwudmFsdWUgPSB0ZXh0IHx8ICcnOyBlbHNlIGVsLmlubmVyVGV4dCA9IHRleHQgfHwgJyc7CiAgfTsKICAvL0BmaW4KICAvL0BzaSBwcm9wcwogIC8vIGPDoW1hcmEgeSBtaWNyw7Nmb25vICh1aS5jYW1lcmEgLyB1aS5taWMpOiB1bmEgZXRpcXVldGEgcGFzYSBhIHNlciB2aXNvciBvIG1lZGlkb3IgZGUgbml2ZWwKICBjb25zdCBhdiA9IChpZCwgZWwsIGtpbmQsIHYpID0+IHsKICAgIGlmIChlbC5fX3N0b3ApIHsgZWwuX19zdG9wKCk7IGVsLl9fc3RvcCA9IG51bGw7IH0KICAgIGVsLnRleHRDb250ZW50ID0gJyc7IHB1dChpZCwgJzAnKTsgICAvLyB1aS52YWx1ZShpZCk6IGPDoW1hcmEgMC8xLCBtaWNyw7Nmb25vIDAuLjEwMAogICAgaWYgKCF2KSByZXR1cm47CiAgICBsZXQgb2ZmID0gZmFsc2UsIHN0cmVhbSA9IG51bGwsIHRpbWVyID0gMCwgYWMgPSBudWxsLCB3YWtlID0gbnVsbDsKICAgIGVsLl9fc3RvcCA9ICgpID0+IHsgb2ZmID0gdHJ1ZTsgY2xlYXJJbnRlcnZhbCh0aW1lcik7IGlmIChzdHJlYW0pIHN0cmVhbS5nZXRUcmFja3MoKS5mb3JFYWNoKHQgPT4gdC5zdG9wKCkpOyBpZiAoYWMpIGFjLmNsb3NlKCkuY2F0Y2goKCkgPT4ge30pOyBpZiAod2FrZSkgcmVtb3ZlRXZlbnRMaXN0ZW5lcigncG9pbnRlcmRvd24nLCB3YWtlLCB0cnVlKTsgfTsKICAgIGNvbnN0IGZhaWwgPSBlID0+IHsgaWYgKCFvZmYpIGVsLnRleHRDb250ZW50ID0gKGtpbmQgPT09ICdjYW1lcmEnID8gJ1NpbiBjw6FtYXJhOiAnIDogJ1NpbiBtaWNyw7Nmb25vOiAnKSArICgoZSAmJiBlLm1lc3NhZ2UpIHx8IGUpOyB9OwogICAgY29uc3QgbWQgPSBuYXZpZ2F0b3IubWVkaWFEZXZpY2VzOwogICAgaWYgKCFtZCB8fCAhbWQuZ2V0VXNlck1lZGlhKSByZXR1cm4gZmFpbCgnbGEgcMOhZ2luYSB0aWVuZSBxdWUgc2VyIGh0dHBzLCBsb2NhbGhvc3QgbyBsYSB2ZW50YW5hIGRlIHNwaycpOwogICAgbWQuZ2V0VXNlck1lZGlhKGtpbmQgPT09ICdjYW1lcmEnID8geyB2aWRlbzogeyBmYWNpbmdNb2RlOiB2IH0gfSA6IHsgYXVkaW86IHRydWUgfSkudGhlbihzID0+IHsKICAgICAgaWYgKG9mZikgeyBzLmdldFRyYWNrcygpLmZvckVhY2godCA9PiB0LnN0b3AoKSk7IHJldHVybjsgfQogICAgICBzdHJlYW0gPSBzOwogICAgICBpZiAoa2luZCA9PT0gJ2NhbWVyYScpIHsKICAgICAgICBjb25zdCB2aWRlbyA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ3ZpZGVvJyk7IHZpZGVvLmF1dG9wbGF5ID0gdHJ1ZTsgdmlkZW8ubXV0ZWQgPSB0cnVlOyB2aWRlby5wbGF5c0lubGluZSA9IHRydWU7CiAgICAgICAgdmlkZW8uc3R5bGUuY3NzVGV4dCA9ICd3aWR0aDoxMDAlO2hlaWdodDoxMDAlO29iamVjdC1maXQ6Y29udGFpbjtiYWNrZ3JvdW5kOiMwMDAnOwogICAgICAgIHZpZGVvLnNyY09iamVjdCA9IHM7IGVsLmFwcGVuZENoaWxkKHZpZGVvKTsgdmlkZW8ucGxheSgpLmNhdGNoKCgpID0+IHt9KTsgcHV0KGlkLCAnMScpOyByZXR1cm47CiAgICAgIH0KICAgICAgY29uc3QgdHJhY2sgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdkaXYnKSwgYmFyID0gZG9jdW1lbnQuY3JlYXRlRWxlbWVudCgnZGl2Jyk7CiAgICAgIHRyYWNrLnN0eWxlLmNzc1RleHQgPSAnd2lkdGg6MTAwJTtoZWlnaHQ6MTAwJTttaW4taGVpZ2h0OjhweDtiYWNrZ3JvdW5kOiM4ODg0O2JvcmRlci1yYWRpdXM6NnB4O292ZXJmbG93OmhpZGRlbic7CiAgICAgIGJhci5zdHlsZS5jc3NUZXh0ID0gJ3dpZHRoOjA7aGVpZ2h0OjEwMCU7YmFja2dyb3VuZDojM2ZiZjZmJzsgdHJhY2suYXBwZW5kQ2hpbGQoYmFyKTsgZWwuYXBwZW5kQ2hpbGQodHJhY2spOwogICAgICBjb25zdCBBQyA9IHdpbmRvdy5BdWRpb0NvbnRleHQgfHwgd2luZG93LndlYmtpdEF1ZGlvQ29udGV4dDsgYWMgPSBuZXcgQUMoKTsKICAgICAgY29uc3QgYW4gPSBhYy5jcmVhdGVBbmFseXNlcigpOyBhbi5mZnRTaXplID0gMTAyNDsgYWMuY3JlYXRlTWVkaWFTdHJlYW1Tb3VyY2UocykuY29ubmVjdChhbik7CiAgICAgIHdha2UgPSAoKSA9PiB7IGlmIChhYy5zdGF0ZSA9PT0gJ3N1c3BlbmRlZCcpIGFjLnJlc3VtZSgpOyB9OyB3YWtlKCk7IGFkZEV2ZW50TGlzdGVuZXIoJ3BvaW50ZXJkb3duJywgd2FrZSwgdHJ1ZSk7ICAgLy8gZWwgbmF2ZWdhZG9yIHB1ZWRlIHBlZGlyIHVuIHRvcXVlCiAgICAgIGNvbnN0IGRhdGEgPSBuZXcgVWludDhBcnJheShhbi5mZnRTaXplKTsgbGV0IGxhc3QgPSAwOwogICAgICB0aW1lciA9IHNldEludGVydmFsKCgpID0+IHsKICAgICAgICBhbi5nZXRCeXRlVGltZURvbWFpbkRhdGEoZGF0YSk7IGxldCBzdW0gPSAwOyBmb3IgKGNvbnN0IGQgb2YgZGF0YSkgc3VtICs9IChkIC0gMTI4KSAqIChkIC0gMTI4KTsKICAgICAgICBjb25zdCBsZXZlbCA9IE1hdGgubWluKDEwMCwgTWF0aC5yb3VuZChNYXRoLnNxcnQoc3VtIC8gZGF0YS5sZW5ndGgpIC8gMTI4ICogMzAwKSk7CiAgICAgICAgYmFyLnN0eWxlLndpZHRoID0gbGV2ZWwgKyAnJSc7IGlmIChsZXZlbCAhPT0gbGFzdCkgeyBsYXN0ID0gbGV2ZWw7IHB1dChpZCwgU3RyaW5nKGxldmVsKSk7IH0KICAgICAgfSwgODApOwogICAgfSkuY2F0Y2goZmFpbCk7CiAgfTsKICAvL0BmaW4KICAvL0BzaSB3aWRnZXRzCiAgY29uc3QgY3JlYXRlID0gKHRhZywgeCwgeSwgdywgaCwgdGV4dCwgZmlkKSA9PiB7CiAgICBjb25zdCBpZCA9IGZpZCAhPT0gdW5kZWZpbmVkID8gTnVtYmVyKGZpZCkgOiBTLmlkKys7CiAgICBjb25zdCBpbml0ID0gdGFnID09PSAnY2hlY2tib3gnID8gJzAnIDogdGFnID09PSAnc2VsZWN0JyA/IHRleHQuc3BsaXQoJ3wnKVswXSA6IHRhZyA9PT0gJ3NsaWRlcicgPyAodGV4dC5zcGxpdCgnfCcpWzJdID8/ICcwJykgOiAodGFnID09PSAnaW5wdXQnIHx8IHRhZyA9PT0gJ3RleHRhcmVhJykgPyB0ZXh0IDogbnVsbDsKICAgIGlmIChpbml0ICE9PSBudWxsKSBTLnRleHRzLnNldChpZCwgaW5pdCk7CiAgICBhZGQoaWQsIHRhZywgTnVtYmVyKHgpLCBOdW1iZXIoeSksIE51bWJlcih3KSwgTnVtYmVyKGgpLCB0ZXh0LCBTLmxheW91dC5sZW5ndGggPyBTLmxheW91dFtTLmxheW91dC5sZW5ndGggLSAxXSA6IDApOwogICAgcmV0dXJuIEJpZ0ludChpZCk7CiAgfTsKICAvL0BmaW4KICAvL0BzaSBpbWFnZXMKICBjb25zdCBpbWdzID0gbmV3IE1hcCgpLCBpbWcgPSB1ID0+IHsKICAgIGNvbnN0IGtleSA9IHR5cGVvZiBTQl9GSUxFUyAhPT0gJ3VuZGVmaW5lZCcgJiYgU0JfRklMRVMuZ2V0KHUpIHx8IF9fc2JhKHUpOyAgIC8vIGxvIGJhamFkbyBjb24gbmV0LmRvd25sb2FkIGVzdMOhIGVuIG1lbW9yaWEKICAgIGxldCBpID0gaW1ncy5nZXQoa2V5KTsKICAgIGlmICghaSkgewogICAgICAvLyBzaSBubyBlc3TDoSBqdW50byBhIGxhIHDDoWdpbmEsIHNlIHBydWViYSBlbiBhc3NldHMvaW1nLyB5IGVuIGltZy8KICAgICAgaSA9IG5ldyBJbWFnZSgpOyBjb25zdCBhbHQgPSBrZXkgIT09IHUgfHwgL14oPzpbYS16XSs6fFwvfGFzc2V0c1wvfGltZ1wvKS9pLnRlc3QodSkgPyBbXSA6IFsnYXNzZXRzL2ltZy8nICsgdSwgJ2ltZy8nICsgdV07CiAgICAgIGkub25lcnJvciA9ICgpID0+IHsgY29uc3QgbiA9IGFsdC5zaGlmdCgpOyBpZiAobikgaS5zcmMgPSBuOyB9OwogICAgICBpLmFkZEV2ZW50TGlzdGVuZXIoJ2xvYWQnLCAoKSA9PiB7IFMuZGlydHkgPSB0cnVlOyB9KTsKICAgICAgaS5zcmMgPSBrZXk7IGltZ3Muc2V0KGtleSwgaSk7CiAgICB9CiAgICByZXR1cm4gaTsKICB9OwogIC8vQGZpbgogIC8vQHNpIHNvdW5kCiAgbGV0IGF1ZGlvID0gbnVsbCwgYWN0eCA9IG51bGw7CiAgLy9AZmluCiAgLy8gdWkuZm9udDogZmFtaWxpYSBwYXJhIGVsIHRleHRvIGRpYnVqYWRvIChzaSBubyBleGlzdGUsIG1vbm9lc3BhY2lhZGEpIHkgcGFyYSBsb3MgY29udHJvbGVzCiAgbGV0IGZhbWlseSA9ICcnLCBTVCA9IG51bGw7CiAgY29uc3QgZm9udE9mID0gKHNpemUsIG5hbWUpID0+IHNpemUgKyAncHggJyArIChuYW1lID8gJyInICsgbmFtZSArICciLCAnIDogJycpICsgJ21vbm9zcGFjZSc7CiAgY29uc3Qgc2V0Rm9udCA9IGYgPT4geyBpZiAoZiAhPT0gbGZvbnQpIGN0eC5mb250ID0gbGZvbnQgPSBmOyB9OwogIC8vQHNpIHN0YWNrCiAgLy8gY29sdW1uYSBhdXRvbcOhdGljYSAodWkuc3RhY2spOiBzZSBhcHVudGFuIGxvcyBlbGVtZW50b3MgeSBhbCBjZXJyYXIgc2UgbWlkZW4geSBzZSBjZW50cmFuCiAgY29uc3QgbGF5b3V0U3RhY2sgPSAoKSA9PiB7CiAgICBjb25zdCBnYXAgPSBTVC5nYXAsIFcgPSBMVygpLCBIID0gTEgoKSwgbWF4VyA9IE1hdGgubWF4KDQwLCBXIC0gMTYpLCByb3dzID0gW107CiAgICBmb3IgKGNvbnN0IG0gb2YgU1QuaXRlbXMpIHsKICAgICAgaWYgKG1bMF0gPT09ICd0ZXh0JykgewogICAgICAgIGNvbnN0IFssIHQsIHNpemUsIGMsIG5hbWVdID0gbTsgc2V0Rm9udChmb250T2Yoc2l6ZSwgbmFtZSkpOwogICAgICAgIGNvbnN0IGxpbmVzID0gWycnXTsgICAvLyBzaSBubyBjYWJlLCBzZSBwYXJ0ZSBwb3IgcGFsYWJyYXMKICAgICAgICBmb3IgKGNvbnN0IHdvcmQgb2YgdC5zcGxpdCgnICcpKSB7IGNvbnN0IGN1ciA9IGxpbmVzW2xpbmVzLmxlbmd0aCAtIDFdLCBuZXh0ID0gY3VyID8gY3VyICsgJyAnICsgd29yZCA6IHdvcmQ7IGlmIChjdXIgJiYgY3R4Lm1lYXN1cmVUZXh0KG5leHQpLndpZHRoID4gbWF4VykgbGluZXMucHVzaCh3b3JkKTsgZWxzZSBsaW5lc1tsaW5lcy5sZW5ndGggLSAxXSA9IG5leHQ7IH0KICAgICAgICBjb25zdCBsaCA9IE1hdGgucm91bmQoc2l6ZSAqIDEuMyk7CiAgICAgICAgcm93cy5wdXNoKHsgaDogbGggKiBsaW5lcy5sZW5ndGgsIGRyYXc6IHkgPT4geyBjdHguZmlsbFN0eWxlID0gYzsgc2V0Rm9udChmb250T2Yoc2l6ZSwgbmFtZSkpOyBsaW5lcy5mb3JFYWNoKChsLCBpKSA9PiBjdHguZmlsbFRleHQobCwgTWF0aC5yb3Vu",
    "ZCgoVyAtIGN0eC5tZWFzdXJlVGV4dChsKS53aWR0aCkgLyAyIC0gUy5jeCksIHkgKyBpICogbGggKyBzaXplIC0gUy5jeSkpOyB9IH0pOwogICAgICB9IGVsc2UgaWYgKG1bMF0gPT09ICdpbWFnZScpIHsgICAvLyBsYXMgaW3DoWdlbmVzIHNlZ3VpZGFzIGNvbXBhcnRlbiBmaWxhCiAgICAgICAgbGV0IHJvdyA9IHJvd3Nbcm93cy5sZW5ndGggLSAxXTsKICAgICAgICBpZiAoIXJvdyB8fCAhcm93LmltZ3MgfHwgcm93LncgKyBnYXAgKyBtWzJdID4gbWF4VykgeyByb3cgPSB7IGg6IDAsIHc6IC1nYXAsIGltZ3M6IFtdIH07IHJvd3MucHVzaChyb3cpOyB9CiAgICAgICAgcm93LmltZ3MucHVzaChtKTsgcm93LncgKz0gZ2FwICsgbVsyXTsgcm93LmggPSBNYXRoLm1heChyb3cuaCwgbVszXSk7CiAgICAgIH0gZWxzZSBpZiAobVswXSA9PT0gJ3NwYWNlJykgcm93cy5wdXNoKHsgaDogbVsxXSwgZHJhdzogKCkgPT4ge30gfSk7CiAgICAgIGVsc2UgewogICAgICAgIGNvbnN0IGVsID0gZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoJ2N0cmxfJyArIG1bMV0pOyBpZiAoIWVsKSBjb250aW51ZTsKICAgICAgICBjb25zdCBiID0gZWwucGFyZW50RWxlbWVudCAmJiBlbC5wYXJlbnRFbGVtZW50LnRhZ05hbWUgPT09ICdMQUJFTCcgPyBlbC5wYXJlbnRFbGVtZW50IDogZWw7CiAgICAgICAgYi5kYXRhc2V0LnN0YWNrID0gJzEnOwogICAgICAgIHJvd3MucHVzaCh7IGg6IGIub2Zmc2V0SGVpZ2h0LCBkcmF3OiB5ID0+IHsgYi5zdHlsZS5wb3NpdGlvbiA9ICdhYnNvbHV0ZSc7IGIuc3R5bGUubGVmdCA9IE1hdGgucm91bmQoKFcgLSBiLm9mZnNldFdpZHRoKSAvIDIgLSBTLmN4KSArICdweCc7IGIuc3R5bGUudG9wID0gTWF0aC5yb3VuZCh5IC0gUy5jeSkgKyAncHgnOyB9IH0pOwogICAgICB9CiAgICB9CiAgICBsZXQgeSA9IE1hdGgubWF4KDAsIE1hdGgucm91bmQoKEggLSByb3dzLnJlZHVjZSgocywgcikgPT4gcyArIHIuaCwgMCkgLSBnYXAgKiBNYXRoLm1heCgwLCByb3dzLmxlbmd0aCAtIDEpKSAvIDIpKTsKICAgIGZvciAoY29uc3QgciBvZiByb3dzKSB7CiAgICAgIGlmIChyLmltZ3MpIHsKICAgICAgICBsZXQgeCA9IE1hdGgucm91bmQoKFcgLSByLncpIC8gMiAtIFMuY3gpOwogICAgICAgIGZvciAoY29uc3QgWywgdSwgdywgaF0gb2Ygci5pbWdzKSB7IGNvbnN0IGkgPSBpbWcodSksIHB4ID0geCwgcHkgPSB5ICsgTWF0aC5yb3VuZCgoci5oIC0gaCkgLyAyKSAtIFMuY3ksIGQgPSAoKSA9PiB7IGlmIChpLm5hdHVyYWxXaWR0aCkgY3R4LmRyYXdJbWFnZShpLCBweCwgcHksIHcsIGgpOyB9OyBpZiAoaS5jb21wbGV0ZSkgZCgpOyBlbHNlIGkuYWRkRXZlbnRMaXN0ZW5lcignbG9hZCcsIGQsIHsgb25jZTogdHJ1ZSB9KTsgeCArPSB3ICsgZ2FwOyB9CiAgICAgIH0gZWxzZSByLmRyYXcoeSk7CiAgICAgIHkgKz0gci5oICsgZ2FwOwogICAgfQogICAgU1QgPSBudWxsOwogIH07CiAgLy9AZmluCiAgLy9Ac2kgdmlzdGEKICAvLyBtb2RvIFNWRzogdW4gwqtjdHjCuyBjb24gbGFzIG1pc21hcyBmdW5jaW9uZXMgZGVsIGxpZW56byBxdWUgZGlidWphIGVsZW1lbnRvcyB2ZWN0b3JpYWxlcy4gVHJhcyB1aS5jbGVhciBzZQogIC8vIHJldXRpbGl6YW4gbG9zIGRlbCBmb3RvZ3JhbWEgYW50ZXJpb3IgKHNpbiBwYXJwYWRlbykgeSBsb3MgcXVlIHNvYnJlbiBzZSBxdWl0YW4gYW50ZXMgZGUgcGludGFyCiAgY29uc3Qgc3ZnQ29udGV4dCA9IGVsID0+IHsKICAgIGNvbnN0IE5TID0gJ2h0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnJywgbWVhc3VyZSA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2NhbnZhcycpLmdldENvbnRleHQoJzJkJyk7CiAgICBsZXQgYXQgPSAwLCBwZW5kaW5nID0gZmFsc2UsIHRmID0gJycsIHBhdGggPSBudWxsOwogICAgY29uc3Qgc2F2ZWQgPSBbXTsKICAgIGNvbnN0IHN3ZWVwID0gKCkgPT4geyBwZW5kaW5nID0gZmFsc2U7IHdoaWxlIChlbC5jaGlsZE5vZGVzLmxlbmd0aCA+IGF0KSBlbC5sYXN0Q2hpbGQucmVtb3ZlKCk7IH07CiAgICBjb25zdCBzZXQgPSAobiwgYXR0cnMpID0+IHsgZm9yIChjb25zdCBrIGluIGF0dHJzKSB7IGNvbnN0IHYgPSBTdHJpbmcoYXR0cnNba10pOyBpZiAobi5nZXRBdHRyaWJ1dGUoaykgIT09IHYpIG4uc2V0QXR0cmlidXRlKGssIHYpOyB9IHJldHVybiBuOyB9OwogICAgY29uc3Qgbm9kZSA9ICh0YWcsIGF0dHJzKSA9PiB7CiAgICAgIGlmIChhdCA+PSAyMDAwMCkgeyBlbC5maXJzdENoaWxkLnJlbW92ZSgpOyBhdC0tOyB9ICAgLy8gc2luIHVpLmNsZWFyIG5vIHNlIGFjdW11bGEgc2luIGzDrW1pdGUKICAgICAgbGV0IG4gPSBlbC5jaGlsZE5vZGVzW2F0XTsKICAgICAgaWYgKCFuIHx8IG4ubG9jYWxOYW1lICE9PSB0YWcpIHsgY29uc3QgbSA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnROUyhOUywgdGFnKTsgaWYgKG4pIGVsLnJlcGxhY2VDaGlsZChtLCBuKTsgZWxzZSBlbC5hcHBlbmRDaGlsZChtKTsgbiA9IG07IH0KICAgICAgYXQrKzsKICAgICAgcmV0dXJuIHNldChuLCBhdHRycyk7CiAgICB9OwogICAgY29uc3Qgb3BhcXVlID0gYyA9PiAhL14ocmdiYXxoc2xhfHRyYW5zcGFyZW50KXxeIyhbMC05YS1mXXs0fXxbMC05YS1mXXs4fSkkL2kudGVzdChTdHJpbmcoYykudHJpbSgpKTsKICAgIGNvbnN0IGJveCA9ICh4LCB5LCB3LCBoKSA9PiAoeyB4OiBNYXRoLm1pbih4LCB4ICsgdyksIHk6IE1hdGgubWluKHksIHkgKyBoKSwgd2lkdGg6IE1hdGguYWJzKHcpLCBoZWlnaHQ6IE1hdGguYWJzKGgpIH0pOwogICAgcmV0dXJuIHsKICAgICAgZmlsbFN0eWxlOiAnIzAwMCcsIHN0cm9rZVN0eWxlOiAnIzAwMCcsIGZvbnQ6ICcxMHB4IG1vbm9zcGFjZScsCiAgICAgIGNsZWFyUmVjdCgpIHsgYXQgPSAwOyBpZiAoIXBlbmRpbmcpIHsgcGVuZGluZyA9IHRydWU7IHJlcXVlc3RBbmltYXRpb25GcmFtZShzd2VlcCk7IH0gfSwKICAgICAgZmlsbFJlY3QoeCwgeSwgdywgaCkgewogICAgICAgIGlmICghdGYgJiYgeCA8PSAwICYmIHkgPD0gMCAmJiB4ICsgdyA+PSBMVygpICYmIHkgKyBoID49IExIKCkgJiYgb3BhcXVlKHRoaXMuZmlsbFN0eWxlKSkgeyBhdCA9IDA7IGlmICghcGVuZGluZykgeyBwZW5kaW5nID0gdHJ1ZTsgcmVxdWVzdEFuaW1hdGlvbkZyYW1lKHN3ZWVwKTsgfSB9CiAgICAgICAgbm9kZSgncmVjdCcsIHsgLi4uYm94KHgsIHksIHcsIGgpLCBmaWxsOiB0aGlzLmZpbGxTdHlsZSwgdHJhbnNmb3JtOiB0ZiB9KTsKICAgICAgfSwKICAgICAgYmVnaW5QYXRoKCkgeyBwYXRoID0geyBkOiAnJywgYXJjOiBudWxsIH07IH0sCiAgICAgIGFyYyh4LCB5LCByKSB7IHBhdGguYXJjID0gW3gsIHksIHJdOyB9LAogICAgICBtb3ZlVG8oeCwgeSkgeyBwYXRoLmQgKz0gJ00nICsgeCArICcgJyArIHk7IH0sCiAgICAgIGxpbmVUbyh4LCB5KSB7IHBhdGguZCArPSAnTCcgKyB4ICsgJyAnICsgeTsgfSwKICAgICAgZmlsbCgpIHsgaWYgKHBhdGggJiYgcGF0aC5hcmMpIG5vZGUoJ2NpcmNsZScsIHsgY3g6IHBhdGguYXJjWzBdLCBjeTogcGF0aC5hcmNbMV0sIHI6IE1hdGgubWF4KDAsIHBhdGguYXJjWzJdKSwgZmlsbDogdGhpcy5maWxsU3R5bGUsIHRyYW5zZm9ybTogdGYgfSk7IH0sCiAgICAgIHN0cm9rZSgpIHsgaWYgKHBhdGgpIG5vZGUoJ3BhdGgnLCB7IGQ6IHBhdGguZCwgc3Ryb2tlOiB0aGlzLnN0cm9rZVN0eWxlLCAnc3Ryb2tlLXdpZHRoJzogMSwgZmlsbDogJ25vbmUnLCB0cmFuc2Zvcm06IHRmIH0pOyB9LAogICAgICBmaWxsVGV4dCh0LCB4LCB5KSB7CiAgICAgICAgY29uc3QgbiA9IG5vZGUoJ3RleHQnLCB7IHgsIHksIGZpbGw6IHRoaXMuZmlsbFN0eWxlLCB0cmFuc2Zvcm06IHRmLCBzdHlsZTogJ3doaXRlLXNwYWNlOnByZTtmb250OicgKyB0aGlzLmZvbnQgfSk7CiAgICAgICAgaWYgKG4udGV4dENvbnRlbnQgIT09IFN0cmluZyh0KSkgbi50ZXh0Q29udGVudCA9IHQ7CiAgICAgIH0sCiAgICAgIG1lYXN1cmVUZXh0KHQpIHsgbWVhc3VyZS5mb250ID0gdGhpcy5mb250OyByZXR1cm4gbWVhc3VyZS5tZWFzdXJlVGV4dCh0KTsgfSwKICAgICAgZHJhd0ltYWdlKGksIC4uLmEpIHsKICAgICAgICBpZiAoIWkubmF0dXJhbFdpZHRoKSByZXR1cm47CiAgICAgICAgaWYgKGEubGVuZ3RoIDwgOCkgewogICAgICAgICAgY29uc3QgW3gsIHksIHcgPSBpLm5hdHVyYWxXaWR0aCwgaCA9IGkubmF0dXJhbEhlaWdodF0gPSBhOwogICAgICAgICAgbm9kZSgnaW1hZ2UnLCB7IGhyZWY6IGkuc3JjLCAuLi5ib3goeCwgeSwgdywgaCksIHByZXNlcnZlQXNwZWN0UmF0aW86ICdub25lJywgdHJhbnNmb3JtOiB0ZiB9KTsKICAgICAgICB9IGVsc2UgeyAgIC8vIHRyb3pvIGRlIHVuYSBob2phIGRlIHNwcml0ZXM6IHVuIDxzdmc+IGludGVyaW9yIHF1ZSByZWNvcnRhCiAgICAgICAgICBjb25zdCBbc3gsIHN5LCBzdywgc2gsIHgsIHksIHcsIGhdID0gYSwgZyA9IG5vZGUoJ2cnLCB7IHRyYW5zZm9ybTogdGYgfSk7CiAgICAgICAgICBjb25zdCBzID0gZy5maXJzdENoaWxkIHx8IGcuYXBwZW5kQ2hpbGQoZG9jdW1lbnQuY3JlYXRlRWxlbWVudE5TKE5TLCAnc3ZnJykpOwogICAgICAgICAgc2V0KHMsIHsgLi4uYm94KHgsIHksIHcsIGgpLCB2aWV3Qm94OiBbc3gsIHN5LCBzdywgc2hdLmpvaW4oJyAnKSwgcHJlc2VydmVBc3BlY3RSYXRpbzogJ25vbmUnIH0pOwogICAgICAgICAgY29uc3QgbSA9IHMuZmlyc3RDaGlsZCB8fCBzLmFwcGVuZENoaWxkKGRvY3VtZW50LmNyZWF0ZUVsZW1lbnROUyhOUywgJ2ltYWdlJykpOwogICAgICAgICAgc2V0KG0sIHsgaHJlZjogaS5zcmMsIHdpZHRoOiBpLm5hdHVyYWxXaWR0aCwgaGVpZ2h0OiBpLm5hdHVyYWxIZWlnaHQgfSk7CiAgICAgICAgfQogICAgICB9LAogICAgICBzaGFwZShrLCB4LCB5LCB3LCBoLCBmaWxsLCBzdHJva2UsIGcpIHsKICAgICAgICBjb25zdCBhID0geyBmaWxsLCBzdHJva2UsICdzdHJva2Utd2lkdGgnOiBnLCB0cmFuc2Zvcm06IHRmIH07CiAgICAgICAgaWYgKGsgPT09IDApIG5vZGUoJ3JlY3QnLCB7IC4uLmJveCh4LCB5LCB3LCBoKSwgLi4uYSB9KTsKICAgICAgICBlbHNlIGlmIChrID09PSAxKSBub2RlKCdlbGxpcHNlJywgeyBjeDogeCwgY3k6IHksIHJ4OiBNYXRoLmFicyh3KSAvIDIsIHJ5OiBNYXRoLmFicyhoKSAvIDIsIC4uLmEgfSk7CiAgICAgICAgZWxzZSBub2RlKCdsaW5lJywgeyB4MTogeCwgeTE6IHksIHgyOiB3LCB5MjogaCwgJ3N0cm9rZS1saW5lY2FwJzogJ3JvdW5kJywgLi4uYSB9KTsKICAgICAgfSwKICAgICAgc2F2ZSgpIHsgc2F2ZWQucHVzaCh0Zik7IH0sIHJlc3RvcmUoKSB7IHRmID0gc2F2ZWQucG9wKCkgPz8gJyc7IH0sCiAgICAgIHRyYW5zbGF0ZSh4LCB5KSB7IHRmICs9ICd0cmFuc2xhdGUoJyArIHggKyAnICcgKyB5ICsgJyknOyB9LAogICAgICByb3RhdGUocikgeyB0ZiArPSAncm90YXRlKCcgKyByICogMTgwIC8gTWF0aC5QSSArICcpJzsgfSwKICAgICAgc2NhbGUoeCwgeSkgeyB0ZiArPSAnc2NhbGUoJyArIHggKyAnICcgKyB5ICsgJyknOyB9LAogICAgfTsKICB9OwogIGNvbnN0IHRvU3ZnID0gKCkgPT4gewogICAgaWYgKHN2ZykgcmV0dXJuOwogICAgc3ZnID0gZG9jdW1lbnQuY3JlYXRlRWxlbWVudE5TKCdodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZycsICdzdmcnKTsKICAgIHN2Zy5pZCA9ICdzcGstc3ZnJzsKICAgIHN2Zy5zZXRBdHRyaWJ1dGUoJ3dpZHRoJywgTFcoKSk7IHN2Zy5zZXRBdHRyaWJ1dGUoJ2hlaWdodCcsIExIKCkpOwogICAgc3ZnLnN0eWxlLmNzc1RleHQgPSAncG9zaXRpb246YWJzb2x1dGU7bGVmdDowO3RvcDowO3otaW5kZXg6MTtkaXNwbGF5OmJsb2NrO292ZXJmbG93OmhpZGRlbjt0b3VjaC1hY3Rpb246bm9uZTt1c2VyLXNlbGVjdDpub25lJzsKICAgIGN2LmFmdGVyKHN2Zyk7IGN2LnN0eWxlLnZpc2liaWxpdHkgPSAnaGlkZGVuJzsKICAgIGN0eCA9IHN2Z0NvbnRleHQoc3ZnKTsgbGZvbnQgPSAnJzsgaWYgKCFTLmNtb2RlKSBvcHMgPSBudWxsOyBlbHNlIFMuZGlydHkgPSB0cnVlOwog",
    "ICAgaWYgKFMuZml4ZWQpIGNlbnRlcigpOwogIH07CiAgLy9AZmluCiAgaWYgKEJSKSBzZXRUaW1lb3V0KCgpID0+IEJSLnJlYWR5KCksIDApOwogIGNvbnN0IGFwaSA9IHsKICAgIFMsCiAgICAvL0BzaSB3aWRnZXRzCiAgICBjcmVhdGUsIGFkZCwKICAgIC8vQGZpbgogICAgd2luZG93KHQsIHcsIGgpIHsgZG9jdW1lbnQudGl0bGUgPSB0OyB3ID0gTnVtYmVyKHcpOyBoID0gTnVtYmVyKGgpOyBpZiAodyA+IDAgJiYgaCA+IDAgJiYgIWZsdWlkKCkpIHsgUy5maXhlZCA9IHsgdywgaCB9OyBjdi53aWR0aCA9IHc7IGN2LmhlaWdodCA9IGg7IFMucmVzID0gMTsgb3BzID0gW107IGxmb250ID0gJyc7IGlmIChzdmcpIHsgc3ZnLnNldEF0dHJpYnV0ZSgnd2lkdGgnLCB3KTsgc3ZnLnNldEF0dHJpYnV0ZSgnaGVpZ2h0JywgaCk7IH0gY2VudGVyKCk7IH0gfSwKICAgIHdhaXQ6IG1zID0+IG5ldyBQcm9taXNlKHIgPT4gc2V0VGltZW91dChyLCBNYXRoLm1heCgwLCBOdW1iZXIobXMpKSkpLAogICAgLy8gY29uIHZlbnRhbmEgZGUgdGFtYcOxbyBmaWpvLCBlbCBjb2xvciBkZSB1aS5jbGVhciBjdWJyZSB0YW1iacOpbiBsbyBxdWUgc29icmUgYWxyZWRlZG9yCiAgICBjbGVhcihjKSB7IFNUID0gbnVsbDsgYXV0b1RoZW1lKGMpOyBjdHguZmlsbFN0eWxlID0gYzsgY3R4LmZpbGxSZWN0KDAsIDAsIExXKCksIExIKCkpOyBpZiAoUy5maXhlZCAmJiBTLmJnICE9PSBjKSBtYXJnaW5zKGMpOyB9LAogICAgcmVjdCh4LCB5LCB3LCBoLCBjKSB7IGN0eC5maWxsU3R5bGUgPSBjOyBjdHguZmlsbFJlY3QoTnVtYmVyKHgpLCBOdW1iZXIoeSksIE51bWJlcih3KSwgTnVtYmVyKGgpKTsgfSwKICAgIC8vIGJ1ZmZlciBkZSBww614ZWxlcyAodWkucGl4ZWxzKTogc2UgZXNjcmliZSBwb3IgZmlsYXMgKFJHQiBlbiBiYXNlNjQpIHkgc2UgZGlidWphIGFtcGxpYWRvIGsgdmVjZXMsIHNpbiBzdWF2aXphcgogICAgcGl4ZWxzKGlkLCB4LCB5LCB3LCBoLCBrLCByb3csIGI2NCkgewogICAgICBpZCA9IE51bWJlcihpZCk7IHcgPSBOdW1iZXIodyk7IGggPSBOdW1iZXIoaCk7CiAgICAgIGxldCBiID0gUElYLmdldChpZCk7CiAgICAgIGlmICghYiB8fCBiLncgIT09IHcgfHwgYi5oICE9PSBoKSB7IGNvbnN0IGMgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdjYW52YXMnKTsgYy53aWR0aCA9IHc7IGMuaGVpZ2h0ID0gaDsgYiA9IHsgYywgZzogYy5nZXRDb250ZXh0KCcyZCcpLCB3LCBoIH07IFBJWC5zZXQoaWQsIGIpOyB9CiAgICAgIGIueCA9IE51bWJlcih4KTsgYi55ID0gTnVtYmVyKHkpOyBiLmsgPSBNYXRoLm1heCgxLCBOdW1iZXIoaykgfHwgMSk7CiAgICAgIGlmIChiNjQpIHsKICAgICAgICBjb25zdCB0ID0gYXRvYihiNjQpLCBuID0gTWF0aC5mbG9vcih0Lmxlbmd0aCAvICgzICogdykpOwogICAgICAgIGlmIChuID4gMCkgeyBjb25zdCBpbSA9IGIuZy5jcmVhdGVJbWFnZURhdGEodywgbik7IGZvciAobGV0IGkgPSAwLCBqID0gMDsgaSA8IHcgKiBuOyBpKyspIHsgaW0uZGF0YVtqKytdID0gdC5jaGFyQ29kZUF0KGkgKiAzKTsgaW0uZGF0YVtqKytdID0gdC5jaGFyQ29kZUF0KGkgKiAzICsgMSk7IGltLmRhdGFbaisrXSA9IHQuY2hhckNvZGVBdChpICogMyArIDIpOyBpbS5kYXRhW2orK10gPSAyNTU7IH0gYi5nLnB1dEltYWdlRGF0YShpbSwgMCwgTnVtYmVyKHJvdykpOyB9CiAgICAgIH0KICAgICAgYXBpLnBpeGRyYXcoaWQpOwogICAgfSwKICAgIHBpeGRyYXcoaWQpIHsgY29uc3QgYiA9IFBJWC5nZXQoTnVtYmVyKGlkKSk7IGlmICghYikgcmV0dXJuOyBjb25zdCBzbSA9IGN0eC5pbWFnZVNtb290aGluZ0VuYWJsZWQ7IGN0eC5pbWFnZVNtb290aGluZ0VuYWJsZWQgPSBmYWxzZTsgY3R4LmRyYXdJbWFnZShiLmMsIGIueCwgYi55LCBiLncgKiBiLmssIGIuaCAqIGIuayk7IGN0eC5pbWFnZVNtb290aGluZ0VuYWJsZWQgPSBzbTsgfSwKICAgIGNpcmNsZSh4LCB5LCByLCBjKSB7IGN0eC5maWxsU3R5bGUgPSBjOyBjdHguYmVnaW5QYXRoKCk7IGN0eC5hcmMoTnVtYmVyKHgpLCBOdW1iZXIoeSksIE51bWJlcihyKSwgMCwgNi4yODMyKTsgY3R4LmZpbGwoKTsgfSwKICAgIGxpbmUoeDEsIHkxLCB4MiwgeTIsIGMpIHsgY3R4LnN0cm9rZVN0eWxlID0gYzsgY3R4LmJlZ2luUGF0aCgpOyBjdHgubW92ZVRvKE51bWJlcih4MSksIE51bWJlcih5MSkpOyBjdHgubGluZVRvKE51bWJlcih4MiksIE51bWJlcih5MikpOyBjdHguc3Ryb2tlKCk7IH0sCiAgICAvLyBmaWd1cmEgY29uIGVzdGlsbyAobcOzZHVsb3MgZHJhdyB5IHVpKTogMCA9IHJlY3TDoW5ndWxvLCAxID0gZWxpcHNlIChjZW50cm8sIGFuY2hvLCBhbHRvKSwgMiA9IGzDrW5lYTsgIiIgPSBzaW4gcmVsbGVubyAvIHNpbiBib3JkZQogICAgc2hhcGUoaywgeCwgeSwgdywgaCwgZiwgcywgZykgewogICAgICBrID0gTnVtYmVyKGspOyB4ID0gTnVtYmVyKHgpOyB5ID0gTnVtYmVyKHkpOyB3ID0gTnVtYmVyKHcpOyBoID0gTnVtYmVyKGgpOyBnID0gTnVtYmVyKGcpOwogICAgICBjb25zdCBmaWxsID0gayAhPT0gMiAmJiBmLCBzdHJva2UgPSBzICYmIGcgPiAwOwogICAgICBpZiAoc3ZnKSByZXR1cm4gY3R4LnNoYXBlKGssIHgsIHksIHcsIGgsIGZpbGwgfHwgJ25vbmUnLCBzdHJva2UgPyBzIDogJ25vbmUnLCBnKTsKICAgICAgY3R4LmJlZ2luUGF0aCgpOwogICAgICBpZiAoayA9PT0gMCkgY3R4LnJlY3QoeCwgeSwgdywgaCk7CiAgICAgIGVsc2UgaWYgKGsgPT09IDEpIGN0eC5lbGxpcHNlKHgsIHksIE1hdGguYWJzKHcpIC8gMiwgTWF0aC5hYnMoaCkgLyAyLCAwLCAwLCA2LjI4MzIpOwogICAgICBlbHNlIHsgY3R4Lm1vdmVUbyh4LCB5KTsgY3R4LmxpbmVUbyh3LCBoKTsgfQogICAgICBpZiAoZmlsbCkgeyBjdHguZmlsbFN0eWxlID0gZjsgY3R4LmZpbGwoKTsgfQogICAgICBpZiAoc3Ryb2tlKSB7IGN0eC5zdHJva2VTdHlsZSA9IHM7IGN0eC5saW5lV2lkdGggPSBnOyBpZiAoayA9PT0gMikgY3R4LmxpbmVDYXAgPSAncm91bmQnOyBjdHguc3Ryb2tlKCk7IGN0eC5saW5lV2lkdGggPSAxOyBjdHgubGluZUNhcCA9ICdidXR0JzsgfQogICAgfSwKICAgIC8vQHNpIG1lZGlhCiAgICAvLyBmb3RvLCBtw7pzaWNhIG8gdsOtZGVvICh1aS5vcGVuIC8gdWkubWVkaWEpLiBDb24gYW5jaG8gbyBhbHRvIDAgb2N1cGEgbGEgdmVudGFuYTsgYG5hbWVgIGRhIGVsIHRpcG87IHVybCAnJyBsb3MgcXVpdGEKICAgIG1lZGlhKHVybCwgbmFtZSwgeCwgeSwgdywgaCkgewogICAgICBpZiAoIXVybCkgeyBmb3IgKGNvbnN0IGUgb2YgbGF5ZXIucXVlcnlTZWxlY3RvckFsbCgnLnNway1tZWRpYScpKSBlLnJlbW92ZSgpOyByZXR1cm47IH0KICAgICAgeCA9IE51bWJlcih4KTsgeSA9IE51bWJlcih5KTsgdyA9IE51bWJlcih3KTsgaCA9IE51bWJlcihoKTsKICAgICAgY29uc3QgZnVsbCA9ICEodyA+IDAgJiYgaCA+IDApLCBwb3MgPSBmdWxsID8gJ2Z1bGwnIDogW3gsIHksIHcsIGhdLmpvaW4oJywnKTsKICAgICAgY29uc3Qgb2xkID0gbGF5ZXIucXVlcnlTZWxlY3RvcignLnNway1tZWRpYVtkYXRhLXBvcz0iJyArIHBvcyArICciXScpOwogICAgICBpZiAob2xkKSB7IGlmIChvbGQuZGF0YXNldC51cmwgPT09IHVybCkgcmV0dXJuOyBvbGQucmVtb3ZlKCk7IH0KICAgICAgY29uc3QgZXh0ID0gU3RyaW5nKG5hbWUgfHwgdXJsKS5zcGxpdCgvWz8jXS8pWzBdLnNwbGl0KCcuJykucG9wKCkudG9Mb3dlckNhc2UoKTsKICAgICAgY29uc3QgdGFnID0gL14ocG5nfGpwZT9nfGdpZnx3ZWJwfGJtcHxzdmcpJC8udGVzdChleHQpID8gJ2ltZycgOiAvXihtcDR8bTR2fHdlYm18b2d2fG1vdnxta3YpJC8udGVzdChleHQpID8gJ3ZpZGVvJyA6ICdhdWRpbyc7CiAgICAgIGNvbnN0IGJveCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2RpdicpLCBtID0gZG9jdW1lbnQuY3JlYXRlRWxlbWVudCh0YWcpOwogICAgICBib3guY2xhc3NOYW1lID0gJ3Nway1tZWRpYSBzcGstY3RybCc7IGJveC5kYXRhc2V0LnBvcyA9IHBvczsgYm94LmRhdGFzZXQudXJsID0gdXJsOwogICAgICBib3guc3R5bGUuY3NzVGV4dCA9ICdwb3NpdGlvbjphYnNvbHV0ZTtkaXNwbGF5OmZsZXg7ZmxleC1kaXJlY3Rpb246Y29sdW1uO2FsaWduLWl0ZW1zOmNlbnRlcjtqdXN0aWZ5LWNvbnRlbnQ6Y2VudGVyO2dhcDoxMnB4O292ZXJmbG93OmhpZGRlbjsnCiAgICAgICAgKyAoZnVsbCA/ICdsZWZ0OjA7dG9wOjA7d2lkdGg6MTAwJTtoZWlnaHQ6MTAwJTtiYWNrZ3JvdW5kOiMwMDA7Y29sb3I6I2VlZScgOiAnbGVmdDonICsgeCArICdweDt0b3A6JyArIHkgKyAncHg7d2lkdGg6JyArIHcgKyAncHg7aGVpZ2h0OicgKyBoICsgJ3B4JyArICh0YWcgPT09ICdhdWRpbycgPyAnO2JhY2tncm91bmQ6IzIyMjtjb2xvcjojZWVlO2JvcmRlci1yYWRpdXM6OHB4JyA6ICcnKSk7CiAgICAgIGlmICh0YWcgPT09ICdhdWRpbycpIHsKICAgICAgICBjb25zdCB0ID0gZG9jdW1lbnQuY3JlYXRlRWxlbWVudCgnZGl2Jyk7IHQudGV4dENvbnRlbnQgPSBTdHJpbmcobmFtZSB8fCB1cmwpLnNwbGl0KCcvJykucG9wKCk7IGJveC5hcHBlbmRDaGlsZCh0KTsKICAgICAgICBtLnN0eWxlLndpZHRoID0gJzkwJSc7CiAgICAgIH0gZWxzZSBtLnN0eWxlLmNzc1RleHQgPSAnd2lkdGg6MTAwJTtoZWlnaHQ6MTAwJTtvYmplY3QtZml0OmNvbnRhaW47bWluLWhlaWdodDowJzsKICAgICAgaWYgKHRhZyAhPT0gJ2ltZycpIHsgbS5jb250cm9scyA9IHRydWU7IG0uYXV0b3BsYXkgPSB0cnVlOyB9CiAgICAgIG0ub25lcnJvciA9ICgpID0+IHsgYm94LnRleHRDb250ZW50ID0gJ05vIHB1ZWRvIGFicmlyICcgKyAobmFtZSB8fCB1cmwpICsgJyAoZm9ybWF0byBvIGPDs2RlYyBubyBhZG1pdGlkbyknOyB9OwogICAgICBtLnNyYyA9IF9fc2JhKHVybCk7IGJveC5hcHBlbmRDaGlsZChtKTsgbGF5ZXIuYXBwZW5kQ2hpbGQoYm94KTsKICAgIH0sCiAgICAvL0BmaW4KICAgIHRleHQoeCwgeSwgdCwgYywgc2l6ZSwgZmFtKSB7IGN0eC5maWxsU3R5bGUgPSBjOyBzZXRGb250KGZvbnRPZihzaXplID8/IDE2LCBmYW0gPz8gZmFtaWx5KSk7IGN0eC5maWxsVGV4dCh0LCBOdW1iZXIoeCksIE51bWJlcih5KSk7IH0sCiAgICB0ZXh0Q2VudGVyKHksIHQsIHNpemUsIGMsIGZhbSkgeyBjdHguZmlsbFN0eWxlID0gYzsgc2V0Rm9udChmb250T2YoTnVtYmVyKHNpemUpLCBmYW0gPz8gZmFtaWx5KSk7IGN0eC5maWxsVGV4dCh0LCBNYXRoLnJvdW5kKChMVygpIC0gY3R4Lm1lYXN1cmVUZXh0KHQpLndpZHRoKSAvIDIgLSBTLmN4KSwgTnVtYmVyKHkpKTsgfSwKICAgIGZvbnQobikgewogICAgICBmYW1pbHkgPSBTdHJpbmcobikucmVwbGFjZSgvW15ccHtMfVxwe059IF8tXS9ndSwgJycpOwogICAgICBsZXQgc3QgPSBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgnc3BrLWZvbnQnKTsKICAgICAgaWYgKCFzdCkgeyBzdCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ3N0eWxlJyk7IHN0LmlkID0gJ3Nway1mb250JzsgZG9jdW1lbnQuaGVhZC5hcHBlbmRDaGlsZChzdCk7IH0KICAgICAgY29uc3QgY3NzID0gZmFtaWx5ID8gJyNzcGstdWktbGF5ZXIgLnNway1jdHJse2ZvbnQtZmFtaWx5OiInICsgZmFtaWx5ICsgJyIsc3lzdGVtLXVpLHNhbnMtc2VyaWYgIWltcG9ydGFudH0nIDogJyc7CiAgICAgIGlmIChzdC50ZXh0Q29udGVudCAhPT0gY3NzKSBzdC50ZXh0Q29udGVudCA9IGNzczsKICAgIH0sCiAgICAvL0BzaSBzdGFjawogICAgc3RhY2soZ2FwKSB7IFNUID0geyBnYXA6IE51bWJlcihnYXApLCBpdGVtczogW10gfTsgfSwKICAgIHN0YWNrVGV4dCh0LCBzaXplLCBjLCBmYW0pIHsgaWYgKFNUKSBTVC5pdGVtcy5wdXNoKFsndGV4dCcsIFN0cmluZyh0KSwgTnVtYmVyKHNpemUpLCBjLCBmYW0gPz8gZmFtaWx5XSk7IH0sCiAgICBzdGFja0ltYWdlKHUsIHcsIGgpIHsgaWYgKFNUKSBTVC5pdGVtcy5wdXNoKFsnaW1hZ2UnLCB1LCBOdW1iZXIodyksIE51bWJlcihoKV0pOyB9LAogICAgc3RhY2tTcGFjZShoKSB7IGlmIChTVCkg",
    "U1QuaXRlbXMucHVzaChbJ3NwYWNlJywgTnVtYmVyKGgpXSk7IH0sCiAgICBzdGFja1VpKGlkKSB7IGlmIChTVCkgU1QuaXRlbXMucHVzaChbJ3VpJywgTnVtYmVyKGlkKV0pOyB9LAogICAgc3RhY2tFbmQoKSB7IGlmIChTVCkgbGF5b3V0U3RhY2soKTsgfSwKICAgIC8vQGZpbgogICAgLy9Ac2kgaW1hZ2VzCiAgICBzcHJpdGUodSwgc3gsIHN5LCBzdywgc2gsIHgsIHksIHcsIGgpIHsgY29uc3QgaSA9IGltZyh1KSwgZiA9ICgpID0+IHsgaWYgKGkubmF0dXJhbFdpZHRoKSBjdHguZHJhd0ltYWdlKGksIE51bWJlcihzeCksIE51bWJlcihzeSksIE51bWJlcihzdyksIE51bWJlcihzaCksIE51bWJlcih4KSwgTnVtYmVyKHkpLCBOdW1iZXIodyksIE51bWJlcihoKSk7IH07IGlmIChpLmNvbXBsZXRlKSBmKCk7IGVsc2UgaS5hZGRFdmVudExpc3RlbmVyKCdsb2FkJywgZiwgeyBvbmNlOiB0cnVlIH0pOyB9LAogICAgc3ByaXRlRXgodSwgc3gsIHN5LCBzdywgc2gsIHgsIHksIHcsIGgsIGEsIGYpIHsgY29uc3QgaSA9IGltZyh1KSwgZmwgPSBOdW1iZXIoZiksIGQgPSAoKSA9PiB7IGlmICghaS5uYXR1cmFsV2lkdGgpIHJldHVybjsgY3R4LnNhdmUoKTsgY3R4LnRyYW5zbGF0ZShOdW1iZXIoeCkgKyBOdW1iZXIodykgLyAyLCBOdW1iZXIoeSkgKyBOdW1iZXIoaCkgLyAyKTsgY3R4LnJvdGF0ZShOdW1iZXIoYSkgKiBNYXRoLlBJIC8gMTgwKTsgY3R4LnNjYWxlKGZsICYgMSA/IC0xIDogMSwgZmwgJiAyID8gLTEgOiAxKTsgY3R4LmRyYXdJbWFnZShpLCBOdW1iZXIoc3gpLCBOdW1iZXIoc3kpLCBOdW1iZXIoc3cpLCBOdW1iZXIoc2gpLCAtTnVtYmVyKHcpIC8gMiwgLU51bWJlcihoKSAvIDIsIE51bWJlcih3KSwgTnVtYmVyKGgpKTsgY3R4LnJlc3RvcmUoKTsgfTsgaWYgKGkuY29tcGxldGUpIGQoKTsgZWxzZSBpLmFkZEV2ZW50TGlzdGVuZXIoJ2xvYWQnLCBkLCB7IG9uY2U6IHRydWUgfSk7IH0sCiAgICAvL0BmaW4KICAgIC8vQHNpIHNvdW5kCiAgICB0b25lKGh6LCBtcykgeyB0cnkgeyBjb25zdCBBQyA9IHdpbmRvdy5BdWRpb0NvbnRleHQgfHwgd2luZG93LndlYmtpdEF1ZGlvQ29udGV4dDsgYWN0eCA9IGFjdHggfHwgbmV3IEFDKCk7IGNvbnN0IG8gPSBhY3R4LmNyZWF0ZU9zY2lsbGF0b3IoKSwgZyA9IGFjdHguY3JlYXRlR2FpbigpOyBvLnR5cGUgPSAnc3F1YXJlJzsgby5mcmVxdWVuY3kudmFsdWUgPSBOdW1iZXIoaHopOyBnLmdhaW4udmFsdWUgPSAwLjA4OyBvLmNvbm5lY3QoZyk7IGcuY29ubmVjdChhY3R4LmRlc3RpbmF0aW9uKTsgby5zdGFydCgpOyBvLnN0b3AoYWN0eC5jdXJyZW50VGltZSArIE1hdGgubWF4KDEsIE51bWJlcihtcykpIC8gMTAwMCk7IH0gY2F0Y2ggKGUpIHsgY29uc29sZS5lcnJvcihlKTsgfSB9LAogICAgLy9AZmluCiAgICAvL0BzaSBpbWFnZXMKICAgIGltYWdlKHUsIHgsIHksIHcsIGgpIHsgY29uc3QgaSA9IGltZyh1KSwgZiA9ICgpID0+IHsgaWYgKGkubmF0dXJhbFdpZHRoKSB3ID09PSB1bmRlZmluZWQgPyBjdHguZHJhd0ltYWdlKGksIE51bWJlcih4KSwgTnVtYmVyKHkpKSA6IGN0eC5kcmF3SW1hZ2UoaSwgTnVtYmVyKHgpLCBOdW1iZXIoeSksIE51bWJlcih3KSwgTnVtYmVyKGgpKTsgfTsgaWYgKGkuY29tcGxldGUpIGYoKTsgZWxzZSBpLmFkZEV2ZW50TGlzdGVuZXIoJ2xvYWQnLCBmLCB7IG9uY2U6IHRydWUgfSk7IH0sCiAgICAvL0BmaW4KICAgIC8vQHNpIHdpZGdldHMKICAgIGJveChraW5kLCBnYXAsIGNvbHMsIGZpZCkgeyBjb25zdCB0YWcgPSBraW5kID09PSAwbiA/ICdyb3cnIDoga2luZCA9PT0gMW4gPyAnY29sJyA6ICdncmlkJzsgY29uc3QgaWQgPSBOdW1iZXIoY3JlYXRlKHRhZywgMCwgMCwgMCwgMCwgTWF0aC5tYXgoTnVtYmVyKGdhcCksIDApICsgJ3wnICsgTWF0aC5tYXgoTnVtYmVyKGNvbHMpLCAxKSwgZmlkKSk7IFMubGF5b3V0LnB1c2goaWQpOyByZXR1cm4gQmlnSW50KGlkKTsgfSwKICAgIGVuZCgpIHsgaWYgKCFTLmxheW91dC5wb3AoKSkgdGhyb3cgbmV3IFNiRXJyb3IoJ3VpLmVuZCgpOiBubyBoYXkgbmluZ8O6biBjb250ZW5lZG9yIGFiaWVydG8nKTsgfSwKICAgIHNldFRleHQoaWQsIHQpIHsgaWYgKCFCUikgUy50ZXh0cy5zZXQoTnVtYmVyKGlkKSwgdCk7IGNvbnN0IGVsID0gZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoJ2N0cmxfJyArIGlkKTsgaWYgKCFlbCkgcmV0dXJuOyBpZiAoZWwudGFnTmFtZSA9PT0gJ0lOUFVUJyB8fCBlbC50YWdOYW1lID09PSAnVEVYVEFSRUEnIHx8IGVsLnRhZ05hbWUgPT09ICdTRUxFQ1QnKSBlbC52YWx1ZSA9IHQ7IGVsc2UgZWwuaW5uZXJUZXh0ID0gdDsgfSwKICAgIC8vQGZpbgogICAgLy9Ac2kgcHJvcHMKICAgIHNldChpZCwgcHJvcCwgdikgeyBjb25zdCBlbCA9IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCdjdHJsXycgKyBpZCk7IGlmICghZWwpIHJldHVybjsgY29uc3QgYm94ID0gZWwucGFyZW50RWxlbWVudCAmJiBlbC5wYXJlbnRFbGVtZW50LnRhZ05hbWUgPT09ICdMQUJFTCcgPyBlbC5wYXJlbnRFbGVtZW50IDogZWw7IGNvbnN0IG9uID0gdiA9PT0gJ3RydWUnIHx8IHYgPT09ICcxJyB8fCB2ID09PSAnVHJ1ZScsIHB4ID0geCA9PiB2ICsgJ3B4Jzsgc3dpdGNoIChTdHJpbmcocHJvcCkudG9Mb3dlckNhc2UoKSkgeyBjYXNlICdjYW1lcmEnOiBhdihOdW1iZXIoaWQpLCBlbCwgJ2NhbWVyYScsIHYpOyBicmVhazsgY2FzZSAnbWljJzogYXYoTnVtYmVyKGlkKSwgZWwsICdtaWMnLCB2KTsgYnJlYWs7IGNhc2UgJ2VuYWJsZWQnOiBlbC5kaXNhYmxlZCA9ICFvbjsgZWwuc3R5bGUub3BhY2l0eSA9IG9uID8gJycgOiAnMC41JzsgZWwuc3R5bGUucG9pbnRlckV2ZW50cyA9IG9uID8gJycgOiAnbm9uZSc7IGJyZWFrOyBjYXNlICd2aXNpYmxlJzogYm94LnN0eWxlLmRpc3BsYXkgPSBvbiA/ICcnIDogJ25vbmUnOyBicmVhazsgY2FzZSAnbGVmdCc6IGJveC5zdHlsZS5sZWZ0ID0gcHgoKTsgYnJlYWs7IGNhc2UgJ3RvcCc6IGJveC5zdHlsZS50b3AgPSBweCgpOyBicmVhazsgY2FzZSAnd2lkdGgnOiBib3guc3R5bGUud2lkdGggPSBweCgpOyBicmVhazsgY2FzZSAnaGVpZ2h0JzogYm94LnN0eWxlLmhlaWdodCA9IHB4KCk7IGJyZWFrOyBjYXNlICdiYWNrY29sb3InOiBib3guc3R5bGUuc2V0UHJvcGVydHkoJ2JhY2tncm91bmQnLCB2LCAnaW1wb3J0YW50Jyk7IGJyZWFrOyBjYXNlICdmb3JlY29sb3InOiBib3guc3R5bGUuc2V0UHJvcGVydHkoJ2NvbG9yJywgdiwgJ2ltcG9ydGFudCcpOyBicmVhazsgY2FzZSAnZm9udHNpemUnOiBib3guc3R5bGUuZm9udFNpemUgPSBweCgpOyBicmVhazsgY2FzZSAndmFyaWFudCc6IGVsLmNsYXNzTGlzdC50b2dnbGUoJ3N6LWJ0bi1vdXRsaW5lZCcsIHYgPT09ICdvdXRsaW5lZCcpOyBlbC5jbGFzc0xpc3QudG9nZ2xlKCdzei1idG4tZmlsbGVkJywgdiAhPT0gJ291dGxpbmVkJyk7IGJyZWFrOyBjYXNlICdib2xkJzogYm94LnN0eWxlLmZvbnRXZWlnaHQgPSBvbiA/ICc3MDAnIDogJyc7IGJyZWFrOyBjYXNlICdncm91cCc6IGVsLm5hbWUgPSAnc3BrLWctJyArIHY7IGJyZWFrOyBjYXNlICdraW5kJzogaWYgKHYgPT09ICdyYWRpbycpIHsgZWwudHlwZSA9ICdyYWRpbyc7IGVsLm5hbWUgPSBlbC5uYW1lICYmIGVsLm5hbWUgIT09ICdzcGstcmFkaW9zJyA/IGVsLm5hbWUgOiAnc3BrLXJhZGlvcyc7IGlmICghZWwuX19yZCkgeyBlbC5fX3JkID0gMTsgZWwuYWRkRXZlbnRMaXN0ZW5lcignY2hhbmdlJywgKCkgPT4geyBpZiAoIWVsLmNoZWNrZWQpIHJldHVybjsgZG9jdW1lbnQucXVlcnlTZWxlY3RvckFsbCgnaW5wdXRbdHlwZT1yYWRpb10nKS5mb3JFYWNoKG8gPT4geyBpZiAoby5uYW1lICE9PSBlbC5uYW1lKSByZXR1cm47IGlmIChvICE9PSBlbCkgeyBvLmNoZWNrZWQgPSBmYWxzZTsgby5kaXNwYXRjaEV2ZW50KG5ldyBFdmVudCgnY2hhbmdlJykpOyB9IH0pOyB9KTsgfSB9IGVsc2UgaWYgKHYgPT09ICdzd2l0Y2gnKSB7IGlmICghZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoJ3Nway1zdy1jc3MnKSkgeyBjb25zdCBzdCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ3N0eWxlJyk7IHN0LmlkID0gJ3Nway1zdy1jc3MnOyBzdC50ZXh0Q29udGVudCA9ICcuc3BrLXN3aXRjaHthcHBlYXJhbmNlOm5vbmU7LXdlYmtpdC1hcHBlYXJhbmNlOm5vbmU7d2lkdGg6NDBweCFpbXBvcnRhbnQ7aGVpZ2h0OjIycHghaW1wb3J0YW50O2JvcmRlci1yYWRpdXM6MTFweDtiYWNrZ3JvdW5kOiM4YThmOTg7cG9zaXRpb246cmVsYXRpdmU7Y3Vyc29yOnBvaW50ZXI7dHJhbnNpdGlvbjpiYWNrZ3JvdW5kIC4xNXM7ZmxleDpub25lfS5zcGstc3dpdGNoOmNoZWNrZWR7YmFja2dyb3VuZDojNjc1MGE0fS5zcGstc3dpdGNoOjphZnRlcntjb250ZW50OiIiO3Bvc2l0aW9uOmFic29sdXRlO3RvcDoycHg7bGVmdDoycHg7d2lkdGg6MThweDtoZWlnaHQ6MThweDtib3JkZXItcmFkaXVzOjUwJTtiYWNrZ3JvdW5kOiNmZmY7dHJhbnNpdGlvbjpsZWZ0IC4xNXN9LnNway1zd2l0Y2g6Y2hlY2tlZDo6YWZ0ZXJ7bGVmdDoyMHB4fSc7IGRvY3VtZW50LmhlYWQuYXBwZW5kQ2hpbGQoc3QpOyB9IGVsLmNsYXNzTGlzdC5hZGQoJ3Nway1zd2l0Y2gnKTsgfSBlbHNlIGlmICh2ID09PSAnbnVtYmVyJykgZWwudHlwZSA9ICdudW1iZXInOyBlbHNlIGlmICh2ID09PSAncGFzc3dvcmQnKSB7IGVsLnR5cGUgPSAncGFzc3dvcmQnOyBlbC5hdXRvY29tcGxldGUgPSAnb2ZmJzsgfSBicmVhazsgY2FzZSAnYWxpZ24nOiBib3guc3R5bGUuanVzdGlmeUNvbnRlbnQgPSB2OyBib3guc3R5bGUudGV4dEFsaWduID0gdjsgYnJlYWs7IGNhc2UgJ3ZhbHVlJzogZWwudmFsdWUgPSB2OyBpZiAoIUJSKSBTLnRleHRzLnNldChOdW1iZXIoaWQpLCBlbC52YWx1ZSk7IGJyZWFrOyBjYXNlICdjaGVja2VkJzogZWwuY2hlY2tlZCA9IG9uOyBpZiAoIUJSKSBTLnRleHRzLnNldChOdW1iZXIoaWQpLCBvbiA/ICcxJyA6ICcwJyk7IGJyZWFrOyB9IH0sCiAgICAvL0BmaW4KICAgIC8vQHNpIHdpZGdldHMKICAgIGdldFRleHQ6IGlkID0+IFMudGV4dHMuZ2V0KE51bWJlcihpZCkpID8/ICcnLAogICAgY2xpY2tlZChpZCkgeyBpZCA9IE51bWJlcihpZCk7IGNvbnN0IHIgPSBTLmNsaWNrZWQuaGFzKGlkKTsgUy5jbGlja2VkLmRlbGV0ZShpZCk7IHJldHVybiByOyB9LAogICAgY2hlY2tlZDogaWQgPT4gUy50ZXh0cy5nZXQoTnVtYmVyKGlkKSkgPT09ICcxJywKICAgIHZhbHVlKGlkKSB7IGNvbnN0IG4gPSBwYXJzZUludCgoUy50ZXh0cy5nZXQoTnVtYmVyKGlkKSkgPz8gJycpLnRyaW0oKSwgMTApOyByZXR1cm4gTnVtYmVyLmlzTmFOKG4pID8gMG4gOiBCaWdJbnQobik7IH0sCiAgICAvL0BmaW4KICAgIC8vQHNpIHRoZW1lCiAgICB0aGVtZShuKSB7IGlmICh0eXBlb2YgbiA9PT0gJ3N0cmluZycgJiYgKG4uc3RhcnRzV2l0aCgnYmc6JykgfHwgbi5zdGFydHNXaXRoKCdpbWFnZTonKSkpIHsgY29uc3QgYyA9IG4uc3RhcnRzV2l0aCgnYmc6JykgPyBuLnNsaWNlKDMpIDogJycsIGltID0gbi5zdGFydHNXaXRoKCdpbWFnZTonKSA/IF9fc2JhKG4uc2xpY2UoNikpIDogJyc7IGZvciAoY29uc3QgZSBvZiBbZG9jdW1lbnQuZG9jdW1lbnRFbGVtZW50LCBkb2N1bWVudC5ib2R5XSkgeyBpZiAoYykgZS5zdHlsZS5zZXRQcm9wZXJ0eSgnYmFja2dyb3VuZC1jb2xvcicsIGMsICdpbXBvcnRhbnQnKTsgaWYgKGltKSB7IGUuc3R5bGUuc2V0UHJvcGVydHkoJ2JhY2tncm91bmQtaW1hZ2UnLCAndXJsKCInICsgaW0ucmVwbGFjZSgvXFwvZywgJy8nKS5yZXBsYWNlKC8iL2csICclMjInKSArICciKScsICdpbXBvcnRhbnQnKTsgZS5zdHlsZS5zZXRQcm9wZXJ0eSgnYmFja2dyb3VuZC1zaXplJywgJ2NvdmVyJywgJ2ltcG9ydGFudCcpOyBlLnN0eWxlLnNldFByb3BlcnR5KCdiYWNrZ3JvdW5kLXBvc2l0aW9uJywgJ2NlbnRlcicsICdpbXBvcnRhbnQnKTsgZS5zdHlsZS5zZXRQcm9wZXJ0eSgnYmFja2dyb3VuZC1yZXBlYXQnLCAnbm8tcmVwZWF0JywgJ2ltcG9ydGFudCcpOyB9IH0g",
    "cmV0dXJuOyB9IGlmICh0eXBlb2YgbiA9PT0gJ3N0cmluZycgJiYgbi5zdGFydHNXaXRoKCdwcmltYXJ5OicpKSB7IGRvY3VtZW50LmRvY3VtZW50RWxlbWVudC5zdHlsZS5zZXRQcm9wZXJ0eSgnLS1zei1wcmltYXJ5Jywgbi5zbGljZSg4KSk7IHJldHVybjsgfSBpZiAobiA9PT0gJ2NlbnRlcicpIHJldHVybiBjZW50ZXJNb2RlKCk7IGlmIChuID09PSAnc3ZnJykgcmV0dXJuIHRvU3ZnKCk7IGlmIChuID09PSAnZXN0YW5kYXInIHx8IG4gPT09ICd2ZXJkZScgfHwgbiA9PT0gJ2F6dWwnIHx8IG4gPT09ICdhbWJhcicgfHwgbiA9PT0gJ2F6dWxhZG8nKSB7IGZvciAoY29uc3QgaCBvZiBbZG9jdW1lbnQuZG9jdW1lbnRFbGVtZW50LCBkb2N1bWVudC5ib2R5XSkgeyBoLnN0eWxlLnJlbW92ZVByb3BlcnR5KCctLXN6LXByaW1hcnknKTsgaWYgKG4gPT09ICdlc3RhbmRhcicpIGgucmVtb3ZlQXR0cmlidXRlKCdkYXRhLWFjY2VudCcpOyBlbHNlIGguc2V0QXR0cmlidXRlKCdkYXRhLWFjY2VudCcsIG4pOyB9IHJldHVybjsgfSBTLnRoZW1lU2V0ID0gdHJ1ZTsgUy50aGVtZSA9IG4gPT09ICdsaWdodCcgPyAnbGlnaHQnIDogJ2RhcmsnOyBmb3IgKGNvbnN0IGUgb2YgW2RvY3VtZW50LmRvY3VtZW50RWxlbWVudCwgZG9jdW1lbnQuYm9keV0pIHsgZS5jbGFzc0xpc3QucmVtb3ZlKCdzei1kYXJrJywgJ3N6LWxpZ2h0Jyk7IGUuY2xhc3NMaXN0LmFkZCgnc3otJyArIFMudGhlbWUpOyBlLnNldEF0dHJpYnV0ZSgnZGF0YS10aGVtZScsIFMudGhlbWUpOyB9IH0sCiAgICAvL0BmaW4KICAgIGtleURvd246IGsgPT4gUy5rZXlzLmhhcyhrKSwKICAgIC8vQHNpIHNvdW5kCiAgICBwbGF5KHUsIGxvb3AsIHZvbCkgeyB0cnkgeyBpZiAobG9vcCAmJiBhdWRpbykgYXVkaW8ucGF1c2UoKTsgY29uc3QgYSA9IG5ldyBBdWRpbyhfX3NiYSh1KSk7IGEubG9vcCA9ICEhbG9vcDsgYS52b2x1bWUgPSB2b2wgPz8gMTsgYS5wbGF5KCk7IGlmIChsb29wKSBhdWRpbyA9IGE7IH0gY2F0Y2ggKGUpIHsgY29uc29sZS5lcnJvcihlKTsgfSB9LAogICAgc3RvcCgpIHsgaWYgKGF1ZGlvKSB7IGF1ZGlvLnBhdXNlKCk7IGF1ZGlvID0gbnVsbDsgfSB9LAogICAgLy9AZmluCiAgfTsKICAvLyBzZSBhcHVudGEgY2FkYSBkaWJ1am87IHVpLmNsZWFyIGVtcGllemEgbGEgbGlzdGEgZGUgbnVldm8gKGNvbiBsYSBmdWVudGUgcXVlIGhheWEgcHVlc3RhKQogIGNvbnN0IHJhdyA9IHt9OwogIGZvciAoY29uc3QgbiBvZiBbJ2NsZWFyJywgJ3JlY3QnLCAnY2lyY2xlJywgJ2xpbmUnLCAnc2hhcGUnLCAndGV4dCcsICd0ZXh0Q2VudGVyJywgJ2ZvbnQnLCAnc3RhY2snLCAnc3RhY2tUZXh0JywgJ3N0YWNrSW1hZ2UnLCAnc3RhY2tTcGFjZScsICdzdGFja1VpJywgJ3N0YWNrRW5kJywgJ3Nwcml0ZScsICdzcHJpdGVFeCcsICdpbWFnZScsICdwaXhkcmF3J10pIHsKICAgIGNvbnN0IGYgPSByYXdbbl0gPSBhcGlbbl07CiAgICBhcGlbbl0gPSAoLi4uYSkgPT4gewogICAgICBpZiAoUy5jbW9kZSkgeyAgIC8vIGNvbiBgY2VudGVyYCBzb2xvIHNlIGFwdW50YTsgc2UgcGludGEgdG9kbyBqdW50bywgeWEgY2VudHJhZG8sIGVuIGVsIHNpZ3VpZW50ZSBmb3RvZ3JhbWEKICAgICAgICBpZiAobiA9PT0gJ2NsZWFyJykgeyBTLmJnMiA9IGFbMF07IGF1dG9UaGVtZShhWzBdKTsgb3BzID0gW1snZm9udCcsIFtmYW1pbHldXV07IGlmIChTLmZpeGVkICYmIFMuYmcgIT09IGFbMF0pIG1hcmdpbnMoYVswXSk7IH0KICAgICAgICBlbHNlIHsgaWYgKG4gPT09ICdmb250JykgZiguLi5hKTsgaWYgKG4gPT09ICdwaXhkcmF3JykgeyBjb25zdCBpID0gb3BzLmZpbmRJbmRleChvID0+IG9bMF0gPT09ICdwaXhkcmF3JyAmJiBvWzFdWzBdID09PSBhWzBdKTsgaWYgKGkgPj0gMCkgb3BzLnNwbGljZShpLCAxKTsgfSBvcHMucHVzaChbbiwgYV0pOyBpZiAob3BzLmxlbmd0aCA+IDUwMDApIG9wcy5zaGlmdCgpOyB9CiAgICAgICAgUy5kaXJ0eSA9IHRydWU7IHJldHVybjsKICAgICAgfQogICAgICBpZiAobiA9PT0gJ2NsZWFyJykgb3BzID0gc3ZnID8gbnVsbCA6IFtbJ2ZvbnQnLCBbZmFtaWx5XV1dOwogICAgICBpZiAob3BzKSB7CiAgICAgICAgaWYgKG4gPT09ICdwaXhkcmF3JykgeyBjb25zdCBpID0gb3BzLmZpbmRJbmRleChvID0+IG9bMF0gPT09ICdwaXhkcmF3JyAmJiBvWzFdWzBdID09PSBhWzBdKTsgaWYgKGkgPj0gMCkgb3BzLnNwbGljZShpLCAxKTsgfQogICAgICAgIGlmIChvcHMubGVuZ3RoIDwgNTAwMCkgb3BzLnB1c2goW24sIGFdKTsgZWxzZSBvcHMgPSBudWxsOwogICAgICB9ICAgLy8gc2luIHVpLmNsZWFyIG5vIHNlIGd1YXJkYSBzaW4gbMOtbWl0ZQogICAgICByZXR1cm4gZiguLi5hKTsKICAgIH07CiAgfQogIC8vQHNpIHZpc3RhCiAgY29uc3QgYm91bmRzID0gKCkgPT4gewogICAgbGV0IHgwID0gSW5maW5pdHksIHkwID0gSW5maW5pdHksIHgxID0gLUluZmluaXR5LCB5MSA9IC1JbmZpbml0eTsKICAgIGNvbnN0IGdyb3cgPSAoeCwgeSwgdywgaCkgPT4geyB4ID0gTnVtYmVyKHgpOyB5ID0gTnVtYmVyKHkpOyB4MCA9IE1hdGgubWluKHgwLCB4KTsgeTAgPSBNYXRoLm1pbih5MCwgeSk7IHgxID0gTWF0aC5tYXgoeDEsIHggKyBOdW1iZXIodykpOyB5MSA9IE1hdGgubWF4KHkxLCB5ICsgTnVtYmVyKGgpKTsgfTsKICAgIGZvciAoY29uc3QgW24sIGFdIG9mIG9wcykgewogICAgICBpZiAobiA9PT0gJ3JlY3QnKSBncm93KGFbMF0sIGFbMV0sIGFbMl0sIGFbM10pOwogICAgICBlbHNlIGlmIChuID09PSAnY2lyY2xlJykgZ3JvdyhOdW1iZXIoYVswXSkgLSBOdW1iZXIoYVsyXSksIE51bWJlcihhWzFdKSAtIE51bWJlcihhWzJdKSwgMiAqIE51bWJlcihhWzJdKSwgMiAqIE51bWJlcihhWzJdKSk7CiAgICAgIGVsc2UgaWYgKG4gPT09ICdzaGFwZScpIHsgY29uc3QgayA9IE51bWJlcihhWzBdKSwgeCA9IE51bWJlcihhWzFdKSwgeSA9IE51bWJlcihhWzJdKSwgdyA9IE51bWJlcihhWzNdKSwgaCA9IE51bWJlcihhWzRdKTsKICAgICAgICBpZiAoayA9PT0gMCkgZ3Jvdyh4LCB5LCB3LCBoKTsgZWxzZSBpZiAoayA9PT0gMSkgZ3Jvdyh4IC0gdyAvIDIsIHkgLSBoIC8gMiwgdywgaCk7IGVsc2UgZ3JvdyhNYXRoLm1pbih4LCB3KSwgTWF0aC5taW4oeSwgaCksIE1hdGguYWJzKHcgLSB4KSwgTWF0aC5hYnMoaCAtIHkpKTsgfQogICAgICBlbHNlIGlmIChuID09PSAnbGluZScpIGdyb3coTWF0aC5taW4oTnVtYmVyKGFbMF0pLCBOdW1iZXIoYVsyXSkpLCBNYXRoLm1pbihOdW1iZXIoYVsxXSksIE51bWJlcihhWzNdKSksIE1hdGguYWJzKE51bWJlcihhWzJdKSAtIE51bWJlcihhWzBdKSksIE1hdGguYWJzKE51bWJlcihhWzNdKSAtIE51bWJlcihhWzFdKSkpOwogICAgICBlbHNlIGlmIChuID09PSAndGV4dCcpIHsgY29uc3Qgc2l6ZSA9IE51bWJlcihhWzRdID8/IDE2KTsgY3R4LmZvbnQgPSBmb250T2Yoc2l6ZSwgYVs1XSA/PyBmYW1pbHkpOyBncm93KGFbMF0sIE51bWJlcihhWzFdKSAtIHNpemUsIGN0eC5tZWFzdXJlVGV4dChhWzJdKS53aWR0aCwgc2l6ZSAqIDEuMjUpOyB9CiAgICAgIGVsc2UgaWYgKG4gPT09ICd0ZXh0Q2VudGVyJykgeyB5MCA9IE1hdGgubWluKHkwLCBOdW1iZXIoYVswXSkgLSBOdW1iZXIoYVsyXSkpOyB5MSA9IE1hdGgubWF4KHkxLCBOdW1iZXIoYVswXSkgKyBOdW1iZXIoYVsyXSkgLyA0KTsgfSAgIC8vIHlhIHZhIGNlbnRyYWRvIGEgbG8gYW5jaG8KICAgICAgZWxzZSBpZiAobiA9PT0gJ2ltYWdlJykgeyBjb25zdCBpID0gaW1nKGFbMF0pOyBpZiAoYVszXSAhPT0gdW5kZWZpbmVkKSBncm93KGFbMV0sIGFbMl0sIGFbM10sIGFbNF0pOyBlbHNlIGlmIChpLm5hdHVyYWxXaWR0aCkgZ3JvdyhhWzFdLCBhWzJdLCBpLm5hdHVyYWxXaWR0aCwgaS5uYXR1cmFsSGVpZ2h0KTsgfQogICAgICBlbHNlIGlmIChuID09PSAnc3ByaXRlJyB8fCBuID09PSAnc3ByaXRlRXgnKSBncm93KGFbNV0sIGFbNl0sIGFbN10sIGFbOF0pOwogICAgICBlbHNlIGlmIChuID09PSAncGl4ZHJhdycpIHsgY29uc3QgcSA9IFBJWC5nZXQoTnVtYmVyKGFbMF0pKTsgaWYgKHEpIGdyb3cocS54LCBxLnksIHEudyAqIHEuaywgcS5oICogcS5rKTsgfQogICAgfQogICAgZm9yIChjb25zdCBlIG9mIGxheWVyLnF1ZXJ5U2VsZWN0b3JBbGwoJzpzY29wZSA+IC5zcGstY3RybCcpKSBpZiAoZS5vZmZzZXRXaWR0aCAmJiAhZS5kYXRhc2V0LnN0YWNrKSBncm93KGUub2Zmc2V0TGVmdCwgZS5vZmZzZXRUb3AsIGUub2Zmc2V0V2lkdGgsIGUub2Zmc2V0SGVpZ2h0KTsKICAgIGxmb250ID0gJyc7CiAgICBpZiAoeTEgPCB5MCkgcmV0dXJuIG51bGw7CiAgICBpZiAoeDEgPCB4MCkgeyB4MCA9IDA7IHgxID0gTFcoKTsgfQogICAgcmV0dXJuIFt4MCwgeTAsIHgxIC0geDAsIHkxIC0geTBdOwogIH07CiAgY29uc3QgcmVuZGVyQ2VudGVyZWQgPSAoKSA9PiB7CiAgICBjb25zdCBXID0gTFcoKSwgSCA9IExIKCksIGIgPSBmbHVpZCgpID8gbnVsbCA6IGJvdW5kcygpOwogICAgY29uc3Qgc2hpZnQgPSAobG8sIHNpemUsIHJvb20pID0+IHNpemUgPD0gcm9vbSA/IE1hdGgucm91bmQoKHJvb20gLSBzaXplKSAvIDIgLSBsbykgOiAwOyAgIC8vIHNpIG5vIGNhYmUsIG5vIHNlIG11ZXZlCiAgICBjb25zdCBkeCA9IGIgPyBzaGlmdChiWzBdLCBiWzJdLCBXKSA6IDAsIGR5ID0gYiA/IHNoaWZ0KGJbMV0sIGJbM10sIEgpIDogMDsKICAgIGNvbnN0IGtleSA9IGR4ICsgJywnICsgZHkgKyAnLCcgKyBXICsgJywnICsgSDsKICAgIGlmICghUy5kaXJ0eSAmJiBrZXkgPT09IFMua2V5KSByZXR1cm47CiAgICBTLmRpcnR5ID0gZmFsc2U7IFMua2V5ID0ga2V5OyBTLmN4ID0gZHg7IFMuY3kgPSBkeTsKICAgIGlmIChTLmJnMikgeyBjdHguZmlsbFN0eWxlID0gUy5iZzI7IGN0eC5maWxsUmVjdCgwLCAwLCBXLCBIKTsgfSBlbHNlIGN0eC5jbGVhclJlY3QoMCwgMCwgVywgSCk7CiAgICBjdHguc2F2ZSgpOyBjdHgudHJhbnNsYXRlKGR4LCBkeSk7IGxmb250ID0gJyc7CiAgICBjb25zdCBzdCA9IFNULCBmYW0gPSBmYW1pbHk7IFNUID0gbnVsbDsKICAgIGZvciAoY29uc3QgW24sIGFdIG9mIG9wcykgcmF3W25dKC4uLmEpOwogICAgU1QgPSBzdDsgaWYgKGZhbWlseSAhPT0gZmFtKSByYXcuZm9udChmYW0pOwogICAgY3R4LnJlc3RvcmUoKTsgbGZvbnQgPSAnJzsKICAgIHBsYWNlTGF5ZXIoKTsKICB9OwogIGNvbnN0IGNlbnRlck1vZGUgPSAoKSA9PiB7CiAgICBpZiAoUy5jbW9kZSkgcmV0dXJuOwogICAgUy5jbW9kZSA9IHRydWU7IFMuZGlydHkgPSB0cnVlOyBvcHMgPSBvcHMgfHwgW107CiAgICBjb25zdCB0aWNrID0gKCkgPT4geyB0cnkgeyByZW5kZXJDZW50ZXJlZCgpOyB9IGNhdGNoIChlKSB7IGNvbnNvbGUuZXJyb3IoZSk7IH0gcmVxdWVzdEFuaW1hdGlvbkZyYW1lKHRpY2spOyB9OwogICAgcmVxdWVzdEFuaW1hdGlvbkZyYW1lKHRpY2spOwogIH07CiAgLy9AZmluCiAgcmVwbGF5ID0gKCkgPT4gewogICAgaWYgKFMuY21vZGUpIHsgUy5kaXJ0eSA9IHRydWU7IHJldHVybiBmYWxzZTsgfQogICAgaWYgKCFvcHMpIHJldHVybiBmYWxzZTsKICAgIGNvbnN0IHN0ID0gU1QsIGZhbSA9IGZhbWlseTsKICAgIGZvciAoY29uc3QgW24sIGFdIG9mIG9wcykgcmF3W25dKC4uLmEpOwogICAgU1QgPSBzdDsgaWYgKGZhbWlseSAhPT0gZmFtKSByYXcuZm9udChmYW0pOwogICAgcmV0dXJuIHRydWU7CiAgfTsKICByZXR1cm4gYXBpOwp9KSgpOwovLyBidWlsdGlucyBkZWwgbGVuZ3VhamUgKGxhcyBsbGFtYSBlbCBjw7NkaWdvIGdlbmVyYWRvKQpjb25zdCB1aV93aW5kb3cgPSAodCwgdywgaCkgPT4gc2J1aS53aW5kb3codCwgdywgaCk7CnVpX3dhaXQgPSBtcyA9PiB7IHNiX2ZsdXNoKCk7IHJldHVybiBzYnVpLndhaXQobXMpOyB9Owpjb25zdCB1aV9kcmF3X2NsZWFyID0gYyA9PiBzYnVpLmNsZWFyKGMpLCB1aV9kcmF3X3RleHQgPSAoeCwgeSwgdCwgYykgPT4gc2J1aS50ZXh0KHgsIHksIHQsIGMpLCB1aV9kcmF3X3RleHRfc2l6ZSA9ICh4",
    "LCB5LCB0LCBzLCBjKSA9PiBzYnVpLnRleHQoeCwgeSwgdCwgYywgTnVtYmVyKHMpKTsKY29uc3QgdWlfZHJhd190ZXh0X2NlbnRlciA9ICh5LCB0LCBzLCBjKSA9PiBzYnVpLnRleHRDZW50ZXIoeSwgdCwgcywgYyksIHVpX3VpX2ZvbnQgPSBuID0+IHNidWkuZm9udChuKTsKY29uc3QgdWlfZHJhd19zdGFjayA9IGcgPT4gc2J1aS5zdGFjayhnKSwgdWlfZHJhd19zdGFja190ZXh0ID0gKHQsIHMsIGMpID0+IHNidWkuc3RhY2tUZXh0KHQsIHMsIGMpLCB1aV9kcmF3X3N0YWNrX2ltYWdlID0gKHAsIHcsIGgpID0+IHNidWkuc3RhY2tJbWFnZShwLCB3LCBoKTsKY29uc3QgdWlfZHJhd19zdGFja19zcGFjZSA9IGggPT4gc2J1aS5zdGFja1NwYWNlKGgpLCB1aV9kcmF3X3N0YWNrX3VpID0gaWQgPT4gc2J1aS5zdGFja1VpKGlkKSwgdWlfZHJhd19zdGFja19lbmQgPSAoKSA9PiBzYnVpLnN0YWNrRW5kKCk7CmNvbnN0IHVpX2RyYXdfY2lyY2xlID0gKHgsIHksIHIsIGMpID0+IHNidWkuY2lyY2xlKHgsIHksIHIsIGMpLCB1aV9kcmF3X3JlY3QgPSAoeCwgeSwgdywgaCwgYykgPT4gc2J1aS5yZWN0KHgsIHksIHcsIGgsIGMpLCB1aV9kcmF3X2xpbmUgPSAoYSwgYiwgYzIsIGQsIGMpID0+IHNidWkubGluZShhLCBiLCBjMiwgZCwgYyk7CmNvbnN0IHVpX2RyYXdfc2hhcGUgPSAoaywgeCwgeSwgdywgaCwgZiwgcywgZykgPT4gc2J1aS5zaGFwZShrLCB4LCB5LCB3LCBoLCBmLCBzLCBnKTsKY29uc3QgdWlfdWlfbWVkaWEgPSAocCwgeCwgeSwgdywgaCkgPT4gc2J1aS5tZWRpYShwLCBwLCB4LCB5LCB3LCBoKTsKY29uc3QgdWlfZHJhd19pbWFnZSA9IChwLCB4LCB5KSA9PiBzYnVpLmltYWdlKHAsIHgsIHkpLCB1aV9kcmF3X2ltYWdlX3NpemUgPSAocCwgeCwgeSwgdywgaCkgPT4gc2J1aS5pbWFnZShwLCB4LCB5LCB3LCBoKTsKY29uc3QgdWlfZHJhd19zcHJpdGVfZXggPSAocCwgc3gsIHN5LCBzdywgc2gsIHgsIHksIHcsIGgsIGEsIGYpID0+IHNidWkuc3ByaXRlRXgocCwgc3gsIHN5LCBzdywgc2gsIHgsIHksIHcsIGgsIGEsIGYpLCB1aV9wbGF5X3RvbmUgPSAoaHosIG1zKSA9PiBzYnVpLnRvbmUoaHosIG1zKTsKY29uc3QgdWlfZHJhd19zcHJpdGUgPSAocCwgc3gsIHN5LCBzdywgc2gsIHgsIHksIHcsIGgpID0+IHNidWkuc3ByaXRlKHAsIHN4LCBzeSwgc3csIHNoLCB4LCB5LCB3LCBoKTsKY29uc3QgdWlfdWlfYnV0dG9uID0gKHgsIHksIHcsIGgsIHQpID0+IHNidWkuY3JlYXRlKCdidXR0b24nLCB4LCB5LCB3LCBoLCB0KSwgdWlfdWlfdGV4dGJveCA9ICh4LCB5LCB3LCBoKSA9PiBzYnVpLmNyZWF0ZSgnaW5wdXQnLCB4LCB5LCB3LCBoLCAnJyksIHVpX3VpX3RleHRhcmVhID0gKHgsIHksIHcsIGgpID0+IHNidWkuY3JlYXRlKCd0ZXh0YXJlYScsIHgsIHksIHcsIGgsICcnKTsKY29uc3QgdWlfdWlfbGFiZWwgPSAoeCwgeSwgdywgaCwgdCkgPT4gc2J1aS5jcmVhdGUoJ2xhYmVsJywgeCwgeSwgdywgaCwgdCksIHVpX3VpX2NoZWNrYm94ID0gKHgsIHksIHcsIGgsIHQpID0+IHNidWkuY3JlYXRlKCdjaGVja2JveCcsIHgsIHksIHcsIGgsIHQpLCB1aV91aV9zZWxlY3QgPSAoeCwgeSwgdywgaCwgbykgPT4gc2J1aS5jcmVhdGUoJ3NlbGVjdCcsIHgsIHksIHcsIGgsIG8pOwpjb25zdCB1aV91aV9zbGlkZXIgPSAoeCwgeSwgdywgaCwgbW4sIG14LCB2KSA9PiBzYnVpLmNyZWF0ZSgnc2xpZGVyJywgeCwgeSwgdywgaCwgbW4gKyAnfCcgKyBteCArICd8JyArIHYpOwpjb25zdCB1aV91aV9ib3ggPSAoaywgZywgYykgPT4gc2J1aS5ib3goaywgZywgYyksIHVpX3VpX2VuZCA9ICgpID0+IHNidWkuZW5kKCk7CmNvbnN0IHVpX3VpX3NldF90ZXh0ID0gKGlkLCB0KSA9PiBzYnVpLnNldFRleHQoaWQsIHQpLCB1aV91aV9nZXRfdGV4dCA9IGlkID0+IHNidWkuZ2V0VGV4dChpZCksIHVpX3VpX3NldCA9IChpZCwgcCwgdikgPT4gc2J1aS5zZXQoaWQsIHAsIHYpLCB1aV91aV9jbGlja2VkID0gaWQgPT4gc2J1aS5jbGlja2VkKGlkKSwgdWlfdWlfY2hlY2tlZCA9IGlkID0+IHNidWkuY2hlY2tlZChpZCksIHVpX3VpX3ZhbHVlID0gaWQgPT4gc2J1aS52YWx1ZShpZCksIHVpX3VpX3RoZW1lID0gbiA9PiBzYnVpLnRoZW1lKG4pOwpjb25zdCB1aV9rZXlfZG93biA9IGsgPT4gc2J1aS5rZXlEb3duKGspLCB1aV9tb3VzZV94ID0gKCkgPT4gQmlnSW50KE1hdGgucm91bmQoc2J1aS5TLm14KSksIHVpX21vdXNlX3kgPSAoKSA9PiBCaWdJbnQoTWF0aC5yb3VuZChzYnVpLlMubXkpKTsKY29uc3QgdWlfcGxheV9zb3VuZCA9IHAgPT4gc2J1aS5wbGF5KHAsIGZhbHNlKSwgdWlfcGxheV9zb3VuZF9sb29wID0gcCA9PiBzYnVpLnBsYXkocCwgdHJ1ZSwgMSksIHVpX3BsYXlfc291bmRfbG9vcF92b2x1bWUgPSAocCwgdikgPT4gc2J1aS5wbGF5KHAsIHRydWUsIE51bWJlcih2KSAvIDEwMCksIHVpX3N0b3Bfc291bmQgPSAoKSA9PiBzYnVpLnN0b3AoKTsKbmF0X3RpbWVfc2xlZXAgPSBtcyA9PiB7IHNiX2ZsdXNoKCk7IHJldHVybiBzYnVpLndhaXQoTnVtYmVyKG1zKSAqIDEwMDApOyB9OwoKPC9zY3JpcHQ+PC9ib2R5PjwvaHRtbD4K",
).joinToString("")
