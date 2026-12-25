@echo off
cd /d "%~dp0"
title Vetorim - Atividade
python -B tests/status_projeto.py --watch
if errorlevel 1 pause
