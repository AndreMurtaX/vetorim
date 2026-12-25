@echo off
cd /d "%~dp0"
if not exist "target\debug\vetorim-player.exe" (
  cargo build --locked -p vetorim-player
  if errorlevel 1 goto failed
)
"target\debug\vetorim-player.exe" %*
if not errorlevel 1 exit /b 0
:failed
pause
exit /b 1
