@echo off
chcp 65001 >nul
title GTA VI in Romana (by @cipriansimi) - Instalare
echo.
echo ============================================================
echo   GTA VI in Limba Romana - by Ciprian (TikTok: @cipriansimi)
echo ============================================================
echo.

if exist "%~dp0GTA6-RO-Setup.exe" (
  echo Se deschide instalatorul grafic GTA6-RO-Setup.exe...
  start "" "%~dp0GTA6-RO-Setup.exe"
  exit /b 0
)

echo Nu am gasit GTA6-RO-Setup.exe langa acest fisier.
echo Se porneste scriptul PowerShell oficial (fara ExecutionPolicy Bypass)...
echo.
powershell -NoProfile -File "%~dp0scripts\install.ps1"

if errorlevel 1 (
  echo.
  echo Daca Windows blocheaza rularea scripturilor PowerShell nesemnate,
  echo descarca instalatorul grafic GTA6-RO-Setup.exe din GitHub Releases
  echo sau copiaza manual fisierele conform instructiunilor din README.md.
  echo.
  pause
  exit /b 1
)

echo.
echo ============================================================
echo   GATA! INSTALARE REUSITA — GTA VI este in Romana!
echo   Poti porni jocul normal. Salvarile nu au fost atinse.
echo ============================================================
echo.
pause
exit /b 0
