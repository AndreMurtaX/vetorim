@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
".\vetorim-studio.exe" ".\examples\flight.json"
set "result=%errorlevel%"
popd
exit /b %result%
