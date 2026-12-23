# 9. Ventanas y controles

## Abrir una ventana

```sb
import ui

ui.window("Saludo", 320, 200)
let caja = ui.textbox(16, 16, 200, 30)
let boton = ui.button(16, 56, 100, 36, "Saludar")
let mensaje = ui.label(16, 104, 280, 24, "")

while true {
    if ui.clicked(boton) {
        ui.set_text(mensaje, "Hola " + ui.get_text(caja))
    }
    ui.wait(20)
}
```

Así funciona una app en `spk`:

1. Se crea la ventana y los controles. Cada control devuelve un número que lo identifica.
2. Un bucle pregunta qué ha pasado.
3. `ui.wait(ms)` pinta y atiende a la ventana. **Sin él, la ventana se cuelga.**

## Los controles

`button`, `textbox`, `textarea`, `label`, `checkbox`, `select`, `slider`.

Se leen y escriben con `get_text`, `set_text`, `clicked`, `checked` y `value`.

## Que se coloquen solos

Con `col` y `row` no hace falta calcular posiciones.

```sb
import ui

ui.window("Registro", 400, 240)
ui.col(10)
    ui.label(0, 0, 0, 0, "Nombre")
    let nombre = ui.textbox(0, 0, 0, 0)
    ui.row(8)
        let ok = ui.button(0, 0, 100, 0, "Guardar")
    ui.end()
    let aviso = ui.label(0, 0, 0, 0, "")
ui.end()

while true {
    if ui.clicked(ok) { ui.set_text(aviso, "Guardado: " + ui.get_text(nombre)) }
    ui.wait(20)
}
```

## Temas

`ui.theme("dark")` o `ui.theme("light")`. Para el color de acento: `"verde"`, `"azul"`, `"ambar"`, `"azulado"`.

**Prueba tú:** un botón que cuente cuántas veces lo pulsas.
