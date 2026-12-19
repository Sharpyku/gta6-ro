@echo off
chcp 65001 >nul
title GTA VI in Romana (by @cipriansimi) - Instalare Automata
echo.
echo ============================================================
echo   GTA VI in Limba Romana - by Ciprian (TikTok: @cipriansimi)
echo ============================================================
echo.
echo ATENTIE: Alege folderul PORTULUI (ex: victory-bogdy, VODKA-RDNA, VODKA, clancy-larp, Larp sau MiniXS),
echo NU folderul cu fisierele originale ale jocului (Grand Theft Auto VI).
echo.

powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "Add-Type -AssemblyName System.Windows.Forms; " ^
  "$dlg = New-Object System.Windows.Forms.FolderBrowserDialog; " ^
  "$dlg.Description = 'Alege folderul PORTULUI (ex: victory-bogdy, VODKA-RDNA, VODKA, clancy-larp, Larp, MiniXS) - NU Grand Theft Auto VI'; " ^
  "$dlg.ShowNewFolderButton = $false; " ^
  "if ($dlg.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) { Write-Host 'Instalare anulata.' -ForegroundColor Yellow; exit 1 }; " ^
  "try { & '%~dp0scripts\install.ps1' -TargetDir $dlg.SelectedPath } catch { Write-Host ''; Write-Host ('EROARE: ' + $_.Exception.Message) -ForegroundColor Red; exit 1 }"

if errorlevel 1 (
  echo.
  pause
  exit /b 1
)

echo.
echo ============================================================
echo   GATA! INSTALARE REUSITA (100%%) — GTA VI este in Romana!
echo   Poti porni jocul normal. Salvarile nu au fost atinse.
echo   Live-uri, update-uri si suport pe TikTok: @cipriansimi
echo   https://www.tiktok.com/@cipriansimi
echo ============================================================
echo.
pause
choice /C TI /N /M "Apasa [T] pentru a deschide profilul TikTok @cipriansimi sau [I] pentru a inchide: "
if errorlevel 2 exit /b 0
if errorlevel 1 start "" "https://www.tiktok.com/@cipriansimi"
exit /b 0
