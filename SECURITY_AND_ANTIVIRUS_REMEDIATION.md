# Analiza detectiilor antivirus si status remediere (v1.30)

> Acest raport se refera doar la v1.30. Pentru versiunile ulterioare, folositi fisierele .sha256 publicate alaturi de fiecare versiune.

**Proiect analizat:** GTA6-RO `v1.30`  
**Data actualizarii:** 20 decembrie 2026  
**Tipul analizei:** inspectie statica a surselor, analiza binarelor PE (sectiuni, entropie, resurse, importuri), teste automate Rust (`7/7` + `5/5`) si scanare locala cu Microsoft Defender CLI (`MpCmdRun.exe -Scan -ScanType 3`).

## Concluzie executiva

Alertele raportate de unii utilizatori la versiunile anterioare (`<= v1.29`) aveau cauze tehnice euristice si de reputatie concrete: executabile **nesemnate digital**, entropie extrem de ridicata (`7.99`) cauzata de compresia LZMS in `.rdata`, lipsa totala a metadatelor PE (`VS_VERSION_INFO`), o pagina de memorie `PAGE_EXECUTE_READWRITE` persistenta in `src\hook.rs`, enumerarea implicita a tuturor discurilor fixe/USB la pornirea instalatorului si utilizarea `-ExecutionPolicy Bypass` in `INSTALEAZA.cmd`.

In **`v1.30`**, toate cauzele euristice controlabile din cod au fost remediate si verificate. Scanarea locala cu Microsoft Defender CLI pe `GTA6-RO-Setup.exe` si `winmm.dll` raporteaza **`0` amenintari**.

> **Nota importanta de transparenta:** remedierea euristicilor elimina semnalele false de tip *packed dropper / RWX / missing metadata / script bypass*, insa **nu poate elimina singura avertismentul SmartScreen („Unknown publisher”)** pe fisiere descarcate de pe internet cat timp binarele nu sunt semnate cu un certificat de incredere (OV/EV sau Microsoft Artifact Signing). Pentru o detectie concreta raportata de un utilizator, verificati intotdeauna hash-ul SHA-256 si trimiteti fisierul detectat la Microsoft WDSI / furnizorul antivirus. **Nu recomandam dezactivarea Defender, adaugarea de excluderi generale sau sfaturi oarbe de tip „Run anyway”.**

---

## Corectii implementate in v1.30 (Inainte vs. Dupa)

| Factor euristic / risc | Stare anterioara (`v1.29`) | Stare remediata (`v1.30`) | Fisier |
| :--- | :--- | :--- | :--- |
| **Entropie `.rdata` pe Setup EXE** | **`7.99 / 8.00`** (`12.5 MB` LZMS custom `G6RO1` + import `cabinet.dll`) — profil de dropper impachetat | **`5.12 / 8.00`** (stocare transparenta `FLAG_RAW` UTF-8 necompresat, zero `cabinet.dll`) | `installer/src/archive_fmt.rs` |
| **Metadate PE (`VS_VERSION_INFO`)** | Lipsa completa (`winmm.dll` `ResourceDir=0`; Setup fara `VS_VERSION_INFO`, manifest `1.18.0.0`) | **`VS_VERSION_INFO` complet** compilat cu `rc.exe` in ambele binare + `app.manifest` aliniat (`1.30.0.0`, `asInvoker`) | `build.rs`, `installer/build.rs`, `installer/app.manifest` |
| **Memorie RWX persistenta (W^X)** | `alloc_near` aloca pagina cu `PAGE_EXECUTE_READWRITE` permanent | Alocare initiala `PAGE_READWRITE` -> scriere stub -> `VirtualProtect(..., PAGE_EXECUTE_READ)` + `FlushInstructionCache` | `src/hook.rs`, `src/win32.rs` |
| **Auto-scanare agresiva la pornire** | Enumerare automata a tuturor discurilor fixe si USB (`DRIVE_FIXED \| DRIVE_REMOVABLE`) la startup | La pornire verifica doar locatii standard comunicate clar (`C:\Games`, `D:\Games`, `%USERPROFILE%\Games\|Desktop\|Downloads`, `%LOCALAPPDATA%\AmericasLauncher`); scanare discuri fixe doar la click explicit (`Scaneaza discuri`); zero scanare USB | `installer/src/ports.rs`, `installer/src/gui.rs`, `installer/src/main.rs` |
| **Mesaje de excludere antivirus in UI** | Mesaj popup care recomanda `Windows Security -> Exclusions` | Inlocuit cu verificare *Protection history*, comparare SHA-256 oficial si raportare fals pozitiv la Microsoft WDSI | `installer/src/gui.rs`, `installer/src/ports.rs` |
| **Politica PowerShell relaxata** | `INSTALEAZA.cmd` invoca `powershell -ExecutionPolicy Bypass` | Eliminat complet `-ExecutionPolicy Bypass`; lanseaza direct `GTA6-RO-Setup.exe` sau ruleaza `install.ps1` fara bypass | `INSTALEAZA.cmd` |
| **Pipeline semnare Authenticode** | Nesuportat in scriptul de impachetare | Suport optional `-SignCertThumbprint` + `-TimestampUrl` in ordinea corecta (DLL -> semnare -> Setup EXE -> semnare -> `signtool verify /pa /v` -> ZIP -> SHA-256) | `scripts/package_release.ps1` |

---

## Masuratori verificate pe artefactele v1.30

- **Teste automate Rust:** `gta6-ro` (`7 passed; 0 failed`), `gta6-ro-setup` (`5 passed; 0 failed`).
- **Microsoft Defender CLI (`MpCmdRun.exe -Scan -ScanType 3`):**
  - `dist\GTA6-RO-Setup.exe`: `found no threats` (`exit 0`)
  - `target\release\winmm.dll`: `found no threats` (`exit 0`)
- **Inspectie PE (`v1.30`):**
  - `winmm.dll` (`179.712` bytes): `ResourceDir Size = 976` (`VS_VERSION_INFO` prezent: `1.30.0.0`), `.text` `Entropy = 6.41`, `.rdata` `Entropy = 5.59`, `AuthenticodeSecDir = 0` (nesemnat pana la obtinerea certificatului).
  - `GTA6-RO-Setup.exe` (`27.773.440` bytes): `ResourceDir Size = 2160` (`VS_VERSION_INFO` + manifest `asInvoker` `1.30.0.0`), `.rdata` `Entropy = 5.12` (scazuta de la `7.99`), `AuthenticodeSecDir = 0` (nesemnat pana la obtinerea certificatului).
- **SHA-256 verificat (`v1.30`):**
  - `winmm.dll`: `62a293c6f8372d7cbec4b615779e095522a5d6d7c5f065454aba6887e3714c3f`
  - `GTA6-RO-Setup.exe`: `b744b9ebebece636961093a82135fa931e67345e572e7b7123124ad71d966592`
  - Pentru arhiva `GTA6-RO-v1.30.zip`, verificati fisierul `.sha256` si `SHA256SUMS.txt` publicate pe pagina oficiala a release-ului GitHub.

---

## Ce ramane specific arhitecturii unui mod offline (explicat transparent)

1. **Proxy DLL `winmm.dll` (pentru porturile fara plugin loader nativ):**
   - Pe **VODKA / VODKA-RDNA**, modulul se incarca nativ prin folderul oficial `mods\gta6_ro.dll`.
   - Pe **VIctory-Bogdy / Clancy / LarpCity / MiniXS / Darner**, care nu expun un plugin loader dedicat, se foloseste forwarding-ul standard `winmm.dll` (catre `%SystemRoot%\System32\winmm.dll`) pentru a intercepta `fwTextDatabase::FindInBank` exclusiv dupa verificarea stricta a bytes-ilor `game_scarlett_master.exe` v1.0.2.1.
   - Modul functioneaza **100% offline** (zero conexiuni de retea, zero persistenta in startup Windows, zero acces la credentiale). Instalatorul deschide linkurile GitHub/TikTok numai la apasarea explicita a butoanelor din interfata.
   - Deoarece modifica comportamentul procesului jocului in memorie, este destinat exclusiv utilizarii offline pe porturile PC compatibile si **nu trebuie folosit cu sisteme anti-cheat sau moduri online**.

---

## Pasi operationali ramasi (Semnare digitala & Microsoft WDSI)

### 1. Semnarea digitala a release-urilor (cand certificatul este disponibil)
Scriptul `scripts/package_release.ps1` suporta deja semnarea in ordinea corecta (DLL semnat -> incorporat in Setup -> Setup semnat -> `signtool verify /pa /v` -> ZIP -> regenerare SHA-256):

```powershell
.\scripts\package_release.ps1 `
  -Version "v1.30" `
  -SignCertThumbprint "<THUMBPRINT-CERTIFICAT>" `
  -TimestampUrl "<URL-TIMESTAMP-RFC3161>"
```

- Cheia privata se pastreaza exclusiv in HSM / token hardware sau serviciu gestionat (ex: Microsoft Artifact Signing) — niciodata in Git sau in arhive.

### 2. Procedura cand un utilizator raporteaza o alerta antivirus
1. Cereti **numele exact al detectiei**, produsul antivirus, fisierul blocat si screenshot din **Windows Security -> Protection history**.
2. Diferentiati:
   - **SmartScreen („Windows protected your PC” / editor necunoscut):** avertisment de reputatie pentru executabile nesemnate, nu clasificare malware.
   - **PUA / Euristica:** verificati hash-ul SHA-256 fata de release-ul oficial GitHub.
   - **Trojan / Stealer / Backdoor:** tratati cu precautie maxima pana la verificarea SHA-256 (asigurati-va ca fisierul provine din `github.com/Sharpyku/gta6-ro/releases`, nu dintr-o sursa modificata).
3. Daca hash-ul SHA-256 corespunde release-ului oficial, trimiteti **fisierul individual** (`GTA6-RO-Setup.exe` sau `winmm.dll`) la [Microsoft Security Intelligence file submission](https://www.microsoft.com/wdsi/filesubmission/) (selectand „Incorrectly detected as malware/malicious” sau „Incorrectly detected as PUA”), incluzand hash-ul, URL-ul release-ului si descrierea tehnica a modului open-source.

---

## Checklist de validare release

- [x] `VS_VERSION_INFO` prezent in `winmm.dll` si `GTA6-RO-Setup.exe` + manifest `asInvoker` sincronizat.
- [x] Entropia `.rdata` a `GTA6-RO-Setup.exe` redusa sub `5.5` (`5.12`, zero compresie opaca LZMS, zero `cabinet.dll`).
- [x] Trampoline-ul din `src/hook.rs` respecta W^X (`PAGE_READWRITE` -> `PAGE_EXECUTE_READ`), fara pagini RWX persistente.
- [x] Auto-scanarea la pornire inspecteaza doar locatii standard comunicate clar si nu scaneaza discuri USB.
- [x] Eliminat `-ExecutionPolicy Bypass` din `INSTALEAZA.cmd` si eliminate instructiunile de `Exclusions` din GUI/README.
- [x] DLL-ul verifica strict bytes-ii `game_scarlett_master.exe` v1.0.2.1 si refuza modulele necunoscute.
- [x] Scanare locala `MpCmdRun.exe`: `0` amenintari pe `GTA6-RO-Setup.exe` si `winmm.dll`.
- [ ] Semnare Authenticode cu certificat de incredere (OV/EV sau Microsoft Artifact Signing) + `signtool verify /pa /v` (in asteptarea obtinerii certificatului).
- [ ] Re-testare pe Windows curat cu definitii actualizate dupa semnarea digitala / raspunsul Microsoft WDSI.

## Referinte oficiale

- [Microsoft: Submit a file for malware analysis](https://www.microsoft.com/wdsi/filesubmission)
- [Microsoft Learn: SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool)
- [Microsoft Learn: Smart App Control](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview)
- [Microsoft Learn: criteriile malware/PUA si software necunoscut](https://learn.microsoft.com/en-us/defender-xdr/criteria)
- [Microsoft Learn: Artifact Signing in Azure](https://learn.microsoft.com/en-us/azure/artifact-signing/overview)
