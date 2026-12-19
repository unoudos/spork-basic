@echo off
rem Compila spkui_fltk.dll. Baja las librerias de FLTK ya compiladas de fltk-rs (necesita internet la primera vez).
rem Si el enlace falla, usa: cargo build --release --no-default-features  (hacen falta CMake y un compilador de C++)
cd /d "%~dp0"
cargo build --release || exit /b 1
copy /y target\release\spkui_fltk.dll spkui_fltk.dll >nul
echo Hecho: %~dp0spkui_fltk.dll
