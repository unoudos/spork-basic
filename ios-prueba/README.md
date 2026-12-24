# Prueba de Kotlin/Native en iOS

`hola_ios.sb` pasado por `spk ktn` y adaptado a mano para iOS (solo consola, sin ventana):

- destino `iosSimulatorArm64` en `build.gradle.kts`;
- `actual_ios.kt` (iOS no deja lanzar otros programas: `os.run` devuelve -1);
- `os.run` pasa por `sb_system` y `os.platform()` devuelve `ios`.

`spk ktn` todavía no genera nada de esto. Lo compila y lo ejecuta en el simulador
`.github/workflows/ios-prueba.yml`.
