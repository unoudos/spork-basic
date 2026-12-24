@echo off
rem Instala lo que hace falta para compilar spk y sus destinos en Windows. Lo que ya esta, no se toca.
rem   ins-dependencias.cmd            todo
rem   ins-dependencias.cmd basico     solo lo necesario para compilar spk (sin Kotlin ni Android)
setlocal
set "BASE=%LOCALAPPDATA%\spk-deps"
set KOTLIN=2.2.10
set GRADLE=9.8.0

where winget >nul 2>nul || (echo Falta winget: instala "Instalador de aplicacion" desde Microsoft Store. & goto :fin)

echo == Git, Rust y herramientas de C
where git >nul 2>nul || call :winget Git.Git
where cargo >nul 2>nul || call :winget Rustlang.Rustup

set "VCDIR="
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if exist "%VSWHERE%" for /f "usebackq delims=" %%i in (`"%VSWHERE%" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VCDIR=%%i"
if not defined VCDIR winget install -e --id Microsoft.VisualStudio.2022.BuildTools --accept-source-agreements --accept-package-agreements --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

echo == WebView2, para las ventanas
call :winget Microsoft.EdgeWebView2Runtime

echo == gcc de MSYS2, para los bloques c{}
where gcc >nul 2>nul && goto :gcc_ok
if not exist C:\msys64\usr\bin\bash.exe call :winget MSYS2.MSYS2
if exist C:\msys64\usr\bin\bash.exe (
    C:\msys64\usr\bin\bash.exe -lc "pacman -Sy --needed --noconfirm mingw-w64-ucrt-x86_64-gcc"
    call :path "C:\msys64\ucrt64\bin"
)
:gcc_ok

if /i "%~1"=="basico" goto :listo

echo == Java 17
where javac >nul 2>nul || call :winget Microsoft.OpenJDK.17

echo == Kotlin %KOTLIN%
where kotlinc >nul 2>nul && goto :kotlin_ok
call :zip "https://github.com/JetBrains/kotlin/releases/download/v%KOTLIN%/kotlin-compiler-%KOTLIN%.zip"
if exist "%BASE%\kotlinc\bin" call :path "%BASE%\kotlinc\bin"
:kotlin_ok

echo == Gradle %GRADLE%
where gradle >nul 2>nul && goto :gradle_ok
call :zip "https://services.gradle.org/distributions/gradle-%GRADLE%-bin.zip"
if exist "%BASE%\gradle-%GRADLE%\bin" call :path "%BASE%\gradle-%GRADLE%\bin"
:gradle_ok

echo == Android Studio
if not exist "%LOCALAPPDATA%\Android\Sdk\platform-tools" if not exist "%ProgramFiles%\Android\Android Studio" call :winget Google.AndroidStudio

if not exist "%~dp0android-libs\arm64-v8a\libspkui.so" echo Aviso: falta android-libs\...\libspkui.so. Sin ella no se hacen apps Android con ventana.

:listo
echo.
echo Listo. Cierra esta ventana y abre otra para que se actualice el PATH; despues ejecuta compila.cmd
if /i not "%~1"=="basico" echo Para Android, abre Android Studio una vez: descarga el SDK y deja crear un movil virtual.
:fin
pause
exit /b

:winget
winget install -e --id %1 --accept-source-agreements --accept-package-agreements
exit /b 0

:zip
if not exist "%BASE%" mkdir "%BASE%"
curl -fL -o "%BASE%\descarga.zip" %1 || (echo No se ha podido descargar %~1 & exit /b 1)
tar -xf "%BASE%\descarga.zip" -C "%BASE%"
del "%BASE%\descarga.zip"
exit /b 0

:path
powershell -NoProfile -Command "$d='%~1'; $p=[string][Environment]::GetEnvironmentVariable('Path','User'); if(($p -split ';') -notcontains $d){[Environment]::SetEnvironmentVariable('Path',($p.TrimEnd(';')+';'+$d).TrimStart(';'),'User')}"
set "PATH=%PATH%;%~1"
exit /b 0
