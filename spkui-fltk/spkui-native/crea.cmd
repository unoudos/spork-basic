@echo off
rem Compila spkui_native.dll con las librerias de FLTK ya compiladas (necesita internet la primera vez).
rem Si el enlace falla: cargo build --release --no-default-features  (hacen falta CMake y un compilador de C++)
cd /d "%~dp0"
cargo build --release || exit /b 1
echo Hecho: %~dp0target\release\spkui_native.dll
