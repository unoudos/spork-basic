// Generado por `spk kt`. No lo edites a mano. El runtime está en SbRuntime.kt.
import kotlin.math.*

// ---- programa ----
fun suma(n: Long): Long {
    sb_line = 4
    var t = 0L
    for (i in (1L) until (n)) {
        sb_line = 5
        t = sb_add(t, i)
    }
    sb_line = 6
    return t
    throw SbError("la función no devuelve ningún valor")
}
fun sb_top() {
    sb_line = 9
    sb_print("Hola desde iOS")
    sb_line = 10
    sb_print(sb_add("plataforma: ", sb_str(nat_os_platform())))
    sb_line = 11
    var lista: MutableList<Long> = sb_ll(5L, 2L, 8L, 1L)
    sb_line = 12
    var mayor = 0L
    for (x in sb_iterl(lista)) {
        sb_line = 13
        if ((x > mayor)) {
            sb_line = 13
            mayor = x
        }
    }
    sb_line = 14
    sb_print(sb_add(sb_add(sb_add("lista: ", sb_str(lista)), " mayor: "), sb_str(mayor)))
    sb_line = 15
    sb_print(sb_add("suma: ", sb_str(suma(100L))))
}
val sb_lineNames_init = run {
}
fun main(args: Array<String>) {
    sb_args.addAll(args)
    sb_run { sb_top() }
}
