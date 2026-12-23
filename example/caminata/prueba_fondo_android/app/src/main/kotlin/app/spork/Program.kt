package app.spork

// Generado por `spk kt`. No lo edites a mano. El runtime está en SbRuntime.kt.
import kotlin.math.*

// ---- programa ----
var estilo__relleno: String = ""
var estilo__borde: String = ""
var estilo__grosor: Long = 0L
var estilo__pila: String = ""
fun sb_top() {
    sb_line = 3000004
    estilo__relleno = "rgb(255,255,255)"
    sb_line = 3000005
    estilo__borde = "rgb(0,0,0)"
    sb_line = 3000006
    estilo__grosor = 1L
    sb_line = 3000007
    estilo__pila = ""
    sb_line = 9
    sbui_window("Prueba en segundo plano", 360L, 740L)
    sb_line = 10
    sbui_ui_theme("dark")
    sb_line = 12
    sbui_draw_clear("#10233f")
    sb_line = 13
    sbui_draw_circle(285L, 250L, 38L, "#ffe29a")
    sb_line = 14
    sbui_draw_circle(268L, 238L, 34L, "#10233f")
    sb_line = 15
    sbui_draw_circle(60L, 220L, 2L, "white")
    sb_line = 16
    sbui_draw_circle(150L, 290L, 2L, "white")
    sb_line = 17
    sbui_draw_circle(200L, 200L, 2L, "white")
    sb_line = 18
    sbui_draw_circle(330L, 350L, 2L, "white")
    sb_line = 19
    sbui_draw_circle(60L, 800L, 230L, "#1f6f54")
    sb_line = 20
    sbui_draw_circle(320L, 840L, 250L, "#175c46")
    sb_line = 21
    sbui_draw_rect(12L, 28L, 336L, 126L, "#1d3a66")
    sb_line = 22
    val estado = sbui_ui_label(20L, 40L, 320L, 40L, "Preparando...")
    sb_line = 23
    val gps = sbui_ui_label(20L, 100L, 320L, 40L, "")
    sb_line = 25
    val fondo = nat_os_background(true)
    sb_line = 26
    val hay_gps = nat_os_gps_start()
    sb_line = 28
    val tramo = 180000L
    sb_line = 29
    val inicio = nat_time_millis()
    sb_line = 30
    var avisos = 0L
    sb_line = 31
    var puntos = 0L
    sb_line = 32
    var retraso = 0L
    sb_line = 33
    while ((avisos < 4L)) {
        sb_line = 34
        while ((nat_os_gps_next() != "")) {
            sb_line = 34
            puntos = sb_add(puntos, 1L)
        }
        sb_line = 35
        val tarde = sb_sub(sb_sub(nat_time_millis(), inicio), sb_mul(sb_add(avisos, 1L), tramo))
        sb_line = 36
        if ((tarde >= 0L)) {
            sb_line = 37
            avisos = sb_add(avisos, 1L)
            sb_line = 38
            if ((tarde > retraso)) {
                sb_line = 38
                retraso = sb_cp(tarde)
            }
            sb_line = 39
            if ((sb_rem(avisos, 2L) == 1L)) {
                sb_line = 40
                nat_os_vibrate(300L)
                sb_line = 41
                sbui_wait(500L)
                sb_line = 42
                nat_os_vibrate(300L)
            } else {
                sb_line = 44
                nat_os_vibrate(900L)
            }
        }
        sb_line = 47
        sbui_ui_set_text(estado, sb_add(sb_add(sb_add(sb_add("fondo: ", sb_str(fondo)), "  avisos: "), sb_str(avisos)), "/4"))
        sb_line = 48
        sbui_ui_set_text(gps, sb_add(sb_add(sb_add("gps: ", sb_str(hay_gps)), "  puntos: "), sb_str(puntos)))
        sb_line = 49
        sbui_wait(200L)
    }
    sb_line = 51
    nat_os_gps_stop()
    sb_line = 52
    nat_os_background(false)
    sb_line = 53
    sbui_ui_set_text(estado, sb_add(sb_add(sb_add(sb_add("Terminado: ", sb_str(avisos)), " avisos, "), sb_str(puntos)), " puntos"))
    sb_line = 54
    sbui_ui_set_text(gps, sb_add(sb_add("mayor retraso: ", sb_str(retraso)), " ms"))
}
val sb_lineNames_init = run {
    sb_lineNames[3000004] = "línea 4 de estilo.sb"
    sb_lineNames[3000005] = "línea 5 de estilo.sb"
    sb_lineNames[3000006] = "línea 6 de estilo.sb"
    sb_lineNames[3000007] = "línea 7 de estilo.sb"
}
fun sbMain(args: Array<String> = arrayOf()) {
    sb_args.addAll(args)
    sb_run { sb_top() }
}
