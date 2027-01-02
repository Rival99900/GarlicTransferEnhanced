<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Descărcați salvările de pe PS5 pe PC și trimiteți-le înapoi, fără jailbreak.**

[![Total downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?style=for-the-badge&label=downloads&logo=github&color=2ea44f)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)
[![Latest release downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?style=for-the-badge&label=latest%20release&logo=github&color=0a84ff)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?style=for-the-badge&label=version&color=8a5cf6)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)

[![Windows](https://img.shields.io/badge/Windows-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-000000?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-FCC624?style=flat-square&logo=linux&logoColor=black)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Android](https://img.shields.io/badge/Android-3DDC84?style=flat-square&logo=android&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![iOS](https://img.shields.io/badge/iOS%20%2F%20iPadOS-007AFF?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square)](../LICENSE)
[![Based on GarlicTransfer](https://img.shields.io/badge/based%20on-GarlicTransfer%200.4.38-8a5cf6?style=flat-square)](https://github.com/earthonion/GarlicTransfer)

[![Support me on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/rival960)

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | **Română** | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Traducere a [README-ului în engleză](../README.md); în caz de diferențe, versiunea în engleză este cea valabilă.*

GarlicTransfer Enhanced este un fork al [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
creat de earthonion. Comunică cu PS5 prin protocolul Data Transfer al Sony pentru a
descărca containerele salvărilor pe un PC, a le edita și a le trimite înapoi pe o
consolă cu cel mai nou firmware. Cheile PPR vin de la workerii voluntari
GarlicSaves sau de la propria dumneavoastră PS5 cu jailbreak.

> [!NOTE]
> **PS5 trebuie să aibă cel mai nou firmware.** Nu folosiți cu acest instrument un
> DNS care blochează serverele Sony (aceeași notă ca la GarlicTransfer).

> [!IMPORTANT]
> Este un software de cercetare. **Faceți o copie de rezervă a salvărilor înainte
> de încărcare.** O încărcare poate suprascrie sau șterge date de pe consolă, iar
> procedura vă cere să ștergeți mai întâi salvările originale. Pagina **Ajutor**
> din aplicație explică de ce.

> [!NOTE]
> GarlicTransfer Enhanced se instalează alături de GarlicTransfer oficial. La prima
> pornire copiază setările GarlicTransfer, numele de conturi salvate și asocierile
> PS5. Salvările ajung în `Documents/GarlicTransferEnhanced`; pagina Bibliotecă
> propune copierea salvărilor din `Documents/GarlicTransfer` (originalele rămân).
> Autorizați noua instalare o singură dată în **Setări → Oracle**.

<p align="center">
  <img src="../docs/images/console-classic.webp" alt="Console page: PS5 list with names, pairing and the Getting started checklist (Garlic Classic skin)" width="49%">
  <img src="../docs/images/upload-classic.webp" alt="Upload page: saves grouped by account, Refresh users, external save with PS5 or PS4 game ID" width="49%">
</p>
<p align="center">
  <img src="../docs/images/help-classic.webp" alt="Help page with search and questions grouped by topic" width="49%">
  <img src="../docs/images/console-chill-onion.webp" alt="Console page with the Chill Onion skin" width="49%">
</p>
<p align="center">
  <img src="../docs/images/save-editor-items.webp" alt="Save Editor" width="49%">
  <img src="../docs/images/guided-save.webp" alt="Guided Save" width="49%">
</p>

## Ce adaugă Enhanced

Comparativ cu GarlicTransfer 0.4.38. Versiunile Enhanced urmează numerotarea
GarlicTransfer și rămân peste cea mai nouă versiune a lui, de aceea prima este
**0.4.30**.

- **Gândit pentru începători**
  - Garlic Classic este tema implicită.
  - O listă „Primii pași” pe pagina Consolă, pași „Cum funcționează” pe paginile
    Descărcare și Încărcare și o pagină **Ajutor** cu căutare (primul transfer,
    siguranță, GarlicSaves, OFW și JB, salvări PS4, Account ID, mesaje frecvente)
    plus un formular **Raportați o problemă** care exportă un raport de eroare fără
    date personale.
  - Un asistent pe pagina Încărcare pentru înlocuirea unei salvări aflate deja pe
    PS5 (păstrați o copie, ștergeți-o pe PS5, încărcați).
  - Un jurnal de activitate lizibil și colorat: fiecare pas al transferului în
    cuvinte simple (lista salvărilor primită, gata de descărcare, salvări trimise,
    PS5 închide Data Transfer), o frază clară pentru erorile frecvente, liniile
    protocolului doar cu „Afișați detaliile tehnice”.
  - Confirmări într-o fereastră proprie a aplicației, în culorile temei, în locul
    casetelor de mesaj Windows.
  - Interfața în 25 de limbi.
- **Salvările își păstrează data**: o salvare trimisă pe PS5 își arată data reală,
  nu 01.01.1970, iar o descărcare păstrează pe fișier data de pe PS5.
- **Salvări externe PS4 cu cheia lor**: **Adăugați o salvare externă…** ia salvarea
  și `.bin`-ul ei împreună și adaugă singur `.bin`-ul de lângă salvarea aleasă,
  inclusiv la tragere.
- **Asociere care așteaptă coada**: **Setări → Asocierea așteaptă până la** 5–30
  de minute, pe PC, Android și iOS; o coadă GarlicSaves lungă nu o mai întrerupe.
- **Trimiteți pe rând**: fiecare salvare este un transfer separat, una eșuată nu le
  oprește pe următoarele, iar Istoricul grupează coada.
- **Comparați cu Biblioteca** după Răsfoire (doar pe PS5, doar pe acest PC, pe
  ambele) cu **Descărcați ce lipsește**; filtre ale Bibliotecii (PS5 / PS4,
  dimensiune) și sortare; steaua și nota unei salvări în lista Bibliotecii și în
  Istoric.
- **Modul tester** în Ajutor pentru cei care testează versiuni noi (vedeți
  [fișa testerului](../tests/TESTING-COMMUNITY.md)); pe un Chromebook, aplicația
  explică faptul că PS5 nu poate ajunge la aplicațiile Linux și oferă link către
  aplicația Android.
- **Coada gratuită GarlicSaves în direct**: un rând pe paginile Descărcare,
  Încărcare și Ajutor arată dacă coada gratuită este închisă, deschisă sau
  plină și când se redeschide o coadă plină; cardurile devin verzi la
  redeschidere. Cât timp este închisă, transferurile se opresc imediat cu un
  mesaj clar (membrii Priority Queue continuă). **Setări → Oracle →
  Configurați un PS5 cu jailbreak…** trimite helperul pe un PS5 cu jailbreak,
  îi testează cheile și serviciile de salvări, apoi comută aplicația pe el.
- **PS5 nu este găsită?** Ajutorul verifică în cinci pași (aceeași rețea ca PS5,
  firewall, porturi libere, IPv6 link-local, VPN), fiecare verde, portocaliu sau
  roșu cu acțiunea sa, precum și PS5 la adresa ei; în Windows, **Reparați
  rețeaua** corectează cauzele obișnuite (un Anulare în fereastra Windows
  Firewall, o rețea publică, reguli vechi ale versiunilor portabile) cu o singură
  aprobare de administrator. Când routerul aruncă căutările din toată rețeaua,
  aplicația întreabă fiecare adresă din rețea. Vedeți
  [docs/network-setup.md](../docs/network-setup.md).
- **Erori care spun ce trebuie făcut**: un titlu simplu și pașii, în limba
  interfeței, plus un răspuns în Ajutor pentru erorile obișnuite; **Un cod pe
  ecranul PS5?** explică un cod PS5 tastat în Ajutor, cu un link către
  [căutarea de erori GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Jurnalul de activitate se salvează și pe disc, câte un fișier pe pornire, iar un
  crash este raportat la pornirea următoare.
- **Actualizările se instalează singure** (setup Windows, exe portabil Windows,
  AppImage / .deb Linux, macOS): aplicația descarcă noua versiune, verifică suma de control, o
  instalează și repornește.
- **Urmărește PS5**: după fiecare transfer și la fiecare 30 de secunde în repaus,
  aplicația verifică dacă PS5 aleasă încă răspunde, așa că asocierea funcționează
  din nou imediat după repornirea PS5.
- **Pornește mai repede și ocupă mai puțin**: din 0.6.0 aplicația este făcută
  cu Tauri, Rust și TypeScript în loc de Electron. Exe-ul portabil pentru
  Windows a scăzut de la 113 MB la 26 MB.
- **Gata cu încărcările blocate**: după ce salvările sunt trimise, o PS5 care
  închide Data Transfer încheie încărcarea în loc să blocheze aplicația cu
  „another transfer is already running”. Consola emulată de aplicație în timpul
  unui transfer nu mai apare ca a doua PS5.
- **Copii de rezervă și trimiteri mai rapide**: **Copie de rezervă pentru toate
  salvările** dintr-un clic și trageți un fișier de salvare, un folder sau un ZIP
  pe pagina Încărcare, chiar înainte de Pregătiți încărcarea. Orice nume de fișier
  trimis de PS5 este păstrat (Phasmophobia, „.txt”, „.json”…), nu doar câteva
  sufixe cunoscute. Salvările externe acceptă un ID de joc PS5 (PPSA) sau PS4
  (CUSA) și își arată fișierele și dimensiunea; un ZIP de salvare își poate ține
  fișierele într-un folder. Revenirea la Descărcare în timp ce se pregătește o
  încărcare lasă lista salvărilor deschisă.
- **O listă de încărcare logică**: salvări grupate pe utilizator PS5, salvările din
  Bibliotecă ale altui cont sub numele acelui cont, iar **Reîmprospătați
  utilizatorii** citește un utilizator abia adăugat pe PS5.
- **Istoric** al fiecărei descărcări și încărcări (PS5, utilizator, salvări, oră,
  motivul unui eșec) cu **Descărcați / Trimiteți din nou aceste salvări**.
- **PS5-ul dumneavoastră, numele dumneavoastră**: un nume și o culoare pentru
  fiecare PS5 și **starea GarlicSaves** (joburi în așteptare în coada
  dumneavoastră, workeri online) în bara laterală, cu un panou complet de
  statistici la un clic distanță, reîmprospătat la fiecare 5 secunde: coada
  gratuită (joburi în așteptare față de limita de 500, în roșu când e plină sau
  închisă) sau, cu Priority Queue, joburile dumneavoastră prioritare, plus toate
  cifrele GarlicSaves. Bara laterală și panoul arată aceeași coadă.
- **Erori PS5 explicate**: când PS5 încheie un transfer cu o eroare, jurnalul și o
  fereastră arată codul (de exemplu NW-102264), ce înseamnă și ce trebuie făcut.
  Încărcarea unei salvări resemnate pentru alt cont cere mai întâi confirmare.
- **Setări pe alt PC** (export și import, niciodată cheia GarlicSaves sau
  asocierile), orice **Account ID adăugat manual**, comenzi rapide de la tastatură
  și un jurnal cu căutare și filtre.
- **Bibliotecă pe orice unitate**: o Bibliotecă pe o unitate FAT32 sau exFAT (stick
  USB, card SD) funcționează; salvările sunt copiate acolo unde unitatea nu poate
  lega fișiere.
- **Corecturi trimise în upstream**
  - „Remember PS5 pairing”: o asociere refuzată de PS5 este pusă deoparte și
    aplicația se asociază din nou, în loc să eșueze la fiecare pornire cu
    „download backend exited with status 1”
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), în GarlicTransfer 0.4.23).
  - Încărcarea nu mai eșuează cu „save manifest for entry … contains no files”
    când PS5 și-a renumerotat salvările după descărcarea dumneavoastră
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), din [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Versiunile pentru macOS includ propriul Python, iar autorizarea unei instalări
    funcționează chiar dacă browserul nu se poate deschide
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue GarlicSaves în Setări**: vedeți dacă contul are prioritate,
  planul, zilele rămase, data de final și reînnoirea și luați, reînnoiți,
  gestionați sau anulați abonamentul într-o fereastră a aplicației, ca în cardul
  de susținător din aplicația pentru iPhone.
- **Erori clare ale oracolului de chei**: când GarlicWorker de pe un PS5 cu
  jailbreak nu trimite chei („0/40 bytes”), aplicația numește oracolul de chei și
  recomandă verificarea lui sau reactivarea **Folosiți oracolul la distanță**;
  Setări → Oracle spune de unde vin cheile când este dezactivat.
- **Android**: o singură cheie de semnare pentru toate versiunile (actualizările se
  instalează peste începând cu 0.5.0), propriul ID de aplicație lângă cel din
  upstream, **Copie de rezervă pentru tot** într-un ZIP și înapoi, descărcări care
  continuă cu ecranul stins și un APK de 1,4 MB.
- **Android**: pasul cu butonul de pornire funcționează pe firmware-ul PS5 14.40 și
  mai nou, iar **Detaliile tehnice** din jurnalul sesiunii (cu **Copiați jurnalul**)
  arată unde se oprește un transfer.
- **Android pentru începători**: o pagină **Ajutor** explică fiecare pas cu capturi
  de ecran marcate; pe un telefon cu root, **Acordați root** deschide cererea
  Magisk, KernelSU sau APatch de care are nevoie încărcarea; consolele PS5 sunt
  găsite chiar și dintr-o mașină virtuală Android (PS5 memorate, apoi fiecare
  adresă din rețea).
- **Încărcare prin IPv4** pe un PS5 cu hardware ID 3 al cărui adaptor de rețea nu
  are IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Joburi GarlicSaves mai stabile**: un server ocupat sau inaccesibil pentru scurt
  timp nu mai încheie sesiunea Data Transfer. Cererile sunt reîncercate cu limită de
  timp, iar paginile de eroare HTML sunt reduse la un singur rând lizibil.
- **Rulează alături de aplicația oficială** cu folder de date, programe de
  instalare și canal de actualizare proprii; importă setările o singură dată și nu
  propune niciodată o versiune din upstream drept „actualizare”.
- **Card de susținere în Setări** cu paginile Ko-fi ale oamenilor din spatele
  proiectului.
- **Diagnostic**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) compară două descărcări
  ale aceleiași salvări, acum cu structura actuală `Saves/` + `Transfer-Metadata/`.
- **Versiune nativă pentru iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) și versiunea Android, alături
  de aplicația desktop.
- **Pentru dezvoltatori**: `npm run verify` (verificarea sintaxei, ESLint,
  verificarea variabilelor globale partajate ale rendererului, teste Node, Python
  și ale workerului nativ), un [ghid de arhitectură](../docs/ARCHITECTURE.md) și un
  [jurnal al modificărilor](../CHANGELOG.md).

## Funcții

- Găsirea consolelor PS5 din rețea sau introducerea manuală a unei adrese IP.
- Asocierea unei PS5 o singură dată, apoi răsfoirea salvărilor ei din ecranul
  principal.
- Descărcarea uneia sau a mai multor salvări; sesiunea poate rămâne deschisă.
- Încărcarea mai multor salvări deodată la utilizatorul ales.
- Bibliotecă locală cu căutare, import, export și export ZIP decriptat.
- Editor de salvări: decriptare, editarea fișierelor, criptare, resemnare pentru
  alt cont, ReRegion.
- **Copii în cloud** (PC, Android, iOS): membrii GarlicSaves Priority Queue au 25 GB pentru
  salvările criptate online, fără PlayStation Plus. Fișierele ajung la
  GarlicSaves, niciodată la Sony.
- **Alegerea salvărilor**: pe pagina Descărcare, „Alege salvările…” arată
  salvările unui joc și le descarcă doar pe cele dorite. **Ghiduri animate**
  arată ce ai de făcut pe PS5, iar **bara de progres** de sus (și pe Android și
  iOS) urmărește fiecare pas.
- Pagina **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (salvări PS4 și PS5). Atribute,
  toate obiectele cu o imagine 3D, depozit, bossi, abilități și modificări
  rapide: mod zeu, muniție infinită, ce cere un trofeu. Fiecare modificare
  apare într-o listă și poate fi anulată înainte de scriere. Pe baza
  editoarelor lui [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) și
  [@alfizari](https://github.com/alfizari); celelalte sunt ale noastre, vezi
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: mașinile din garaj în 3D (adăugare, piese, finisaj, număr) și
    înfățișarea altor personaje. **God of War**: rune cu statistici editabile.
    **Bloodborne**: geme de sânge, Gem Forge, potire.
  - **GTA V**: bani, arme, haine, 809 vehicule (și din GTA Online) cu vopsea
    și piese, misiuni, Strangers and Freaks, Director Mode.
  - Salvările din Bibliotecă sunt grupate după cont și slot, cu numele
    utilizatorului PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Aceasta este o versiune modificată, nu cea oficială: autorul ei nu o face, nu o verifică și nu oferă asistență pentru ea.
- Pagina **Salvare ghidată**: înlocuiește o salvare de pe PS5 cu una din
  comunitate (Save DB de la GarlicSaves) sau cu a ta, după o copie a
  originalului. Cu un worker local (un PS5 cu jailbreak), totul rămâne în
  rețeaua ta, fără cont GarlicSaves; doar căutarea salvărilor comunității
  contactează GarlicSaves, și numai când o ceri.
- Teme (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) și
  suplimente ale comunității, vedeți [SKINS.md](../docs/SKINS.md).
- Interfață în 25 de limbi: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil și Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 și 繁體中文.
- Numele jocurilor PS4/PS5 offline datorită
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: o listă doar în citire a obiectelor din cutia, gențile și
  echipamentele fiecărui vânător, când deschideți `data001Slot.bin` în editorul de
  salvări ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), fără
  asistentul Ollama).

## Descărcare

Luați cea mai nouă versiune de pe [pagina de versiuni](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Sistem | Fișier |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (instalare) sau `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (fără instalare, rulați-l din orice folder; prima pornire a unei versiuni o dezarhivează o dată, următoarele sunt imediate) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (încărcarea necesită root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, semnat ad hoc: instalați-l cu SideStore, AltStore, Sideloadly sau iloader) |

Aplicația iOS este construită din [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (înainte jxz4y) a început-o și a încetat să lucreze la ea în decembrie 2026: este întreținută aici de la versiunea 0.6.4 ([ghidul celui care o întreține](../ios/MAINTAINER_GUIDE.md)). Are același număr de versiune ca celelalte aplicații și își găsește actualizările în lansările acestui depozit. Angel Garlic și Enhanced Garlic sunt disponibile ca pictograme alternative.

> **Ai versiunea 0.6.3 sau una mai veche?** Instalează o dată 0.6.4 peste ea: aplicația căuta actualizări într-un depozit care nu mai există. Salvările și setările rămân.

Pentru a primi actualizările pe iPhone, deschideți pe iPhone unul dintre aceste
butoane ca să adăugați sursa în aplicația de semnare:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL-ul sursei de copiat manual</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Dacă vechea sursă a lui jxz4y este încă în aplicația de semnare, eliminați-o: nu mai răspunde, iar o aplicație de semnare poate refuza o a doua sursă pentru aceeași aplicație.
- AltStore PAL nu este acceptat; folosiți AltStore Classic sau SideStore.
- Sideloadly și iloader instalează în schimb IPA-ul din versiune (fără sursă).

</details>

Setup-ul Windows, exe-ul portabil și AppImage / `.deb` / macOS se actualizează singure din mesajul
afișat la pornire sau din **Verificați actualizările** de jos din Setări.

Aveți nevoie de un PS5 și un PC în aceeași rețea locală și fie de un cont
GarlicSaves, fie de un PS5 cu jailbreak pentru oracolul local.

> **GarlicSaves**: Coada gratuită are loc pentru 500 de sarcini în așteptare,
> împărțite între toți. Când se umple, se închide o vreme, apoi se redeschide
> singură. Sarcinile prioritare folosesc o coadă separată. Asocierea și
> transferurile folosesc chei PPR: deocamdată, 15 sunt gratuite la fiecare 12
> ore. Pagina Account din GarlicSaves arată ce a rămas. Cloudul este inclus în
> planul lunar cu reînnoire și în planurile de 65 de zile, 4 luni și 1 an.
> [Priority Queue](https://garlicsaves.com/donate/priority).

## Pornire rapidă

Lista **Primii pași** de pe pagina Consolă vă ghidează prin acești pași și îl face
verde pe fiecare după ce îl terminați:

1. În **Setări → Oracle**, faceți clic pe **Autorizați această instalare** și
   aprobați-o cu contul [GarlicSaves](https://garlicsaves.com/register).
2. Pe pagina **Consolă**, faceți clic pe **Găsiți PlayStation**, alegeți consola
   și asociați-o.
3. Folosiți **Descărcare** pentru a copia salvări pe PC și **Încărcare** pentru a
   le trimite înapoi. Pentru a înlocui o salvare aflată deja pe PS5, folosiți
   **Înlocuiți o salvare aflată deja pe PS5-ul meu** pe pagina Încărcare.

**Pe Android**, atingeți **?** din partea de sus (sau **Sunteți nou? Vedeți cum
funcționează** pe pagina Descoperiți): pagina Ajutor parcurge fiecare pas cu
capturi de ecran marcate. Descărcarea funcționează fără root; încărcarea necesită
root, iar **Acordați root** pe pagina Încărcare deschide cererea de root (Magisk,
KernelSU sau APatch). Într-o mașină virtuală Android, introduceți adresa IP a
PS5 dacă căutarea nu găsește nimic.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Ghidul utilizatorului](../docs/USER-GUIDE.md) acoperă fiecare pas, Account ID și
opțiunile de asociere, încărcările, biblioteca locală și depanarea.

<details>
<summary><b>Jurnal de activitate</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Coada gratuită GarlicSaves în direct</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Setări: Priority Queue GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Setări → Oracle: configurarea unui PS5 cu jailbreak</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Statistici GarlicSaves (la fiecare 5 secunde)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Setări: susțineți proiectul</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Compilare din sursă

Cerințe: Rust, Node.js 22+ (recomandat 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Comandă | Rol |
| --- | --- |
| `npm run verify` | Tot ce urmează, ca în CI. |
| `npm run lint` | ESLint și verificarea variabilelor globale partajate ale rendererului. |
| `npm test` | Teste Node, PowerShell (dacă e instalat), Python și ale workerului nativ. |
| `npm run preview` | Interfața într-un browser la http://127.0.0.1:4173/ cu console și salvări simulate (`?language=ro`, `&page=settings`, `&skin=cmp`; alt port: `npm run preview -- 4174`). Nu se conectează niciodată la un PS5 și nu scrie `config.ini`. |
| `npm run dist` / `dist:portable` | Programe de instalare (vedeți [build/windows/build.bat](../build/windows/build.bat) pentru Python-ul Windows inclus). |

Pe Linux, încărcările deschid porturile 1004–1006 prin `pkexec` (PolicyKit); nu
rulați toată aplicația ca root.

Structura proiectului:

| Folder | Conținut |
| --- | --- |
| `src-tauri/`, `src/` | Aplicația desktop; `src/enhanced/` conține tot ce adaugă GarlicTransfer Enhanced |
| `poc/` | Backend Python (protocolul Data Transfer, bibliotecă, editor de salvări) |
| `android/`, `ios/` | Versiuni mobile |
| `build/` | Resurse de împachetare (pictograme, Linux, macOS, `build/windows/`) |
| `scripts/` | Verificări, unelte de traducere, rulare de teste |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Teste; `tests/TESTING-COMMUNITY.md` este fișa pentru testeri |
| `readme/` | Acest README în celelalte 24 de limbi ale aplicației |
| `examples/` | Exemple și șablon de teme |
| `docs/` | Ghidul utilizatorului, arhitectură, formatul temelor, rapoarte |

Setările, datele de autentificare GarlicSaves, salvările și jurnalele
(`config.ini`, `dt_downloads/`, `*.log`) sunt ignorate de Git, deci nu ajung
niciodată într-un commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) explică modul în care colaborează
aplicația Tauri, backendul Python și oracolele și cum se îmbină versiunile noi
ale GarlicTransfer.

## Susțineți proiectul

GarlicTransfer Enhanced este gratuit. Dacă v-a salvat progresul, îi puteți susține
pe oamenii care îl fac posibil:

| Cine | Ce face | Susținere |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves și găzduirea lui | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Coada workerilor voluntari | [Priority Queue](https://garlicsaves.com/donate/priority) (joburi mai rapide; în aplicație: Setări → Priority Queue GarlicSaves) |

Aceleași linkuri se află în **Setări → Susțineți proiectul**.

## Mulțumiri

GarlicTransfer Enhanced există datorită GarlicTransfer și oamenilor de mai jos.
Fiecare versiune îi menționează și ea.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves și rețeaua de workeri voluntari
  ([Ko-fi](https://ko-fi.com/earthonion)). Pictograma aplicației este o redesenare
  modernizată a usturoiului GarlicSaves din
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): teme, aspectul CMP, editorul de salvări și multe altele
  în upstream, plus [#71](https://github.com/earthonion/GarlicTransfer/pull/71) în
  Enhanced (Asociere / Reasociere / Uitare, fișierele editorului în afara AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): aplicația iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) până la versiunea 0.4.30 din [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) și ghidul pentru întreținerea ei; acum este întreținută de [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), folosit de aplicația iOS.
- **nobunaga_ita** (Discord): testează workerul local pe un PS5 cu jailbreak.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Contribuitori upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) și toți cei care au raportat probleme sau au trimis jurnale pe Discord.
- Pull requesturi îmbinate în Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), cititorul de inventar Wilds din
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Numele obiectelor din Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) de [@kvasszn](https://github.com/kvasszn).
- Editoare de salvări: Dark Souls I, II și III, Elden Ring și Nightreign de [@alfizari](https://github.com/alfizari) (Apache-2.0 și MIT), rescrise în `src-tauri/core/src/save_editors/`.
- Datele titlurilor PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) de [@andshrew](https://github.com/andshrew) (MIT).

## Licență

GPL-3.0, ca GarlicTransfer. Vedeți [LICENSE](../LICENSE). Datele titlurilor incluse
își păstrează propria licență MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
