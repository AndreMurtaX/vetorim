@echo off
setlocal DisableDelayedExpansion
cd /d "%~dp0" || exit /b 1
python -B -u tests\mac_mini.py --ssh
set "code=%errorlevel%"
if not "%code%"=="0" echo Mac verification failed.
pause
exit /b %code%
