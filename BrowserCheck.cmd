@echo off
setlocal DisableDelayedExpansion
cd /d "%~dp0" || exit /b 1
set "browser=%ProgramFiles%\Google\Chrome\Application\chrome.exe"
if not exist "%browser%" set "browser=%ProgramFiles(x86)%\Microsoft\Edge\Application\msedge.exe"
if not exist "%browser%" (
    echo Chrome or Edge is required. See docs\vetorim-script.md for custom paths.
    pause
    exit /b 1
)
echo Building Vetorim offline...
call cargo build --locked --offline --workspace
if errorlevel 1 goto failed
echo Running six browser checks with "%browser%"
python -B tests\templates.py --browser "%browser%"
if errorlevel 1 goto failed
echo All six browser cases passed.
pause
exit /b 0
:failed
echo Verification failed. Keep the error above for diagnosis.
pause
exit /b 1
