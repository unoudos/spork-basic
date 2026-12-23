# 10. Dibujo y juegos

## Dibujar

El punto (0, 0) es la esquina de arriba a la izquierda.

```sb
import ui

ui.window("Dibujo", 400, 300)
ui.clear("black")
ui.circle(200, 150, 40, "orange")
ui.rect(20, 20, 80, 50, "#4caf50")
ui.line(0, 299, 399, 0, "white")
ui.text(10, 280, "Hola", "white")

while true { ui.wait(100) }
```

## El módulo draw: dibujar como en p5.js

Primero eliges el estilo y luego dibujas. El estilo se mantiene hasta que lo cambies.

```sb
import draw
import ui

ui.window("Estilo p5", 420, 200)
ui.clear("white")

draw.fill(230, 60, 60)          // relleno
draw.stroke(20)                 // borde
draw.stroke_weight(4)           // grosor del borde
draw.rect(30, 50, 90, 90)

draw.no_fill()
draw.circle(200, 95, 90)        // centro y diámetro

draw.no_stroke()
draw.fill(40, 180, 110, 200)    // el cuarto número es la opacidad
draw.ellipse(320, 95, 100, 70)

while true { ui.wait(50) }
```

| Función | Qué hace |
|---|---|
| `fill(r, g, b)` / `no_fill()` | relleno |
| `stroke(r, g, b)` / `no_stroke()` | borde |
| `stroke_weight(n)` | grosor |
| `push()` / `pop()` | guardar y recuperar el estilo |
| `rect`, `square`, `circle`, `ellipse`, `line` | figuras |

Con un solo número, `fill` y `stroke` dan un gris. Ojo: `draw.circle` recibe el **diámetro** y `ui.circle` el **radio**.

## Moverse

Un juego es un bucle: leer el teclado, mover, borrar, dibujar y esperar.

```sb
import ui

ui.window("Mover", 400, 300)
var x = 200

while true {
    if ui.key_down("left") { x -= 4 }
    if ui.key_down("right") { x += 4 }
    ui.clear("black")
    ui.circle(x, 150, 20, "orange")
    ui.wait(16)
}
```

## La misma velocidad en todas partes

`game.frame(60)` espera al siguiente fotograma y devuelve cuántos milisegundos han pasado.

```sb
import ui
import game

ui.window("Pelota", 800, 500)
var x = 400.0
var vx = 300.0

while true {
    let s = game.secs(game.frame(60))
    x += vx * s
    if x < 8.0 || x > 792.0 { vx = -vx }
    ui.clear("black")
    ui.circle(int(x), 250, 8, "white")
}
```

## Choques

`game` trae `hit_rect`, `hit_circle`, `hit_point_rect` y `hit_circle_rect`.

```sb
import game

print(game.hit_rect(0, 0, 10, 10, 5, 5, 10, 10))
print(game.hit_circle(0, 0, 3, 100, 0, 3))
```

Salida:

```
true
false
```

## Sonido

`game.beep()`, `game.coin()` y `game.boom()` suenan sin archivos. Para los tuyos, `ui.play_sound("golpe.wav")`.

Hay un Pong completo en `example/pong/pong_game.sb`.

**Prueba tú:** haz que la pelota se mueva también en vertical y rebote.
