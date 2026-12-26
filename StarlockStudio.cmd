@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
for %%F in ("Cargo.toml" "examples\starlock.json" "examples\starlock.vts") do (
    if not exist "%%~F" (
        echo Missing %%~F. Keep this launcher with the workspace.
        popd
        pause
        exit /b 1
    )
)
call cargo run --locked --offline -p vetorim-studio -- "examples\starlock.json" --script "examples\starlock.vts"
set "result=%errorlevel%"
popd
if not "%result%"=="0" (
    echo Starlock Studio exited with code %result%. This launcher needs Rust and a populated Cargo cache.
    pause
)
exit /b %result%
