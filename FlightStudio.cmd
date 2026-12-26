@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
if not exist "examples\flight.json" (
    echo Missing examples\flight.json. Keep this launcher with the workspace.
    popd
    pause
    exit /b 1
)
call cargo run --locked --offline -p vetorim-studio -- "examples\flight.json"
set "result=%errorlevel%"
popd
if not "%result%"=="0" (
    echo Flight Studio exited with code %result%. This launcher needs Rust and a populated Cargo cache.
    pause
)
exit /b %result%
