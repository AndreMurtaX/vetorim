@echo off
setlocal DisableDelayedExpansion
cd /d "%~dp0" || exit /b 1
python -B -u tests\browser_pair.py
if errorlevel 1 (
    echo Browser verification incomplete. See the diagnostics above.
    pause
    exit /b 1
)
pause
exit /b 0
