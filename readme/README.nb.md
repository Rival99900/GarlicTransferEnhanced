<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Last ned PS5-lagringer til PC-en og send dem tilbake, uten jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | **Norsk bokmål** | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Oversettelse av [den engelske README-en](../README.md); ved forskjeller gjelder den engelske versjonen.*

GarlicTransfer Enhanced er en fork av [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
av earthonion. Den snakker med PS5-en via Sonys Data Transfer-protokoll for å
laste ned lagringsbeholdere til en PC, redigere dem og sende dem tilbake til en
konsoll med nyeste fastvare. PPR-nøklene kommer fra GarlicSaves' frivillige
workers eller fra din egen jailbreakede PS5.

> [!NOTE]
> **PS5-en må ha nyeste fastvare.** Ikke bruk en DNS som blokkerer Sonys servere
> sammen med dette verktøyet (samme merknad som for GarlicTransfer).

> [!IMPORTANT]
> Dette er forskningsprogramvare. **Ta sikkerhetskopi av lagringene dine før du
> laster opp.** En opplasting kan overskrive eller fjerne lagrede data på
> konsollen, og fremgangsmåten ber deg slette de opprinnelige lagringene først.
> Siden **Hjelp** i appen forklarer hvorfor.

> [!NOTE]
> GarlicTransfer Enhanced installeres ved siden av det offisielle GarlicTransfer.
> Ved første oppstart kopierer den GarlicTransfer-innstillingene dine, lagrede
> kontonavn og PS5-sammenkoblinger. Lagringer havner i
> `Documents/GarlicTransferEnhanced`; siden Bibliotek tilbyr å kopiere
> lagringene i `Documents/GarlicTransfer` (originalene beholdes). Godkjenn den nye
> installasjonen én gang under **Innstillinger → Oracle**.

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

## Dette legger Enhanced til

Sammenlignet med GarlicTransfer 0.4.38. Enhanced-versjoner følger GarlicTransfers
nummerering og ligger over den nyeste versjonen, så den første er **0.4.30**.

- **Laget for nybegynnere**
  - Garlic Classic er standardskall.
  - En sjekkliste «Kom i gang» på siden Konsoll, trinn «Slik fungerer det» på
    Last ned og Last opp, og en **Hjelp**-side med søk (første overføring,
    sikkerhet, GarlicSaves, OFW og JB, PS4-lagringer, Account-ID, vanlige
    meldinger) og et skjema **Rapporter et problem** som eksporterer en
    feilrapport uten personopplysninger.
  - En veiviser på siden Last opp for å erstatte en lagring som allerede ligger
    på PS5-en (behold en kopi, slett den på PS5-en, last opp).
  - En lesbar aktivitetslogg i farger: hvert overføringstrinn med vanlige ord
    (lagringsliste mottatt, klar til nedlasting, lagringer sendt, PS5-en lukker
    Data Transfer), en tydelig setning for vanlige feil, protokollinjer bare med
    «Vis tekniske detaljer».
  - Bekreftelser i appens egen dialog, i skallets farger, i stedet for
    Windows-meldingsbokser.
  - Grensesnittet på 25 språk.
- **Lagringer beholder datoen sin**: en lagring som sendes til PS5-en viser sin
  ekte dato, ikke 1.1.1970, og en nedlasting beholder PS5-ens dato på filen.
- **Eksterne PS4-lagringer med nøkkelen sin**: **Legg til ekstern lagring…** tar
  lagringen og `.bin`-filen sammen, og legger selv til `.bin` ved siden av en
  valgt lagring, også når du drar den inn.
- **Sammenkobling som venter på køen**: **Innstillinger → Sammenkobling venter
  opptil** 5 til 30 minutter, på PC, Android og iOS; en lang GarlicSaves-kø
  avbryter den ikke lenger.
- **Send én om gangen**: hver lagring er sin egen overføring, en som mislykkes
  stopper ikke de neste, og Historikk grupperer køen.
- **Sammenlign med biblioteket** etter Bla gjennom (bare på PS5-en, bare på denne
  PC-en, på begge) med **Last ned det som mangler**; bibliotekfiltre (PS5 /
  PS4, størrelse) og sortering; stjernen og notatet for en lagring i
  biblioteklisten og i Historikk.
- **Testermodus** i Hjelp for dem som tester nye versjoner (se
  [testerarket](../tests/TESTING-COMMUNITY.md)); på en Chromebook forklarer appen at
  PS5-en ikke når Linux-apper, og lenker til Android-appen.
- **GarlicSaves' gratiskø direkte**: en linje på Last ned, Last opp og Hjelp
  viser om gratiskøen er stengt, åpen eller full, og når en full kø åpner
  igjen; kortene blir grønne når den åpner igjen. Mens den er stengt, stopper
  overføringer med en gang med en tydelig melding (Priority Queue-medlemmer
  fortsetter). **Innstillinger → Oracle → Sett opp en jailbreaket PS5…**
  sender hjelperen til en jailbreaket PS5, tester nøklene og
  lagringstjenestene og bytter deretter appen over til den.
- **Finner du ikke PS5-en?** Hjelp sjekker i fem trinn (samme nettverk som PS5-en,
  brannmur, ledige porter, IPv6 link-local, VPN), hvert grønt, oransje eller rødt
  med sin handling, og PS5-en på adressen sin; på Windows retter **Reparer
  nettverket** de vanlige årsakene (et Avbryt i Windows-brannmurens vindu, et
  offentlig nettverk, gamle regler fra bærbare versjoner) med én enkelt
  administratorgodkjenning. Når ruteren dropper søk i hele nettverket, spør appen
  hver adresse i nettverket. Se [docs/network-setup.md](../docs/network-setup.md).
- **Feil som sier hva du skal gjøre**: en enkel tittel og trinnene, på
  grensesnittets språk, og et Hjelp-svar om de vanlige feilene; **En kode på
  PS5-skjermen?** forklarer en PS5-kode skrevet i Hjelp, med en lenke til
  [GarlicSaves' feiloppslag](https://garlicsaves.com/tools/error-lookup).
  Aktivitetsloggen lagres også på disk, én fil per oppstart, og en krasj
  rapporteres ved neste oppstart.
- **Oppdateringer installerer seg selv** (Windows-installasjon, bærbar
  Windows-exe, Linux-AppImage / .deb, macOS): appen laster ned den nye versjonen, sjekker
  kontrollsummen, installerer den og starter på nytt.
- **Følger PS5-en**: etter hver overføring og hvert 30. sekund i ro sjekker appen
  at den valgte PS5-en fortsatt svarer, så sammenkoblingen virker igjen rett
  etter at PS5-en er startet på nytt.
- **Starter raskere og tar mindre plass**: siden 0.6.0 er appen laget med
  Tauri, Rust og TypeScript i stedet for Electron. Den bærbare Windows-exe-en
  gikk fra 113 MB til 26 MB.
- **Ingen flere opplastinger som henger**: når lagringene er sendt, avslutter en
  PS5 som lukker Data Transfer opplastingen i stedet for å låse appen med
  «another transfer is already running». Konsollen appen etterligner under en
  overføring, vises ikke lenger som en ekstra PS5.
- **Raskere sikkerhetskopi og sending**: **Sikkerhetskopier alle lagringer** med
  ett klikk, og dra en lagringsfil, mappe eller ZIP til siden Last opp, til og
  med før Forbered opplasting. Hvert filnavn PS5-en sender, beholdes
  (Phasmophobia, «.txt», «.json»…), ikke bare noen få kjente endelser. Eksterne
  lagringer tar en spill-ID for PS5 (PPSA) eller PS4 (CUSA) og viser filene og
  størrelsen sin; en lagrings-ZIP kan ha filene i en mappe. Å gå tilbake til Last
  ned mens en opplasting forberedes, holder lagringslisten åpen.
- **En fornuftig opplastingsliste**: lagringer gruppert etter PS5-bruker,
  biblioteklagringer fra en annen konto under den kontoens navn, og **Oppdater
  brukere** for å lese en bruker som nettopp er lagt til på PS5-en.
- **Historikk** over hver nedlasting og opplasting (PS5, bruker, lagringer, tid,
  årsak til en feil) med **Last ned / Send disse lagringene igjen**.
- **Din PS5, dine navn**: et navn og en farge for hver PS5, og
  **GarlicSaves-status** (ventende jobber i køen din, workers på nett) i
  sidepanelet, med et fullstendig statistikkpanel ett klikk unna, oppdatert hvert
  5. sekund: gratiskøen (ventende jobber mot grensen på 500, rød når den er full
  eller stengt) eller, med Priority Queue, dine prioriterte jobber, pluss alle
  tallene fra GarlicSaves. Sidepanelet og statistikkpanelet viser samme kø.
- **PS5-feil forklart**: når PS5-en avslutter en overføring med en feil, viser
  loggen og et vindu koden (som NW-102264), hva den betyr og hva du skal gjøre.
  Opplasting av en lagring som er signert på nytt for en annen konto, spør først.
- **Innstillinger til en annen PC** (eksport og import, aldri GarlicSaves-nøkkelen
  eller sammenkoblingene), hvilken som helst **Account-ID lagt til for hånd**,
  hurtigtaster og en logg med søk og filtre.
- **Bibliotek på hvilken som helst disk**: et bibliotek på en FAT32- eller
  exFAT-disk (minnepinne, SD-kort) fungerer; lagringer kopieres der disken ikke
  kan lenke filer.
- **Rettelser sendt upstream**
  - «Remember PS5 pairing»: en sammenkobling som PS5-en avviser, legges til side,
    og appen kobler sammen på nytt i stedet for å feile ved hver oppstart med
    «download backend exited with status 1»
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), i GarlicTransfer 0.4.23).
  - Opplasting feiler ikke lenger med «save manifest for entry … contains no
    files» når PS5-en har nummerert lagringene på nytt etter nedlastingen din
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), fra [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS-bygg har sin egen Python, og godkjenning av en installasjon virker også
    når nettleseren ikke kan åpnes
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSaves Priority Queue i Innstillinger**: se om kontoen din har
  prioritet, planen, dagene som er igjen, sluttdatoen og fornyelsen, og tegn,
  forny, administrer eller avslutt den i et vindu i appen, slik som
  støttespillerkortet i iPhone-appen.
- **Tydelige feil fra nøkkel-oraclet**: når GarlicWorker på en jailbreaket PS5
  ikke sender noen nøkler («0/40 bytes»), navngir appen nøkkel-oraclet og ber deg
  sjekke det eller slå på **Bruk ekstern oracle** igjen; Innstillinger → Oracle
  sier hvor nøklene kommer fra når det er slått av.
- **Android**: én signeringsnøkkel for alle versjoner (oppdateringer installeres
  oppå fra 0.5.0), egen app-ID ved siden av upstreams, **Sikkerhetskopier alt**
  til en ZIP og tilbake, nedlastinger som fortsetter med skjermen av, og en APK
  på 1,4 MB.
- **Android**: trinnet med av/på-knappen fungerer på PS5-fastvare 14.40 og nyere,
  og **Tekniske detaljer** i øktloggen (med **Kopier logg**) viser hvor en
  overføring stopper.
- **Android for nybegynnere**: en **Hjelp**-side forklarer hvert trinn med
  merkede skjermbilder; på en rootet telefon åpner **Gi root** forespørselen fra
  Magisk, KernelSU eller APatch som opplasting trenger; PS5-er finnes selv fra en
  Android-VM (huskede PS5-er, deretter hver adresse i nettverket).
- **Opplasting over IPv4** til en PS5 med maskinvare-ID 3 der nettverkskortet
  mangler IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Mer stabile GarlicSaves-jobber**: en opptatt eller kortvarig utilgjengelig
  server avslutter ikke lenger Data Transfer-økten. Forespørsler prøves på nytt
  med en tidsgrense, og HTML-feilsider kortes ned til én lesbar linje.
- **Kjører ved siden av den offisielle appen** med egen datamappe, egne
  installasjonsfiler og egen oppdateringskanal; den importerer innstillingene
  dine én gang og tilbyr aldri en upstream-versjon som «oppdatering».
- **Støttekort i Innstillinger** med Ko-fi-sidene til folkene bak prosjektet.
- **Diagnostikk**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) sammenligner to
  nedlastinger av samme lagring, nå med den nåværende strukturen `Saves/` +
  `Transfer-Metadata/`.
- **Innebygd iOS-port** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) og Android-porten, ved siden av
  skrivebordsappen.
- **For utviklere**: `npm run verify` (syntakssjekk, ESLint, sjekk av
  rendererens delte globale variabler, tester for Node, Python og den innebygde
  workeren), en [arkitekturveiledning](../docs/ARCHITECTURE.md) og en
  [endringslogg](../CHANGELOG.md).

## Funksjoner

- Finn PS5-konsoller i nettverket, eller skriv inn en IP-adresse for hånd.
- Koble sammen en PS5 én gang, og bla deretter i lagringene fra startskjermen.
- Last ned én eller mange lagringer; hold økten åpen for flere.
- Last opp flere lagringer samtidig til brukeren du velger.
- Lokalt bibliotek med søk, import, eksport og dekryptert ZIP-eksport.
- Lagringsredigering: dekrypter, rediger filer, krypter, signer på nytt for en
  annen konto, ReRegion.
- **Sikkerhetskopier i skyen** (PC, Android, iOS): medlemmer av GarlicSaves Priority Queue får 25
  GB til krypterte lagringer på nett, uten PlayStation Plus. Filene går til
  GarlicSaves, aldri til Sony.
- **Velg lagringer**: på siden Nedlasting viser «Velg lagringer…» lagringene i
  et spill og laster bare ned dem du vil ha. **Animerte veiledninger** viser hva
  du skal gjøre på PS5-en, og **fremdriftslinjen** øverst (også på Android og
  iOS) følger hvert trinn.
- Siden **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4- og PS5-lagringer).
  Egenskaper, alle gjenstander med et 3D-bilde, lager, bosser, ferdigheter og
  raske endringer: gudemodus, uendelig ammunisjon, det et trofé krever. Hver
  endring står i en liste og kan angres før noe skrives. Etter redigererne til
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) og
  [@alfizari](https://github.com/alfizari); de andre er våre egne, se
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: garasjens biler i 3D (legg til, deler, lakk, skilt) og andre
    figurers utseende. **God of War**: runer med verdier som kan endres.
    **Bloodborne**: blodsteiner, Gem Forge, kalker.
  - **GTA V**: penger, våpen, klær, 809 kjøretøy (også fra GTA Online) med
    lakk og deler, oppdrag, Strangers and Freaks, Director Mode.
  - Lagringene i biblioteket er sortert etter konto og plass, med navnet på
    PS5-brukeren.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Dette er en endret versjon, ikke den offisielle: forfatteren lager, kontrollerer eller støtter den ikke.
- Siden **Veiledet lagring**: bytt ut en PS5-lagring med en fra fellesskapet
  (Save DB hos GarlicSaves) eller din egen, etter en sikkerhetskopi av
  originalen. Med en lokal worker (en jailbreaket PS5) blir alt på nettverket
  ditt, uten GarlicSaves-konto; bare søket etter fellesskapets lagringer
  kontakter GarlicSaves, og først når du ber om det.
- Skall (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) og
  tillegg fra fellesskapet, se [SKINS.md](../docs/SKINS.md).
- Grensesnitt på 25 språk: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil og Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 og 繁體中文.
- PS4/PS5-spillnavn uten nett takket være
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: en skrivebeskyttet liste over gjenstandene i hver jegers
  Item Box, vesker og utrustninger når du åpner `data001Slot.bin` i
  lagringsredigeringen ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  uten Ollama-assistenten).

## Last ned

Hent den nyeste versjonen på [utgivelsessiden](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| System | Fil |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (installasjon) eller `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (uten installasjon, kjør den fra hvilken som helst mappe; første oppstart av en versjon pakker den ut én gang, senere oppstarter går med en gang) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (opplasting krever root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ad hoc-signert: installer med SideStore, AltStore, Sideloadly eller iloader) |

iOS-appen bygges fra [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (tidligere jxz4y) startet den og sluttet å jobbe med den i desember 2026: den vedlikeholdes her siden versjon 0.6.4 ([vedlikeholdsguide](../ios/MAINTAINER_GUIDE.md)). Den har samme versjonsnummer som de andre appene og finner oppdateringene i utgivelsene i dette repoet. Angel Garlic og Enhanced Garlic finnes som alternative ikoner.

> **Kommer du fra 0.6.3 eller eldre?** Installer 0.6.4 over den én gang: appen lette etter oppdateringer i et repo som ikke finnes lenger. Lagringene og innstillingene blir værende.

For å få oppdateringene på iPhonen åpner du en av disse knappene på iPhonen for å
legge til kilden i signeringsappen din:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Kilde-URL å kopiere for hånd</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Hvis den gamle kilden til jxz4y fortsatt ligger i signeringsappen din, fjern den: den svarer ikke lenger, og en signeringsapp kan avvise en ny kilde for den samme appen.
- AltStore PAL støttes ikke; bruk AltStore Classic eller SideStore.
- Sideloadly og iloader installerer i stedet IPA-en fra utgivelsen (uten kilde).

</details>

Windows-installasjonen, den bærbare exe-en og AppImage / `.deb` / macOS oppdaterer seg selv via
meldingen ved oppstart eller **Se etter oppdateringer** nederst i Innstillinger.

Du trenger en PS5 og en PC i samme lokale nettverk, og enten en GarlicSaves-konto
eller en jailbreaket PS5 for det lokale oraclet.

> **GarlicSaves**: Den gratis køen har plass til 500 ventende jobber, delt av
> alle. Når den er full, stenger den en stund og åpner så av seg selv.
> Prioriterte jobber bruker en egen kø. Paring og overføringer bruker
> PPR-nøkler: foreløpig er 15 gratis hver 12. time. Siden Account hos
> GarlicSaves viser hva som er igjen. Skyen følger med månedsabonnementet som
> fornyes, og med abonnementene på 65 dager, 4 måneder og 1 år. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Hurtigstart

Sjekklisten **Kom i gang** på siden Konsoll tar deg gjennom disse trinnene og gjør
hvert trinn grønt når det er gjort:

1. Under **Innstillinger → Oracle** klikker du **Godkjenn denne installasjonen**
   og bekrefter med [GarlicSaves](https://garlicsaves.com/register)-kontoen din.
2. På **Konsoll** klikker du **Finn PlayStation**, velger konsollen din og kobler
   den sammen.
3. Bruk **Last ned** for å kopiere lagringer til PC-en og **Last opp** for å sende
   dem tilbake. For å erstatte en lagring som allerede ligger på PS5-en, bruker du
   **Erstatt en lagring som allerede er på PS5-en min** på siden Last opp.

**På Android** trykker du på **?** øverst (eller **Ny her? Slik fungerer det**
under Oppdag): Hjelp-siden går gjennom hvert trinn med merkede skjermbilder.
Nedlasting fungerer uten root; opplasting krever root, og **Gi root** på siden
Last opp åpner root-forespørselen (Magisk, KernelSU eller APatch). I en
Android-VM skriver du inn PS5-ens IP-adresse hvis søket ikke finner noe.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Brukerveiledningen](../docs/USER-GUIDE.md) dekker hvert trinn, Account-ID og
sammenkoblingsvalg, opplastinger, det lokale biblioteket og feilsøking.

<details>
<summary><b>Aktivitetslogg</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves' gratiskø direkte</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Innstillinger: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Innstillinger → Oracle: sett opp en jailbreaket PS5</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves-statistikk (hvert 5. sekund)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Innstillinger: støtt prosjektet</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Bygg fra kildekoden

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
| `npm run lint` | ESLint og sjekken av rendererens delte globale variabler. |
| `npm test` | Tester for Node, PowerShell (hvis installert), Python og den innebygde workeren. |
| `npm run preview` | Grensesnittet i en nettleser på http://127.0.0.1:4173/ med simulerte konsoller og lagringer (`?language=nb`, `&page=settings`, `&skin=cmp`; annen port: `npm run preview -- 4174`). Kobler seg aldri til en PS5 og skriver ingen `config.ini`. |
| `npm run dist` / `dist:portable` | Installasjonsfiler (se [build/windows/build.bat](../build/windows/build.bat) for den medfølgende Windows-Python). |

På Linux åpner opplastinger portene 1004–1006 via `pkexec` (PolicyKit); ikke kjør
hele appen som root.

Prosjektets oppbygning:

| Mappe | Innhold |
| --- | --- |
| `src-tauri/`, `src/` | Skrivebordsapp; `src/enhanced/` inneholder alt GarlicTransfer Enhanced legger til |
| `poc/` | Python-backend (Data Transfer-protokoll, bibliotek, lagringsredigering) |
| `android/`, `ios/` | Mobile porter |
| `build/` | Pakkeressurser (ikoner, Linux, macOS, `build/windows/`) |
| `scripts/` | Sjekker, oversettelsesverktøy, testkjørere |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tester; `tests/TESTING-COMMUNITY.md` er arket for testere |
| `readme/` | Denne README-en på appens 24 andre språk |
| `examples/` | Skalleksempler og mal |
| `docs/` | Brukerveiledning, arkitektur, skallformat, rapporter |

Innstillingene dine, GarlicSaves-påloggingen, lagringer og logger (`config.ini`,
`dt_downloads/`, `*.log`) ignoreres av Git, så de havner aldri i en commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) forklarer hvordan Tauri-appen,
Python-backenden og oraclene henger sammen, og hvordan nye versjoner av
GarlicTransfer flettes inn.

## Støtt prosjektet

GarlicTransfer Enhanced er gratis. Hvis det reddet fremgangen din, kan du støtte
menneskene som gjør det mulig:

| Hvem | Hva de gjør | Støtte |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves og driften av det | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Kø med frivillige workers | [Priority Queue](https://garlicsaves.com/donate/priority) (raskere jobber; i appen: Innstillinger → GarlicSaves Priority Queue) |

De samme lenkene finnes under **Innstillinger → Støtt prosjektet**.

## Takk til

GarlicTransfer Enhanced finnes takket være GarlicTransfer og folkene nedenfor.
Hver utgivelse nevner dem også.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves og nettverket av frivillige workers
  ([Ko-fi](https://ko-fi.com/earthonion)). Appikonet er en modernisert
  nytegning av GarlicSaves' hvitløk fra
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skall, CMP-oppsettet, lagringsredigeringen og mye mer
  upstream, pluss [#71](https://github.com/earthonion/GarlicTransfer/pull/71) i
  Enhanced (Koble sammen / Koble sammen på nytt / Glem, redigeringsfiler utenfor
  AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): iOS-appen ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) fram til versjon 0.4.30 av [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS), og guiden for å vedlikeholde den; vedlikeholdes nå av [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), som iOS-appen bruker.
- **nobunaga_ita** (Discord): tester den lokale workeren på en jailbreaket PS5.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstream-bidragsytere: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) og alle som har rapportert problemer eller sendt logger på Discord.
- Pull requests flettet inn i Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), Wilds-inventarleseren fra
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Gjenstandsnavn i Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) av [@kvasszn](https://github.com/kvasszn).
- Redigeringsverktøy for lagringer: Dark Souls I, II og III, Elden Ring og Nightreign av [@alfizari](https://github.com/alfizari) (Apache-2.0 og MIT), skrevet om i `src-tauri/core/src/save_editors/`.
- Titteldata for PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) av [@andshrew](https://github.com/andshrew) (MIT).

## Lisens

GPL-3.0, som GarlicTransfer. Se [LICENSE](../LICENSE). De medfølgende titteldataene
beholder sin egen MIT-lisens
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
