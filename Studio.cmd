@echo off
cd /d "%~dp0"
if not exist "target\debug\vetorim-studio.exe" (
  cargo build --locked -p vetorim-studio
  if errorlevel 1 goto failed
)
"target\debug\vetorim-studio.exe" %*
if not errorlevel 1 exit /b 0
:failed
pause
exit /b 1
