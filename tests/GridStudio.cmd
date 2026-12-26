@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
".\vetorim-studio.exe" ".\examples\starlock.json" --script ".\examples\grid-formulas.vts"
set "result=%errorlevel%"
popd
exit /b %result%
