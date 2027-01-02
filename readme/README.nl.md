<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Download PS5-saves naar je pc en zet ze terug, zonder jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | **Nederlands** | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Vertaling van de [Engelse README](../README.md); bij verschillen geldt de Engelse versie.*

GarlicTransfer Enhanced is een fork van [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
van earthonion. Het praat met de PS5 via Sony's Data Transfer-protocol om
save-containers naar een pc te downloaden, ze te bewerken en ze terug te sturen
naar een console met de nieuwste firmware. De PPR-sleutels komen van de
vrijwillige workers van GarlicSaves of van je eigen gejailbreakte PS5.

> [!NOTE]
> **De PS5 moet de nieuwste firmware hebben.** Gebruik met deze tool geen DNS
> die de servers van Sony blokkeert (dezelfde opmerking als bij GarlicTransfer).

> [!IMPORTANT]
> Dit is onderzoekssoftware. **Maak een back-up van je saves voor het uploaden.**
> Een upload kan savegegevens op de console overschrijven of verwijderen, en de
> werkwijze vraagt je eerst de originele saves te verwijderen. De pagina
> **Help** in de app legt uit waarom.

> [!NOTE]
> GarlicTransfer Enhanced installeert naast de officiële GarlicTransfer. Bij de
> eerste start kopieert het je GarlicTransfer-instellingen, opgeslagen
> accountnamen en PS5-koppelingen. Saves gaan naar
> `Documents/GarlicTransferEnhanced`; de pagina Bibliotheek biedt aan de saves
> van `Documents/GarlicTransfer` te kopiëren (de originelen blijven staan).
> Autoriseer de nieuwe installatie één keer in **Instellingen → Oracle**.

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

## Wat Enhanced toevoegt

Vergeleken met GarlicTransfer 0.4.38. Versies van Enhanced volgen de nummering
van GarlicTransfer en blijven boven de nieuwste versie ervan, daarom is de eerste
**0.4.30**.

- **Gemaakt voor beginners**
  - Garlic Classic is de standaardskin.
  - Een checklist "Aan de slag" op de pagina Console, stappen "Zo werkt het" bij
    Downloaden en Uploaden, en een **Help**-pagina met zoeken (eerste
    overdracht, veiligheid, GarlicSaves, OFW en JB, PS4-saves, Account-ID,
    veelvoorkomende meldingen) en een formulier **Probleem melden** dat een
    foutrapport zonder persoonlijke gegevens exporteert.
  - Een assistent op de pagina Uploaden om een save te vervangen die al op de
    PS5 staat (een kopie bewaren, op de PS5 verwijderen, uploaden).
  - Een leesbaar activiteitenlogboek in kleur: elke stap van de overdracht in
    gewone woorden (savelijst ontvangen, klaar om te downloaden, saves
    verzonden, de PS5 sluit Data Transfer), een duidelijke zin bij veelvoorkomende
    fouten, protocolregels alleen met "Technische details tonen".
  - Bevestigingen in een eigen venster van de app, in de kleuren van de skin, in
    plaats van Windows-meldingen.
  - De interface in 25 talen.
- **Saves houden hun datum**: een save die naar de PS5 is gestuurd toont zijn
  echte datum, niet meer 1-1-1970, en een download houdt de datum van de PS5 op
  het bestand.
- **Externe PS4-saves met hun sleutel**: **Externe save toevoegen…** neemt de save
  en zijn `.bin` samen, en voegt de `.bin` naast een gekozen save vanzelf toe,
  ook als je hem erin sleept.
- **Een koppeling die op de wachtrij wacht**: **Instellingen → Koppelen wacht
  maximaal** 5 tot 30 minuten, op pc, Android en iOS; een lange GarlicSaves-wachtrij
  breekt hem niet meer af.
- **Eén voor één verzenden**: elke save is een eigen overdracht, een mislukte
  stopt de volgende niet, en Geschiedenis groepeert de wachtrij.
- **Vergelijken met Bibliotheek** na Bladeren (alleen op de PS5, alleen op deze
  pc, op beide) met **Ontbrekende downloaden**; bibliotheekfilters (PS5 / PS4,
  grootte) en sortering; de ster en notitie van een save in de bibliotheeklijst
  en in Geschiedenis.
- **Testermodus** in Help voor wie nieuwe versies test (zie het
  [testerblad](../tests/TESTING-COMMUNITY.md)); op een Chromebook legt de app uit
  dat de PS5 Linux-apps niet kan bereiken en verwijst naar de Android-app.
- **Gratis GarlicSaves-wachtrij live**: een regel op Downloaden, Uploaden en
  Help zegt of de gratis wachtrij gesloten, open of vol is, en wanneer een
  volle weer opengaat; de kaarten worden groen als hij weer opengaat. Zolang
  hij gesloten is, stoppen overdrachten meteen met een duidelijke melding
  (Priority Queue-leden gaan door). **Instellingen → Oracle → Een
  gejailbreakte PS5 instellen…** stuurt de helper naar een gejailbreakte PS5,
  test de sleutels en savediensten en schakelt de app er dan naar over.
- **De PS5 wordt niet gevonden?** Help controleert in vijf stappen (hetzelfde
  netwerk als de PS5, firewall, vrije poorten, IPv6 link-local, VPN), elk groen,
  oranje of rood met de bijbehorende actie, en de PS5 op zijn adres; op Windows
  verhelpt **Netwerk repareren** de gebruikelijke oorzaken (een Annuleren in het
  venster van de Windows-firewall, een openbaar netwerk, oude regels van
  draagbare versies) met één beheerdersgoedkeuring. Als de router zoekopdrachten
  over het hele netwerk laat vallen, vraagt de app elk adres van het netwerk
  apart. Zie [docs/network-setup.md](../docs/network-setup.md).
- **Fouten die zeggen wat je moet doen**: een eenvoudige titel en de stappen, in
  de taal van de interface, en een Help-antwoord over de gebruikelijke fouten;
  **Een code op het PS5-scherm?** legt een in Help getypte PS5-code uit, met een
  link naar de [foutzoeker van GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Het activiteitenlogboek wordt ook op schijf bewaard, één bestand per start, en
  een crash wordt bij de volgende start gemeld.
- **Updates installeren zichzelf** (Windows-setup, draagbare Windows-exe,
  Linux-AppImage / .deb, macOS): de app downloadt de nieuwe versie, controleert de checksum,
  installeert hem en start opnieuw.
- **Volgt de PS5**: na elke overdracht en elke 30 seconden in rust controleert de
  app of de gekozen PS5 nog antwoordt, zodat koppelen direct na een herstart van
  de PS5 weer werkt.
- **Start sneller en is kleiner**: sinds 0.6.0 is de app gemaakt met Tauri,
  Rust en TypeScript in plaats van Electron. De draagbare Windows-exe ging van
  113 MB naar 26 MB.
- **Geen vastgelopen uploads meer**: zodra de saves verzonden zijn, beëindigt een
  PS5 die Data Transfer sluit de upload in plaats van de app te blokkeren met
  "another transfer is already running". De console die de app tijdens een
  overdracht nabootst, verschijnt niet meer als tweede PS5.
- **Sneller back-uppen en verzenden**: **Back-up van alle saves** met één klik, en
  sleep een savebestand, map of ZIP naar de pagina Uploaden, zelfs vóór Upload
  voorbereiden. Elke bestandsnaam die de PS5 stuurt, blijft behouden
  (Phasmophobia, ".txt", ".json"…), niet alleen een paar bekende achtervoegsels.
  Externe saves nemen een PS5- (PPSA) of PS4- (CUSA) game-ID en tonen hun
  bestanden en grootte; een save-ZIP mag zijn bestanden in een map hebben. Terug
  naar Downloaden terwijl een upload wordt voorbereid houdt de savelijst open.
- **Een logische uploadlijst**: saves gegroepeerd per PS5-gebruiker,
  bibliotheeksaves van een ander account onder de naam van dat account, en
  **Gebruikers vernieuwen** om een net op de PS5 toegevoegde gebruiker te lezen.
- **Geschiedenis** van elke download en upload (PS5, gebruiker, saves, tijd,
  reden van een fout) met **Deze saves opnieuw downloaden / verzenden**.
- **Jouw PS5, jouw namen**: een naam en een kleur per PS5, en de
  **GarlicSaves-status** (wachtende jobs in jouw wachtrij, workers online) in de
  zijbalk, met een volledig statistiekenpaneel op één klik afstand, elke 5
  seconden ververst: de gratis wachtrij (wachtende jobs tegenover de limiet van
  500, rood als hij vol of gesloten is) of, met de Priority Queue, jouw
  prioriteitsjobs, plus alle cijfers van GarlicSaves. Zijbalk en paneel tonen
  dezelfde wachtrij.
- **PS5-fouten uitgelegd**: als de PS5 een overdracht met een fout beëindigt,
  tonen het logboek en een venster de code (zoals NW-102264), wat die betekent en
  wat je moet doen. Het uploaden van een save die voor een ander account opnieuw
  is ondertekend, vraagt eerst om bevestiging.
- **Instellingen naar een andere pc** (exporteren en importeren, nooit de
  GarlicSaves-sleutel of de koppelingen), elk **handmatig toegevoegd
  Account-ID**, sneltoetsen en een logboek met zoeken en filters.
- **Bibliotheek op elke schijf**: een bibliotheek op een FAT32- of exFAT-schijf
  (usb-stick, SD-kaart) werkt; saves worden gekopieerd waar de schijf geen
  bestanden kan koppelen.
- **Correcties naar upstream gestuurd**
  - "Remember PS5 pairing": een koppeling die de PS5 weigert, wordt opzijgezet en
    de app koppelt opnieuw, in plaats van bij elke start te mislukken met
    "download backend exited with status 1"
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), in GarlicTransfer 0.4.23).
  - Uploaden mislukt niet meer met "save manifest for entry … contains no
    files" als de PS5 zijn saves na je download heeft hernummerd
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), uit [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS-builds hebben hun eigen Python, en een installatie autoriseren werkt
    ook als de browser niet opent
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSaves Priority Queue in Instellingen**: zie of je account prioriteit
  heeft, het abonnement, de resterende dagen, de einddatum en de verlenging, en
  neem, verleng, beheer of annuleer het in een venster van de app, zoals de
  supporterkaart van de iPhone-app.
- **Duidelijke fouten van het sleutel-oracle**: als GarlicWorker op een
  gejailbreakte PS5 geen sleutels stuurt ("0/40 bytes"), noemt de app het
  sleutel-oracle en raadt aan het te controleren of **Externe oracle gebruiken**
  weer aan te zetten; Instellingen → Oracle zegt waar de sleutels vandaan komen
  als het uit staat.
- **Android**: één ondertekeningssleutel voor elke versie (updates installeren
  vanaf 0.5.0 eroverheen), een eigen app-ID naast die van upstream, **Alles
  back-uppen** naar een ZIP en terug, downloads die doorgaan met het scherm uit,
  en een APK van 1,4 MB.
- **Android**: de stap met de aan/uit-knop werkt op PS5-firmware 14.40 en later,
  en **Technische details** in het sessielogboek (met **Logboek kopiëren**) tonen
  waar een overdracht stopt.
- **Android voor beginners**: een **Help**-pagina legt elke stap uit met
  gemarkeerde screenshots; op een geroote telefoon opent **Root toestaan** de
  vraag van Magisk, KernelSU of APatch die uploaden nodig heeft; PS5's worden
  zelfs vanuit een Android-VM gevonden (onthouden PS5's, daarna elk adres van het
  netwerk).
- **Uploaden via IPv4** naar een PS5 met hardware-ID 3 waarvan de netwerkadapter
  geen IPv6 heeft ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Stabielere GarlicSaves-jobs**: een drukke of kort onbereikbare server
  beëindigt de Data Transfer-sessie niet meer. Verzoeken worden opnieuw
  geprobeerd met een tijdslimiet, en HTML-foutpagina's worden teruggebracht tot
  één leesbare regel.
- **Draait naast de officiële app** met een eigen gegevensmap, installers en
  updatekanaal; het importeert je instellingen één keer en biedt nooit een
  upstream-build aan als "update".
- **Steunkaart in Instellingen** met de Ko-fi-pagina's van de mensen achter het
  project.
- **Diagnose**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) vergelijkt twee downloads van
  dezelfde save, nu met de huidige indeling `Saves/` + `Transfer-Metadata/`.
- **Native iOS-port** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) en de Android-port, naast de desktop-app.
- **Voor ontwikkelaars**: `npm run verify` (syntaxcontrole, ESLint, controle van
  de gedeelde globals van de renderer, tests voor Node, Python en de native
  worker), een [architectuurgids](../docs/ARCHITECTURE.md) en een
  [changelog](../CHANGELOG.md).

## Functies

- PS5-consoles in je netwerk vinden, of een IP-adres met de hand invoeren.
- Een PS5 één keer koppelen en daarna de saves vanaf het beginscherm bekijken.
- Eén of meerdere saves downloaden; de sessie open houden voor meer.
- Meerdere saves tegelijk uploaden naar de gebruiker die je kiest.
- Lokale bibliotheek met zoeken, importeren, exporteren en ontsleutelde
  ZIP-export.
- Save-editor: ontsleutelen, bestanden bewerken, versleutelen, opnieuw
  ondertekenen voor een ander account, ReRegion.
- **Cloudback-ups** (PC, Android, iOS): leden van de GarlicSaves Priority Queue krijgen 25 GB om
  versleutelde saves online te bewaren, zonder PlayStation Plus. De bestanden
  gaan naar GarlicSaves, nooit naar Sony.
- **Saves kiezen**: op de pagina Download toont ‘Saves kiezen…’ de saves van een
  game en downloadt alleen die je wilt. **Geanimeerde uitleg** toont wat je op
  de PS5 doet, en de **voortgangsbalk** bovenaan (ook op Android en iOS) volgt
  elke stap.
- Pagina **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4- en PS5-saves). Attributen,
  alle voorwerpen met een 3D-afbeelding, opslagkist, bazen, vaardigheden en
  snelle wijzigingen: godmodus, oneindige munitie, wat een trofee vraagt. Elke
  wijziging staat in een lijst en is ongedaan te maken voordat er wordt
  geschreven. Op basis van de editors van
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) en
  [@alfizari](https://github.com/alfizari); de andere zijn van ons, zie
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: de auto's van de garage in 3D (toevoegen, onderdelen, lak,
    kenteken) en het uiterlijk van andere personages. **God of War**: runen
    met aanpasbare waarden. **Bloodborne**: bloedstenen, Gem Forge, kelken.
  - **GTA V**: geld, wapens, kleding, 809 voertuigen (ook uit GTA Online) met
    lak en onderdelen, missies, Strangers and Freaks, Director Mode.
  - De saves uit de Bibliotheek staan per account en per slot, met de naam van
    de PS5-gebruiker.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Dit is een aangepaste versie, niet de officiële: de auteur maakt, controleert of ondersteunt deze niet.
- Pagina **Begeleide save**: vervang een PS5-save door een van de community
  (Save DB van GarlicSaves) of door je eigen save, met eerst een back-up van
  het origineel. Met een lokale worker (een gejailbreakte PS5) blijft alles op
  je netwerk, zonder GarlicSaves-account; alleen het zoeken naar
  community-saves neemt contact op met GarlicSaves, en pas als je erom vraagt.
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) en
  community-add-ins, zie [SKINS.md](../docs/SKINS.md).
- Interface in 25 talen: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil en Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 en 繁體中文.
- Offline PS4/PS5-gamenamen dankzij
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: een alleen-lezen lijst van de voorwerpen in de Item Box,
  de tassen en de uitrustingen van elke jager, als je `data001Slot.bin` in de
  save-editor opent ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  zonder de Ollama-assistent).

## Downloaden

Haal de nieuwste versie op de [releasepagina](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Systeem | Bestand |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (setup) of `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (zonder installatie, vanuit elke map te starten; de eerste start van een versie pakt die één keer uit, latere starts zijn direct) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (uploaden vereist root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ad-hoc ondertekend: installeer met SideStore, AltStore, Sideloadly of iloader) |

De iOS-app wordt gebouwd vanuit [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (voorheen jxz4y) is ermee begonnen en stopte er in december 2026 mee: sinds versie 0.6.4 wordt de app hier onderhouden ([gids voor beheerders](../ios/MAINTAINER_GUIDE.md)). De app heeft hetzelfde versienummer als de andere apps en vindt updates in de releases van deze repository. Angel Garlic en Enhanced Garlic zijn beschikbaar als alternatieve pictogrammen.

> **Heb je 0.6.3 of ouder?** Installeer 0.6.4 er één keer overheen: de app zocht updates in een repository die niet meer bestaat. Je saves en instellingen blijven staan.

Om de updates op de iPhone te krijgen, open je op de iPhone een van deze knoppen
om de bron aan je ondertekeningsapp toe te voegen:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Bron-URL om met de hand te kopiëren</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Staat de oude bron van jxz4y nog in je ondertekenapp, verwijder hem dan: hij antwoordt niet meer, en een ondertekenapp kan een tweede bron voor dezelfde app weigeren.
- AltStore PAL wordt niet ondersteund; gebruik AltStore Classic of SideStore.
- Sideloadly en iloader installeren in plaats daarvan de IPA uit de release
  (zonder bron).

</details>

De Windows-setup, de draagbare exe en de AppImage / `.deb` / macOS werken zichzelf bij via de
melding bij het starten of **Op updates controleren** onderaan Instellingen.

Je hebt een PS5 en een pc in hetzelfde lokale netwerk nodig, en een
GarlicSaves-account of een gejailbreakte PS5 voor het lokale oracle.

> **GarlicSaves**: De gratis wachtrij heeft plaats voor 500 wachtende taken,
> voor iedereen samen. Als ze vol is, sluit ze een tijdje en gaat daarna vanzelf
> weer open. Taken met voorrang gebruiken een aparte wachtrij. Koppelen en
> overzetten gebruiken PPR-sleutels: voorlopig zijn er 15 gratis per 12 uur. De
> pagina Account van GarlicSaves toont wat er over is. De cloud hoort bij het
> maandplan met verlenging en bij de plannen van 65 dagen, 4 maanden en 1 jaar.
> [Priority Queue](https://garlicsaves.com/donate/priority).

## Snel aan de slag

De checklist **Aan de slag** op de pagina Console loodst je door deze stappen en
kleurt elke stap groen als die klaar is:

1. Klik in **Instellingen → Oracle** op **Deze installatie autoriseren** en keur
   hem goed met je [GarlicSaves](https://garlicsaves.com/register)-account.
2. Klik op **Console** op **PlayStations zoeken**, kies je console en koppel hem.
3. Gebruik **Downloaden** om saves naar de pc te kopiëren en **Uploaden** om ze
   terug te sturen. Om een save te vervangen die al op de PS5 staat, gebruik je
   **Een save vervangen die al op mijn PS5 staat** op de pagina Uploaden.

**Op Android** tik je bovenaan op **?** (of op **Nieuw hier? Zo werkt het** bij
Ontdekken): de Help-pagina legt elke stap uit met gemarkeerde screenshots.
Downloaden werkt zonder root; uploaden heeft root nodig, en **Root toestaan** op
de pagina Uploaden opent de rootvraag (Magisk, KernelSU of APatch). Typ in een
Android-VM het IP-adres van de PS5 als het zoeken niets vindt.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

De [gebruikershandleiding](../docs/USER-GUIDE.md) behandelt elke stap, het
Account-ID en de koppelopties, uploads, de lokale bibliotheek en tips bij
problemen.

<details>
<summary><b>Activiteitenlogboek</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Gratis GarlicSaves-wachtrij live</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Instellingen: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Instellingen → Oracle: een gejailbreakte PS5 instellen</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves-statistieken (elke 5 seconden)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Instellingen: het project steunen</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Bouwen vanaf de broncode

Vereisten: Rust, Node.js 22+ (22 aanbevolen), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Opdracht | Doel |
| --- | --- |
| `npm run verify` | Alles hieronder, zoals de CI. |
| `npm run lint` | ESLint en de controle van de gedeelde globals van de renderer. |
| `npm test` | Tests voor Node, PowerShell (indien geïnstalleerd), Python en de native worker. |
| `npm run preview` | De interface in een browser op http://127.0.0.1:4173/ met gesimuleerde consoles en saves (`?language=nl`, `&page=settings`, `&skin=cmp`; andere poort: `npm run preview -- 4174`). Maakt nooit verbinding met een PS5 en schrijft geen `config.ini`. |
| `npm run dist` / `dist:portable` | Installers (zie [build/windows/build.bat](../build/windows/build.bat) voor de meegeleverde Windows-Python). |

Op Linux openen uploads de poorten 1004–1006 via `pkexec` (PolicyKit); start niet
de hele app als root.

Projectindeling:

| Map | Inhoud |
| --- | --- |
| `src-tauri/`, `src/` | Desktop-app; `src/enhanced/` bevat alles wat GarlicTransfer Enhanced toevoegt |
| `poc/` | Python-backend (Data Transfer-protocol, bibliotheek, save-editor) |
| `android/`, `ios/` | Mobiele ports |
| `build/` | Verpakkingsbronnen (pictogrammen, Linux, macOS, `build/windows/`) |
| `scripts/` | Controles, vertaalhulpmiddelen, testrunners |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tests; `tests/TESTING-COMMUNITY.md` is het blad voor testers |
| `readme/` | Deze README in de 24 andere talen van de app |
| `examples/` | Skinvoorbeelden en sjabloon |
| `docs/` | Gebruikershandleiding, architectuur, skinformaat, rapporten |

Je instellingen, GarlicSaves-inloggegevens, saves en logboeken (`config.ini`,
`dt_downloads/`, `*.log`) worden door Git genegeerd en komen dus nooit in een
commit terecht.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) legt uit hoe de Tauri-app, de
Python-backend en de oracles samenwerken, en hoe je nieuwe versies van
GarlicTransfer samenvoegt.

## Steun het project

GarlicTransfer Enhanced is gratis. Heeft het je voortgang gered, dan kun je de
mensen steunen die het mogelijk maken:

| Wie | Wat ze doen | Steun |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves en de hosting ervan | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Wachtrij van vrijwillige workers | [Priority Queue](https://garlicsaves.com/donate/priority) (snellere jobs; in de app: Instellingen → GarlicSaves Priority Queue) |

Dezelfde links staan in **Instellingen → Het project steunen**.

## Dankwoord

GarlicTransfer Enhanced bestaat dankzij GarlicTransfer en de mensen hieronder.
Elke release noemt ze ook.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves en het netwerk van vrijwillige
  workers ([Ko-fi](https://ko-fi.com/earthonion)). Het app-pictogram is een
  gemoderniseerde hertekening van de GarlicSaves-knoflook uit
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skins, de CMP-indeling, de save-editor en veel meer
  upstream, plus [#71](https://github.com/earthonion/GarlicTransfer/pull/71) in
  Enhanced (Koppelen / Opnieuw koppelen / Vergeten, editorbestanden buiten
  AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): de iOS-app ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) tot versie 0.4.30 van [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS), en de gids om de app te onderhouden; nu onderhouden door [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), gebruikt door de iOS-app.
- **nobunaga_ita** (Discord): test de lokale worker op een gejailbreakte PS5.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstream-bijdragers: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) en iedereen die op Discord problemen meldde of logboeken stuurde.
- In Enhanced samengevoegde pull requests: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), de Wilds-inventarislezer uit
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Voorwerpnamen van Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) van [@kvasszn](https://github.com/kvasszn).
- Save-editors: Dark Souls I, II en III, Elden Ring en Nightreign van [@alfizari](https://github.com/alfizari) (Apache-2.0 en MIT), herschreven in `src-tauri/core/src/save_editors/`.
- PS4/PS5-titelgegevens: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) van [@andshrew](https://github.com/andshrew) (MIT).

## Licentie

GPL-3.0, net als GarlicTransfer. Zie [LICENSE](../LICENSE). De meegeleverde
titelgegevens houden hun eigen MIT-licentie
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
