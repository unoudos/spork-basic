# 14. El móvil

> El GPS y el segundo plano son recientes y tienen poco rodaje. Las apps se instalan en versión de depuración.

## Qué necesitas

El SDK de Android, Gradle, un móvil con depuración USB (o un emulador) y la librería `libspkui.so` en `android-libs/<abi>/`. Esa librería se compila desde [spkui](https://github.com/unoudos/spkui); todavía no viene incluida.

## Tu primera app

Con `#@kt-and` en la primera línea, `spk programa.sb` crea el proyecto y lo instala.

```sb
#@kt-and
import ui

ui.window("Mi app", 360, 640)
let boton = ui.button(20, 40, 320, 60, "Púlsame")
let texto = ui.label(20, 120, 320, 40, "")
var veces = 0

while true {
    if ui.clicked(boton) {
        veces++
        ui.set_text(texto, "Van #{veces}")
    }
    ui.wait(20)
}
```

## GPS, vibración y pantalla apagada

```sb
#@kt-and
import os
import ui

ui.window("Paseo", 360, 640)
let texto = ui.label(20, 40, 320, 40, "Buscando GPS...")

os.background(true)
let hay_gps = os.gps_start()

var puntos = 0
while hay_gps {
    let p = os.gps_next()
    if p != "" {
        puntos++
        ui.set_text(texto, "puntos: #{puntos}")
        if puntos % 100 == 0 { os.vibrate(500) }
    }
    ui.wait(500)
}
```

- `os.gps_start()` pide el permiso y devuelve `false` si se deniega.
- `os.gps_next()` da `""` o un JSON con `lat`, `lon`, `vel`, `precision` y `hora`.
- `os.background(true)` sigue con la pantalla apagada y muestra una notificación fija.

## Permisos

`spk` los añade según las funciones que llames. Solo si es **tu página** (`ui.web`) la que usa GPS, cámara o vibración, hay que declararlo:

```
#@perm gps vibrar
```

Detalles en [permisos de Android](../permisos_android.md). Un ejemplo completo: `example/caminata/prueba_fondo.sb`.

## iOS

`spk` no genera apps de iOS. Kotlin/Native (la tecnología de JetBrains) sí puede compilar para iOS, pero `#@kt-native` de `spk` es experimental y solo genera para Windows y Linux. La librería de ventanas, `spkui`, solo se ha probado allí en simulador, no en un dispositivo real.
