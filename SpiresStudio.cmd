@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
for %%F in ("Cargo.toml" "examples\spires.json" "examples\spires.vts") do (
    if not exist "%%~F" (
        echo Missing %%~F. Keep this launcher with the workspace.
        popd
        pause
        exit /b 1
    )
)
call cargo run --locked --offline -p vetorim-studio -- --preview-3d "examples\spires.json" "examples\spires.vts"
set "result=%errorlevel%"
popd
if not "%result%"=="0" (
    echo Spires Studio exited with code %result%. This launcher needs Rust and a populated Cargo cache.
    pause
)
exit /b %result%
