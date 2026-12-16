@echo off
chcp 65001 >nul
title GTA VI in Romana - Instalare Automata
echo.
echo ========================================================
echo   GTA VI in Limba Romana - Instalare cu 1 Click
echo ========================================================
echo.
echo Se deschide fereastra de selectare a folderului...
echo Alege folderul unde ai jocul (ex: VIctory-Bogdy, VODKA, VODKA-RDNA, Larp sau MiniXS).
echo.

powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "Add-Type -AssemblyName System.Windows.Forms; " ^
  "$dlg = New-Object System.Windows.Forms.FolderBrowserDialog; " ^
  "$dlg.Description = 'Alege folderul principal al jocului (ex: D:\Games\victory-bogdy sau D:\Games\VODKA-RDNA)'; " ^
  "$dlg.ShowNewFolderButton = $false; " ^
  "if ($dlg.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) { Write-Host 'Instalare anulata.' -ForegroundColor Yellow; exit 1 }; " ^
  "& '%~dp0scripts\install.ps1' -TargetDir $dlg.SelectedPath"

echo.
pause
