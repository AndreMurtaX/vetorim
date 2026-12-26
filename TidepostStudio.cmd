@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
for %%F in ("Cargo.toml" "examples\tidepost.json" "examples\tidepost.vts") do (
    if not exist "%%~F" (
        echo Missing %%~F. Keep this launcher with the workspace.
        popd
        pause
        exit /b 1
    )
)
call cargo run --locked --offline -p vetorim-studio -- "examples\tidepost.json" --script "examples\tidepost.vts"
set "result=%errorlevel%"
popd
if not "%result%"=="0" (
    echo Tidepost Studio exited with code %result%. This launcher needs Rust and a populated Cargo cache.
    pause
)
exit /b %result%
