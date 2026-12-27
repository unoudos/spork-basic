# AGENTS.md: spork-basic

`spk` es un intérprete y compilador en Rust para programas `.sb`. Para escribir en ese lenguaje lee [llms.txt](llms.txt); la referencia completa es [MANUAL.md](MANUAL.md).

## Mapa

| Ruta | Qué hay |
|---|---|
| `src/lexer.rs`, `parser.rs`, `ast.rs`, `sugar.rs` | análisis |
| `src/checker.rs`, `generics.rs`, `hof.rs` | comprobación de tipos |
| `src/interp.rs`, `native.rs` | intérprete y funciones nativas |
| `src/jit*.rs` | JIT con Cranelift |
| `src/emit_ts.rs`, `emit_kt.rs` | generación de TS/JS/HTML y Kotlin |
| `src/rs.rs`, `wasm.rs` | bloques `rs{}` y `#@wasm` |
| `src/gui.rs`, `native_ui.rs`, `forms.rs` | ventanas y modo formulario |
| `src/sql.rs` | módulo `sql` (SQLite con `rusqlite`); las páginas lo usan con el comando `sql` de spk (`__spkui.invoke('sql', …)`) |
| `src/storage.rs` | `local_storage` y `session_storage` (en las páginas, los del navegador: `ts/runtime.js`) |
| `src/wsk.rs` | `.wsk` (ZIP con la app + `assets/`) y `.exe` autónomos: `spk pack`, `spk unpack`, apertura de `.wsk` (página `app.htv` o un `.sb` suelto); el `.exe` se marca como subsistema de ventana |
| `src/web_opts.rs` | opciones de publicación web: `single` (assets en base64), `pwa` (manifest + service worker) y `serve` (servidor local) |
| `lib/`, `lib/*/` | módulos incluidos en el ejecutable (`modules.rs`), en carpetas por tema |
| `ts/`, `kt/` | runtimes de cada destino; `ts/ui_web.js` es el motor de ventana común |
| `example/`, `tests/` | ejemplos y pruebas |

No tocar: `src/backup/`, `src/old-backup-no-tocar/`, `_to_delete/`, `target/`.

## Compilar (Windows)

- Compilación única: `compila.cmd` (`cargo build --release`) y copia `spk.exe` y `spkw.exe` a `C:\spork` (falla si están en uso: cierra antes lite-editor y las ventanas de spk). Ya no hay `rapido.cmd` ni `target\rapido`.
- `compila.cmd`: versión final.

`spkui` se toma de GitHub por etiqueta (`tag` en `Cargo.toml`). Para probar el `spkui` local sin tocar nada:
`cargo build --release --config 'patch."https://github.com/unoudos/spkui".spkui.path="../spork/spkui"'`.
`.cargo/config.toml` solo enlaza el runtime de C dentro del `.exe`; no lo borres.

## Probar

Desde Git Bash o WSL, con `target/release/spk` compilado:

- `tests/run_tests.sh`: compara el intérprete con el JIT y con `tests/expected/`.
- `tests/run_ts.sh`: compara la salida generada en TS y JS (necesita Bun y Node).
- `tests/run_kt.sh`: lo mismo para Kotlin.

Los programas con ventana no se prueban solos: hay que abrirlos y mirarlos.

## Al cambiar el lenguaje

1. Un mismo programa debe dar la misma salida con el intérprete, el JIT y cada emisor. Si un destino no admite algo, que dé un error claro.
2. Añade un ejemplo en `example/` y su salida en `tests/expected/`.
3. Actualiza `MANUAL.md` y `llms.txt`.

## Estilo

- Textos para el usuario, mensajes de error y documentación, en español.
- Comprueba cualquier ejemplo `.sb` con `spk check` antes de ponerlo en la documentación.
- No hagas commit, tag ni push sin que te lo pidan.
