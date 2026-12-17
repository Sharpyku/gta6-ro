# GTA VI in Limba Romana (PC)

Traducere completa in limba romana pentru **Grand Theft Auto VI (PC)** — **572.131 de texte** (meniuri, harti, mesaje, misiuni, articole, subtitrari si replici), fara modificarea fisierelor originale ale jocului.

> **Live-uri GTA VI in Romana, update-uri noi si ajutor la instalare pe TikTok:**
> **[Urmareste @cipriansimi pe TikTok](https://www.tiktok.com/@cipriansimi)**

---

## Descarcare

> ### [DESCARCA ULTIMA VERSIUNE DE AICI (GTA6-RO.zip)](https://github.com/cipriansimion2584-cmyk/gta6-ro/releases/latest)
> *(Apasa pe linkul de mai sus, apoi descarca fisierul `GTA6-RO-v*.zip` din sectiunea **Assets**.)*

---

## Cum se instaleaza (3 pasi simpli)

1. **Dezarhiveaza** fisierul `GTA6-RO-v*.zip` descarcat (click dreapta pe el -> **Extract All...** / **Extrage tot**).
2. Intra in folderul extras si da **dublu click** pe **`INSTALEAZA.cmd`**.
   - *(Daca apare fereastra albastra **Windows protected your PC / SmartScreen**, apasa **More info** / **Mai multe informatii** -> **Run anyway** / **Ruleaza oricum**.)*
   - Se va deschide o fereastra simpla: alege cu mouse-ul **folderul PORTULUI / launcher-ului** si apasa **OK**:
     - **Alege corect:** `victory-bogdy`, `VODKA-RDNA`, `VODKA`, `clancy-larp`, `Larp` sau `MiniXS` *(folderul in care se afla `victory-amd.exe`, `vodka.exe`, `Clancy Launcher.exe`, `larp.exe` sau `MiniXS.exe`)*.
     - **NU alege:** folderul `Grand Theft Auto VI` cu fisierele brute ale jocului!
   - Installer-ul recunoaste singur varianta ta si copiaza automat fisierele corecte.
3. **Porneste jocul normal** — totul este deja in limba romana!

> **Ai deja o versiune mai veche instalata?** Pentru **actualizare (update)**, descarca noua arhiva si ruleaza din nou **`INSTALEAZA.cmd`** — fisierele de traducere se actualizeaza automat, fara sa iti atinga salvarile.
>
> **Folosesti VODKA sau VODKA-RDNA?** Daca pornesti din *VODKA Launcher*, intra o singura data in tab-ul **Mods** si verifica sa fie bifat **`gta6_ro.dll`**.

---

## Versiuni compatibile

| Varianta de joc | Recomandare & Status |
| :--- | :--- |
| **VIctory-Bogdy** *(v2.4+)* | **Recomandat #1** — cel mai stabil si fluid *(pachet gata de jucat cu RO inclus: **[gta6-victory-bogdy-ro](https://github.com/cipriansimion2584-cmyk/gta6-victory-bogdy-ro)**)* |
| **[VODKA](https://github.com/skuza-oss/vodka)** *(v0.7.7+)* | Testat si confirmat live |
| **[VODKA-RDNA](https://github.com/VGLALALA/vodka-rdna)** *(v1.4+)* | Testat si confirmat live |
| **[Clancy / LarpCity](https://github.com/ka1qux/clancy-larp)** *(v1.9.7+)* | Testat si confirmat live |
| **MiniXS 2.2** | Testat si confirmat live |

> **Vrei un pachet complet plug & play (fara configurare separata)?** Descarca **[VIctory Bogdy V2.4 + GTA VI in Romana](https://github.com/cipriansimion2584-cmyk/gta6-victory-bogdy-ro/releases/latest)**. Statisticile si progresul porturilor pot fi urmarite pe **[PortWatch VI](https://portwatch-vi.xyz/)**.

---

## Intrebari frecvente (FAQ)

- **Imi strica fisierele jocului sau scade FPS-ul?**
  Nu. Modul nu modifica niciun fisier `.exe` sau `.rpf`, ruleaza 100% offline si nu afecteaza performanta.
- **De ce nu au diacritice (ă, â, î, ș, ț) textele?**
  Fonturile jocului nu contin aceste caractere si ar afisa patratele goale (`[]`) in locul lor. Folosind `a, i, s, t`, textele se citesc curat in toate meniurile si subtitrarile.
- **Imi apar inca texte in engleza dupa instalare. Ce fac?**
  1. Verifica sa fi selectat folderul principal unde se afla `victory-amd.exe` / `vodka.exe` (nu un subfolder gol).
  2. La **VODKA / VODKA-RDNA**, verifica in **VODKA Launcher -> Mods** ca `gta6_ro.dll` este bifat.
  3. La **LarpCity**, dezactiveaza optiunea *MFG Unlocker* din meniul `F10`.
- **Cum sterg modul?**
  Sterge `winmm.dll` (sau `mods\gta6_ro.dll`) si folderul `tr_yama` din folderul jocului.

---

<details>
<summary><strong>Acoperire pe categorii (572.131 intrari)</strong></summary>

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

</details>

<details>
<summary><strong>Instalare manuala, partajare salvari si verificare log (pentru avansati)</strong></summary>

### Instalare manuala per port
- **VIctory-Bogdy:** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` si `tr_yama\` langa `victory-amd.exe` si `SDL3.dll`.
- **VODKA / VODKA-RDNA:** copiaza `VODKA_si_VODKA-RDNA\mods\gta6_ro.dll` si `tr_yama\` in `mods\`.
- **LarpCity / Clancy:** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` si `tr_yama\` in `bin\` (la Clancy) sau `Larp\bin\` (la LarpCity).
- **MiniXS 2.2:** copiaza `LarpCity_MiniXS_VictoryBogdy\winmm.dll` si `tr_yama\` langa `MiniXS.exe`.

### Instalare din PowerShell
```powershell
.\scripts\install.ps1 -TargetDir "D:\Games\victory-bogdy"
```

### Partajarea unei singure copii de `tr_yama\` si salvari intre porturi
- Cu installer-ul:
  ```powershell
  .\scripts\install.ps1 -Variant VODKA-RDNA -TargetDir "D:\Games\VODKA-RDNA" -JunctionSource "D:\Games\victory-bogdy\tr_yama"
  ```
- Sau prin variabila de mediu `GTA6_RO_DIR=D:\Calea\Catre\tr_yama`.
- Pentru a folosi aceleasi salvari intre porturi (dupa backup), leaga folderul `7952987A\saves` prin NTFS Junction:
  ```cmd
  mklink /J "D:\Games\VODKA\data\7952987A\saves" "D:\Games\Larp\data\7952987A\saves"
  mklink /J "D:\Games\VODKA-RDNA\data\7952987A\saves" "D:\Games\Larp\data\7952987A\saves"
  mklink /J "%LOCALAPPDATA%\VIctoryBogdy\data\7952987A\saves" "D:\Games\Larp\data\7952987A\saves"
  ```

### Verificare in log
Dupa prima pornire a jocului, deschide `tr_yama\tr_yama.log`. Instalarea e activa cand apar:
```text
[gta6-ro] hook installed | base=0x... size=0xb06d000 call_site=+0x3758453 trampoline=0x...
[gta6-ro] active | dir=...\tr_yama | enabled=true | safe_font=true | files=7 | entries=572131 | dump_en=false | dump_banks=false
[gta6-ro] first Romanian translation served (hash=6a1a3eea)
```

> **Versiune suportata a jocului:** `game_scarlett_master.exe` **v1.0.2.1** (Xbox Series). Loader-ul Rust este bazat pe [emretascii/gta6-tr-yama](https://github.com/emretascii/gta6-tr-yama) (licenta MIT) si nu include fisiere ale jocului.

</details>
