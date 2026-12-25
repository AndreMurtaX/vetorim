@echo off
cd /d "%~dp0"
title Vetorim - Activity
python -B tests/status.py --watch
if errorlevel 1 pause
