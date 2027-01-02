<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Hent PS5-gemmefiler ned på din pc og send dem tilbage igen, uden jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | **Dansk** | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Oversættelse af [den engelske README](../README.md); ved forskelle gælder den engelske version.*

GarlicTransfer Enhanced er en fork af [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
af earthonion. Den taler med PS5'en via Sonys Data Transfer-protokol for at hente
gemmecontainere ned på en pc, redigere dem og sende dem tilbage til en konsol med
den nyeste firmware. PPR-nøglerne kommer fra GarlicSaves' frivillige workers
eller fra din egen jailbreakede PS5.

> [!NOTE]
> **PS5'en skal have den nyeste firmware.** Brug ikke en DNS, der blokerer Sonys
> servere, sammen med dette værktøj (samme bemærkning som for GarlicTransfer).

> [!IMPORTANT]
> Dette er forskningssoftware. **Tag en sikkerhedskopi af dine gemmefiler, før du
> uploader.** En upload kan overskrive eller fjerne gemte data på konsollen, og
> forløbet beder dig slette de originale gemmefiler først. Siden **Hjælp** i
> appen forklarer hvorfor.

> [!NOTE]
> GarlicTransfer Enhanced installeres ved siden af det officielle GarlicTransfer.
> Ved første start kopierer den dine GarlicTransfer-indstillinger, gemte
> kontonavne og PS5-parringer. Gemmefiler havner i
> `Documents/GarlicTransferEnhanced`; siden Bibliotek tilbyder at kopiere
> gemmefilerne i `Documents/GarlicTransfer` (originalerne bevares). Godkend den
> nye installation én gang under **Indstillinger → Oracle**.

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

## Det tilføjer Enhanced

Sammenlignet med GarlicTransfer 0.4.38. Enhanced-versioner følger GarlicTransfers
nummerering og ligger over dens nyeste version, så den første er **0.4.30**.

- **Lavet til begyndere**
  - Garlic Classic er standardskin.
  - En tjekliste "Kom i gang" på siden Konsol, trin "Sådan virker det" på Hent og
    Upload, og en **Hjælp**-side med søgning (første overførsel, sikkerhed,
    GarlicSaves, OFW og JB, PS4-gemmefiler, Account-ID, almindelige beskeder) og
    en formular **Rapportér et problem**, der eksporterer en fejlrapport uden
    personlige oplysninger.
  - En guide på siden Upload til at erstatte en gemmefil, der allerede ligger på
    PS5'en (behold en kopi, slet den på PS5'en, upload).
  - En læsbar aktivitetslog i farver: hvert overførselstrin med almindelige ord
    (gemmeliste modtaget, klar til hentning, gemmefiler sendt, PS5'en lukker Data
    Transfer), en klar sætning for almindelige fejl, protokollinjer kun med "Vis
    tekniske detaljer".
  - Bekræftelser i appens egen dialog, i skinnets farver, i stedet for
    Windows-beskedbokse.
  - Brugerfladen på 25 sprog.
- **Gemmefiler beholder deres dato**: en gemmefil, der sendes til PS5'en, viser
  sin rigtige dato, ikke længere 1/1/1970, og en hentning beholder PS5'ens dato på
  filen.
- **Eksterne PS4-gemmefiler med deres nøgle**: **Tilføj ekstern gemmefil…** tager
  gemmefilen og dens `.bin` sammen og tilføjer selv `.bin` ved siden af en valgt
  gemmefil, også når du trækker den ind.
- **Parring, der venter på køen**: **Indstillinger → Parring venter op til** 5 til
  30 minutter, på pc, Android og iOS; en lang GarlicSaves-kø afbryder den ikke
  længere.
- **Send én ad gangen**: hver gemmefil er sin egen overførsel, en der fejler
  stopper ikke de næste, og Historik grupperer køen.
- **Sammenlign med Bibliotek** efter Gennemse (kun på PS5'en, kun på denne pc, på
  begge) med **Hent det, der mangler**; biblioteksfiltre (PS5 / PS4, størrelse)
  og sortering; stjernen og noten for en gemmefil i bibliotekslisten og i
  Historik.
- **Testertilstand** i Hjælp til dem, der tester nye versioner (se
  [testerarket](../tests/TESTING-COMMUNITY.md)); på en Chromebook forklarer appen,
  at PS5'en ikke kan nå Linux-apps, og linker til Android-appen.
- **GarlicSaves' gratiskø live**: en linje på Hent, Upload og Hjælp viser, om
  gratiskøen er lukket, åben eller fuld, og hvornår en fuld kø åbner igen;
  kortene bliver grønne, når den åbner igen. Mens den er lukket, stopper
  overførsler med det samme med en klar besked (Priority Queue-medlemmer
  fortsætter). **Indstillinger → Oracle → Opsæt en jailbreaket PS5…** sender
  hjælperen til en jailbreaket PS5, tester dens nøgler og gemmetjenester og
  skifter derefter appen over til den.
- **PS5'en bliver ikke fundet?** Hjælp tjekker i fem trin (samme netværk som
  PS5'en, firewall, ledige porte, IPv6 link-local, VPN), hvert grønt, orange eller
  rødt med sin handling, og PS5'en på dens adresse; på Windows retter **Reparér
  netværket** de sædvanlige årsager (et Annuller i Windows-firewallens vindue, et
  offentligt netværk, gamle regler fra bærbare versioner) med én enkelt
  administratorgodkendelse. Når routeren dropper søgninger på hele netværket,
  spørger appen hver adresse på netværket. Se
  [docs/network-setup.md](../docs/network-setup.md).
- **Fejl, der siger, hvad du skal gøre**: en enkel titel og trinnene, på
  brugerfladens sprog, og et Hjælp-svar om de almindelige fejl; **En kode på
  PS5-skærmen?** forklarer en PS5-kode skrevet i Hjælp, med et link til
  [GarlicSaves' fejlopslag](https://garlicsaves.com/tools/error-lookup).
  Aktivitetsloggen gemmes også på disken, én fil pr. start, og et nedbrud
  rapporteres ved næste start.
- **Opdateringer installerer sig selv** (Windows-installation, bærbar
  Windows-exe, Linux-AppImage / .deb, macOS): appen henter den nye version, tjekker dens
  kontrolsum, installerer den og genstarter.
- **Følger PS5'en**: efter hver overførsel og hvert 30. sekund i hvile tjekker
  appen, at den valgte PS5 stadig svarer, så parring virker igen lige efter en
  genstart af PS5'en.
- **Starter hurtigere og fylder mindre**: siden 0.6.0 er appen lavet med
  Tauri, Rust og TypeScript i stedet for Electron. Den bærbare Windows-exe gik
  fra 113 MB til 26 MB.
- **Ikke flere uploads, der hænger**: når gemmefilerne er sendt, afslutter en
  PS5, der lukker Data Transfer, uploaden i stedet for at låse appen med
  "another transfer is already running". Konsollen, som appen efterligner under
  en overførsel, vises ikke længere som en anden PS5.
- **Hurtigere sikkerhedskopi og afsendelse**: **Sikkerhedskopiér alle
  gemmefiler** med ét klik, og træk en gemmefil, mappe eller ZIP til siden Upload,
  endda før Forbered upload. Alle filnavne, PS5'en sender, bevares
  (Phasmophobia, ".txt", ".json"…), ikke kun nogle få kendte endelser. Eksterne
  gemmefiler tager et spil-ID til PS5 (PPSA) eller PS4 (CUSA) og viser deres filer
  og størrelse; en gemme-ZIP må have sine filer i en mappe. At gå tilbage til Hent,
  mens en upload forberedes, holder gemmelisten åben.
- **En fornuftig uploadliste**: gemmefiler grupperet efter PS5-bruger,
  biblioteksgemmefiler fra en anden konto under den kontos navn, og **Opdater
  brugere** for at læse en bruger, der lige er tilføjet på PS5'en.
- **Historik** over hver hentning og upload (PS5, bruger, gemmefiler, tid, årsag
  til en fejl) med **Hent / Send disse gemmefiler igen**.
- **Din PS5, dine navne**: et navn og en farve til hver PS5, og
  **GarlicSaves-status** (ventende jobs i din kø, workers online) i sidepanelet,
  med et komplet statistikpanel ét klik væk, opdateret hvert 5. sekund:
  gratiskøen (ventende jobs mod grænsen på 500, rød når den er fuld eller lukket)
  eller, med Priority Queue, dine prioriterede jobs, plus alle GarlicSaves' tal.
  Sidepanelet og statistikpanelet viser den samme kø.
- **PS5-fejl forklaret**: når PS5'en afslutter en overførsel med en fejl, viser
  loggen og et vindue koden (som NW-102264), hvad den betyder, og hvad du skal
  gøre. Upload af en gemmefil, der er gensigneret til en anden konto, spørger
  først.
- **Indstillinger til en anden pc** (eksport og import, aldrig GarlicSaves-nøglen
  eller parringerne), ethvert **Account-ID tilføjet i hånden**, tastaturgenveje
  og en log med søgning og filtre.
- **Bibliotek på ethvert drev**: et bibliotek på et FAT32- eller exFAT-drev
  (USB-nøgle, SD-kort) virker; gemmefiler kopieres, hvor drevet ikke kan linke
  filer.
- **Rettelser sendt upstream**
  - "Remember PS5 pairing": en parring, som PS5'en afviser, lægges til side, og
    appen parrer igen i stedet for at fejle ved hver start med "download backend
    exited with status 1"
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), i GarlicTransfer 0.4.23).
  - Upload fejler ikke længere med "save manifest for entry … contains no files",
    når PS5'en har omnummereret sine gemmefiler efter din hentning
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), fra [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS-builds har deres egen Python, og godkendelse af en installation virker,
    selv når browseren ikke kan åbne
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSaves Priority Queue i Indstillinger**: se om din konto har prioritet,
  planen, de resterende dage, slutdatoen og fornyelsen, og tegn, forny, administrér
  eller opsig den i et vindue i appen, ligesom iPhone-appens supporterkort.
- **Tydelige fejl fra nøgle-oraclet**: når GarlicWorker på en jailbreaket PS5 ikke
  sender nogen nøgler ("0/40 bytes"), nævner appen nøgle-oraclet og beder dig
  tjekke det eller slå **Brug fjern-oracle** til igen; Indstillinger → Oracle
  siger, hvor nøglerne kommer fra, når det er slået fra.
- **Android**: én signeringsnøgle til alle versioner (opdateringer installeres
  ovenpå fra 0.5.0), sit eget app-ID ved siden af upstreams, **Sikkerhedskopiér
  alt** til en ZIP og tilbage, hentninger der fortsætter med skærmen slukket, og
  en APK på 1,4 MB.
- **Android**: trinnet med tænd/sluk-knappen virker på PS5-firmware 14.40 og
  nyere, og **Tekniske detaljer** i sessionsloggen (med **Kopiér log**) viser, hvor
  en overførsel stopper.
- **Android for begyndere**: en **Hjælp**-side forklarer hvert trin med markerede
  skærmbilleder; på en rootet telefon åbner **Giv root** den forespørgsel fra
  Magisk, KernelSU eller APatch, som upload kræver; PS5'er findes selv fra en
  Android-VM (huskede PS5'er, derefter hver adresse på netværket).
- **Upload over IPv4** til en PS5 med hardware-ID 3, hvis netværkskort ikke har
  IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Mere stabile GarlicSaves-jobs**: en travl eller kortvarigt utilgængelig server
  afslutter ikke længere Data Transfer-sessionen. Forespørgsler gentages med en
  tidsgrænse, og HTML-fejlsider forkortes til én læsbar linje.
- **Kører ved siden af den officielle app** med egen datamappe, egne
  installationsfiler og egen opdateringskanal; den importerer dine indstillinger
  én gang og tilbyder aldrig en upstream-version som "opdatering".
- **Støttekort i Indstillinger** med Ko-fi-siderne for folkene bag projektet.
- **Diagnose**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) sammenligner to hentninger af
  samme gemmefil, nu med den nuværende struktur `Saves/` + `Transfer-Metadata/`.
- **Indbygget iOS-port** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) og Android-porten, ved siden af
  skrivebordsappen.
- **Til udviklere**: `npm run verify` (syntakstjek, ESLint, tjek af rendererens
  delte globale variabler, tests for Node, Python og den indbyggede worker), en
  [arkitekturguide](../docs/ARCHITECTURE.md) og en [ændringslog](../CHANGELOG.md).

## Funktioner

- Find PS5-konsoller på dit netværk, eller indtast en IP-adresse i hånden.
- Par en PS5 én gang, og gennemse derefter dens gemmefiler fra startskærmen.
- Hent én eller mange gemmefiler; hold sessionen åben til flere.
- Upload flere gemmefiler på én gang til den bruger, du vælger.
- Lokalt bibliotek med søgning, import, eksport og dekrypteret ZIP-eksport.
- Gemmeredigering: dekryptér, redigér filer, kryptér, gensignér til en anden
  konto, ReRegion.
- **Sikkerhedskopier i skyen** (PC, Android, iOS): medlemmer af GarlicSaves Priority Queue får 25
  GB til krypterede saves online, uden PlayStation Plus. Filerne sendes til
  GarlicSaves, aldrig til Sony.
- **Vælg gemmefiler**: på siden Hentning viser »Vælg gemmefiler…« gemmefilerne i
  et spil og henter kun dem, du vil have. **Animerede vejledninger** viser, hvad
  du skal gøre på PS5'en, og **statuslinjen** øverst (også på Android og iOS)
  følger hvert trin.
- Siden **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4- og PS5-saves). Egenskaber,
  alle genstande med et 3D-billede, lager, bosser, færdigheder og hurtige
  ændringer: gudetilstand, uendelig ammunition, det et trofæ kræver. Hver
  ændring står på en liste og kan fortrydes, før noget skrives. Efter
  editorerne af [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) og
  [@alfizari](https://github.com/alfizari); de andre er vores egne, se
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: garagens biler i 3D (tilføj, dele, lak, nummerplade) og andre
    figurers udseende. **God of War**: runer med værdier, der kan ændres.
    **Bloodborne**: blodsten, Gem Forge, kalke.
  - **GTA V**: penge, våben, tøj, 809 køretøjer (også fra GTA Online) med lak
    og dele, missioner, Strangers and Freaks, Director Mode.
  - Bibliotekets gemte spil er delt op efter konto og plads, med navnet på
    PS5-brugeren.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Dette er en ændret version, ikke den officielle: forfatteren laver, kontrollerer eller understøtter den ikke.
- Siden **Guidet save**: erstat en PS5-save med en fra fællesskabet (Save DB
  hos GarlicSaves) eller din egen, efter en sikkerhedskopi af originalen. Med
  en lokal worker (en jailbreaket PS5) bliver alt på dit netværk, uden
  GarlicSaves-konto; kun søgningen efter fællesskabets saves kontakter
  GarlicSaves, og først når du beder om det.
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) og
  tilføjelser fra fællesskabet, se [SKINS.md](../docs/SKINS.md).
- Brugerflade på 25 sprog: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil og Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 og 繁體中文.
- PS4/PS5-spilnavne offline takket være
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: en skrivebeskyttet liste over genstandene i hver jægers
  Item Box, tasker og udrustninger, når du åbner `data001Slot.bin` i
  gemmeredigeringen ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  uden Ollama-assistenten).

## Hent

Hent den nyeste version på [release-siden](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| System | Fil |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (installation) eller `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (uden installation, kør den fra enhver mappe; første start af en version pakker den ud én gang, senere starter er øjeblikkelige) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (upload kræver root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ad hoc-signeret: installér med SideStore, AltStore, Sideloadly eller iloader) |

iOS-appen bygges fra [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (tidligere jxz4y) startede den og stoppede arbejdet i december 2026: den vedligeholdes her siden version 0.6.4 ([vedligeholderguide](../ios/MAINTAINER_GUIDE.md)). Den har samme versionsnummer som de andre apps og finder sine opdateringer i dette repositorys udgivelser. Angel Garlic og Enhanced Garlic findes som alternative ikoner.

> **Kommer du fra 0.6.3 eller ældre?** Installer 0.6.4 oven i én gang: appen ledte efter opdateringer i et repository, der ikke findes længere. Dine gemte filer og indstillinger bliver.

For at få opdateringerne på iPhonen skal du åbne en af disse knapper på iPhonen
for at tilføje kilden til din signeringsapp:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Kilde-URL til at kopiere i hånden</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Hvis den gamle kilde fra jxz4y stadig er i din signeringsapp, så fjern den: den svarer ikke længere, og en signeringsapp kan afvise en anden kilde til den samme app.
- AltStore PAL understøttes ikke; brug AltStore Classic eller SideStore.
- Sideloadly og iloader installerer i stedet IPA'en fra releasen (uden kilde).

</details>

Windows-installationen, den bærbare exe og AppImage / `.deb` / macOS opdaterer sig selv via
beskeden ved start eller **Søg efter opdateringer** nederst i Indstillinger.

Du skal bruge en PS5 og en pc på samme lokale netværk og enten en
GarlicSaves-konto eller en jailbreaket PS5 til det lokale oracle.

> **GarlicSaves**: Den gratis kø rummer op til 500 ventende job, som alle deler.
> Når den er fuld, lukker den et stykke tid og åbner så af sig selv.
> Prioriterede job bruger en separat kø. Parring og overførsler bruger
> PPR-nøgler: indtil videre er 15 gratis hver 12. time. Siden Account hos
> GarlicSaves viser, hvad der er tilbage. Skyen følger med månedsabonnementet,
> der fornyes, og med abonnementerne på 65 dage, 4 måneder og 1 år. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Hurtig start

Tjeklisten **Kom i gang** på siden Konsol fører dig gennem disse trin og gør hvert
trin grønt, når det er klaret:

1. Under **Indstillinger → Oracle** klikker du på **Godkend denne installation**
   og bekræfter med din [GarlicSaves](https://garlicsaves.com/register)-konto.
2. På **Konsol** klikker du på **Find PlayStation**, vælger din konsol og parrer
   den.
3. Brug **Hent** til at kopiere gemmefiler til pc'en og **Upload** til at sende
   dem tilbage. For at erstatte en gemmefil, der allerede ligger på PS5'en, bruger
   du **Erstat en gemmefil, der allerede er på min PS5** på siden Upload.

**På Android** trykker du på **?** øverst (eller **Ny her? Sådan virker det**
under Opdag): Hjælp-siden gennemgår hvert trin med markerede skærmbilleder.
Hentning virker uden root; upload kræver root, og **Giv root** på siden Upload
åbner root-forespørgslen (Magisk, KernelSU eller APatch). I en Android-VM skal du
skrive PS5'ens IP-adresse, hvis søgningen ikke finder noget.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Brugervejledningen](../docs/USER-GUIDE.md) dækker hvert trin, Account-ID og
parringsmuligheder, uploads, det lokale bibliotek og fejlfinding.

<details>
<summary><b>Aktivitetslog</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves' gratiskø live</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Indstillinger: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Indstillinger → Oracle: opsæt en jailbreaket PS5</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves-statistik (hvert 5. sekund)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Indstillinger: støt projektet</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Byg fra kildekoden

Krav: Rust, Node.js 22+ (22 anbefales), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Kommando | Formål |
| --- | --- |
| `npm run verify` | Alt nedenfor, som i CI. |
| `npm run lint` | ESLint og tjekket af rendererens delte globale variabler. |
| `npm test` | Tests for Node, PowerShell (hvis installeret), Python og den indbyggede worker. |
| `npm run preview` | Brugerfladen i en browser på http://127.0.0.1:4173/ med simulerede konsoller og gemmefiler (`?language=da`, `&page=settings`, `&skin=cmp`; anden port: `npm run preview -- 4174`). Forbinder aldrig til en PS5 og skriver ingen `config.ini`. |
| `npm run dist` / `dist:portable` | Installationsfiler (se [build/windows/build.bat](../build/windows/build.bat) for den medfølgende Windows-Python). |

På Linux åbner uploads portene 1004–1006 via `pkexec` (PolicyKit); kør ikke hele
appen som root.

Projektets opbygning:

| Mappe | Indhold |
| --- | --- |
| `src-tauri/`, `src/` | Skrivebordsapp; `src/enhanced/` indeholder alt, hvad GarlicTransfer Enhanced tilføjer |
| `poc/` | Python-backend (Data Transfer-protokol, bibliotek, gemmeredigering) |
| `android/`, `ios/` | Mobile porte |
| `build/` | Pakningsressourcer (ikoner, Linux, macOS, `build/windows/`) |
| `scripts/` | Tjek, oversættelsesværktøjer, testkørsler |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tests; `tests/TESTING-COMMUNITY.md` er arket til testere |
| `readme/` | Denne README på appens 24 andre sprog |
| `examples/` | Skin-eksempler og skabelon |
| `docs/` | Brugervejledning, arkitektur, skin-format, rapporter |

Dine indstillinger, GarlicSaves-legitimationsoplysninger, gemmefiler og logfiler
(`config.ini`, `dt_downloads/`, `*.log`) ignoreres af Git, så de ender aldrig i
en commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) forklarer, hvordan Tauri-appen,
Python-backenden og oraclerne hænger sammen, og hvordan nye versioner af
GarlicTransfer flettes ind.

## Støt projektet

GarlicTransfer Enhanced er gratis. Hvis det reddede dine fremskridt, kan du støtte
de mennesker, der gør det muligt:

| Hvem | Hvad de laver | Støtte |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves og dets hosting | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Kø med frivillige workers | [Priority Queue](https://garlicsaves.com/donate/priority) (hurtigere jobs; i appen: Indstillinger → GarlicSaves Priority Queue) |

De samme links findes under **Indstillinger → Støt projektet**.

## Tak til

GarlicTransfer Enhanced findes takket være GarlicTransfer og folkene nedenfor.
Hver release nævner dem også.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves og netværket af frivillige workers
  ([Ko-fi](https://ko-fi.com/earthonion)). Appikonet er en moderniseret
  gentegning af GarlicSaves' hvidløg fra
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skins, CMP-layoutet, gemmeredigeringen og meget mere
  upstream, plus [#71](https://github.com/earthonion/GarlicTransfer/pull/71) i
  Enhanced (Par / Par igen / Glem, redigeringens filer uden for AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): iOS-appen ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) op til version 0.4.30 af [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) og guiden til at vedligeholde den; vedligeholdes nu af [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), som iOS-appen bruger.
- **nobunaga_ita** (Discord): tester den lokale worker på en jailbreaket PS5.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstream-bidragydere: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) og alle, der har rapporteret problemer eller sendt logfiler på Discord.
- Pull requests flettet ind i Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), Wilds-inventarlæseren fra
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Genstandsnavne i Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) af [@kvasszn](https://github.com/kvasszn).
- Save-editorer: Dark Souls I, II og III, Elden Ring og Nightreign af [@alfizari](https://github.com/alfizari) (Apache-2.0 og MIT), omskrevet i `src-tauri/core/src/save_editors/`.
- Titeldata til PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) af [@andshrew](https://github.com/andshrew) (MIT).

## Licens

GPL-3.0, ligesom GarlicTransfer. Se [LICENSE](../LICENSE). De medfølgende titeldata
beholder deres egen MIT-licens
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
