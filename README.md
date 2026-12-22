# spk (spork-basic)

Un lenguaje pequeño y con tipos, con llaves `{}` en vez de indentación. Ejecuta programas `.sb` con intérprete y JIT, abre ventanas y genera TypeScript, JavaScript, HTML y Kotlin, incluidas apps Android.

*English: `spk` is a small typed language written in Rust. It runs `.sb` programs (interpreter and JIT) and emits TypeScript, JavaScript, HTML and Kotlin/Android. Docs are in Spanish.*

<img src="docs/img/caminata.jpg" width="260" alt="App Android hecha con un archivo .sb: GPS y segundo plano">

## Un archivo, una app Android

```sb
#@kt-and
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

`spk` deduce los permisos de Android a partir de las llamadas (ver [docs/permisos_android.md](docs/permisos_android.md)). Ejemplo completo: [example/caminata/prueba_fondo.sb](example/caminata/prueba_fondo.sb).

## El lenguaje

```sb
struct Punto { int x, int y }

fn distancia2(Punto p) -> int {
    return p.x * p.x + p.y * p.y
}

var {string: int} edades = {"Ana": 31}
edades["Leo"] = 8
for nombre, edad in edades { print("#{nombre}: #{edad}") }

print(distancia2(Punto { x: 3, y: 4 }))
```

## Empezar

Necesitas [Rust](https://rustup.rs). En Windows:

```
git clone https://github.com/unoudos/spork-basic
cd spork-basic
crea.cmd
```

`crea.cmd` compila y copia `spk.exe` y `spkw.exe` a `C:\spork`. Después:

| Orden | Qué hace |
|---|---|
| `spk programa.sb` | Comprueba tipos y ejecuta |
| `spk check programa.sb` | Solo busca errores |
| `spk html programa.sb` | Genera la página web |
| `spk pack programa.sb --exe` | Crea un `.exe` |

## Android

Además necesitas el SDK de Android, Gradle y un móvil o emulador. Las ventanas usan [spkui](https://github.com/unoudos/spkui): su librería `libspkui.so` **todavía no viene en este repositorio**. Hay que compilarla desde `spkui` con el NDK (feature `spk-app`) y ponerla en `android-libs/<abi>/`.

## Estado

Proyecto personal en desarrollo; puede cambiar sin avisar.

- GPS y segundo plano en Android: recién añadidos, con poco rodaje.
- Las apps se instalan en versión de depuración; no hay APK firmado.
- iOS: `spkui` solo se ha probado en GitHub Actions, nunca en un dispositivo real.

## Documentación

- [MANUAL.md](MANUAL.md): referencia completa
- [llms.txt](llms.txt): resumen para asistentes de IA
- [example/](example/): ejemplos

## Licencia

[MIT](LICENSE). Los archivos de terceros incluidos (por ejemplo, el Kotlin generado por [wry](https://github.com/tauri-apps/wry) en `kt/wry/` o los modelos 3D de algunos ejemplos) conservan sus propias licencias.
