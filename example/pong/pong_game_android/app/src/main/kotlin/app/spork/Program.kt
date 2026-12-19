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

fun <T> sb_idx(a: List<T>, i: Long): T { if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); return a[i.toInt()] }
@Suppress("UNCHECKED_CAST")
fun <K, V> sb_idx(m: Map<K, V>, k: K): V { val v = m[k]; if (v == null && !m.containsKey(k)) throw SbError("la clave ${sb_show(k)} no existe en el diccionario"); return v as V }
fun sb_idx(s: String, i: Long): String {
    val n = s.codePointCount(0, s.length)
    if (i < 0 || i >= n) throw SbError("índice $i fuera de rango (len $n)")
    val a = s.offsetByCodePoints(0, i.toInt()); return s.substring(a, s.offsetByCodePoints(a, 1))
}
fun <T> sb_set(a: MutableList<T>, i: Long, v: T) { if (i < 0 || i >= a.size) throw SbError("índice $i fuera de rango (len ${a.size})"); a[i.toInt()] = v }
fun <K, V> sb_set(m: MutableMap<K, V>, k: K, v: V) { m[k] = v }

fun <T> sb_iter(a: List<T>): List<T> = ArrayList(a)
fun <K, V> sb_iter(m: Map<K, V>): List<K> = ArrayList(m.keys)
fun sb_iter(s: String): List<String> { val r = ArrayList<String>(); var i = 0; while (i < s.length) { val j = s.offsetByCodePoints(i, 1); r.add(s.substring(i, j)); i = j }; return r }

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
fun nat_fs_list(p: String): MutableList<String> { try { java.nio.file.Files.list(java.nio.file.Paths.get(p)).use { st -> return st.map { it.fileName.toString() }.sorted().toList().toMutableList() } } catch (e: Exception) { throw sb_ioerr("listar", p, e) } }
fun nat_os_chdir(p: String) { if (!java.io.File(p).isDirectory) throw SbError("no puedo entrar en '$p': no existe"); System.setProperty("user.dir", java.io.File(p).absolutePath) }
val sb_lineNames = HashMap<Int, String>()
fun sb_at(l: Int): String = sb_lineNames[l] ?: "línea $l"

// ---- json ----
class SbJ(val v: Any?) {
    override fun equals(other: Any?) = other is SbJ && other.v == v
    override fun hashCode() = v.hashCode()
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
fun nat_net_recv_bytes(h: Long, max: Long): MutableList<Long> = sb_raw(sb_conn(h), max).map { (it.toInt() and 0xff).toLong() }.toMutableList()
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
fun sbui_window(t: String, w: Long, h: Long) { SbUi.opener?.invoke(t, w, h); SbUi.start(); SbUi.js("sbui.window(${sb_jq(t)},$w,$h)") }
private var sb_paceNext = -1L
private val sb_isAndroid = System.getProperty("java.vm.name") == "Dalvik"
fun sbui_wait(ms: Long) {
    SbUi.start(); SbUi.commit(); SbUi.flushNow()
    while (SbUi.paused) Thread.sleep(100)   // app en segundo plano: el programa se detiene aquí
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
fun sbui_draw_circle(x: Long, y: Long, r: Long, c: String) { SbUi.js("sbui.circle($x,$y,$r,${sb_jq(c)})") }
fun sbui_draw_rect(x: Long, y: Long, w: Long, h: Long, c: String) { SbUi.js("sbui.rect($x,$y,$w,$h,${sb_jq(c)})") }
fun sbui_draw_line(a: Long, b: Long, c2: Long, d: Long, c: String) { SbUi.js("sbui.line($a,$b,$c2,$d,${sb_jq(c)})") }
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
    "PCFkb2N0eXBlIGh0bWw+CjxodG1sIGRhdGEtdGhlbWU9ImRhcmsiPjxoZWFkPjxtZXRhIGNoYXJzZXQ9InV0Zi04Ij48bWV0YSBuYW1lPSJ2aWV3cG9ydCIgY29udGVudD0id2lkdGg9ZGV2aWNlLXdpZHRoLGluaXRpYWwtc2NhbGU9MSI+PHRpdGxlPnNwb3JrPC90aXRsZT4KPHN0eWxlPmh0bWwsYm9keXttYXJnaW46MDtwYWRkaW5nOjA7d2lkdGg6MTAwJTtoZWlnaHQ6MTAwJTtvdmVyZmxvdzpoaWRkZW47Zm9udC1mYW1pbHk6c3lzdGVtLXVpLHNhbnMtc2VyaWZ9OnJvb3R7LS1iZzojMTIxMjEyOy0tZmc6I2VlZTstLXNmOiMxZTFlMWU7LS1wcjojNjc1MEE0fVtkYXRhLXRoZW1lPWxpZ2h0XXstLWJnOiNmYWZhZmE7LS1mZzojMjIyOy0tc2Y6I2ZmZjstLXByOiM2NzUwQTR9Ym9keXtiYWNrZ3JvdW5kOnZhcigtLWJnKTtjb2xvcjp2YXIoLS1mZyl9I3Nwb3JrLWNvbnNvbGV7bWFyZ2luOjA7cGFkZGluZzoxMnB4O2ZvbnQ6MTRweC8xLjQ1IHVpLW1vbm9zcGFjZSxDb25zb2xhcyxtb25vc3BhY2U7d2hpdGUtc3BhY2U6cHJlLXdyYXA7d29yZC1icmVhazpicmVhay13b3JkO2hlaWdodDoxMDAlO2JveC1zaXppbmc6Ym9yZGVyLWJveDtvdmVyZmxvdzphdXRvO2JhY2tncm91bmQ6IzEwMTQxODtjb2xvcjojZTZlNmU2fSNzcGstY2FudmFze3RvdWNoLWFjdGlvbjpub25lO3Bvc2l0aW9uOmFic29sdXRlO2xlZnQ6MDt0b3A6MDt6LWluZGV4OjE7ZGlzcGxheTpibG9ja30jc3BrLXVpLWxheWVye3Bvc2l0aW9uOmFic29sdXRlO2xlZnQ6MDt0b3A6MDt3aWR0aDoxMDAlO2hlaWdodDoxMDAlO3otaW5kZXg6MTA7cG9pbnRlci1ldmVudHM6bm9uZX0uc3BrLWN0cmx7cG9zaXRpb246YWJzb2x1dGU7cG9pbnRlci1ldmVudHM6YXV0bztib3gtc2l6aW5nOmJvcmRlci1ib3h9LnNway1idG57YmFja2dyb3VuZDp2YXIoLS1wcik7Y29sb3I6I2ZmZjtib3JkZXI6MDtib3JkZXItcmFkaXVzOjk5cHg7Zm9udC13ZWlnaHQ6NjAwO2N1cnNvcjpwb2ludGVyO3BhZGRpbmc6NnB4IDE2cHg7Zm9udC1zaXplOjE0cHh9LnNway1pbnB1dHtiYWNrZ3JvdW5kOnZhcigtLXNmKTtjb2xvcjp2YXIoLS1mZyk7Ym9yZGVyOjFweCBzb2xpZCAjODg4O2JvcmRlci1yYWRpdXM6OHB4O3BhZGRpbmc6NnB4IDEycHg7Zm9udDppbmhlcml0O2ZvbnQtc2l6ZToxNHB4O291dGxpbmU6bm9uZX0uc3BrLWxhYmVse2NvbG9yOnZhcigtLWZnKTtmb250LXdlaWdodDo1MDA7Zm9udC1zaXplOjE0cHg7ZGlzcGxheTpmbGV4O2FsaWduLWl0ZW1zOmNlbnRlcjt1c2VyLXNlbGVjdDpub25lfXNlbGVjdHtiYWNrZ3JvdW5kOnZhcigtLXNmKTtjb2xvcjp2YXIoLS1mZyk7Ym9yZGVyOjFweCBzb2xpZCAjODg4O2JvcmRlci1yYWRpdXM6OHB4O3BhZGRpbmc6NnB4fTwvc3R5bGU+PC9oZWFkPgo8Ym9keT48Y2FudmFzIGlkPSJzcGstY2FudmFzIiB3aWR0aD0iODAwIiBoZWlnaHQ9IjUwMCI+PC9jYW52YXM+PGRpdiBpZD0ic3BrLXVpLWxheWVyIj48L2Rpdj4KPHNjcmlwdD4KLy8gLS0tLSBVSSBwYXJhIGVsIG5hdmVnYWRvciAobG8gYcOxYWRlIGBzcGsgaHRtbGAgY3VhbmRvIGVsIHByb2dyYW1hIHVzYSB2ZW50YW5hLCBkaWJ1am8gbyB3aWRnZXRzKSAtLS0tCi8vIE1pc21vIGNvbXBvcnRhbWllbnRvIHF1ZSBsYSB2ZW50YW5hIG5hdGl2YTogbGllbnpvICsgY2FwYSBkZSBjb250cm9sZXM7IHVpX2NsaWNrZWQgLyB1aV9nZXRfdGV4dCAvIHVpX3ZhbHVlIGxlZW4gZWwgZXN0YWRvLgpjb25zdCBzYnVpID0gKCgpID0+IHsKICBjb25zdCBCUiA9IHR5cGVvZiBTcG9ya0JyaWRnZSAhPT0gJ3VuZGVmaW5lZCcgPyBTcG9ya0JyaWRnZSA6IG51bGw7ICAgLy8gZW4gQW5kcm9pZCwgS290bGluIHJlY2liZSBsb3MgZXZlbnRvcyB5IGd1YXJkYSBlbCBlc3RhZG8KICBjb25zdCBTID0geyBpZDogMSwgbGF5b3V0OiBbXSwgY2xpY2tlZDogbmV3IFNldCgpLCB0ZXh0czogbmV3IE1hcCgpLCBrZXlzOiBuZXcgU2V0KCksIG14OiAwLCBteTogMCwgdGhlbWU6ICdkYXJrJywgbG9vcDogbnVsbCB9OwogIGxldCByYyA9IG51bGwsIGxmb250ID0gJyc7ICAgLy8gcmM6IHJlY3TDoW5ndWxvIGRlbCBsaWVuem8gZW4gY2FjaMOpIChnZXRCb3VuZGluZ0NsaWVudFJlY3QgZnVlcnphIGxheW91dCBlbiBjYWRhIG1vdmltaWVudG8pOyBsZm9udDogw7psdGltYSBmdWVudGUgcHVlc3RhCiAgY29uc3QgcmVjdCA9ICgpID0+IHJjIHx8IChyYyA9IGN2LmdldEJvdW5kaW5nQ2xpZW50UmVjdCgpKTsKICBjb25zdCBjdiA9IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCdzcGstY2FudmFzJyksIGN0eCA9IGN2LmdldENvbnRleHQoJzJkJyksIGxheWVyID0gZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoJ3Nway11aS1sYXllcicpOwogIGNvbnN0IHJlc2l6ZSA9ICgpID0+IHsgaWYgKFMuZml4ZWQpIHJldHVybiBjZW50ZXIoKTsgY29uc3QgdyA9IE1hdGgubWF4KDEsIGlubmVyV2lkdGgpLCBoID0gTWF0aC5tYXgoMSwgaW5uZXJIZWlnaHQpOyBpZiAoY3Yud2lkdGggPT09IHcgJiYgY3YuaGVpZ2h0ID09PSBoKSByZXR1cm47CiAgICBjb25zdCBvbGQgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdjYW52YXMnKTsgb2xkLndpZHRoID0gY3Yud2lkdGg7IG9sZC5oZWlnaHQgPSBjdi5oZWlnaHQ7IG9sZC5nZXRDb250ZXh0KCcyZCcpLmRyYXdJbWFnZShjdiwgMCwgMCk7CiAgICBjdi53aWR0aCA9IHc7IGN2LmhlaWdodCA9IGg7IGxmb250ID0gJyc7IHJjID0gbnVsbDsgY3R4LmRyYXdJbWFnZShvbGQsIDAsIDApOyB9OwogIC8vIGNvbiB1aV93aW5kb3codCwgdywgaCkgZWwgbGllbnpvIHRpZW5lIGVzZSB0YW1hw7FvIGZpam8geSBxdWVkYSBjZW50cmFkbyBlbiBsYSBww6FnaW5hIChjb21vIGxhIHZlbnRhbmEgbmF0aXZhKQogIC8vIHNpIGxhIHBhbnRhbGxhIGVzIG3DoXMgcGVxdWXDsWEgcXVlIGVsIGxpZW56byAobcOzdmlsKSwgc2UgcmVkdWNlIHBhcmEgcXVlIHF1ZXBhIGVudGVybyAoayDiiaQgMSk7IGVuIHVuYSB2ZW50YW5hIG5vcm1hbCBrID0gMQogIC8vIEVuIGVsIFdlYlZpZXcgZGUgQW5kcm9pZCBlbCB2aWV3cG9ydCAiY3JlY2UiIGhhc3RhIGVsIGFuY2hvIGRlbCBsaWVuem8gKGlubmVyV2lkdGggPSA4MDApLCBhc8OtIHF1ZSBzZSBsaW1pdGEgY29uIHNjcmVlbi53aWR0aC9oZWlnaHQKICBjb25zdCBjZW50ZXIgPSAoKSA9PiB7IHJjID0gbnVsbDsgY29uc3QgZiA9IFMuZml4ZWQ7IGlmICghZikgcmV0dXJuOyBkb2N1bWVudC5kb2N1bWVudEVsZW1lbnQuc3R5bGUub3ZlcmZsb3cgPSAnaGlkZGVuJzsgZG9jdW1lbnQuYm9keS5zdHlsZS5vdmVyZmxvdyA9ICdoaWRkZW4nOwogICAgY29uc3QgVyA9IE1hdGgubWluKGlubmVyV2lkdGgsIHNjcmVlbi53aWR0aCB8fCBpbm5lcldpZHRoKSwgSCA9IE1hdGgubWluKGlubmVySGVpZ2h0LCBzY3JlZW4uaGVpZ2h0IHx8IGlubmVySGVpZ2h0KTsKICAgIGNvbnN0IGsgPSBTLmsgPSBNYXRoLm1pbigxLCBXIC8gZi53LCBIIC8gZi5oKSB8fCAxOwogICAgY29uc3QgbCA9IE1hdGgubWF4KDAsIChXIC0gZi53ICogaykgLyAyKSArICdweCcsIHQgPSBNYXRoLm1heCgwLCAoSCAtIGYuaCAqIGspIC8gMikgKyAncHgnOwogICAgZm9yIChjb25zdCBlbCBvZiBbY3YsIGxheWVyXSkgeyBlbC5zdHlsZS5sZWZ0ID0gbDsgZWwuc3R5bGUudG9wID0gdDsgZWwuc3R5bGUud2lkdGggPSBmLncgKyAncHgnOyBlbC5zdHlsZS5oZWlnaHQgPSBmLmggKyAncHgnOyBlbC5zdHlsZS50cmFuc2Zvcm1PcmlnaW4gPSAnMCAwJzsgZWwuc3R5bGUudHJhbnNmb3JtID0gayA8IDEgPyAnc2NhbGUoJyArIGsgKyAnKScgOiAnJzsgfSB9OwogIHJlc2l6ZSgpOyBhZGRFdmVudExpc3RlbmVyKCdyZXNpemUnLCByZXNpemUpOyBhZGRFdmVudExpc3RlbmVyKCdzY3JvbGwnLCAoKSA9PiB7IHJjID0gbnVsbDsgfSwgdHJ1ZSk7CiAgY29uc3QgS0VZTUFQID0geyBBcnJvd0xlZnQ6ICdsZWZ0JywgQXJyb3dSaWdodDogJ3JpZ2h0JywgQXJyb3dVcDogJ3VwJywgQXJyb3dEb3duOiAnZG93bicsICcgJzogJ3NwYWNlJyB9OwogIGNvbnN0IHR5cGluZyA9IGUgPT4gZS50YXJnZXQgJiYgKGUudGFyZ2V0LnRhZ05hbWUgPT09ICdJTlBVVCcgfHwgZS50YXJnZXQudGFnTmFtZSA9PT0gJ1RFWFRBUkVBJyB8fCBlLnRhcmdldC50YWdOYW1lID09PSAnU0VMRUNUJyk7CiAgYWRkRXZlbnRMaXN0ZW5lcigna2V5ZG93bicsIGUgPT4geyBpZiAodHlwaW5nKGUpIHx8IGUucmVwZWF0KSByZXR1cm47IHsgY29uc3QgayA9IEtFWU1BUFtlLmtleV0gfHwgZS5rZXkudG9Mb3dlckNhc2UoKTsgaWYgKEJSKSBCUi5rZXkoaywgMSk7IGVsc2UgUy5rZXlzLmFkZChrKTsgfSBpZiAoZS5rZXkuc3RhcnRzV2l0aCgnQXJyb3cnKSB8fCBlLmtleSA9PT0gJyAnKSBlLnByZXZlbnREZWZhdWx0KCk7IH0sIHRydWUpOwogIGFkZEV2ZW50TGlzdGVuZXIoJ2tleXVwJywgZSA9PiB7IGlmICh0eXBpbmcoZSkpIHJldHVybjsgeyBjb25zdCBrID0gS0VZTUFQW2Uua2V5XSB8fCBlLmtleS50b0xvd2VyQ2FzZSgpOyBpZiAoQlIpIEJSLmtleShrLCAwKTsgZWxzZSBTLmtleXMuZGVsZXRlKGspOyB9IH0sIHRydWUpOwogIC8vIHJhdMOzbiB5IHTDoWN0aWw6IGxhIHRlY2xhIGBtb3VzZWAgZXN0w6EgcHVsc2FkYSBtaWVudHJhcyBoYXlhIHVuIGRlZG8gbyB1biBib3TDs24gYXByZXRhZG8gKGtleV9kb3duKCJtb3VzZSIpKQogIGNvbnN0IHBvcyA9IGUgPT4geyBjb25zdCByID0gcmVjdCgpOyBTLm14ID0gKGUuY2xpZW50WCAtIHIubGVmdCkgLyAoUy5rIHx8IDEpOyBTLm15ID0gKGUuY2xpZW50WSAtIHIudG9wKSAvIChTLmsgfHwgMSk7IGlmIChCUikgQlIubW91c2UoUy5teCwgUy5teSk7IH07CiAgY29uc3Qgb25DdHJsID0gZSA9PiBlLnRhcmdldCAmJiBlLnRhcmdldC5jbG9zZXN0ICYmIGUudGFyZ2V0LmNsb3Nlc3QoJy5zcGstY3RybCcpOwogIGFkZEV2ZW50TGlzdGVuZXIoJ3BvaW50ZXJtb3ZlJywgcG9zLCB0cnVlKTsKICBhZGRFdmVudExpc3RlbmVyKCdwb2ludGVyZG93bicsIGUgPT4geyBpZiAob25DdHJsKGUpKSByZXR1cm47IHBvcyhlKTsgaWYgKEJSKSBCUi5rZXkoJ21vdXNlJywgMSk7IGVsc2UgUy5rZXlzLmFkZCgnbW91c2UnKTsgfSwgdHJ1ZSk7CiAgY29uc3QgdXAgPSAoKSA9PiB7IGlmIChCUikgQlIua2V5KCdtb3VzZScsIDApOyBlbHNlIFMua2V5cy5kZWxldGUoJ21vdXNlJyk7IH07CiAgYWRkRXZlbnRMaXN0ZW5lcigncG9pbnRlcnVwJywgdXAsIHRydWUpOyBhZGRFdmVudExpc3RlbmVyKCdwb2ludGVyY2FuY2VsJywgdXAsIHRydWUpOwogIGNvbnN0IHB1dCA9IChpZCwgdikgPT4geyBpZiAoQlIpIEJSLmlucHV0KGlkLCBTdHJpbmcodikpOyBlbHNlIFMudGV4dHMuc2V0KGlkLCBTdHJpbmcodikpOyB9OwogIGNvbnN0IGJveCA9IChpZCwgdGFnLCB0ZXh0LCBwYXJlbnQpID0+IHsKICAgIGNvbnN0IHAgPSAodGV4dCB8fCAnOHwxJykuc3BsaXQoJ3wnKSwgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdkaXYnKTsKICAgIGVsLmlkID0gJ2JveF8nICsgaWQ7IGVsLnN0eWxlLmNzc1RleHQgPSAnYm94LXNpemluZzpib3JkZXItYm94O3BvaW50ZXItZXZlbnRzOm5vbmU7bWluLXdpZHRoOjA7bWluLWhlaWdodDowO2dhcDonICsgcFswXSArICdweDsnOwogICAgaWYgKHRhZyA9PT0gJ2dyaWQnKSB7IGVsLnN0eWxlLmRpc3BsYXkgPSAnZ3JpZCc7IGVsLnN0eWxlLmdyaWRUZW1wbGF0ZUNvbHVtbnMgPSAncmVwZWF0KCcgKyBwWzFdICsgJywgbWlubWF4KDAsIDFmcikpJzsgZWwuc3R5bGUuYWxpZ25JdGVtcyA9ICdjZW50ZXInOyB9CiAgICBlbHNlIHsgZWwuc3R5bGUuZGlzcGxheSA9ICdmbGV4JzsgZWwuc3R5bGUuZmxleERpcmVjdGlvbiA9IHRhZyA9PT0gJ2NvbCcgPyAnY29sdW1uJyA6ICdyb3cnOyBlbC5zdHlsZS5hbGlnbkl0ZW1zID0gdGFnID09PSAnY29sJyA/ICdzdHJldGNoJyA6ICdjZW50ZXInOyB9CiAgICBpZiAocGFyZW50KSBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgnYm94XycgKyBwYXJlbnQpLmFwcGVuZENoaWxkKGVsKTsK",
    "ICAgIGVsc2UgeyBlbC5zdHlsZS5wb3NpdGlvbiA9ICdhYnNvbHV0ZSc7IGVsLnN0eWxlLmxlZnQgPSAnMCc7IGVsLnN0eWxlLnRvcCA9ICcwJzsgZWwuc3R5bGUud2lkdGggPSAnMTAwJSc7IGVsLnN0eWxlLmhlaWdodCA9ICcxMDAlJzsgZWwuc3R5bGUucGFkZGluZyA9ICc4cHgnOyBsYXllci5hcHBlbmRDaGlsZChlbCk7IH0KICB9OwogIGNvbnN0IHBsYWNlID0gKGVsLCB4LCB5LCB3LCBoLCBwYXJlbnQsIGdyb3cpID0+IHsKICAgIGlmICghcGFyZW50KSB7IGVsLnN0eWxlLmxlZnQgPSB4ICsgJ3B4JzsgZWwuc3R5bGUudG9wID0geSArICdweCc7IGVsLnN0eWxlLndpZHRoID0gdyArICdweCc7IGVsLnN0eWxlLmhlaWdodCA9IGggKyAncHgnOyByZXR1cm47IH0KICAgIGVsLnN0eWxlLnBvc2l0aW9uID0gJ3JlbGF0aXZlJzsgZWwuc3R5bGUud2lkdGggPSB3ID4gMCA/IHcgKyAncHgnIDogJyc7IGVsLnN0eWxlLmhlaWdodCA9IGggPiAwID8gaCArICdweCcgOiAnJzsKICAgIGlmIChncm93ICYmICEodyA+IDApKSB7IGVsLnN0eWxlLmZsZXggPSAnMSAxIGF1dG8nOyBlbC5zdHlsZS5taW5XaWR0aCA9ICcwJzsgfQogIH07CiAgY29uc3QgYWRkID0gKGlkLCB0YWcsIHgsIHksIHcsIGgsIHRleHQsIHBhcmVudCkgPT4gewogICAgaWYgKHRhZyA9PT0gJ3JvdycgfHwgdGFnID09PSAnY29sJyB8fCB0YWcgPT09ICdncmlkJykgcmV0dXJuIGJveChpZCwgdGFnLCB0ZXh0LCBwYXJlbnQpOwogICAgY29uc3QgaG9zdCA9IHBhcmVudCA/IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCdib3hfJyArIHBhcmVudCkgOiBsYXllcjsKICAgIGlmICh0YWcgPT09ICdjaGVja2JveCcgfHwgdGFnID09PSAnc2VsZWN0JyB8fCB0YWcgPT09ICdzbGlkZXInKSB7CiAgICAgIGNvbnN0IHdyYXAgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdsYWJlbCcpOyB3cmFwLmNsYXNzTmFtZSA9ICdzcGstbGFiZWwgc3BrLWN0cmwnOyB3cmFwLnN0eWxlLmdhcCA9ICc4cHgnOyBsZXQgZWw7CiAgICAgIGlmICh0YWcgPT09ICdjaGVja2JveCcpIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdpbnB1dCcpOyBlbC50eXBlID0gJ2NoZWNrYm94JzsgY29uc3Qgc3AgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdzcGFuJyk7IHNwLnRleHRDb250ZW50ID0gdGV4dDsgd3JhcC5hcHBlbmQoZWwsIHNwKTsgZWwub25jaGFuZ2UgPSAoKSA9PiBwdXQoaWQsIGVsLmNoZWNrZWQgPyAnMScgOiAnMCcpOyB9CiAgICAgIGVsc2UgaWYgKHRhZyA9PT0gJ3NlbGVjdCcpIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdzZWxlY3QnKTsgZWwuc3R5bGUuY3NzVGV4dCA9ICd3aWR0aDoxMDAlJzsgdGV4dC5zcGxpdCgnfCcpLmZvckVhY2gobyA9PiB7IGNvbnN0IG9wID0gZG9jdW1lbnQuY3JlYXRlRWxlbWVudCgnb3B0aW9uJyk7IG9wLnZhbHVlID0gbzsgb3AudGV4dENvbnRlbnQgPSBvOyBlbC5hcHBlbmRDaGlsZChvcCk7IH0pOyB3cmFwLmFwcGVuZENoaWxkKGVsKTsgZWwub25jaGFuZ2UgPSAoKSA9PiBwdXQoaWQsIGVsLnZhbHVlKTsgfQogICAgICBlbHNlIHsgY29uc3QgcCA9IHRleHQuc3BsaXQoJ3wnKTsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdpbnB1dCcpOyBlbC50eXBlID0gJ3JhbmdlJzsgZWwubWluID0gcFswXTsgZWwubWF4ID0gcFsxXTsgZWwudmFsdWUgPSBwWzJdOyBlbC5zdHlsZS53aWR0aCA9ICcxMDAlJzsgd3JhcC5hcHBlbmRDaGlsZChlbCk7IGVsLm9uaW5wdXQgPSAoKSA9PiBwdXQoaWQsIGVsLnZhbHVlKTsgfQogICAgICBlbC5pZCA9ICdjdHJsXycgKyBpZDsgaG9zdC5hcHBlbmRDaGlsZCh3cmFwKTsgcGxhY2Uod3JhcCwgeCwgeSwgdywgaCwgcGFyZW50LCB0YWcgIT09ICdjaGVja2JveCcpOyByZXR1cm47CiAgICB9CiAgICBsZXQgZWw7CiAgICBpZiAodGFnID09PSAnYnV0dG9uJykgeyBlbCA9IGRvY3VtZW50LmNyZWF0ZUVsZW1lbnQoJ2J1dHRvbicpOyBlbC5jbGFzc05hbWUgPSAnc3BrLWJ0biBzcGstY3RybCc7IGVsLm9uY2xpY2sgPSAoKSA9PiB7IGlmIChCUikgQlIuY2xpY2soaWQpOyBlbHNlIFMuY2xpY2tlZC5hZGQoaWQpOyB9OyB9CiAgICBlbHNlIGlmICh0YWcgPT09ICdpbnB1dCcpIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdpbnB1dCcpOyBlbC5jbGFzc05hbWUgPSAnc3BrLWlucHV0IHNway1jdHJsJzsgZWwub25pbnB1dCA9ICgpID0+IHB1dChpZCwgZWwudmFsdWUpOyB9CiAgICBlbHNlIGlmICh0YWcgPT09ICd0ZXh0YXJlYScpIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCd0ZXh0YXJlYScpOyBlbC5jbGFzc05hbWUgPSAnc3BrLWlucHV0IHNway1jdHJsJzsgZWwub25pbnB1dCA9ICgpID0+IHB1dChpZCwgZWwudmFsdWUpOyB9CiAgICBlbHNlIHsgZWwgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCdkaXYnKTsgZWwuY2xhc3NOYW1lID0gJ3Nway1sYWJlbCBzcGstY3RybCc7IH0KICAgIGVsLmlkID0gJ2N0cmxfJyArIGlkOyBob3N0LmFwcGVuZENoaWxkKGVsKTsgcGxhY2UoZWwsIHgsIHksIHcsIGgsIHBhcmVudCwgdGFnID09PSAnaW5wdXQnIHx8IHRhZyA9PT0gJ3RleHRhcmVhJyk7CiAgICBpZiAodGFnID09PSAnaW5wdXQnIHx8IHRhZyA9PT0gJ3RleHRhcmVhJykgZWwudmFsdWUgPSB0ZXh0IHx8ICcnOyBlbHNlIGVsLmlubmVyVGV4dCA9IHRleHQgfHwgJyc7CiAgfTsKICBjb25zdCBjcmVhdGUgPSAodGFnLCB4LCB5LCB3LCBoLCB0ZXh0LCBmaWQpID0+IHsKICAgIGNvbnN0IGlkID0gZmlkICE9PSB1bmRlZmluZWQgPyBOdW1iZXIoZmlkKSA6IFMuaWQrKzsKICAgIGNvbnN0IGluaXQgPSB0YWcgPT09ICdjaGVja2JveCcgPyAnMCcgOiB0YWcgPT09ICdzZWxlY3QnID8gdGV4dC5zcGxpdCgnfCcpWzBdIDogdGFnID09PSAnc2xpZGVyJyA/ICh0ZXh0LnNwbGl0KCd8JylbMl0gPz8gJzAnKSA6ICh0YWcgPT09ICdpbnB1dCcgfHwgdGFnID09PSAndGV4dGFyZWEnKSA/IHRleHQgOiBudWxsOwogICAgaWYgKGluaXQgIT09IG51bGwpIFMudGV4dHMuc2V0KGlkLCBpbml0KTsKICAgIGFkZChpZCwgdGFnLCBOdW1iZXIoeCksIE51bWJlcih5KSwgTnVtYmVyKHcpLCBOdW1iZXIoaCksIHRleHQsIFMubGF5b3V0Lmxlbmd0aCA/IFMubGF5b3V0W1MubGF5b3V0Lmxlbmd0aCAtIDFdIDogMCk7CiAgICByZXR1cm4gQmlnSW50KGlkKTsKICB9OwogIGNvbnN0IGltZ3MgPSBuZXcgTWFwKCksIGltZyA9IHUgPT4gewogICAgbGV0IGkgPSBpbWdzLmdldCh1KTsKICAgIGlmICghaSkgewogICAgICAvLyBzaSBubyBlc3TDoSBqdW50byBhIGxhIHDDoWdpbmEsIHNlIHBydWViYSBlbiBhc3NldHMvaW1nLyB5IGVuIGltZy8KICAgICAgaSA9IG5ldyBJbWFnZSgpOyBjb25zdCBhbHQgPSAvXig/OlthLXpdKzp8XC98YXNzZXRzXC98aW1nXC8pL2kudGVzdCh1KSA/IFtdIDogWydhc3NldHMvaW1nLycgKyB1LCAnaW1nLycgKyB1XTsKICAgICAgaS5vbmVycm9yID0gKCkgPT4geyBjb25zdCBuID0gYWx0LnNoaWZ0KCk7IGlmIChuKSBpLnNyYyA9IG47IH07CiAgICAgIGkuc3JjID0gdTsgaW1ncy5zZXQodSwgaSk7CiAgICB9CiAgICByZXR1cm4gaTsKICB9OwogIGxldCBhdWRpbyA9IG51bGwsIGFjdHggPSBudWxsOwogIGlmIChCUikgc2V0VGltZW91dCgoKSA9PiBCUi5yZWFkeSgpLCAwKTsKICByZXR1cm4gewogICAgUywgY3JlYXRlLCBhZGQsCiAgICB3aW5kb3codCwgdywgaCkgeyBkb2N1bWVudC50aXRsZSA9IHQ7IHcgPSBOdW1iZXIodyk7IGggPSBOdW1iZXIoaCk7IGlmICh3ID4gMCAmJiBoID4gMCkgeyBTLmZpeGVkID0geyB3LCBoIH07IGN2LndpZHRoID0gdzsgY3YuaGVpZ2h0ID0gaDsgbGZvbnQgPSAnJzsgY2VudGVyKCk7IH0gfSwKICAgIHdhaXQ6IG1zID0+IG5ldyBQcm9taXNlKHIgPT4gc2V0VGltZW91dChyLCBNYXRoLm1heCgwLCBOdW1iZXIobXMpKSkpLAogICAgY2xlYXIoYykgeyBjdHguZmlsbFN0eWxlID0gYzsgY3R4LmZpbGxSZWN0KDAsIDAsIGN2LndpZHRoLCBjdi5oZWlnaHQpOyB9LAogICAgcmVjdCh4LCB5LCB3LCBoLCBjKSB7IGN0eC5maWxsU3R5bGUgPSBjOyBjdHguZmlsbFJlY3QoTnVtYmVyKHgpLCBOdW1iZXIoeSksIE51bWJlcih3KSwgTnVtYmVyKGgpKTsgfSwKICAgIGNpcmNsZSh4LCB5LCByLCBjKSB7IGN0eC5maWxsU3R5bGUgPSBjOyBjdHguYmVnaW5QYXRoKCk7IGN0eC5hcmMoTnVtYmVyKHgpLCBOdW1iZXIoeSksIE51bWJlcihyKSwgMCwgNi4yODMyKTsgY3R4LmZpbGwoKTsgfSwKICAgIGxpbmUoeDEsIHkxLCB4MiwgeTIsIGMpIHsgY3R4LnN0cm9rZVN0eWxlID0gYzsgY3R4LmJlZ2luUGF0aCgpOyBjdHgubW92ZVRvKE51bWJlcih4MSksIE51bWJlcih5MSkpOyBjdHgubGluZVRvKE51bWJlcih4MiksIE51bWJlcih5MikpOyBjdHguc3Ryb2tlKCk7IH0sCiAgICB0ZXh0KHgsIHksIHQsIGMsIHNpemUpIHsgY3R4LmZpbGxTdHlsZSA9IGM7IGNvbnN0IGYgPSAoc2l6ZSA/PyAxNikgKyAncHggbW9ub3NwYWNlJzsgaWYgKGYgIT09IGxmb250KSBjdHguZm9udCA9IGxmb250ID0gZjsgY3R4LmZpbGxUZXh0KHQsIE51bWJlcih4KSwgTnVtYmVyKHkpKTsgfSwKICAgIHNwcml0ZSh1LCBzeCwgc3ksIHN3LCBzaCwgeCwgeSwgdywgaCkgeyBjb25zdCBpID0gaW1nKHUpLCBmID0gKCkgPT4gY3R4LmRyYXdJbWFnZShpLCBOdW1iZXIoc3gpLCBOdW1iZXIoc3kpLCBOdW1iZXIoc3cpLCBOdW1iZXIoc2gpLCBOdW1iZXIoeCksIE51bWJlcih5KSwgTnVtYmVyKHcpLCBOdW1iZXIoaCkpOyBpZiAoaS5jb21wbGV0ZSkgZigpOyBlbHNlIGkuYWRkRXZlbnRMaXN0ZW5lcignbG9hZCcsIGYsIHsgb25jZTogdHJ1ZSB9KTsgfSwKICAgIHNwcml0ZUV4KHUsIHN4LCBzeSwgc3csIHNoLCB4LCB5LCB3LCBoLCBhLCBmKSB7IGNvbnN0IGkgPSBpbWcodSksIGZsID0gTnVtYmVyKGYpLCBkID0gKCkgPT4geyBjdHguc2F2ZSgpOyBjdHgudHJhbnNsYXRlKE51bWJlcih4KSArIE51bWJlcih3KSAvIDIsIE51bWJlcih5KSArIE51bWJlcihoKSAvIDIpOyBjdHgucm90YXRlKE51bWJlcihhKSAqIE1hdGguUEkgLyAxODApOyBjdHguc2NhbGUoZmwgJiAxID8gLTEgOiAxLCBmbCAmIDIgPyAtMSA6IDEpOyBjdHguZHJhd0ltYWdlKGksIE51bWJlcihzeCksIE51bWJlcihzeSksIE51bWJlcihzdyksIE51bWJlcihzaCksIC1OdW1iZXIodykgLyAyLCAtTnVtYmVyKGgpIC8gMiwgTnVtYmVyKHcpLCBOdW1iZXIoaCkpOyBjdHgucmVzdG9yZSgpOyB9OyBpZiAoaS5jb21wbGV0ZSkgZCgpOyBlbHNlIGkuYWRkRXZlbnRMaXN0ZW5lcignbG9hZCcsIGQsIHsgb25jZTogdHJ1ZSB9KTsgfSwKICAgIHRvbmUoaHosIG1zKSB7IHRyeSB7IGNvbnN0IEFDID0gd2luZG93LkF1ZGlvQ29udGV4dCB8fCB3aW5kb3cud2Via2l0QXVkaW9Db250ZXh0OyBhY3R4ID0gYWN0eCB8fCBuZXcgQUMoKTsgY29uc3QgbyA9IGFjdHguY3JlYXRlT3NjaWxsYXRvcigpLCBnID0gYWN0eC5jcmVhdGVHYWluKCk7IG8udHlwZSA9ICdzcXVhcmUnOyBvLmZyZXF1ZW5jeS52YWx1ZSA9IE51bWJlcihoeik7IGcuZ2Fpbi52YWx1ZSA9IDAuMDg7IG8uY29ubmVjdChnKTsgZy5jb25uZWN0KGFjdHguZGVzdGluYXRpb24pOyBvLnN0YXJ0KCk7IG8uc3RvcChhY3R4LmN1cnJlbnRUaW1lICsgTWF0aC5tYXgoMSwgTnVtYmVyKG1zKSkgLyAxMDAwKTsgfSBjYXRjaCAoZSkgeyBjb25zb2xlLmVycm9yKGUpOyB9IH0sCiAgICBpbWFnZSh1LCB4LCB5LCB3LCBoKSB7IGNvbnN0IGkgPSBpbWcodSksIGYgPSAoKSA9PiB3ID09PSB1bmRlZmluZWQgPyBjdHguZHJhd0ltYWdlKGksIE51bWJlcih4KSwgTnVtYmVyKHkpKSA6IGN0eC5kcmF3SW1hZ2UoaSwgTnVtYmVyKHgpLCBOdW1iZXIoeSksIE51bWJlcih3KSwgTnVtYmVyKGgpKTsgaWYgKGkuY29tcGxldGUpIGYoKTsgZWxzZSBpLmFkZEV2ZW50TGlzdGVuZXIoJ2xvYWQnLCBmLCB7IG9uY2U6IHRydWUgfSk7IH0sCiAgICBib3goa2luZCwgZ2FwLCBjb2xzLCBmaWQpIHsgY29uc3QgdGFnID0ga2luZCA9PT0gMG4g",
    "PyAncm93JyA6IGtpbmQgPT09IDFuID8gJ2NvbCcgOiAnZ3JpZCc7IGNvbnN0IGlkID0gTnVtYmVyKGNyZWF0ZSh0YWcsIDAsIDAsIDAsIDAsIE1hdGgubWF4KE51bWJlcihnYXApLCAwKSArICd8JyArIE1hdGgubWF4KE51bWJlcihjb2xzKSwgMSksIGZpZCkpOyBTLmxheW91dC5wdXNoKGlkKTsgcmV0dXJuIEJpZ0ludChpZCk7IH0sCiAgICBlbmQoKSB7IGlmICghUy5sYXlvdXQucG9wKCkpIHRocm93IG5ldyBTYkVycm9yKCd1aS5lbmQoKTogbm8gaGF5IG5pbmfDum4gY29udGVuZWRvciBhYmllcnRvJyk7IH0sCiAgICBzZXRUZXh0KGlkLCB0KSB7IGlmICghQlIpIFMudGV4dHMuc2V0KE51bWJlcihpZCksIHQpOyBjb25zdCBlbCA9IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCdjdHJsXycgKyBpZCk7IGlmICghZWwpIHJldHVybjsgaWYgKGVsLnRhZ05hbWUgPT09ICdJTlBVVCcgfHwgZWwudGFnTmFtZSA9PT0gJ1RFWFRBUkVBJyB8fCBlbC50YWdOYW1lID09PSAnU0VMRUNUJykgZWwudmFsdWUgPSB0OyBlbHNlIGVsLmlubmVyVGV4dCA9IHQ7IH0sCiAgICBzZXQoaWQsIHByb3AsIHYpIHsgY29uc3QgZWwgPSBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgnY3RybF8nICsgaWQpOyBpZiAoIWVsKSByZXR1cm47IGNvbnN0IGJveCA9IGVsLnBhcmVudEVsZW1lbnQgJiYgZWwucGFyZW50RWxlbWVudC50YWdOYW1lID09PSAnTEFCRUwnID8gZWwucGFyZW50RWxlbWVudCA6IGVsOyBjb25zdCBvbiA9IHYgPT09ICd0cnVlJyB8fCB2ID09PSAnMScgfHwgdiA9PT0gJ1RydWUnLCBweCA9IHggPT4gdiArICdweCc7IHN3aXRjaCAoU3RyaW5nKHByb3ApLnRvTG93ZXJDYXNlKCkpIHsgY2FzZSAnZW5hYmxlZCc6IGVsLmRpc2FibGVkID0gIW9uOyBlbC5zdHlsZS5vcGFjaXR5ID0gb24gPyAnJyA6ICcwLjUnOyBlbC5zdHlsZS5wb2ludGVyRXZlbnRzID0gb24gPyAnJyA6ICdub25lJzsgYnJlYWs7IGNhc2UgJ3Zpc2libGUnOiBib3guc3R5bGUuZGlzcGxheSA9IG9uID8gJycgOiAnbm9uZSc7IGJyZWFrOyBjYXNlICdsZWZ0JzogYm94LnN0eWxlLmxlZnQgPSBweCgpOyBicmVhazsgY2FzZSAndG9wJzogYm94LnN0eWxlLnRvcCA9IHB4KCk7IGJyZWFrOyBjYXNlICd3aWR0aCc6IGJveC5zdHlsZS53aWR0aCA9IHB4KCk7IGJyZWFrOyBjYXNlICdoZWlnaHQnOiBib3guc3R5bGUuaGVpZ2h0ID0gcHgoKTsgYnJlYWs7IGNhc2UgJ2JhY2tjb2xvcic6IGJveC5zdHlsZS5iYWNrZ3JvdW5kID0gdjsgYnJlYWs7IGNhc2UgJ2ZvcmVjb2xvcic6IGJveC5zdHlsZS5jb2xvciA9IHY7IGJyZWFrOyBjYXNlICdmb250c2l6ZSc6IGJveC5zdHlsZS5mb250U2l6ZSA9IHB4KCk7IGJyZWFrOyBjYXNlICdhbGlnbic6IGJveC5zdHlsZS5qdXN0aWZ5Q29udGVudCA9IHY7IGJveC5zdHlsZS50ZXh0QWxpZ24gPSB2OyBicmVhazsgY2FzZSAndmFsdWUnOiBlbC52YWx1ZSA9IHY7IGlmICghQlIpIFMudGV4dHMuc2V0KE51bWJlcihpZCksIGVsLnZhbHVlKTsgYnJlYWs7IGNhc2UgJ2NoZWNrZWQnOiBlbC5jaGVja2VkID0gb247IGlmICghQlIpIFMudGV4dHMuc2V0KE51bWJlcihpZCksIG9uID8gJzEnIDogJzAnKTsgYnJlYWs7IH0gfSwKICAgIGdldFRleHQ6IGlkID0+IFMudGV4dHMuZ2V0KE51bWJlcihpZCkpID8/ICcnLAogICAgY2xpY2tlZChpZCkgeyBpZCA9IE51bWJlcihpZCk7IGNvbnN0IHIgPSBTLmNsaWNrZWQuaGFzKGlkKTsgUy5jbGlja2VkLmRlbGV0ZShpZCk7IHJldHVybiByOyB9LAogICAgY2hlY2tlZDogaWQgPT4gUy50ZXh0cy5nZXQoTnVtYmVyKGlkKSkgPT09ICcxJywKICAgIHZhbHVlKGlkKSB7IGNvbnN0IG4gPSBwYXJzZUludCgoUy50ZXh0cy5nZXQoTnVtYmVyKGlkKSkgPz8gJycpLnRyaW0oKSwgMTApOyByZXR1cm4gTnVtYmVyLmlzTmFOKG4pID8gMG4gOiBCaWdJbnQobik7IH0sCiAgICB0aGVtZShuKSB7IFMudGhlbWUgPSBuID09PSAnbGlnaHQnID8gJ2xpZ2h0JyA6ICdkYXJrJzsgZG9jdW1lbnQuZG9jdW1lbnRFbGVtZW50LnNldEF0dHJpYnV0ZSgnZGF0YS10aGVtZScsIFMudGhlbWUpOyB9LAogICAga2V5RG93bjogayA9PiBTLmtleXMuaGFzKGspLAogICAgcGxheSh1LCBsb29wLCB2b2wpIHsgdHJ5IHsgaWYgKGxvb3AgJiYgYXVkaW8pIGF1ZGlvLnBhdXNlKCk7IGNvbnN0IGEgPSBuZXcgQXVkaW8odSk7IGEubG9vcCA9ICEhbG9vcDsgYS52b2x1bWUgPSB2b2wgPz8gMTsgYS5wbGF5KCk7IGlmIChsb29wKSBhdWRpbyA9IGE7IH0gY2F0Y2ggKGUpIHsgY29uc29sZS5lcnJvcihlKTsgfSB9LAogICAgc3RvcCgpIHsgaWYgKGF1ZGlvKSB7IGF1ZGlvLnBhdXNlKCk7IGF1ZGlvID0gbnVsbDsgfSB9LAogIH07Cn0pKCk7Ci8vIGJ1aWx0aW5zIGRlbCBsZW5ndWFqZSAobGFzIGxsYW1hIGVsIGPDs2RpZ28gZ2VuZXJhZG8pCmNvbnN0IHVpX3dpbmRvdyA9ICh0LCB3LCBoKSA9PiBzYnVpLndpbmRvdyh0LCB3LCBoKTsKdWlfd2FpdCA9IG1zID0+IHsgc2JfZmx1c2goKTsgcmV0dXJuIHNidWkud2FpdChtcyk7IH07CmNvbnN0IHVpX2RyYXdfY2xlYXIgPSBjID0+IHNidWkuY2xlYXIoYyksIHVpX2RyYXdfdGV4dCA9ICh4LCB5LCB0LCBjKSA9PiBzYnVpLnRleHQoeCwgeSwgdCwgYyksIHVpX2RyYXdfdGV4dF9zaXplID0gKHgsIHksIHQsIHMsIGMpID0+IHNidWkudGV4dCh4LCB5LCB0LCBjLCBOdW1iZXIocykpOwpjb25zdCB1aV9kcmF3X2NpcmNsZSA9ICh4LCB5LCByLCBjKSA9PiBzYnVpLmNpcmNsZSh4LCB5LCByLCBjKSwgdWlfZHJhd19yZWN0ID0gKHgsIHksIHcsIGgsIGMpID0+IHNidWkucmVjdCh4LCB5LCB3LCBoLCBjKSwgdWlfZHJhd19saW5lID0gKGEsIGIsIGMyLCBkLCBjKSA9PiBzYnVpLmxpbmUoYSwgYiwgYzIsIGQsIGMpOwpjb25zdCB1aV9kcmF3X2ltYWdlID0gKHAsIHgsIHkpID0+IHNidWkuaW1hZ2UocCwgeCwgeSksIHVpX2RyYXdfaW1hZ2Vfc2l6ZSA9IChwLCB4LCB5LCB3LCBoKSA9PiBzYnVpLmltYWdlKHAsIHgsIHksIHcsIGgpOwpjb25zdCB1aV9kcmF3X3Nwcml0ZV9leCA9IChwLCBzeCwgc3ksIHN3LCBzaCwgeCwgeSwgdywgaCwgYSwgZikgPT4gc2J1aS5zcHJpdGVFeChwLCBzeCwgc3ksIHN3LCBzaCwgeCwgeSwgdywgaCwgYSwgZiksIHVpX3BsYXlfdG9uZSA9IChoeiwgbXMpID0+IHNidWkudG9uZShoeiwgbXMpOwpjb25zdCB1aV9kcmF3X3Nwcml0ZSA9IChwLCBzeCwgc3ksIHN3LCBzaCwgeCwgeSwgdywgaCkgPT4gc2J1aS5zcHJpdGUocCwgc3gsIHN5LCBzdywgc2gsIHgsIHksIHcsIGgpOwpjb25zdCB1aV91aV9idXR0b24gPSAoeCwgeSwgdywgaCwgdCkgPT4gc2J1aS5jcmVhdGUoJ2J1dHRvbicsIHgsIHksIHcsIGgsIHQpLCB1aV91aV90ZXh0Ym94ID0gKHgsIHksIHcsIGgpID0+IHNidWkuY3JlYXRlKCdpbnB1dCcsIHgsIHksIHcsIGgsICcnKSwgdWlfdWlfdGV4dGFyZWEgPSAoeCwgeSwgdywgaCkgPT4gc2J1aS5jcmVhdGUoJ3RleHRhcmVhJywgeCwgeSwgdywgaCwgJycpOwpjb25zdCB1aV91aV9sYWJlbCA9ICh4LCB5LCB3LCBoLCB0KSA9PiBzYnVpLmNyZWF0ZSgnbGFiZWwnLCB4LCB5LCB3LCBoLCB0KSwgdWlfdWlfY2hlY2tib3ggPSAoeCwgeSwgdywgaCwgdCkgPT4gc2J1aS5jcmVhdGUoJ2NoZWNrYm94JywgeCwgeSwgdywgaCwgdCksIHVpX3VpX3NlbGVjdCA9ICh4LCB5LCB3LCBoLCBvKSA9PiBzYnVpLmNyZWF0ZSgnc2VsZWN0JywgeCwgeSwgdywgaCwgbyk7CmNvbnN0IHVpX3VpX3NsaWRlciA9ICh4LCB5LCB3LCBoLCBtbiwgbXgsIHYpID0+IHNidWkuY3JlYXRlKCdzbGlkZXInLCB4LCB5LCB3LCBoLCBtbiArICd8JyArIG14ICsgJ3wnICsgdik7CmNvbnN0IHVpX3VpX2JveCA9IChrLCBnLCBjKSA9PiBzYnVpLmJveChrLCBnLCBjKSwgdWlfdWlfZW5kID0gKCkgPT4gc2J1aS5lbmQoKTsKY29uc3QgdWlfdWlfc2V0X3RleHQgPSAoaWQsIHQpID0+IHNidWkuc2V0VGV4dChpZCwgdCksIHVpX3VpX2dldF90ZXh0ID0gaWQgPT4gc2J1aS5nZXRUZXh0KGlkKSwgdWlfdWlfc2V0ID0gKGlkLCBwLCB2KSA9PiBzYnVpLnNldChpZCwgcCwgdiksIHVpX3VpX2NsaWNrZWQgPSBpZCA9PiBzYnVpLmNsaWNrZWQoaWQpLCB1aV91aV9jaGVja2VkID0gaWQgPT4gc2J1aS5jaGVja2VkKGlkKSwgdWlfdWlfdmFsdWUgPSBpZCA9PiBzYnVpLnZhbHVlKGlkKSwgdWlfdWlfdGhlbWUgPSBuID0+IHNidWkudGhlbWUobik7CmNvbnN0IHVpX2tleV9kb3duID0gayA9PiBzYnVpLmtleURvd24oayksIHVpX21vdXNlX3ggPSAoKSA9PiBCaWdJbnQoTWF0aC5yb3VuZChzYnVpLlMubXgpKSwgdWlfbW91c2VfeSA9ICgpID0+IEJpZ0ludChNYXRoLnJvdW5kKHNidWkuUy5teSkpOwpjb25zdCB1aV9wbGF5X3NvdW5kID0gcCA9PiBzYnVpLnBsYXkocCwgZmFsc2UpLCB1aV9wbGF5X3NvdW5kX2xvb3AgPSBwID0+IHNidWkucGxheShwLCB0cnVlLCAxKSwgdWlfcGxheV9zb3VuZF9sb29wX3ZvbHVtZSA9IChwLCB2KSA9PiBzYnVpLnBsYXkocCwgdHJ1ZSwgTnVtYmVyKHYpIC8gMTAwKSwgdWlfc3RvcF9zb3VuZCA9ICgpID0+IHNidWkuc3RvcCgpOwpuYXRfdGltZV9zbGVlcCA9IG1zID0+IHsgc2JfZmx1c2goKTsgcmV0dXJuIHNidWkud2FpdChOdW1iZXIobXMpICogMTAwMCk7IH07Cgo8L3NjcmlwdD48L2JvZHk+PC9odG1sPgo=",
).joinToString("")

// ---- programa ----
var game__last_ms: Long = 0L
fun game__frame(fps: Long): Long {
    sb_line = 3000024
    var f = fps
    sb_line = 3000025
    if ((f < 1L)) {
        sb_line = 3000025
        f = 1L
    }
    sb_line = 3000026
    val target = sb_div(1000L, f)
    sb_line = 3000027
    sbui_wait(target)
    sb_line = 3000028
    val now = nat_time_millis()
    sb_line = 3000029
    var dt = target
    sb_line = 3000030
    if ((game__last_ms > 0L)) {
        sb_line = 3000030
        dt = sb_sub(now, game__last_ms)
    }
    sb_line = 3000031
    if ((dt > 100L)) {
        sb_line = 3000031
        dt = 100L
    }
    sb_line = 3000032
    if ((dt < 1L)) {
        sb_line = 3000032
        dt = 1L
    }
    sb_line = 3000033
    game__last_ms = sb_cp(now)
    sb_line = 3000034
    return dt
    throw SbError("la función no devuelve ningún valor")
}
fun game__secs(dt: Long): Double {
    sb_line = 3000038
    return sb_div(sb_float(dt), 1000.0)
    throw SbError("la función no devuelve ningún valor")
}
fun game__pressed(): Boolean {
    sb_line = 3000041
    return sbui_key_down("mouse")
    throw SbError("la función no devuelve ningún valor")
}
fun game__hit_circle_rect(cx: Long, cy: Long, r: Long, rx: Long, ry: Long, rw: Long, rh: Long): Boolean {
    sb_line = 3000063
    var nx = cx
    sb_line = 3000064
    if ((nx < rx)) {
        sb_line = 3000064
        nx = rx
    }
    sb_line = 3000065
    if ((nx > sb_add(rx, rw))) {
        sb_line = 3000065
        nx = sb_add(rx, rw)
    }
    sb_line = 3000066
    var ny = cy
    sb_line = 3000067
    if ((ny < ry)) {
        sb_line = 3000067
        ny = ry
    }
    sb_line = 3000068
    if ((ny > sb_add(ry, rh))) {
        sb_line = 3000068
        ny = sb_add(ry, rh)
    }
    sb_line = 3000069
    val dx = sb_sub(cx, nx)
    sb_line = 3000070
    val dy = sb_sub(cy, ny)
    sb_line = 3000071
    return (sb_add(sb_mul(dx, dx), sb_mul(dy, dy)) <= sb_mul(r, r))
    throw SbError("la función no devuelve ningún valor")
}
fun game__clamp(v: Long, lo: Long, hi: Long): Long {
    sb_line = 3000076
    if ((v < lo)) {
        sb_line = 3000076
        return lo
    }
    sb_line = 3000077
    if ((v > hi)) {
        sb_line = 3000077
        return hi
    }
    sb_line = 3000078
    return v
    throw SbError("la función no devuelve ningún valor")
}
fun sb_top() {
    sb_line = 3000018
    game__last_ms = 0L
    sb_line = 6
    sbui_window("Pong", 800L, 500L)
    sb_line = 7
    var py = 220L
    sb_line = 8
    var ay = 220L
    sb_line = 9
    var bx = 400.0
    sb_line = 10
    var by = 250.0
    sb_line = 11
    var vx = 300.0
    sb_line = 12
    var vy = 160.0
    sb_line = 13
    var p1 = 0L
    sb_line = 14
    var p2 = 0L
    sb_line = 15
    while (true) {
        sb_line = 16
        val dt = game__frame(60L)
        sb_line = 17
        val s = game__secs(dt)
        sb_line = 18
        if (sbui_key_down("up")) {
            sb_line = 18
            py = sb_sub(py, sb_div(sb_mul(420L, dt), 1000L))
        }
        sb_line = 19
        if (sbui_key_down("down")) {
            sb_line = 19
            py = sb_add(py, sb_div(sb_mul(420L, dt), 1000L))
        }
        sb_line = 20
        if (game__pressed()) {
            sb_line = 20
            py = sb_sub(sbui_mouse_y(), 30L)
        }
        sb_line = 21
        py = game__clamp(py, 0L, 440L)
        sb_line = 22
        if ((sb_int(by) < sb_add(ay, 30L))) {
            sb_line = 22
            ay = sb_sub(ay, sb_div(sb_mul(240L, dt), 1000L))
        }
        sb_line = 23
        if ((sb_int(by) > sb_add(ay, 30L))) {
            sb_line = 23
            ay = sb_add(ay, sb_div(sb_mul(240L, dt), 1000L))
        }
        sb_line = 24
        ay = game__clamp(ay, 0L, 440L)
        sb_line = 25
        bx = sb_add(bx, sb_mul(vx, s))
        sb_line = 26
        by = sb_add(by, sb_mul(vy, s))
        sb_line = 27
        if (((by < 8.0) || (by > 492.0))) {
            sb_line = 27
            vy = sb_neg(vy)
        }
        sb_line = 28
        if (((vx < 0.0) && game__hit_circle_rect(sb_int(bx), sb_int(by), 8L, 10L, py, 10L, 60L))) {
            sb_line = 28
            vx = sb_neg(vx)
        }
        sb_line = 29
        if (((vx > 0.0) && game__hit_circle_rect(sb_int(bx), sb_int(by), 8L, 780L, ay, 10L, 60L))) {
            sb_line = 29
            vx = sb_neg(vx)
        }
        sb_line = 30
        if ((bx < 0.0)) {
            sb_line = 30
            p2 = sb_add(p2, 1L)
            sb_line = 30
            bx = 400.0
            sb_line = 30
            by = 250.0
            sb_line = 30
            vx = 300.0
        }
        sb_line = 31
        if ((bx > 800.0)) {
            sb_line = 31
            p1 = sb_add(p1, 1L)
            sb_line = 31
            bx = 400.0
            sb_line = 31
            by = 250.0
            sb_line = 31
            vx = sb_neg(300.0)
        }
        sb_line = 32
        sbui_draw_clear("black")
        sb_line = 33
        sbui_draw_text(330L, 35L, sb_add(sb_add(sb_add("P1: ", sb_str(p1)), "    P2: "), sb_str(p2)), "white")
        sb_line = 34
        sbui_draw_rect(10L, py, 10L, 60L, "white")
        sb_line = 35
        sbui_draw_rect(780L, ay, 10L, 60L, "white")
        sb_line = 36
        sbui_draw_circle(sb_int(bx), sb_int(by), 8L, "white")
    }
}
val sb_lineNames_init = run {
    sb_lineNames[3000018] = "línea 18 de game.sb"
    sb_lineNames[3000024] = "línea 24 de game.sb"
    sb_lineNames[3000025] = "línea 25 de game.sb"
    sb_lineNames[3000026] = "línea 26 de game.sb"
    sb_lineNames[3000027] = "línea 27 de game.sb"
    sb_lineNames[3000028] = "línea 28 de game.sb"
    sb_lineNames[3000029] = "línea 29 de game.sb"
    sb_lineNames[3000030] = "línea 30 de game.sb"
    sb_lineNames[3000031] = "línea 31 de game.sb"
    sb_lineNames[3000032] = "línea 32 de game.sb"
    sb_lineNames[3000033] = "línea 33 de game.sb"
    sb_lineNames[3000034] = "línea 34 de game.sb"
    sb_lineNames[3000038] = "línea 38 de game.sb"
    sb_lineNames[3000041] = "línea 41 de game.sb"
    sb_lineNames[3000063] = "línea 63 de game.sb"
    sb_lineNames[3000064] = "línea 64 de game.sb"
    sb_lineNames[3000065] = "línea 65 de game.sb"
    sb_lineNames[3000066] = "línea 66 de game.sb"
    sb_lineNames[3000067] = "línea 67 de game.sb"
    sb_lineNames[3000068] = "línea 68 de game.sb"
    sb_lineNames[3000069] = "línea 69 de game.sb"
    sb_lineNames[3000070] = "línea 70 de game.sb"
    sb_lineNames[3000071] = "línea 71 de game.sb"
    sb_lineNames[3000076] = "línea 76 de game.sb"
    sb_lineNames[3000077] = "línea 77 de game.sb"
    sb_lineNames[3000078] = "línea 78 de game.sb"
}
fun sbMain(args: Array<String> = arrayOf()) {
    sb_args.addAll(args)
    sb_run { sb_top() }
}
