// Generado por `spk` (`#@kt compose` en el PC, `#@kt-and compose` en Android). No lo edites a mano.
// La misma ventana que ui_android.kt (mismas funciones sbui_*), pintada con Jetpack Compose y sin WebView.
// El programa corre en su hilo y cambia estado de Compose; la pantalla se repinta sola.
package app.spork

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** un control (o un contenedor `row` / `col` / `grid`); lo que puede cambiar es estado de Compose */
class SbW(val id: Long, val tag: String, x: Long, y: Long, w: Long, h: Long, val parent: Long, val gap: Long = 0L, val cols: Long = 1L) {
    var x by mutableStateOf(x)
    var y by mutableStateOf(y)
    var w by mutableStateOf(w)
    var h by mutableStateOf(h)
    var text by mutableStateOf("")
    var value by mutableStateOf("")
    var checked by mutableStateOf(false)
    var enabled by mutableStateOf(true)
    var visible by mutableStateOf(true)
    var bold by mutableStateOf(false)
    var fontSize by mutableStateOf(0L)
    var back by mutableStateOf<Color?>(null)
    var fore by mutableStateOf<Color?>(null)
    var align by mutableStateOf("")
    var kind by mutableStateOf("")
    var group by mutableStateOf("")
    var min = 0L
    var max = 100L
    var options: List<String> = emptyList()
}

/** una orden de dibujo; el texto necesita el medidor de Compose */
typealias SbCmd = DrawScope.(TextMeasurer) -> Unit

object SbUi {
    val widgets = mutableStateListOf<SbW>()
    private val byId = java.util.concurrent.ConcurrentHashMap<Long, SbW>()
    val clicked: MutableSet<Long> = java.util.concurrent.ConcurrentHashMap.newKeySet()
    var winW by mutableStateOf(360L)
    var winH by mutableStateOf(640L)
    var title by mutableStateOf("spk")
    var dark by mutableStateOf(false)
    var back by mutableStateOf<Color?>(null)
    /** dibujo ya confirmado: el programa acumula en `pending` y `wait` lo publica entero */
    var frame by mutableStateOf<List<SbCmd>>(emptyList())
    private val pending = ArrayList<SbCmd>()
    private var dirty = false
    private val stack = ArrayList<Long>()
    private var nid = 1L
    var started = false
    /** el programa ya ha llamado a `window(...)` */
    @Volatile var sized = false
    @Volatile var paused = false
    @Volatile var mx = 0L
    @Volatile var my = 0L
    @Volatile var down = false          // dedo o botón del ratón apretado

    @Synchronized fun draw(f: SbCmd) { pending.add(f); dirty = true }
    @Synchronized fun clear(c: Color) { pending.clear(); dirty = true; back = c }
    @Synchronized fun commit() { if (dirty) { frame = pending.toList(); dirty = false } }

    fun get(id: Long): SbW = byId[id] ?: throw SbError("no hay ningún control con el número $id")
    fun all(): Collection<SbW> = byId.values

    @Synchronized fun add(tag: String, x: Long, y: Long, w: Long, h: Long, gap: Long = 0L, cols: Long = 1L, setup: SbW.() -> Unit = {}): Long {
        val c = SbW(nid++, tag, x, y, w, h, stack.lastOrNull() ?: 0L, gap, cols)
        c.setup()
        byId[c.id] = c
        widgets.add(c)
        return c.id
    }
    @Synchronized fun push(id: Long) { stack.add(id) }
    @Synchronized fun pop() { if (stack.isEmpty()) throw SbError("ui.end(): no hay ningún contenedor abierto"); stack.removeAt(stack.size - 1) }
}

private val sb_colorNames = mapOf(
    "black" to 0x000000, "white" to 0xFFFFFF, "red" to 0xFF0000, "green" to 0x008000, "lime" to 0x00FF00, "blue" to 0x0000FF,
    "yellow" to 0xFFFF00, "cyan" to 0x00FFFF, "aqua" to 0x00FFFF, "magenta" to 0xFF00FF, "fuchsia" to 0xFF00FF, "gray" to 0x808080,
    "grey" to 0x808080, "silver" to 0xC0C0C0, "lightgray" to 0xD3D3D3, "darkgray" to 0xA9A9A9, "orange" to 0xFFA500, "pink" to 0xFFC0CB,
    "purple" to 0x800080, "brown" to 0xA52A2A, "gold" to 0xFFD700, "navy" to 0x000080, "teal" to 0x008080, "olive" to 0x808000,
    "maroon" to 0x800000, "skyblue" to 0x87CEEB, "violet" to 0xEE82EE,
)

fun sb_color(s: String): Color {
    val c = s.trim().lowercase()
    sb_colorNames[c]?.let { return Color(0xFF000000.toInt() or it) }
    if (c.startsWith("#")) {
        var h = c.substring(1)
        if (h.length == 3 || h.length == 4) h = h.map { "$it$it" }.joinToString("")
        val n = h.toLongOrNull(16)
        if (n != null && h.length == 6) return Color(0xFF000000.toInt() or n.toInt())
        if (n != null && h.length == 8) return Color((((n and 0xFF) shl 24) or (n shr 8)).toInt())   // #rrggbbaa
    }
    if (c.startsWith("rgb")) {
        val p = c.substringAfter('(').substringBefore(')').split(',').map { it.trim().toFloatOrNull() ?: 0f }
        if (p.size >= 3) return Color(p[0].toInt().coerceIn(0, 255), p[1].toInt().coerceIn(0, 255), p[2].toInt().coerceIn(0, 255), ((p.getOrElse(3) { 1f }) * 255).toInt().coerceIn(0, 255))
    }
    throw SbError("color no reconocido en modo compose: $s")
}

private fun sb_no(what: String): Nothing = throw SbError("$what: todavía no está en el modo compose (quita «compose» de la primera línea)")

// ---- ventana y tiempo ----
fun sbui_window(t: String, w: Long, h: Long) { SbUi.title = t; SbUi.winW = maxOf(w, 1L); SbUi.winH = maxOf(h, 1L); SbUi.sized = true }
fun sbui_wait(ms: Long) {
    SbUi.commit()
    while (SbUi.paused && !SbOs.inBackground) Thread.sleep(100)   // app en segundo plano: el programa se detiene aquí
    Thread.sleep(maxOf(ms, 1L))
}
fun sbui_ui_theme(n: String) {
    when {
        n == "dark" -> SbUi.dark = true
        n == "light" -> SbUi.dark = false
        n == "svg" -> {}
        n.startsWith("bg:") -> SbUi.back = sb_color(n.substring(3))
        else -> sb_no("ui.theme(\"$n\")")
    }
}

// ---- dibujo (las coordenadas son las de la ventana) ----
private fun sb_text(x: Float?, y: Long, t: String, s: Long, c: String) {
    val color = sb_color(c)
    val w = SbUi.winW
    SbUi.draw { m ->
        // el dibujo va escalado por `density`: se divide para que `s` sean unidades de la ventana
        val r = m.measure(t, TextStyle(color = color, fontSize = (s / (density * fontScale)).sp), softWrap = false)
        val left = x ?: ((w - r.size.width) / 2f)
        drawText(r, topLeft = Offset(left, y - r.firstBaseline))   // `y` es la línea base, como en la ventana web
    }
}
fun sbui_draw_clear(c: String) { SbUi.clear(sb_color(c)) }
fun sbui_draw_text(x: Long, y: Long, t: String, c: String) { sb_text(x.toFloat(), y, t, 16L, c) }
fun sbui_draw_text_size(x: Long, y: Long, t: String, s: Long, c: String) { sb_text(x.toFloat(), y, t, s, c) }
fun sbui_draw_text_center(y: Long, t: String, s: Long, c: String) { sb_text(null, y, t, s, c) }
fun sbui_draw_circle(x: Long, y: Long, r: Long, c: String) { val k = sb_color(c); SbUi.draw { _ -> drawCircle(k, r.toFloat(), Offset(x.toFloat(), y.toFloat())) } }
fun sbui_draw_rect(x: Long, y: Long, w: Long, h: Long, c: String) { val k = sb_color(c); SbUi.draw { _ -> drawRect(k, Offset(x.toFloat(), y.toFloat()), Size(w.toFloat(), h.toFloat())) } }
fun sbui_draw_line(a: Long, b: Long, c2: Long, d: Long, c: String) { val k = sb_color(c); SbUi.draw { _ -> drawLine(k, Offset(a.toFloat(), b.toFloat()), Offset(c2.toFloat(), d.toFloat()), 1f) } }
// figura con estilo (`import draw`): 0 = rectángulo, 1 = elipse (centro, ancho, alto), 2 = línea; "" = sin relleno / sin borde
fun sbui_draw_shape(k: Long, x: Long, y: Long, w: Long, h: Long, f: String, s: String, g: Long) {
    val fill = if (k != 2L && f.isNotEmpty()) sb_color(f) else null
    val line = if (s.isNotEmpty() && g > 0) sb_color(s) else null
    if (fill == null && line == null) return
    val pen = Stroke(g.toFloat())
    if (k == 2L) {
        if (line != null) SbUi.draw { _ -> drawLine(line, Offset(x.toFloat(), y.toFloat()), Offset(w.toFloat(), h.toFloat()), g.toFloat(), StrokeCap.Round) }
        return
    }
    val size = Size(Math.abs(w).toFloat(), Math.abs(h).toFloat())
    val at = if (k == 1L) Offset(x - size.width / 2f, y - size.height / 2f) else Offset(minOf(x, x + w).toFloat(), minOf(y, y + h).toFloat())
    SbUi.draw { _ ->
        if (k == 1L) {
            if (fill != null) drawOval(fill, at, size)
            if (line != null) drawOval(line, at, size, style = pen)
        } else {
            if (fill != null) drawRect(fill, at, size)
            if (line != null) drawRect(line, at, size, style = pen)
        }
    }
}

// ---- controles ----
fun sbui_ui_button(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.add("button", x, y, w, h) { text = t }
fun sbui_ui_label(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.add("label", x, y, w, h) { text = t }
fun sbui_ui_textbox(x: Long, y: Long, w: Long, h: Long): Long = SbUi.add("input", x, y, w, h)
fun sbui_ui_textarea(x: Long, y: Long, w: Long, h: Long): Long = SbUi.add("textarea", x, y, w, h)
fun sbui_ui_checkbox(x: Long, y: Long, w: Long, h: Long, t: String): Long = SbUi.add("checkbox", x, y, w, h) { text = t }
fun sbui_ui_select(x: Long, y: Long, w: Long, h: Long, o: String): Long = SbUi.add("select", x, y, w, h) { options = o.split("|"); value = options[0] }
fun sbui_ui_slider(x: Long, y: Long, w: Long, h: Long, mn: Long, mx: Long, v: Long): Long =
    SbUi.add("slider", x, y, w, h) { min = mn; max = maxOf(mn, mx); value = v.coerceIn(min, max).toString() }
fun sbui_ui_box(kind: Long, gap: Long, cols: Long): Long {
    val id = SbUi.add(if (kind == 0L) "row" else if (kind == 1L) "col" else "grid", 0L, 0L, 0L, 0L, maxOf(gap, 0L), maxOf(cols, 1L))
    SbUi.push(id)
    return id
}
fun sbui_ui_end() { SbUi.pop() }
private fun SbW.hasValue() = tag == "input" || tag == "textarea" || tag == "select" || tag == "slider"
fun sbui_ui_set_text(id: Long, t: String) { val c = SbUi.get(id); if (c.hasValue()) c.value = t else c.text = t }
fun sbui_ui_get_text(id: Long): String { val c = SbUi.get(id); return if (c.hasValue()) c.value else if (c.tag == "checkbox") (if (c.checked) "1" else "0") else c.text }
fun sbui_ui_clicked(id: Long): Boolean = SbUi.clicked.remove(id)
fun sbui_ui_checked(id: Long): Boolean = SbUi.get(id).checked
fun sbui_ui_value(id: Long): Long = SbUi.get(id).value.trim().toLongOrNull() ?: 0L
fun sbui_ui_set(id: Long, prop: String, v: String) {
    val c = SbUi.get(id)
    val on = v == "true" || v == "1" || v == "True"
    val n = v.trim().toDoubleOrNull()?.toLong()
    when (prop.lowercase()) {
        "checked" -> c.checked = on
        "value" -> c.value = if (c.tag == "slider" && n != null) n.coerceIn(c.min, c.max).toString() else v
        "enabled" -> c.enabled = on
        "visible" -> c.visible = on
        "left" -> c.x = n ?: c.x
        "top" -> c.y = n ?: c.y
        "width" -> c.w = n ?: c.w
        "height" -> c.h = n ?: c.h
        "backcolor" -> c.back = sb_color(v)
        "forecolor" -> c.fore = sb_color(v)
        "fontsize" -> c.fontSize = n ?: 0L
        "bold" -> c.bold = on
        "align" -> c.align = v
        "kind" -> c.kind = v
        "group" -> c.group = v
        "camera", "mic" -> sb_no(prop)
    }
}

// ---- todavía sin versión compose ----
fun sbui_ui_font(n: String): Unit = sb_no("ui.font")
fun sbui_draw_stack(gap: Long): Unit = sb_no("ui.stack")
fun sbui_draw_stack_text(t: String, s: Long, c: String): Unit = sb_no("ui.add_text")
fun sbui_draw_stack_image(p: String, w: Long, h: Long): Unit = sb_no("ui.add_image")
fun sbui_draw_stack_space(h: Long): Unit = sb_no("ui.add_space")
fun sbui_draw_stack_ui(id: Long): Unit = sb_no("ui.add")
fun sbui_draw_stack_end(): Unit = sb_no("ui.stack_end")
fun sbui_ui_media(p: String, x: Long, y: Long, w: Long, h: Long): Unit = sb_no("ui.media")
fun sbui_draw_image(p: String, x: Long, y: Long): Unit = sb_no("ui.image")
fun sbui_draw_image_size(p: String, x: Long, y: Long, w: Long, h: Long): Unit = sb_no("ui.image_size")
fun sbui_draw_sprite(p: String, sx: Long, sy: Long, sw: Long, sh: Long, x: Long, y: Long, w: Long, h: Long): Unit = sb_no("ui.sprite")
fun sbui_draw_sprite_ex(p: String, sx: Long, sy: Long, sw: Long, sh: Long, x: Long, y: Long, w: Long, h: Long, a: Long, f: Long): Unit = sb_no("ui.sprite_ex")
fun sbui_play_tone(hz: Long, ms: Long): Unit = sb_no("ui.tone")
fun sbui_play_sound(p: String): Unit = sb_no("play_sound")
fun sbui_play_sound_loop(p: String): Unit = sb_no("play_sound_loop")
fun sbui_play_sound_loop_volume(p: String, v: Long): Unit = sb_no("play_sound_loop_volume")
fun sbui_stop_sound(): Unit = sb_no("stop_sound")
fun sbui_key_down(k: String): Boolean = if (k == "mouse") SbUi.down else sb_no("key_down")
fun sbui_mouse_x(): Long = SbUi.mx
fun sbui_mouse_y(): Long = SbUi.my

// ---- pantalla ----
@Composable
fun SbScreen() {
    MaterialTheme(colorScheme = if (SbUi.dark) darkColorScheme() else lightColorScheme()) {
        Surface(Modifier.fillMaxSize(), color = SbUi.back ?: MaterialTheme.colorScheme.background) {
            BoxWithConstraints(Modifier.fillMaxSize().safeDrawingPadding(), contentAlignment = Alignment.Center) {
                // la ventana del programa (ancho × alto) se escala entera para que quepa en la pantalla
                val d = LocalDensity.current
                val w = SbUi.winW
                val h = SbUi.winH
                val k = minOf(maxWidth.value / w, maxHeight.value / h)
                CompositionLocalProvider(LocalDensity provides Density(d.density * k, d.fontScale)) {
                    SbWindow(w, h)
                }
            }
        }
    }
}

@Composable
private fun SbWindow(w: Long, h: Long) {
    Box(Modifier.requiredSize(w.toInt().dp, h.toInt().dp).pointerInput(Unit) {
        awaitPointerEventScope {
            while (true) {
                val change = awaitPointerEvent(PointerEventPass.Initial).changes.firstOrNull() ?: continue
                SbUi.down = change.pressed
                val p = change.position
                SbUi.mx = (p.x / density).toLong()
                SbUi.my = (p.y / density).toLong()
            }
        }
    }) {
        val measurer = rememberTextMeasurer()
        Canvas(Modifier.fillMaxSize().clipToBounds()) {
            scale(density, Offset.Zero) { for (f in SbUi.frame) f(measurer) }
        }
        val top = SbUi.widgets.filter { it.parent == 0L }
        val boxes = top.filter { it.tag == "row" || it.tag == "col" || it.tag == "grid" }
        if (boxes.isNotEmpty()) {
            Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(8.dp)) {
                for (b in boxes) key(b.id) { SbBox(b, Modifier.fillMaxWidth()) }
            }
        }
        for (c in top) {
            if (c in boxes || !c.visible) continue
            key(c.id) {
                SbControl(c, Modifier.offset(c.x.toInt().dp, c.y.toInt().dp).size(c.w.toInt().dp, c.h.toInt().dp))
            }
        }
    }
}

@Composable
private fun SbBox(b: SbW, m: Modifier) {
    val kids = SbUi.widgets.filter { it.parent == b.id && it.visible }
    val gap = Arrangement.spacedBy(b.gap.toInt().dp)
    when (b.tag) {
        "row" -> Row(m, horizontalArrangement = gap, verticalAlignment = Alignment.CenterVertically) {
            for (c in kids) key(c.id) { SbChild(c, if (c.w > 0) Modifier.width(c.w.toInt().dp) else if (c.tag == "label" || c.tag == "button") Modifier else Modifier.weight(1f)) }
        }
        "col" -> Column(m, verticalArrangement = gap) {
            for (c in kids) key(c.id) { SbChild(c, if (c.w > 0) Modifier.width(c.w.toInt().dp) else Modifier.fillMaxWidth()) }
        }
        else -> Column(m, verticalArrangement = gap) {
            for (line in kids.chunked(b.cols.toInt())) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = gap, verticalAlignment = Alignment.CenterVertically) {
                    for (c in line) key(c.id) { SbChild(c, Modifier.weight(1f)) }
                    repeat(b.cols.toInt() - line.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

@Composable
private fun SbChild(c: SbW, m: Modifier) {
    val mm = if (c.h > 0) m.height(c.h.toInt().dp) else m
    if (c.tag == "row" || c.tag == "col" || c.tag == "grid") SbBox(c, mm) else SbControl(c, mm)
}

@Composable
private fun SbControl(c: SbW, m: Modifier) {
    val bg = c.back
    val fg = c.fore ?: MaterialTheme.colorScheme.onBackground
    val size = if (c.fontSize > 0) c.fontSize.toInt().sp else 14.sp
    val weight = if (c.bold) FontWeight.Bold else FontWeight.Normal
    val center = c.align == "center"
    val style = TextStyle(color = fg, fontSize = size, fontWeight = weight)
    val frame = m.border(1.dp, MaterialTheme.colorScheme.outline, RoundedCornerShape(6.dp))
    when (c.tag) {
        "label" -> Box(m, contentAlignment = if (center) Alignment.Center else Alignment.TopStart) {
            if (bg != null) Canvas(Modifier.matchParentSize()) { drawRect(bg) }
            Text(c.text, style = style, textAlign = if (center) TextAlign.Center else TextAlign.Start)
        }
        "button" -> Button(
            onClick = { SbUi.clicked.add(c.id) }, modifier = m, enabled = c.enabled,
            contentPadding = PaddingValues(horizontal = 8.dp),
            colors = ButtonDefaults.buttonColors(containerColor = bg ?: MaterialTheme.colorScheme.primary, contentColor = c.fore ?: MaterialTheme.colorScheme.onPrimary),
        ) { Text(c.text, fontSize = size, fontWeight = weight, maxLines = 1) }
        "input", "textarea" -> BasicTextField(
            value = c.value, onValueChange = { c.value = it }, modifier = frame.padding(6.dp), enabled = c.enabled,
            singleLine = c.tag == "input", textStyle = style, cursorBrush = SolidColor(fg),
            keyboardOptions = if (c.kind == "number") KeyboardOptions(keyboardType = KeyboardType.Number) else KeyboardOptions.Default,
        )
        "checkbox" -> {
            val toggle = {
                if (c.kind == "radio") {
                    for (o in SbUi.all()) if (o.kind == "radio" && o.group == c.group) o.checked = o.id == c.id
                } else c.checked = !c.checked
                SbUi.clicked.add(c.id)
                Unit
            }
            Row(m.clickable(enabled = c.enabled) { toggle() }, verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = if (center) Arrangement.Center else Arrangement.Start) {
                when (c.kind) {
                    "radio" -> RadioButton(selected = c.checked, onClick = null, enabled = c.enabled)
                    "switch" -> Switch(checked = c.checked, onCheckedChange = null, enabled = c.enabled)
                    else -> Checkbox(checked = c.checked, onCheckedChange = null, enabled = c.enabled)
                }
                Spacer(Modifier.width(8.dp))
                Text(c.text, style = style)
            }
        }
        "select" -> {
            var open by remember { mutableStateOf(false) }
            Box(frame.clickable(enabled = c.enabled) { open = true }.padding(horizontal = 8.dp), contentAlignment = Alignment.CenterStart) {
                Text(c.value + "  ▾", style = style)
                DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
                    for (o in c.options) DropdownMenuItem(text = { Text(o) }, onClick = { c.value = o; open = false })
                }
            }
        }
        "slider" -> Slider(
            value = (c.value.toLongOrNull() ?: c.min).toFloat(),
            onValueChange = { c.value = Math.round(it).toString() },
            modifier = m, enabled = c.enabled,
            valueRange = c.min.toFloat()..c.max.toFloat(),
        )
    }
}
