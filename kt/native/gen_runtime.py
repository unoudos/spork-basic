import re, sys
src = open('/tmp/runtime_orig.kt', encoding='utf-8').read()
lines = src.split('\n')
out = []
def starts(l, *ps): return any(l.startswith(p) for p in ps)

# 1) quitar bloque net (HTTP + sockets) y generar stubs
a = next(i for i,l in enumerate(lines) if l.startswith('// ---- net: HTTP'))
b = next(i for i,l in enumerate(lines) if l.startswith('// ── Arrays primitivos'))
net = lines[a:b]
stubs = []
for l in net:
    m = re.match(r'fun (nat_net_\w+)\(([^)]*)\)(\s*:\s*[^={]+?)?\s*(=|\{)', l)
    if m and m.group(1) not in ('nat_net_encode',):
        name, params, ret = m.group(1), m.group(2), (m.group(3) or '').strip()
        if ret: stubs.append(f'fun {name}({params}){ret} = sb_unsupported("{name[4:].replace("_",".",1)}")')
        else:   stubs.append(f'fun {name}({params}) {{ sb_unsupported("{name[4:].replace("_",".",1)}") }}')
lines = lines[:a] + ['// ---- net: no disponible en Kotlin/Native (sin HTTP ni sockets por ahora) ----'] + stubs + [''] + lines[b:]

# 2) eliminar bloques que se reescriben (por prefijo)
drop_prefix = ('fun sb_ioerr(', 'fun sb_rd(', 'fun nat_fs_write(', 'fun nat_fs_append(', 'fun nat_fs_size(', 'fun nat_fs_remove(', 'fun nat_fs_mkdir(',
               'fun nat_fs_list(', 'fun nat_os_chdir(', 'fun nat_fs_exists(', 'fun nat_fs_is_dir(', 'fun nat_os_platform(', 'fun nat_os_cwd(',
               'fun nat_os_env(', 'fun nat_os_has_env(', 'fun nat_time_millis(', 'fun nat_time_now(', 'fun nat_time_clock(', 'fun nat_time_sleep(',
               'fun sb_stamp(', 'fun sb_parts(', 'fun nat_time_local(', 'fun nat_time_utc(', 'fun nat_time_format(', 'fun nat_time_format_utc(',
               'fun nat_time_make(', 'fun nat_time_make_utc(', 'fun nat_os_run(', 'fun nat_os_output(', 'fun nat_text_base64(', 'fun nat_text_from_base64(',
               'fun nat_text_fixed(', 'fun nat_text_hex(', 'fun nat_text_bin(', 'val sb_out =', 'val sb_err =', 'val sb_rng =', 'fun sb_mul(a: Long')
res = []; i = 0
while i < len(lines):
    l = lines[i]
    if l.startswith('fun sb_strftime('):          # bloque de varias líneas hasta '}' en columna 0
        while not lines[i].startswith('}'): i += 1
        i += 1; continue
    if l.startswith('fun sb_make('):
        while not lines[i].startswith('}'): i += 1
        i += 1; continue
    if l.startswith('fun nat_fs_read_bytes('):
        while not lines[i].startswith('}'): i += 1
        i += 1; continue
    if l.startswith('fun sb_run('):
        while not lines[i].startswith('}'): i += 1
        i += 1; continue
    if l.startswith('fun sb_ioerr('):
        while not lines[i].startswith('}'): i += 1
        i += 1; continue
    if starts(l, *drop_prefix):
        i += 1; continue
    res.append(l); i += 1
txt = '\n'.join(res)

# 3) sustituciones puntuales
txt = txt.replace('String(sb_rd(p), Charsets.UTF_8)', 'sb_rd(p).decodeToString()')
txt = re.sub(r'java\.nio\.file\.Files\.write\(java\.nio\.file\.Paths\.get\(p\), ', 'sb_wr(p, ', txt)
txt = txt.replace('.toByteArray(Charsets.UTF_8)', '.encodeToByteArray()').replace('s.toByteArray().size', 's.encodeToByteArray().size')
txt = txt.replace('java.math.BigDecimal(java.lang.Double.toString(v)).toPlainString()', 'sb_plain(v.toString())')
txt = txt.replace('java.math.BigDecimal(java.lang.Double.toString(r)).toPlainString()', 'sb_plain(r.toString())')
txt = txt.replace('val r = java.math.BigDecimal(f).round(java.math.MathContext(15, java.math.RoundingMode.HALF_EVEN)).toDouble()', 'val r = sb_round15(f)')
txt = txt.replace('abstract', 'abstract')
txt = txt.replace('class SbDA(cap: Int = 8) : java.util.AbstractList<Double>(), java.util.RandomAccess', 'class SbDA(cap: Int = 8) : AbstractMutableList<Double>()')
txt = txt.replace('class SbLA(cap: Int = 8) : java.util.AbstractList<Long>(), java.util.RandomAccess', 'class SbLA(cap: Int = 8) : AbstractMutableList<Long>()')
txt = txt.replace('@JvmField ', '')
txt = re.sub(r'try \{ (sb_wr\([^\n]*?\)) \} catch \(e: Exception\) \{ throw sb_ioerr\("escribir", p, e\) \}', r'\1', txt)
txt = re.sub(r'@JvmName\("[^"]*"\) ', '', txt)
open('/tmp/stage1.kt','w',encoding='utf-8').write(txt)

# 4) bloque nuevo (lo que se quitó, versión nativa)
new = r'''
// ---- reescrito para Kotlin/Native ----
val sb_out = SbPS(false)
val sb_err = SbPS(true)
val sb_rng = kotlin.random.Random.Default
fun sb_mul(a: Long, b: Long): Long { val r = a * b; if (a != 0L && (r / a != b || (a == -1L && b == Long.MIN_VALUE))) throw SbError("desbordamiento de int"); return r }
fun sb_run(body: () -> Unit) {
    var code = 0
    try { body() }
    catch (e: SbExit) { code = e.code }
    catch (e: SbError) { sb_flush(); sb_errln("Error de ejecución: " + (if (e.noLine) "" else sb_at(sb_line) + ": ") + e.message); code = 1 }
    sb_flush()
    if (code != 0) exit(code)
}
fun sb_ioerr(what: String, p: String, e: Exception): SbError = SbError("no puedo $what '$p': ${e.message ?: "error"}")
fun nat_text_fixed(x: Double, d: Long): String { if (!x.isFinite()) return x.toString(); return sb_fixed(x, min(max(d, 0L), 30L).toInt()) }
fun nat_text_hex(n: Long): String = n.toULong().toString(16)
fun nat_text_bin(n: Long): String = n.toULong().toString(2)
@OptIn(kotlin.io.encoding.ExperimentalEncodingApi::class)
fun nat_text_base64(s: String): String = kotlin.io.encoding.Base64.encode(s.encodeToByteArray())
@OptIn(kotlin.io.encoding.ExperimentalEncodingApi::class)
fun nat_text_from_base64(s: String): String = try { kotlin.io.encoding.Base64.decode(s.trim()).decodeToString() } catch (e: Exception) { throw SbError("base64 no válido") }
fun nat_os_platform(): String = when (kotlin.native.Platform.osFamily) { kotlin.native.OsFamily.WINDOWS -> "windows"; kotlin.native.OsFamily.MACOSX -> "macos"; else -> "linux" }
fun nat_os_cwd(): String = memScoped { val b = allocArray<ByteVar>(4096); getcwd(b, 4096.convert())?.toKString() ?: "." }
fun nat_os_env(n: String): String = sb_env[n] ?: getenv(n)?.toKString() ?: ""
fun nat_os_has_env(n: String): Boolean = sb_env.containsKey(n) || getenv(n) != null
fun nat_os_chdir(p: String) { if (!sb_isdir(p)) throw SbError("no puedo entrar en '$p': no existe"); sb_chdir(p) }
fun nat_os_run(c: String): Long { sb_flush(); for ((k, v) in sb_env) sb_setenv(k, v); return sb_system_code(system(c)) }
fun nat_os_output(c: String): String { for ((k, v) in sb_env) sb_setenv(k, v); val f = sb_popen(c) ?: throw SbError("no puedo ejecutar '$c'"); val t = sb_readall(f); sb_pclose(f); return t }
@OptIn(kotlin.time.ExperimentalTime::class)
fun nat_time_millis(): Long = kotlin.time.Clock.System.now().toEpochMilliseconds()
fun nat_time_now(): Double = nat_time_millis() / 1000.0
val sb_t0 = kotlin.time.TimeSource.Monotonic.markNow()
fun nat_time_clock(): Double = sb_t0.elapsedNow().inWholeNanoseconds / 1e9
fun nat_time_sleep(s: Double) { sb_flush(); sb_sleep_ms((s * 1000).toLong()) }
fun nat_fs_exists(p: String): Boolean = sb_exists(p)
fun nat_fs_is_dir(p: String): Boolean = sb_isdir(p)
fun nat_fs_write(p: String, t: String) { sb_wr(p, t.encodeToByteArray()) }
fun nat_fs_append(p: String, t: String) { sb_wr(p, t.encodeToByteArray(), true) }
fun nat_fs_size(p: String): Long = sb_rd(p).size.toLong()
fun nat_fs_remove(p: String) { if (remove(p) != 0) throw sb_errno("borrar", p) }
fun nat_fs_mkdir(p: String) { var cur = ""; for (part in p.replace('\\', '/').split('/')) { cur = if (cur.isEmpty() && p.startsWith("/")) "/$part" else if (cur.isEmpty()) part else "$cur/$part"; if (part.isEmpty() || sb_isdir(cur)) continue; if (sb_mkdir(cur) != 0) throw sb_errno("crear la carpeta", p) } }
fun nat_fs_list(p: String): MutableList<String> = sb_listdir(p)
fun nat_fs_read_bytes(p: String, start: Long, n: Long): MutableList<Long> {
    if (start < 0 || n < 0) throw SbError("fs.read_bytes: inicio y cuantos no pueden ser negativos")
    return sb_readbytes(p, start, n).toMutableList().let { l -> val r = SbLA(l.size); for (x in l) r.addL(x); r }
}
fun sb_dtparts(d: SbDT): MutableList<Long> = mutableListOf(d.year.toLong(), d.monthValue.toLong(), d.dayOfMonth.toLong(), d.hour.toLong(), d.minute.toLong(), d.second.toLong(), d.dow.toLong())
fun sb_epoch(t: Double): Long { if (!t.isFinite()) throw SbError("fecha no válida"); return floor(t).toLong() }
fun nat_time_local(t: Double) = sb_dtparts(sb_local(sb_epoch(t)))
fun nat_time_utc(t: Double) = sb_dtparts(sb_utc(sb_epoch(t)))
fun sb_strftime(d: SbDT, f: String): String {
    val o = StringBuilder(); var i = 0
    while (i < f.length) {
        val c = f[i]
        if (c != '%') { o.append(c); i++; continue }
        i++; if (i >= f.length) throw SbError("formato de fecha no válido: '$f'")
        when (f[i]) {
            'Y' -> o.append(d.year); 'y' -> o.append("%02d".format(d.year % 100)); 'm' -> o.append("%02d".format(d.monthValue))
            'd' -> o.append("%02d".format(d.dayOfMonth)); 'e' -> o.append("%2d".format(d.dayOfMonth)); 'H' -> o.append("%02d".format(d.hour))
            'M' -> o.append("%02d".format(d.minute)); 'S' -> o.append("%02d".format(d.second)); 'j' -> o.append("%03d".format(d.dayOfYear))
            'I' -> o.append("%02d".format(if (d.hour % 12 == 0) 12 else d.hour % 12)); 'p' -> o.append(if (d.hour < 12) "AM" else "PM")
            'a' -> o.append(sb_dayNames[d.dow - 1].substring(0, 3)); 'A' -> o.append(sb_dayNames[d.dow - 1])
            'b' -> o.append(sb_monNames[d.monthValue - 1].substring(0, 3)); 'B' -> o.append(sb_monNames[d.monthValue - 1])
            'F' -> o.append("%04d-%02d-%02d".format(d.year, d.monthValue, d.dayOfMonth)); 'T' -> o.append("%02d:%02d:%02d".format(d.hour, d.minute, d.second))
            'u' -> o.append(d.dow); '%' -> o.append('%')
            else -> throw SbError("formato de fecha no válido: '$f'")
        }
        i++
    }
    return o.toString()
}
fun nat_time_format(t: Double, f: String) = sb_strftime(sb_local(sb_epoch(t)), f)
fun nat_time_format_utc(t: Double, f: String) = sb_strftime(sb_utc(sb_epoch(t)), f)
fun sb_okdt(y: Long, mo: Long, d: Long, h: Long, mi: Long, s: Long) {
    if (y !in -999999999L..999999999L || mo !in 1L..12L || d < 1L || d > sb_dim(y.toInt(), mo.toInt()) || h !in 0L..23L || mi !in 0L..59L || s !in 0L..59L) throw SbError("fecha u hora no válida")
}
fun nat_time_make(y: Long, mo: Long, d: Long, h: Long, mi: Long, s: Long): Double { sb_okdt(y, mo, d, h, mi, s); return sb_mklocal(y.toInt(), mo.toInt(), d.toInt(), h.toInt(), mi.toInt(), s.toInt()).toDouble() }
fun nat_time_make_utc(y: Long, mo: Long, d: Long, h: Long, mi: Long, s: Long): Double { sb_okdt(y, mo, d, h, mi, s); return (sb_days(y.toInt(), mo.toInt(), d.toInt()) * 86400L + h * 3600L + mi * 60L + s).toDouble() }
'''
header_imports = 'import kotlinx.cinterop.*\nimport platform.posix.getenv\nimport platform.posix.getcwd\nimport platform.posix.system\nimport platform.posix.exit\nimport platform.posix.remove\n'
# insertar imports tras la línea 'import kotlin.math.*'
txt = txt.replace('import kotlin.math.*', 'import kotlin.math.*\n' + header_imports, 1)
txt = txt + '\n' + new
open('src/nativeMain/kotlin/runtime_native.kt','w',encoding='utf-8').write(txt)
print('stubs net:', len(stubs))
