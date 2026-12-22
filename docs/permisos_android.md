# Permisos en el móvil (Android con `#@kt-and`, y notas de iOS)

Documento de diseño. La columna **Estado** indica qué existe hoy.

**iOS:** solo probado en GitHub con simulador, no en un dispositivo real (ver [iOS](#ios)).

## La idea

El permiso se deduce de la llamada: si el programa usa `ui.camera`, `spk` añade el permiso
de cámara. No hay que editar el manifiesto, que `spk` reescribe en cada generación.

## Dónde comprobarlo

Todo lo de este documento sobre `spk` sale del código. Si cambia el código, hay que cambiar esto.

| Qué | Dónde mirarlo |
|---|---|
| Qué funciones tiene `os` y qué devuelven | `lib/os.sb` |
| Qué funciones existen en Android | lista `KT_NATIVES` de `src/emit_kt.rs` |
| Qué permiso añade cada llamada y `#@perm` | `src/main.rs`, función `android_run` |
| Qué hace en Android el GPS, la vibración y el segundo plano | `kt/SbDevice.kt` |
| Qué hace `os.gps_start` en el navegador | `ts/runtime.js` |

Para ver los permisos de tu app, abre el manifiesto generado:
`<nombre>_android/app/src/main/AndroidManifest.xml`.

Qué permiso exige Android para cada cosa no sale del código de `spk`, sino de las reglas de Android:
https://developer.android.com/guide/topics/permissions/overview

## Tabla de llamadas y permisos

| Llamada | Permisos de Android | Pide al usuario | Estado |
|---|---|---|---|
| (todas las apps) | `INTERNET` | no | hecho |
| `ui.camera` | `CAMERA` | sí | hecho |
| `ui.mic` | `RECORD_AUDIO`, `MODIFY_AUDIO_SETTINGS` | sí (micrófono) | hecho |
| `os.gps_start` | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` | sí | hecho; arranca en un móvil, falta confirmar que llegan posiciones |
| `os.vibrate` | `VIBRATE` | no | hecho, probado en un móvil |
| `os.background` | `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_LOCATION`, `WAKE_LOCK`, `POST_NOTIFICATIONS` | solo notificaciones (Android 13+) | hecho; falta confirmar la prueba completa con la pantalla apagada |

`os.background` necesita además declarar el `<service>` en el manifiesto, con
`foregroundServiceType="location"`. Con ese tipo, está pensado para usarse junto al GPS:
sin permiso de ubicación concedido, Android 14 o posterior no deja arrancarlo.
Otros usos (audio, por ejemplo) necesitarán su propio tipo de servicio.

## Todas las llamadas de `spk` en Android

Según `lib/` y la lista `KT_NATIVES` de `src/emit_kt.rs` (diciembre de 2026).

### No necesitan permiso

| Llamadas | Nota |
|---|---|
| `math`, `text`, `re`, `json`, `xml`, `time`, `err` | cálculo y datos |
| `fs`, `json.read/write`, `xml.read/write` | en la carpeta privada de la app; fuera de ella haría falta más |
| `os.platform`, `os.env`, `os.args`, `os.exit`, `os.cwd` | |
| `ui` (ventana, controles, dibujo y sonido) | salvo `ui.camera` y `ui.mic` |

### Necesitan permiso

| Llamadas | Permiso | Estado |
|---|---|---|
| `net.*` | `INTERNET`, sin diálogo | hecho |
| `ui.web`, `ui.web_serve`, y el `fetch` sin CORS de spkui | `INTERNET`, sin diálogo | hecho |
| `ui.camera`, `ui.camera_back` | `CAMERA` | hecho |
| `ui.mic` | `RECORD_AUDIO`, `MODIFY_AUDIO_SETTINGS` | hecho |

### No disponibles hoy en `#@kt-and`

No están en `KT_NATIVES`. Si se añaden, traen estos permisos.

| Módulo | Qué haría falta |
|---|---|
| `audio.mic_*` | `RECORD_AUDIO`, con diálogo |
| `serial` por USB | permiso por dispositivo, con diálogo, y la API USB de Android |
| `serial` por Bluetooth clásico | `BLUETOOTH_CONNECT` (Android 12+), con diálogo |
| `wifi` | hoy usa `netsh` y `nmcli`; en Android hay que rehacerlo, y buscar redes pide ubicación o dispositivos cercanos |
| `sql`, `mix`, `local_storage`, `session_storage` | sin permiso si usan datos propios; elegir archivos del usuario se hace con el selector del sistema |

### Red local, a partir de Android 17

Las apps que apunten a la API 37 necesitarán `ACCESS_LOCAL_NETWORK`, con diálogo, para hablar
con equipos de la wifi. `spk` apunta hoy a la 36, así que no afecta todavía. Cuando suba,
tocará a `net.*`, `ui.web_serve` y al `fetch` de spkui contra direcciones locales.
Fuente: https://developer.android.com/privacy-and-security/local-network-permission

## `#@perm`: permisos que `spk` no puede adivinar

**En resumen: si tu app solo usa funciones de `spk` (`os.gps_start`, `os.vibrate`, `ui.camera`...), no pongas nada.**

### Qué problema resuelve

Android solo deja usar el GPS, la cámara, el micrófono o la vibración si la app lo **declara**
al construirse. `spk` lo declara solo, mirando qué funciones llama tu `.sb`.

Pero si abres una página con `ui.web`, `spk` **no lee** el HTML ni el JavaScript de esa página.
Si es la página la que usa el GPS o vibra, `spk` no se entera, no declara el permiso y Android
se lo niega sin preguntar al usuario. `#@perm` sirve para avisarle.

### Cuándo hace falta

| Quién usa el GPS, la cámara... | ¿`#@perm`? |
|---|---|
| Tu `.sb` (`os.gps_start()`, `ui.camera()`...) | No, se deduce |
| La página (`navigator.geolocation`, `getUserMedia`...) | **Sí** |

### Ejemplo

```sb
#@kt-and
#@perm gps vibrar
import ui

ui.web("assets/mapa/index.html", "Mapa", 360, 640)

while true {
    ui.wait(100)
}
```

Y en `assets/mapa/index.html`:

```html
<script>
navigator.geolocation.getCurrentPosition(p => {
  navigator.vibrate(300);
  document.body.textContent = p.coords.latitude + ", " + p.coords.longitude;
});
</script>
```

Sin la línea `#@perm gps vibrar`, esa página no recibe la posición ni vibra.

> El camino de la página (ubicación y vibración desde JavaScript) **no se ha probado todavía en un móvil**.

### Qué se puede escribir

| Nombre | La página puede usar | Permiso de Android |
|---|---|---|
| `gps` | `navigator.geolocation` | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `camara` (o `cámara`) | `getUserMedia` con vídeo | `CAMERA` |
| `micro` | `getUserMedia` con audio | `RECORD_AUDIO`, `MODIFY_AUDIO_SETTINGS` |
| `vibrar` | `navigator.vibrate` | `VIBRATE` |
| `android.permission.NOMBRE` | según el permiso | ese mismo |

- Varios nombres van en la misma línea, separados por espacios.
- Solo afecta a `#@kt-and`; en los demás destinos es un comentario.
- Un nombre desconocido produce un aviso al generar el proyecto.
- **Declarar no es conceder:** el usuario sigue viendo el diálogo en ubicación, cámara y micrófono.
- No activa el segundo plano: para eso está `os.background(true)` en el `.sb`.

## En ejecución

- Declarar un permiso no basta para los que piden confirmación: el usuario debe aceptarlo.
- Desde la página, el código de wry que acompaña a spkui ya lo pide.
- Desde sb, la llamada lo pide sola. `os.gps_start()` espera la respuesta y devuelve
  `false` si se deniega. Puede esperar porque `sbMain` corre en su propio hilo.
- Los permisos se piden de uno en uno o en un solo grupo, nunca dos peticiones a la vez.
- Desde Android 12 el usuario puede conceder solo ubicación aproximada. Para medir ritmo
  no sirve, así que `os.gps_start()` devuelve `false` en ese caso.
- Si el usuario deniega de forma permanente, Android ya no muestra el diálogo. La app
  debe explicar que se activa en Ajustes.
- Denegar las notificaciones no impide el servicio en segundo plano.

## Otros destinos

El mismo programa debe compilar en todos. En navegador, `os.gps_start` usa
`navigator.geolocation` y el navegador pide el permiso. Donde no haya ubicación,
devuelve `false`.

## iOS

> **Aviso:** en iOS, spkui solo se ha probado en GitHub (Actions, con simulador).
> **No se ha probado en un dispositivo real.** Queda pendiente de tener máquinas físicas.
> Lo que sigue sobre permisos está sin comprobar.

`spk` todavía no tiene destino iOS.

iOS no tiene manifiesto de permisos: cada uno lleva en `Info.plist` una frase que explica
al usuario para qué se pide. Sin la frase, el acceso falla o la app se cierra.

| Para | En iOS |
|---|---|
| Cámara | `NSCameraUsageDescription` |
| Micrófono | `NSMicrophoneUsageDescription` |
| GPS | `NSLocationWhenInUseUsageDescription` |
| GPS con la pantalla apagada | además, `location` en `UIBackgroundModes` y activar las actualizaciones en segundo plano desde código nativo |
| Red local | `NSLocalNetworkUsageDescription` |
| Bluetooth BLE | `NSBluetoothAlwaysUsageDescription` |
| Notificaciones | sin clave; se piden desde código |
| Vibrar | sin permiso; `navigator.vibrate` no existe, va en nativo |

No hay servicios en primer plano ni wake lock: `os.background` sería otra implementación.
El puerto serie por USB y el Bluetooth clásico no están abiertos a apps normales.

## Para añadir un permiso nuevo en `spk`

1. Declarar la función nativa en `lib/`.
2. Añadir su fila a la detección de permisos en `src/main.rs`; el código Android va en `kt/SbDevice.kt`.
3. Si pide confirmación, solicitarla en el código Kotlin de la propia función.
4. Añadirlo a esta tabla, a `MANUAL.md` y a `llms.txt`.
