# Permisos en el móvil (Android con `#@kt-and`, y notas de iOS)

Documento de diseño. La columna **Estado** indica qué existe hoy.

**iOS:** solo probado en GitHub con simulador, no en un dispositivo real (ver [iOS](#ios)).

## La idea

El permiso se deduce de la llamada: si el programa usa `ui.camera`, `spk` añade el permiso
de cámara. No hay que editar el manifiesto, que `spk` reescribe en cada generación.

## Tabla de llamadas y permisos

| Llamada | Permisos de Android | Pide al usuario | Estado |
|---|---|---|---|
| (todas las apps) | `INTERNET` | no | hecho |
| `ui.camera` | `CAMERA` | sí | hecho |
| `ui.mic` | `RECORD_AUDIO`, `MODIFY_AUDIO_SETTINGS` | sí (micrófono) | hecho |
| `os.gps_start` | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` | sí | hecho, sin probar en móvil |
| `os.vibrate` | `VIBRATE` | no | hecho, sin probar en móvil |
| `os.background` | `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_LOCATION`, `WAKE_LOCK`, `POST_NOTIFICATIONS` | solo notificaciones (Android 13+) | hecho, sin probar en móvil |

`os.background` necesita además declarar el `<service>` en el manifiesto, con
`foregroundServiceType="location"`. Con ese tipo, está pensado para usarse junto al GPS:
sin permiso de ubicación concedido, Android 14 o posterior no deja arrancarlo.
Otros usos (audio, por ejemplo) necesitarán su propio tipo de servicio.

## Todas las llamadas de `spk` en Android

Según `lib/` y la lista `KT_NATIVES` de `src/emit_kt.rs` (commit 86776b2).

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
con equipos de la wifi. `spk` apunta hoy a la 35, así que no afecta todavía. Cuando suba,
tocará a `net.*`, `ui.web_serve` y al `fetch` de spkui contra direcciones locales.
Fuente: https://developer.android.com/privacy-and-security/local-network-permission

## Permisos que usa la página

Lo que hace el HTML o el JavaScript de la página (`navigator.geolocation`,
`navigator.vibrate`, `getUserMedia`) no se ve en las llamadas del `.sb`.
Se declara con una línea:

    #@kt-and
    #@perm gps vibrar

| Nombre | Equivale a |
|---|---|
| `gps` | ubicación (fina y aproximada) |
| `camara` | `CAMERA` |
| `micro` | `RECORD_AUDIO`, `MODIFY_AUDIO_SETTINGS` |
| `vibrar` | `VIBRATE` |

También admite el nombre completo (`android.permission.…`).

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
