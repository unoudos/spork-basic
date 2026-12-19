@echo off
rem spk con la ventana nativa experimental (FLTK). No toca el spk.exe normal.
rem   uso:  spk-fltk run --fltk programa.sb
cd /d "%~dp0"
setlocal
rem Las librerias de FLTK ya compiladas usan el runtime de C dinamico: aqui se quita el crt-static de .cargo\config.toml.
set "RUSTFLAGS=-C target-feature=-crt-static"
cargo build --release --features fltk --target-dir target\fltk && goto :copiar
echo AVISO: no enlaza con las librerias de FLTK ya compiladas; compilo FLTK desde su codigo (hacen falta CMake y C++).
cargo build --release --features fltk-src --target-dir target\fltk || goto :fin
:copiar
copy /y "target\fltk\release\spk.exe" "C:\spork\spk-fltk.exe" >nul && echo spk-fltk.exe copiado a C:\spork
:fin
pause
