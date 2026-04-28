@echo off
cd /d "%~dp0"
net session >nul 2>&1 || (
    powershell -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)
.venv\Scripts\python.exe timer.py
