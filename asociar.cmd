@echo off
rem Asocia .sb .htv .htx .wsk con spk.exe (solo usuario actual)
set "SPK=%~dp0target\release\spk.exe"
if not exist "%SPK%" (echo No existe %SPK% & pause & exit /b 1)
reg add "HKCU\Software\Classes\SporkBasic" /ve /d "Spork Basic" /f >nul
reg add "HKCU\Software\Classes\SporkBasic\DefaultIcon" /ve /d "\"%SPK%\",0" /f >nul
reg add "HKCU\Software\Classes\SporkBasic\shell\open\command" /ve /d "\"%SPK%\" \"%%1\"" /f >nul
for %%E in (.sb .htv .htx .wsk) do reg add "HKCU\Software\Classes\%%E" /ve /d "SporkBasic" /f >nul
reg add "HKCU\Software\Classes\Applications\spk.exe\shell\open\command" /ve /d "\"%SPK%\" \"%%1\"" /f >nul
for %%E in (.sb .htv .htx .wsk) do reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\%%E\UserChoice" /f >nul 2>&1
ie4uinit.exe -show
taskkill /f /im explorer.exe >nul 2>&1
del /f /q "%LOCALAPPDATA%\IconCache.db" >nul 2>&1
del /f /q "%LOCALAPPDATA%\Microsoft\Windows\Explorer\iconcache*" >nul 2>&1
start explorer.exe
echo Listo. Cierra sesion o reinicia el Explorador y prueba el doble clic.
pause
