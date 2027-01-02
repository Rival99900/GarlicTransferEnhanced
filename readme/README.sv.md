<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Ladda ner PS5-sparfiler till datorn och skicka tillbaka dem, utan jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | **Svenska** | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Översättning av [den engelska README-filen](../README.md); vid skillnader gäller den engelska versionen.*

GarlicTransfer Enhanced är en fork av [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
av earthonion. Den pratar med PS5:an via Sonys Data Transfer-protokoll för att
ladda ner sparbehållare till en dator, redigera dem och skicka tillbaka dem till
en konsol med den senaste firmwaren. PPR-nycklarna kommer från GarlicSaves
frivilliga workers eller från din egen jailbreakade PS5.

> [!NOTE]
> **PS5:an måste ha den senaste firmwaren.** Använd inte en DNS som blockerar
> Sonys servrar med det här verktyget (samma notering som för GarlicTransfer).

> [!IMPORTANT]
> Det här är forskningsprogramvara. **Säkerhetskopiera dina sparfiler innan du
> laddar upp.** En uppladdning kan skriva över eller ta bort sparad data på
> konsolen, och arbetsflödet ber dig ta bort originalen först. Sidan **Hjälp** i
> appen förklarar varför.

> [!NOTE]
> GarlicTransfer Enhanced installeras bredvid det officiella GarlicTransfer. Vid
> första starten kopierar den dina GarlicTransfer-inställningar, sparade
> kontonamn och PS5-parkopplingar. Sparfiler hamnar i
> `Documents/GarlicTransferEnhanced`; sidan Bibliotek erbjuder att kopiera
> sparfilerna i `Documents/GarlicTransfer` (originalen behålls). Auktorisera den
> nya installationen en gång under **Inställningar → Oracle**.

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

## Det här lägger Enhanced till

Jämfört med GarlicTransfer 0.4.38. Enhanced-versioner följer GarlicTransfers
numrering och ligger över dess senaste version, därför är den första **0.4.30**.

- **Gjord för nybörjare**
  - Garlic Classic är standardskal.
  - En checklista ”Kom igång” på sidan Konsol, steg för ”Så fungerar det” på
    Ladda ner och Ladda upp, och en **Hjälp**-sida med sökning (första
    överföringen, säkerhet, GarlicSaves, OFW och JB, PS4-sparfiler, Account-ID,
    vanliga meddelanden) och ett formulär **Rapportera ett problem** som
    exporterar en felrapport utan personuppgifter.
  - En assistent på sidan Ladda upp för att ersätta en sparfil som redan finns
    på PS5:an (behåll en kopia, ta bort den på PS5:an, ladda upp).
  - En läsbar aktivitetslogg i färg: varje överföringssteg med enkla ord
    (sparlistan mottagen, redo att ladda ner, sparfiler skickade, PS5:an stänger
    Data Transfer), en tydlig mening för vanliga fel, protokollrader bara med
    ”Visa tekniska detaljer”.
  - Bekräftelser i appens egen dialog, i skalets färger, i stället för
    Windows-meddelanderutor.
  - Gränssnittet på 25 språk.
- **Sparfiler behåller sitt datum**: en sparfil som skickas till PS5:an visar sitt
  riktiga datum, inte 1970-01-01, och en nedladdning behåller PS5:ans datum på
  filen.
- **Externa PS4-sparfiler med sin nyckel**: **Lägg till extern sparfil…** tar
  sparfilen och dess `.bin` tillsammans och lägger själv till `.bin` bredvid en
  vald sparfil, även när du drar in den.
- **Parkoppling som väntar på kön**: **Inställningar → Parkopplingen väntar
  upp till** 5–30 minuter, på dator, Android och iOS; en lång GarlicSaves-kö
  avbryter den inte längre.
- **Skicka en i taget**: varje sparfil är en egen överföring, en som misslyckas
  stoppar inte nästa, och Historik grupperar kön.
- **Jämför med biblioteket** efter Bläddra (bara på PS5:an, bara på den här
  datorn, på båda) med **Ladda ner det som saknas**; biblioteksfilter (PS5 /
  PS4, storlek) och sortering; stjärnan och anteckningen för en sparfil i
  bibliotekslistan och i Historik.
- **Testarläge** i Hjälp för den som testar nya versioner (se
  [testarbladet](../tests/TESTING-COMMUNITY.md)); på en Chromebook förklarar appen
  att PS5:an inte når Linux-appar och länkar till Android-appen.
- **GarlicSaves gratiskö live**: en rad på Ladda ner, Ladda upp och Hjälp
  visar om gratiskön är stängd, öppen eller full, och när en full kö öppnar
  igen; korten blir gröna när den öppnar igen. Medan den är stängd stoppas
  överföringar direkt med ett tydligt meddelande (Priority Queue-medlemmar
  fortsätter). **Inställningar → Oracle → Ställ in en jailbreakad PS5…**
  skickar hjälparen till en jailbreakad PS5, testar dess nycklar och
  spartjänster och byter sedan appen till den.
- **Hittas inte PS5:an?** Hjälp kontrollerar i fem steg (samma nätverk som
  PS5:an, brandvägg, lediga portar, IPv6 link-local, VPN), vart och ett grönt,
  orange eller rött med sin åtgärd, och PS5:an på dess adress; i Windows åtgärdar
  **Reparera nätverket** de vanliga orsakerna (ett Avbryt i Windows brandväggsfönster,
  ett offentligt nätverk, gamla regler från portabla versioner) med ett enda
  administratörsgodkännande. När routern släpper sökningar över hela nätverket
  frågar appen varje adress i nätverket. Se
  [docs/network-setup.md](../docs/network-setup.md).
- **Fel som säger vad du ska göra**: en enkel rubrik och stegen, på gränssnittets
  språk, och ett Hjälp-svar om de vanliga felen; **En kod på PS5-skärmen?**
  förklarar en PS5-kod som skrivs in i Hjälp, med en länk till
  [GarlicSaves felsökning](https://garlicsaves.com/tools/error-lookup).
  Aktivitetsloggen sparas också på disk, en fil per start, och en krasch
  rapporteras vid nästa start.
- **Uppdateringar installerar sig själva** (Windows-installationen, den portabla
  Windows-exe:n, Linux-AppImage / .deb, macOS): appen laddar ner den nya versionen, kontrollerar
  kontrollsumman, installerar den och startar om.
- **Följer PS5:an**: efter varje överföring och var 30:e sekund i viloläge
  kontrollerar appen att den valda PS5:an fortfarande svarar, så att
  parkopplingen fungerar igen direkt efter att PS5:an startats om.
- **Startar snabbare och tar mindre plats**: sedan 0.6.0 är appen gjord med
  Tauri, Rust och TypeScript i stället för Electron. Den portabla
  Windows-exe:n gick från 113 MB till 26 MB.
- **Inga fler fastnade uppladdningar**: när sparfilerna är skickade avslutar en
  PS5 som stänger Data Transfer uppladdningen i stället för att låsa appen med
  ”another transfer is already running”. Konsolen som appen emulerar under en
  överföring visas inte längre som en andra PS5.
- **Säkerhetskopiera och skicka snabbare**: **Säkerhetskopiera alla sparfiler**
  med ett klick, och dra en sparfil, mapp eller ZIP till sidan Ladda upp, till och
  med före Förbered uppladdning. Varje filnamn som PS5:an skickar behålls
  (Phasmophobia, ”.txt”, ”.json”…), inte bara några kända ändelser. Externa
  sparfiler tar ett spel-ID för PS5 (PPSA) eller PS4 (CUSA) och visar sina filer
  och sin storlek; en spar-ZIP får ha sina filer i en mapp. Att gå tillbaka till
  Ladda ner medan en uppladdning förbereds håller sparlistan öppen.
- **En vettig uppladdningslista**: sparfiler grupperade per PS5-användare,
  bibliotekssparfiler från ett annat konto under det kontots namn, och
  **Uppdatera användare** för att läsa en användare som just lagts till på PS5:an.
- **Historik** över varje nedladdning och uppladdning (PS5, användare, sparfiler,
  tid, orsak till ett fel) med **Ladda ner / Skicka dessa sparfiler igen**.
- **Din PS5, dina namn**: ett namn och en färg för varje PS5, och
  **GarlicSaves-status** (väntande jobb i din kö, workers online) i sidofältet,
  med en fullständig statistikpanel ett klick bort, uppdaterad var 5:e sekund:
  gratiskön (väntande jobb mot gränsen på 500, röd när den är full eller stängd)
  eller, med Priority Queue, dina prioriterade jobb, plus alla GarlicSaves siffror.
  Sidofältet och panelen visar samma kö.
- **PS5-fel förklarade**: när PS5:an avslutar en överföring med ett fel visar
  loggen och ett fönster koden (till exempel NW-102264), vad den betyder och vad
  du ska göra. Uppladdning av en sparfil som signerats om för ett annat konto
  frågar först.
- **Inställningar till en annan dator** (export och import, aldrig
  GarlicSaves-nyckeln eller parkopplingarna), valfritt **Account-ID som läggs till
  för hand**, kortkommandon och en logg med sökning och filter.
- **Bibliotek på vilken enhet som helst**: ett bibliotek på en FAT32- eller
  exFAT-enhet (USB-minne, SD-kort) fungerar; sparfiler kopieras där enheten inte
  kan länka filer.
- **Rättningar skickade upstream**
  - ”Remember PS5 pairing”: en parkoppling som PS5:an vägrar läggs åt sidan och
    appen parkopplar igen, i stället för att misslyckas vid varje start med
    ”download backend exited with status 1”
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), i GarlicTransfer 0.4.23).
  - Uppladdningen misslyckas inte längre med ”save manifest for entry … contains
    no files” när PS5:an numrerat om sina sparfiler efter din nedladdning
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), från [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS-byggen har sin egen Python, och att auktorisera en installation
    fungerar även när webbläsaren inte kan öppnas
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSaves Priority Queue i Inställningar**: se om ditt konto har prioritet,
  planen, dagarna kvar, slutdatumet och förnyelsen, och skaffa, förnya, hantera
  eller avsluta den i ett fönster i appen, som iPhone-appens supporterkort.
- **Tydliga fel från nyckel-oraclet**: när GarlicWorker på en jailbreakad PS5
  inte skickar några nycklar (”0/40 bytes”) namnger appen nyckel-oraclet och
  säger att du ska kontrollera det eller slå på **Använd fjärr-oracle** igen;
  Inställningar → Oracle säger varifrån nycklarna kommer när det är avstängt.
- **Android**: en signeringsnyckel för alla versioner (uppdateringar installeras
  ovanpå från 0.5.0), ett eget app-ID bredvid upstreams, **Säkerhetskopiera allt**
  till en ZIP och tillbaka, nedladdningar som fortsätter med skärmen av, och en
  APK på 1,4 MB.
- **Android**: steget med strömknappen fungerar på PS5-firmware 14.40 och senare,
  och **Tekniska detaljer** i sessionsloggen (med **Kopiera logg**) visar var en
  överföring stannar.
- **Android för nybörjare**: en **Hjälp**-sida förklarar varje steg med
  markerade skärmbilder; på en rootad telefon öppnar **Ge root** den fråga från
  Magisk, KernelSU eller APatch som uppladdningen behöver; PS5:or hittas även från
  en Android-VM (sparade PS5:or, sedan varje adress i nätverket).
- **Uppladdning över IPv4** till en PS5 med hårdvaru-ID 3 vars nätverkskort saknar
  IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Stabilare GarlicSaves-jobb**: en upptagen eller kortvarigt onåbar server
  avslutar inte längre Data Transfer-sessionen. Förfrågningar görs om med
  tidsgräns, och HTML-felsidor kortas till en läsbar rad.
- **Körs bredvid den officiella appen** med egen datamapp, egna installationer och
  egen uppdateringskanal; den importerar dina inställningar en gång och erbjuder
  aldrig en upstream-version som ”uppdatering”.
- **Stödkort i Inställningar** med Ko-fi-sidorna för personerna bakom projektet.
- **Diagnostik**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) jämför två nedladdningar
  av samma sparfil, nu med den nuvarande strukturen `Saves/` +
  `Transfer-Metadata/`.
- **Inbyggd iOS-port** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) och Android-porten, bredvid
  skrivbordsappen.
- **För utvecklare**: `npm run verify` (syntaxkontroll, ESLint, kontroll av
  renderarens delade globala variabler, tester för Node, Python och den inbyggda
  workern), en [arkitekturguide](../docs/ARCHITECTURE.md) och en
  [ändringslogg](../CHANGELOG.md).

## Funktioner

- Hitta PS5-konsoler i nätverket eller ange en IP-adress för hand.
- Parkoppla en PS5 en gång och bläddra sedan bland dess sparfiler från
  startskärmen.
- Ladda ner en eller flera sparfiler; håll sessionen öppen för fler.
- Ladda upp flera sparfiler samtidigt till den användare du väljer.
- Lokalt bibliotek med sökning, import, export och dekrypterad ZIP-export.
- Sparredigerare: dekryptera, redigera filer, kryptera, signera om för ett annat
  konto, ReRegion.
- **Molnbackuper** (PC, Android, iOS): medlemmar i GarlicSaves Priority Queue får 25 GB för
  krypterade sparfiler online, utan PlayStation Plus. Filerna går till
  GarlicSaves, aldrig till Sony.
- **Välj sparfiler**: på sidan Hämtning visar ”Välj sparfiler…” sparfilerna i
  ett spel och hämtar bara dem du vill ha. **Animerade guider** visar vad du ska
  göra på PS5:an, och **förloppsfältet** högst upp (även på Android och iOS)
  följer varje steg.
- Sidan **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4- och PS5-sparfiler).
  Attribut, alla föremål med en 3D-bild, förråd, bossar, färdigheter och
  snabba ändringar: gudaläge, oändlig ammunition, det en trofé kräver. Varje
  ändring listas och kan ångras innan något skrivs. Efter redigerarna av
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) och
  [@alfizari](https://github.com/alfizari); de övriga är våra egna, se
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: garagets bilar i 3D (lägg till, delar, lack, skylt) och andra
    figurers utseende. **God of War**: runor med värden som går att ändra.
    **Bloodborne**: blodstenar, Gem Forge, kalkar.
  - **GTA V**: pengar, vapen, kläder, 809 fordon (även från GTA Online) med
    lack och delar, uppdrag, Strangers and Freaks, Director Mode.
  - Bibliotekets sparfiler är ordnade efter konto och plats, med namnet på
    PS5-användaren.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Detta är en ändrad version, inte den officiella: upphovspersonen gör, kontrollerar eller stöder den inte.
- Sidan **Guidad sparfil**: ersätt en PS5-sparfil med en från communityn (Save
  DB hos GarlicSaves) eller din egen, efter en säkerhetskopia av originalet.
  Med en lokal worker (en jailbreakad PS5) stannar allt i ditt nätverk, utan
  GarlicSaves-konto; bara sökningen efter gemenskapens sparfiler kontaktar
  GarlicSaves, och först när du ber om det.
- Skal (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) och
  tillägg från communityn, se [SKINS.md](../docs/SKINS.md).
- Gränssnitt på 25 språk: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil och Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 och 繁體中文.
- Spelnamn för PS4/PS5 offline tack vare
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: en skrivskyddad lista över föremålen i varje jägares Item
  Box, väskor och utrustningar när du öppnar `data001Slot.bin` i sparredigeraren
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), utan
  Ollama-assistenten).

## Ladda ner

Hämta den senaste versionen från [releasesidan](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| System | Fil |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (installation) eller `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (ingen installation, kör den från valfri mapp; första starten av en version packar upp den en gång, senare starter går direkt) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (uppladdning kräver root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ad hoc-signerad: installera med SideStore, AltStore, Sideloadly eller iloader) |

iOS-appen byggs från [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (tidigare jxz4y) startade den och slutade arbeta med den i december 2026: den underhålls här sedan version 0.6.4 ([guide för den som underhåller](../ios/MAINTAINER_GUIDE.md)). Den har samma versionsnummer som de andra apparna och hittar sina uppdateringar i det här repots utgåvor. Angel Garlic och Enhanced Garlic finns som alternativa ikoner.

> **Kommer du från 0.6.3 eller äldre?** Installera 0.6.4 ovanpå en gång: appen letade efter uppdateringar i ett repo som inte längre finns. Dina sparfiler och inställningar blir kvar.

Öppna en av de här knapparna på iPhonen för att lägga till källan i din
signeringsapp och få uppdateringarna där:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Käll-URL att kopiera för hand</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Om den gamla källan från jxz4y fortfarande finns i din signeringsapp, ta bort den: den svarar inte längre, och en signeringsapp kan vägra en andra källa för samma app.
- AltStore PAL stöds inte; använd AltStore Classic eller SideStore.
- Sideloadly och iloader installerar i stället IPA-filen från releasen (utan
  källa).

</details>

Windows-installationen, den portabla exe:n och AppImage / `.deb` / macOS uppdaterar sig själva via
frågan som visas vid start eller **Sök efter uppdateringar** längst ner i
Inställningar.

Du behöver en PS5 och en dator i samma lokala nätverk, och antingen ett
GarlicSaves-konto eller en jailbreakad PS5 för det lokala oraclet.

> **GarlicSaves**: Den kostnadsfria kön rymmer upp till 500 väntande jobb, som
> alla delar på. När den är full stänger den en stund och öppnar sedan av sig
> själv. Prioriterade jobb använder en egen kö. Parkoppling och överföringar
> använder PPR-nycklar: just nu är 15 kostnadsfria var 12:e timme. Sidan Account
> hos GarlicSaves visar vad som är kvar. Molnet ingår i månadsplanen som förnyas
> och i planerna på 65 dagar, 4 månader och 1 år. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Snabbstart

Checklistan **Kom igång** på sidan Konsol guidar dig genom de här stegen och gör
varje steg grönt när det är klart:

1. Under **Inställningar → Oracle**, klicka på **Auktorisera den här
   installationen** och godkänn den med ditt
   [GarlicSaves](https://garlicsaves.com/register)-konto.
2. På **Konsol**, klicka på **Hitta PlayStation**, välj din konsol och
   parkoppla den.
3. Använd **Ladda ner** för att kopiera sparfiler till datorn och **Ladda upp**
   för att skicka tillbaka dem. För att ersätta en sparfil som redan finns på
   PS5:an, använd **Ersätt en sparfil som redan finns på min PS5** på sidan
   Ladda upp.

**På Android** trycker du på **?** högst upp (eller **Ny här? Så fungerar det**
under Upptäck): Hjälp-sidan går igenom varje steg med markerade skärmbilder.
Nedladdning fungerar utan root; uppladdning kräver root, och **Ge root** på
sidan Ladda upp öppnar root-frågan (Magisk, KernelSU eller APatch). I en
Android-VM skriver du PS5:ans IP-adress om sökningen inte hittar något.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Användarguiden](../docs/USER-GUIDE.md) går igenom varje steg, Account-ID och
parkopplingsalternativ, uppladdningar, det lokala biblioteket och felsökning.

<details>
<summary><b>Aktivitetslogg</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves gratiskö live</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Inställningar: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Inställningar → Oracle: ställ in en jailbreakad PS5</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves-statistik (var 5:e sekund)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Inställningar: stöd projektet</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Bygg från källkod

Krav: Rust, Node.js 22+ (22 rekommenderas), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Kommando | Syfte |
| --- | --- |
| `npm run verify` | Allt nedan, som i CI. |
| `npm run lint` | ESLint och kontrollen av renderarens delade globala variabler. |
| `npm test` | Tester för Node, PowerShell (om installerat), Python och den inbyggda workern. |
| `npm run preview` | Gränssnittet i en webbläsare på http://127.0.0.1:4173/ med simulerade konsoler och sparfiler (`?language=sv`, `&page=settings`, `&skin=cmp`; annan port: `npm run preview -- 4174`). Ansluter aldrig till en PS5 och skriver ingen `config.ini`. |
| `npm run dist` / `dist:portable` | Installationsprogram (se [build/windows/build.bat](../build/windows/build.bat) för den medföljande Windows-Python). |

På Linux öppnar uppladdningar portarna 1004–1006 via `pkexec` (PolicyKit); kör
inte hela appen som root.

Projektets struktur:

| Mapp | Innehåll |
| --- | --- |
| `src-tauri/`, `src/` | Skrivbordsapp; `src/enhanced/` innehåller allt som GarlicTransfer Enhanced lägger till |
| `poc/` | Python-backend (Data Transfer-protokoll, bibliotek, sparredigerare) |
| `android/`, `ios/` | Mobila portar |
| `build/` | Paketeringsresurser (ikoner, Linux, macOS, `build/windows/`) |
| `scripts/` | Kontroller, översättningsverktyg, testkörare |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tester; `tests/TESTING-COMMUNITY.md` är bladet för testare |
| `readme/` | Den här README-filen på appens 24 andra språk |
| `examples/` | Skalexempel och mall |
| `docs/` | Användarguide, arkitektur, skalformat, rapporter |

Dina inställningar, GarlicSaves-uppgifter, sparfiler och loggar (`config.ini`,
`dt_downloads/`, `*.log`) ignoreras av Git, så de hamnar aldrig i en commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) förklarar hur Tauri-appen,
Python-backenden och oraclen hänger ihop, och hur nya versioner av GarlicTransfer
slås ihop.

## Stöd projektet

GarlicTransfer Enhanced är gratis. Om det räddade dina framsteg kan du stödja
personerna som gör det möjligt:

| Vem | Vad de gör | Stöd |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves och dess drift | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Kö med frivilliga workers | [Priority Queue](https://garlicsaves.com/donate/priority) (snabbare jobb; i appen: Inställningar → GarlicSaves Priority Queue) |

Samma länkar finns under **Inställningar → Stöd projektet**.

## Tack till

GarlicTransfer Enhanced finns tack vare GarlicTransfer och personerna nedan.
Varje release nämner dem också.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves och nätverket av frivilliga workers
  ([Ko-fi](https://ko-fi.com/earthonion)). Appikonen är en moderniserad
  omritning av GarlicSaves vitlök från
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skal, CMP-layouten, sparredigeraren och mycket mer
  upstream, plus [#71](https://github.com/earthonion/GarlicTransfer/pull/71) i
  Enhanced (Parkoppla / Parkoppla igen / Glöm, redigerarens filer utanför
  AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): iOS-appen ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) fram till version 0.4.30 av [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS), och guiden för att underhålla den; underhålls nu av [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), som iOS-appen använder.
- **nobunaga_ita** (Discord): testar den lokala workern på en jailbreakad PS5.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstream-bidragsgivare: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) och alla som rapporterat problem eller skickat loggar på Discord.
- Pull requests sammanslagna i Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), Wilds-inventarieläsaren från
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Föremålsnamn i Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) av [@kvasszn](https://github.com/kvasszn).
- Redigerare för sparfiler: Dark Souls I, II och III, Elden Ring och Nightreign av [@alfizari](https://github.com/alfizari) (Apache-2.0 och MIT), omskrivna i `src-tauri/core/src/save_editors/`.
- Titeldata för PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) av [@andshrew](https://github.com/andshrew) (MIT).

## Licens

GPL-3.0, som GarlicTransfer. Se [LICENSE](../LICENSE). Den medföljande titeldatan
behåller sin egen MIT-licens
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
