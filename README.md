# spk (spork-basic)

**spk** es un lenguaje de programación pequeño y con tipos, escrito en Rust. Los programas son archivos `.sb`: se escriben con llaves `{}` (la indentación da igual) y sin punto y coma.

Un mismo programa se puede ejecutar directamente (intérprete y JIT), o convertir en una página web, una app Android, TypeScript, JavaScript, Kotlin o Rust.

*English: `spk` is a small typed language written in Rust. It runs `.sb` programs (interpreter and JIT) and emits TypeScript, JavaScript, HTML, Kotlin/Android and Rust. Docs are in Spanish.*

```sb
let nombre = "mundo"
print("Hola, #{nombre}")
```

## El lenguaje

### Variables y tipos

`let` no cambia y `var` sí. El tipo se deduce del valor o se escribe delante.

```sb
let pi = 3.14159              // float
var contador = 0              // int
var string nombre = "Ana"
var [int] notas = [7, 9, 5]
var {string: int} edades = {"Ana": 31}

contador += 1
push(notas, 10)
edades["Leo"] = 8
print("#{nombre}: #{len(notas)} notas, #{edades["Leo"]} años, pi=#{pi}, #{contador}")
```

Tipos: `int`, `float`, `string`, `bool`, `json`, listas `[T]`, diccionarios `{string: T}` o `{int: T}` y `struct`.

### Condiciones y bucles

Sin paréntesis y siempre con llaves.

```sb
for i in 1..5 {                       // del 1 al 5
    if i % 2 == 0 { print("#{i} es par") } else { print("#{i} es impar") }
}

var n = 10
while n > 0 { n -= 3 }
print(n)

var {string: int} edades = {"Ana": 31, "Leo": 8}
for nombre, edad in edades { print("#{nombre}: #{edad}") }
```

### Funciones y structs

No hay clases: hay `struct` y funciones.

```sb
struct Punto { int x, int y }

fn distancia2(Punto p) -> int {
    return p.x * p.x + p.y * p.y
}

let p = Punto { x: 3, y: 4 }
print(distancia2(p))                  // 25

let doble = fn(int x) -> int => x * 2
print(doble(21))                       // 42
let v = [1, 2, 3, 4]
print(v | filter -> { _ > 2 } | map -> { _ * 10 })
```

### Errores

```sb
try {
    fail("algo va mal")
} catch e {
    print("error: " + e)
}
```

### Módulos

```sb
import fs
import json

fs.write("datos.json", "{\"nombre\": \"Ana\"}")
let j = json.parse(fs.read("datos.json"))
print(json.to_str(j["nombre"]))
```

| Para | Módulos |
|---|---|
| Ventanas, dibujo y juegos | `ui`, `draw`, `game` |
| Archivos y datos | `fs`, `json`, `csv`, `xml`, `sql` (SQLite), `local_storage` |
| Red y hardware | `net` (HTTP, sockets, WebSocket), `serial`, `wifi` |
| Sistema y texto | `os`, `time`, `text`, `re` |
| Cálculo | `math`, `stats`, `mat`, `calc`, `complex`, `sdr`, `numspk` |

Un archivo propio se importa entre comillas: `import "geometria"`.

## Ventanas

Con controles y un bucle:

```sb
import ui

ui.window("Saludo", 320, 200)
let caja = ui.textbox(16, 16, 200, 30)
let boton = ui.button(16, 56, 100, 36, "Saludar")
let msg = ui.label(16, 104, 280, 24, "")
while true {
    if ui.clicked(boton) { ui.set_text(msg, "Hola " + ui.get_text(caja)) }
    ui.wait(20)
}
```

O como un formulario, con eventos y sin bucle:

```sb
window "Contador" 320 200

label  Label1  "Pulsa el botón" 16 16 280 24
button Button1 "Contar"         16 52

var n = 0

fn Button1.click {
    n += 1
    Label1.Caption = "Van #{n}"
}
```

## Instalar

```
git clone https://github.com/unoudos/spork-basic
cd spork-basic
```

| Sistema | Instalar lo necesario | Compilar |
|---|---|---|
| Windows | `ins-dependencias.cmd` | `compila.cmd` (copia `spk.exe` y `spkw.exe` a `C:\spork`) |
| Linux | `sh ins-dependencias.sh` | `sh compila.sh` (copia a `~/.local/bin`) |

Con `basico` al final, `ins-dependencias` instala solo lo necesario para compilar `spk`, sin Kotlin ni Android.

En Linux, con `android` al final (`sh ins-dependencias.sh android`) instala Java 17, Kotlin, Gradle, `adb` y el SDK de Android por línea de comandos, sin Android Studio. Pide aceptar las licencias de Google.

## Usar

| Orden | Qué hace |
|---|---|
| `spk programa.sb` | Comprueba tipos y ejecuta |
| `spk check programa.sb` | Solo busca errores |
| `spk html programa.sb` | Genera la página web |
| `spk js programa.sb` / `spk ts programa.sb` | Genera JavaScript o TypeScript |
| `spk kt programa.sb` | Genera Kotlin |
| `spk rs programa.sb` | Genera Rust (experimental) |
| `spk pack programa.sb --exe` | Crea un `.exe` |

También se puede elegir el destino en la primera línea del programa: `#@html`, `#@kt`, `#@and`, `#@rs`, `#@kt-native` (experimental, sin Java)… No todas las funciones existen en todos los destinos: ver la tabla del apartado 14 del [manual](MANUAL.md).

## Android

Un `.sb` puede ser una app:

```sb
#@and
import os
import ui

window("Paseo", 360, 640)
ui.theme("dark")
let texto = ui.label(20, 40, 320, 40, "Buscando GPS...")

os.background(true)        // sigue con la pantalla apagada
os.gps_start()

var puntos = 0
while true {
    while os.gps_next() != "" { puntos++ }
    ui.set_text(texto, "puntos GPS: #{puntos}")
    wait(500)
}
```

<img src="docs/img/caminata.jpg" width="260" alt="App Android hecha con un archivo .sb: GPS y segundo plano">

`spk` deduce los permisos a partir de las llamadas (ver [docs/permisos_android.md](docs/permisos_android.md)). Ejemplo completo: [example/caminata/prueba_fondo.sb](example/caminata/prueba_fondo.sb).

Hace falta el SDK de Android, Gradle y un móvil o emulador. Las ventanas usan [spkui](https://github.com/unoudos/spkui): su librería `libspkui.so` **todavía no viene en este repositorio**. Hay que compilarla desde `spkui` con el NDK (feature `spk-app`) y ponerla en `android-libs/<abi>/`.

## Mezclar con Rust

Un bloque `rs{}` añade funciones en Rust:

```sb
import rs

rs {
    pub fn suma(a: i64, b: i64) -> i64 { a + b }
}

print(rs.suma(2, 40))
```

También hay bloques `c{}`, `kt{}`, `js{}` y `html{}`, según el destino.

## Documentación

- [Libro](docs/libro/README.md): para aprender paso a paso
- [MANUAL.md](MANUAL.md): referencia completa
- [llms.txt](llms.txt): resumen para asistentes de IA
- [example/](example/): ejemplos

## Estado

Proyecto personal en desarrollo; puede cambiar sin avisar.

- GPS y segundo plano en Android: recién añadidos, con poco rodaje.
- Las apps se instalan en versión de depuración; no hay APK firmado.
- iOS: no se generan apps. Hay una prueba de consola en `ios-prueba/`.
- macOS: sin probar.

## Licencia

[MIT](LICENSE). Los archivos de terceros incluidos (por ejemplo, el Kotlin generado por [wry](https://github.com/tauri-apps/wry) en `kt/wry/` o los modelos 3D de algunos ejemplos) conservan sus propias licencias.
