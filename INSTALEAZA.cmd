@echo off
chcp 65001 >nul
title GTA VI in Romana - Instalare Automata
echo.
echo ========================================================
echo   GTA VI in Limba Romana - Instalare cu 1 Click
echo ========================================================
echo.
echo ATENTIE: Alege folderul PORTULUI (ex: victory-bogdy, VODKA-RDNA, VODKA, Larp sau MiniXS),
echo NU folderul cu fisierele originale ale jocului (Grand Theft Auto VI).
echo.

powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "Add-Type -AssemblyName System.Windows.Forms; " ^
  "$dlg = New-Object System.Windows.Forms.FolderBrowserDialog; " ^
  "$dlg.Description = 'Alege folderul PORTULUI (ex: victory-bogdy, VODKA-RDNA, VODKA, Larp, MiniXS) - NU Grand Theft Auto VI'; " ^
  "$dlg.ShowNewFolderButton = $false; " ^
  "if ($dlg.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) { Write-Host 'Instalare anulata.' -ForegroundColor Yellow; exit 1 }; " ^
  "try { & '%~dp0scripts\install.ps1' -TargetDir $dlg.SelectedPath } catch { Write-Host ''; Write-Host ('EROARE: ' + $_.Exception.Message) -ForegroundColor Red; exit 1 }"

echo.
pause
