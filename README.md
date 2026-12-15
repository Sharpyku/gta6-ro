# GTA VI — Traducere in Limba Romana (Offline, fara diacritice)

Mod de localizare integrala in limba romana pentru **Grand Theft Auto VI (PC)**, conceput fara modificarea niciunui fisier al jocului (`.exe` sau `.rpf`).

- **Compatibilitate multi-port:**
  - **[VODKA](https://github.com/skuza-oss/vodka)** *(testat si confirmat live)*
  - **[VODKA-RDNA](https://github.com/VGLALALA/vodka-rdna)** *(testat si confirmat live pe AMD RDNA)*
  - **LarpCity** si **MiniXS 2.2** *(testat si confirmat live)*
  - **[VIctory-Bogdy](https://github.com/ByBogdy/victory-bogdy)** *(suport experimental via proxy `winmm.dll`)*
- **Acoperire:** **572.131 intrari** (`99,94%` din toate textele traductibile: meniuri, HUD, SMS-uri, tutoriale, articole, misiuni, social media, subtitrari story si dialoguri pietoni).
- **100% offline, zero impact FPS:** dictionarul `.tsv` este incarcat o singura data in memorie la pornirea jocului (`< 100 ms`).
- **Randare curata in fonturile standard EFIGS:** textele folosesc exclusiv setul ASCII romanesc (`a/i/s/t`) pentru a evita patratelele lipsa (`[]`) in UI si subtitrari.
- **Zero fisiere ale jocului distribuite:** repository-ul contine exclusiv codul sursa Rust al loader-ului (MIT, bazat pe [emretascii/gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama)), installer-ul si fisierele `.tsv` cu traducerea in romana (`HASH \t TEXT_RO`).

---

## Acoperire pe categorii

| Fisier (`tr_yama/`) | Intrari | Continut |
| :--- | :---: | :--- |
| `01_ui_prompts.tsv` | **23.952** | Meniu principal, setari, HUD, harta, sfaturi si bannere (`ELIMINAT` / `ARESTAT`) |
| `02_gameplay_messages.tsv` | **10.709** | Notificari, tutoriale, mesaje telefon (SMS), descrieri arme si vehicule |
| `03_world_articles.tsv` | **1.368** | Articole de stiri, site-uri din joc, note si documente |
| `04_missions_gameplay.tsv` | **8.134** | Obiectivele misiunilor, avertismente tactice si mini-jocuri |
| `05_world_items_social.tsv` | **34.374** | Postari social media, magazine, haine, vehicule si obiecte |
| `06_story_subtitles.tsv` | **249.710** | Subtitrarile campaniei principale si cutscene-uri |
| `07_ped_dialogue.tsv` | **243.884** | Replici pietoni, trafic, bande si dispecerat politie |
| **TOTAL** | **572.131** | **99,94% acoperire** *(restul sunt simboluri, numere si `@handles`)* |

> **Versiune suportata a jocului:** `game_scarlett_master.exe` **v1.0.2.1** (Xbox Series). Daca executabilul are o semnatura diferita, mod-ul se dezactiveaza automat fara crash.

---

## Instalare rapida (Recomandat)

1. Descarca ultima arhiva `GTA6-RO-v*.zip` din sectiunea **Releases** si extrage-o intr-un folder temporar.
2. Deschide PowerShell in folderul extras si ruleaza scriptul de instalare automata:

```powershell
# Detecteaza automat portul (VODKA, VODKA-RDNA, LarpCity, MiniXS sau VIctory-Bogdy):
.\scripts\install.ps1 -TargetDir "D:\Games\VODKA-RDNA"
```

Sau specifica explicit varianta dorita:

```powershell
# Pentru VODKA (skuza-oss/vodka):
.\scripts\install.ps1 -Variant VODKA -TargetDir "D:\Games\VODKA"

# Pentru VODKA-RDNA (VGLALALA/vodka-rdna):
.\scripts\install.ps1 -Variant VODKA-RDNA -TargetDir "D:\Games\VODKA-RDNA"

# Pentru VIctory-Bogdy (ByBogdy/victory-bogdy - Experimental):
.\scripts\install.ps1 -Variant VictoryBogdy -TargetDir "D:\Games\VIctory-Bogdy"
```

Daca rulezi `.\scripts\install.ps1` fara parametri (dublu click / terminal), scriptul iti va cere calea folderului si va instala automat fisierele corecte.

---

## Instalare manuala pe fiecare varianta

### 1. VODKA (`skuza-oss/vodka`)

VODKA incarca automat modurile `.dll` din folderul **`mods\`** aflat langa `vodka.exe`:

1. Copiaza **`gta6_ro.dll`** (din `VODKA_si_VODKA-RDNA\mods\`) si folderul **`tr_yama\`** in **`VODKA\mods\`**:

```text
VODKA/
├── vodka.exe
├── vodka-launcher.exe
└── mods/
    ├── gta6_ro.dll          <-- copiaza aici
    └── tr_yama/             <-- copiaza aici
        ├── tr_yama.ini
        ├── 01_ui_prompts.tsv
        ├── ...
        └── 07_ped_dialogue.tsv
```

2. Deschide **VODKA Launcher** → tab-ul **Mods** si asigura-te ca `gta6_ro.dll` este bifat (activ).
3. Porneste jocul cu **Play**.

---

### 2. VODKA-RDNA (`VGLALALA/vodka-rdna`)

VODKA-RDNA foloseste exact acelasi loader nativ `mods\` ca VODKA:

1. Copiaza **`gta6_ro.dll`** (din `VODKA_si_VODKA-RDNA\mods\`) si folderul **`tr_yama\`** in **`VODKA-RDNA\mods\`**:

```text
VODKA-RDNA/
├── vodka.exe
├── vodka-launcher.exe
└── mods/
    ├── gta6_ro.dll          <-- copiaza aici
    └── tr_yama/             <-- copiaza aici
```

2. Verifica in **VODKA Launcher** → **Mods** ca `gta6_ro.dll` este activ (sau porneste direct prin `play.ps1` / executabilul portabil).

---

### 3. VIctory-Bogdy (`ByBogdy/victory-bogdy`) — *Suport Experimental*

Spre deosebire de VODKA si LarpCity, runtime-ul VIctory-Bogdy nu foloseste loader-ul Larp `mods\`, ci ruleaza prin `victory-amd.exe` / `victory.exe` impreuna cu `SDL3.dll` (care incarca nativ `winmm.dll`):

1. Copiaza **`winmm.dll`** (din `LarpCity_MiniXS_VictoryBogdy\`) si folderul **`tr_yama\`** in folderul principal langa **`victory-amd.exe`** si **`SDL3.dll`**:

```text
VIctory-Bogdy/
├── victory-amd.exe
├── SDL3.dll
├── PLAY.cmd
├── winmm.dll                <-- copiaza aici
└── tr_yama/                 <-- copiaza aici
```

2. Porneste jocul prin launcher sau `PLAY.cmd` si verifica aparitia fisierului `tr_yama\tr_yama.log`.
> **Nota:** Aceasta metoda pentru VIctory-Bogdy este marcata ca **experimentala**; raportati in **Issues** daca intalniti particularitati pe o anumita versiune a launcher-ului Bogdy.

---

### 4. LarpCity (`Larp`) & MiniXS 2.2

- **LarpCity:** copiaza `winmm.dll` (din `LarpCity_MiniXS_VictoryBogdy\`) si `tr_yama\` in **`Larp\bin\`**, langa `larp.exe` *(tine dezactivat MFG Unlocker din `F10` cand folosesti `winmm.dll` in `Larp\bin\`)*.
- **MiniXS 2.2:** copiaza `winmm.dll` si `tr_yama\` langa **`MiniXS.exe`**.

---

## Folosirea unei singure copii de traduceri si salvari intre porturi

Daca ai instalate mai multe variante (de exemplu **VODKA**, **VODKA-RDNA** si **LarpCity**), nu este nevoie sa dublezi cei ~28 MB de traduceri si nici sa pierzi salvarile:

### Partajare folder `tr_yama\` (fara dublare)

- **Cu installer-ul:**
  ```powershell
  .\scripts\install.ps1 -Variant VODKA-RDNA -TargetDir "D:\Games\VODKA-RDNA" -JunctionSource "D:\Games\VODKA\mods\tr_yama"
  ```
- **Sau prin variabila de mediu `GTA6_RO_DIR`:**
  Daca setezi variabila `GTA6_RO_DIR=D:\Calea\Catre\tr_yama`, DLL-ul (`gta6_ro.dll` sau `winmm.dll`) va incarca traducerile direct de acolo in orice port.

### Sfat rapid pentru partajarea salvarilor (VODKA ↔ VODKA-RDNA ↔ LarpCity)

Poti folosi acelasi folder de salvari (`data\`) intre variante fie setand **`LARP_DATA_DIR`** catre folderul principal de salvari (de exemplu `Larp\bin\data`), fie legand cu NTFS Junction in Command Prompt (dupa ce faci o copie de siguranta):

```cmd
mklink /J "D:\Games\VODKA\data" "D:\Games\Larp\bin\data"
mklink /J "D:\Games\VODKA-RDNA\data" "D:\Games\Larp\bin\data"
```

---

## Verificare functionare

Dupa prima pornire a jocului, deschide fisierul `tr_yama\tr_yama.log`. Instalarea este confirmata daca apar linii similare cu:

```text
[gta6-ro] hook installed | base=0x... size=0xb06d000 call_site=+0x3758453 trampoline=0x...
[gta6-ro] active | dir=...\tr_yama | enabled=true | safe_font=true | files=7 | entries=572131 | dump_en=false | dump_banks=false
[gta6-ro] first Romanian translation served (hash=6a1a3eea)
```

---

## Configurare (`tr_yama/tr_yama.ini`)

Poti configura mod-ul si din `tr_yama.ini` (sau `gta6_ro.ini`):

| Setare | Valoare implicita | Descriere |
| :--- | :---: | :--- |
| `enabled` | `1` | Activeaza (`1`) sau dezactiveaza (`0`) traducerea fara a sterge fisierele. |
| `safe_font` | `1` | Mentine maparea sigura pentru fonturile EFIGS ale jocului. |
| `dump_banks` | `0` | Dezactivat implicit. |
| `dump_en` | `0` | Dezactivat implicit pentru a evita scrieri inutile pe disk in joc. |
| `log` | `1` | Scrie starea incarcarii in `tr_yama/tr_yama.log`. |

---

## Dezinstalare

Nu este modificat niciun fisier original al jocului. Poti dezinstala curat prin script:

```powershell
.\scripts\install.ps1 -TargetDir "D:\Games\VODKA-RDNA" -Uninstall
```

Sau manual stergand doar fisierele mod-ului:
- **VODKA / VODKA-RDNA:** `mods\gta6_ro.dll` si `mods\tr_yama\`
- **VIctory-Bogdy:** `winmm.dll` si `tr_yama\` de langa `victory-amd.exe`
- **LarpCity / MiniXS:** `winmm.dll` si `tr_yama\`

---

## Compilare din sursa si impachetare Release

Proiectul nu are dependinte externe Cargo (`Cargo.toml`). Ai nevoie doar de Rust (`x86_64-pc-windows-msvc`):

```powershell
cargo test --release
cargo build --release
```

DLL-ul rezultat este in `target\release\winmm.dll` (acelasi binar se foloseste redenumit ca `gta6_ro.dll` in `VODKA\mods\` si `VODKA-RDNA\mods\`).

Pentru a genera arhiva de distributie `dist\GTA6-RO-v1.1.zip` cu `SHA256SUMS.txt`:

```powershell
.\scripts\package_release.ps1 -Version "v1.1"
```

### Nota Windows Defender

Proxy-urile `winmm.dll` / modurile `.dll` care instaleaza un hook in memorie pot declansa uneori o alerta euristica (fals pozitiv) in Windows Defender. Codul sursa integral este public in `src/` pentru verificare si compilare locala. Daca Defender pune DLL-ul in carantina, adauga o exceptie punctuala doar pentru `winmm.dll` / `gta6_ro.dll`.

---

## Credite si Licenta

- Arhitectura proxy `winmm.dll` si hook-ul `fwTextDatabase::FindInBank`: [emretascii/gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama) (**MIT License**).
- Localizarea integrala in limba romana, validarile de integritate RAGE, installer-ul multi-varianta si pachetul de distributie: contributori **gta6-ro** (**MIT License**).
