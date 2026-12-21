@echo off
cd /d "%~dp0"
 cargo build --release|| goto :fin
set D=C:\00\spork-basic
echo.
copy /y "%D%\target\release\spk.exe"  "C:\spork\" >nul && echo spork.exe  copiado a C:\spork
copy /y "%D%\target\release\spkw.exe" "C:\spork\" >nul && echo sporkw.exe copiado a C:\spork
if exist "%~dp0android-libs" xcopy /y /i /s /q "%~dp0android-libs" "C:\spork\android-libs\" >nul && echo android-libs copiado a C:\spork
copy /y "%~dp0tools\ispk.cmd" "C:\spork\" >nul && echo ispk.cmd copiado a C:\spork
:fin
pause
