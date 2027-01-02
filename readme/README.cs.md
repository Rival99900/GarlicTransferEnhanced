<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Stahujte uložené hry z PS5 do počítače a nahrávejte je zpět, bez jailbreaku.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | **Čeština** | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Překlad [anglického README](../README.md); při rozdílech platí anglická verze.*

GarlicTransfer Enhanced je fork projektu [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
od earthonion. Komunikuje s PS5 přes protokol Data Transfer od Sony: stahuje
kontejnery uložených her do počítače, umožňuje je upravit a posílá je zpět do
konzole s nejnovějším firmwarem. Klíče PPR pocházejí od dobrovolných workerů
GarlicSaves nebo z vaší vlastní PS5 s jailbreakem.

> [!NOTE]
> **PS5 musí mít nejnovější firmware.** S tímto nástrojem nepoužívejte DNS, které
> blokuje servery Sony (stejná poznámka jako u GarlicTransfer).

> [!IMPORTANT]
> Jde o výzkumný software. **Před nahráním si uložené hry zálohujte.** Nahrání
> může přepsat nebo odstranit data v konzoli a postup vás nejprve požádá o
> smazání původních uložených her. Stránka **Nápověda** v aplikaci vysvětluje
> proč.

> [!NOTE]
> GarlicTransfer Enhanced se instaluje vedle oficiálního GarlicTransfer. Při prvním
> spuštění zkopíruje vaše nastavení GarlicTransfer, uložené názvy účtů a párování
> PS5. Uložené hry se ukládají do `Documents/GarlicTransferEnhanced`; stránka
> Knihovna nabídne zkopírování uložených her z `Documents/GarlicTransfer`
> (originály zůstanou). Novou instalaci jednou autorizujte v **Nastavení →
> Oracle**.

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

## Co přidává Enhanced

Ve srovnání s GarlicTransfer 0.4.38. Verze Enhanced sledují číslování
GarlicTransfer a zůstávají nad jeho nejnovější verzí, proto je první verze
**0.4.30**.

- **Pro začátečníky**
  - Garlic Classic je výchozí vzhled.
  - Kontrolní seznam „Začínáme“ na stránce Konzole, kroky „Jak to funguje“ na
    stránkách Stahování a Nahrávání a stránka **Nápověda** s vyhledáváním (první
    přenos, bezpečnost, GarlicSaves, OFW a JB, uložené hry PS4, Account ID, běžné
    zprávy) a formulář **Nahlásit problém**, který exportuje hlášení chyby bez
    osobních údajů.
  - Průvodce na stránce Nahrávání pro nahrazení uložené hry, která už v PS5 je
    (ponechat kopii, smazat ji v PS5, nahrát).
  - Čitelný barevný záznam činnosti: každý krok přenosu jednoduchými slovy
    (seznam uložených her přijat, připraveno ke stažení, uložené hry odeslány, PS5
    ukončuje Data Transfer), jasná věta u běžných chyb, řádky protokolu jen s
    volbou „Zobrazit technické podrobnosti“.
  - Potvrzení ve vlastním okně aplikace v barvách vzhledu místo okének Windows.
  - Rozhraní ve 25 jazycích.
- **Uložené hry si zachovají datum**: uložená hra odeslaná do PS5 ukazuje své
  skutečné datum, už ne 1. 1. 1970, a stažení zachová u souboru datum z PS5.
- **Externí uložené hry PS4 s jejich klíčem**: **Přidat externí uloženou hru…**
  vezme uloženou hru a její `.bin` společně a `.bin` vedle vybrané uložené hry
  přidá sám, i při přetažení.
- **Párování, které počká na frontu**: **Nastavení → Párování čeká až** 5 až 30
  minut, na počítači, Androidu i iOS; dlouhá fronta GarlicSaves ho už nepřeruší.
- **Odesílat po jedné**: každá uložená hra je samostatný přenos, neúspěšný
  nezastaví další a Historie frontu seskupí.
- **Porovnat s Knihovnou** po Procházení (jen v PS5, jen v tomto počítači, v
  obou) s volbou **Stáhnout chybějící**; filtry Knihovny (PS5 / PS4, velikost) a
  řazení; hvězdička a poznámka uložené hry v seznamu Knihovny a v Historii.
- **Režim testera** v Nápovědě pro ty, kdo testují nové verze (viz
  [list testera](../tests/TESTING-COMMUNITY.md)); na Chromebooku aplikace vysvětlí,
  že PS5 se k linuxovým aplikacím nedostane, a odkáže na aplikaci pro Android.
- **Bezplatná fronta GarlicSaves živě**: řádek na stránkách Stahování,
  Nahrávání a Nápověda ukazuje, zda je bezplatná fronta zavřená, otevřená nebo
  plná a kdy se plná fronta znovu otevře; karty zezelenají, když se znovu
  otevře. Dokud je zavřená, přenosy se hned zastaví s jasnou zprávou (členové
  Priority Queue pokračují). **Nastavení → Oracle → Nastavit PS5 s
  jailbreakem…** pošle pomocníka do PS5 s jailbreakem, otestuje její klíče a
  služby uložených her a pak na ni aplikaci přepne.
- **PS5 se nenašla?** Nápověda kontroluje v pěti krocích (stejná síť jako PS5,
  brána firewall, volné porty, IPv6 link-local, VPN), každý zeleně, oranžově nebo
  červeně s příslušnou akcí, a také PS5 na její adrese; ve Windows **Opravit síť**
  odstraní obvyklé příčiny (Zrušit v okně brány Windows Firewall, veřejná síť,
  stará pravidla přenosných verzí) jediným souhlasem správce. Když router zahazuje
  hledání v celé síti, aplikace se zeptá každé adresy v síti. Viz
  [docs/network-setup.md](../docs/network-setup.md).
- **Chyby, které řeknou, co dělat**: jednoduchý nadpis a kroky v jazyce rozhraní
  a odpověď v Nápovědě k běžným chybám; **Kód na obrazovce PS5?** vysvětlí kód
  PS5 zadaný v Nápovědě a odkáže na
  [vyhledávání chyb GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Záznam činnosti se ukládá i na disk, jeden soubor na spuštění, a pád se ohlásí
  při dalším spuštění.
- **Aktualizace se instalují samy** (instalátor pro Windows, přenosný exe pro
  Windows, AppImage / .deb pro Linux, macOS): aplikace stáhne novou verzi, ověří kontrolní
  součet, nainstaluje ji a restartuje se.
- **Sleduje PS5**: po každém přenosu a v klidu každých 30 sekund aplikace
  kontroluje, zda vybraná PS5 stále odpovídá, takže párování funguje hned po
  restartu PS5.
- **Rychlejší start a menší instalace**: od verze 0.6.0 je aplikace postavená
  na Tauri, Rustu a TypeScriptu místo Electronu. Přenosný exe pro Windows se
  zmenšil ze 113 MB na 26 MB.
- **Žádné zaseknuté nahrávání**: po odeslání uložených her PS5, která ukončí Data
  Transfer, nahrávání dokončí, místo aby aplikaci zablokovala hláškou „another
  transfer is already running“. Konzole, kterou aplikace během přenosu emuluje,
  se už nezobrazuje jako druhá PS5.
- **Rychlejší zálohy a odesílání**: **Zálohovat všechny uložené hry** jedním
  kliknutím a přetažení souboru uložené hry, složky nebo ZIPu na stránku
  Nahrávání, i před Připravit nahrávání. Každý název souboru, který PS5 pošle,
  zůstane zachován (Phasmophobia, „.txt“, „.json“…), nejen několik známých
  přípon. Externí uložené hry přijímají ID hry PS5 (PPSA) nebo PS4 (CUSA) a
  ukazují své soubory a velikost; ZIP s uloženou hrou může mít soubory ve složce.
  Návrat na Stahování během přípravy nahrávání ponechá seznam uložených her
  otevřený.
- **Smysluplný seznam k nahrání**: uložené hry seskupené podle uživatele PS5,
  uložené hry Knihovny jiného účtu pod názvem toho účtu a **Obnovit uživatele**
  načte uživatele právě přidaného do PS5.
- **Historie** každého stažení a nahrání (PS5, uživatel, uložené hry, čas,
  důvod selhání) s volbou **Stáhnout / Odeslat tyto uložené hry znovu**.
- **Vaše PS5, vaše názvy**: název a barva pro každou PS5 a **stav GarlicSaves**
  (čekající úlohy ve vaší frontě, workery online) v postranním panelu, s úplným
  panelem statistik na jedno kliknutí, obnovovaným každých 5 sekund: bezplatná
  fronta (čekající úlohy vůči limitu 500, červeně, když je plná nebo zavřená),
  nebo s Priority Queue vaše prioritní úlohy, plus všechna čísla GarlicSaves.
  Postranní panel i panel statistik ukazují stejnou frontu.
- **Vysvětlené chyby PS5**: když PS5 ukončí přenos chybou, záznam a okno ukážou
  její kód (třeba NW-102264), co znamená a co dělat. Nahrání uložené hry znovu
  podepsané pro jiný účet se nejdřív zeptá.
- **Nastavení na jiný počítač** (export a import, nikdy klíč GarlicSaves ani
  párování), libovolné **ručně přidané Account ID**, klávesové zkratky a záznam s
  vyhledáváním a filtry.
- **Knihovna na libovolném disku**: Knihovna na disku FAT32 nebo exFAT (USB
  flash disk, SD karta) funguje; uložené hry se zkopírují tam, kde disk neumí
  propojit soubory.
- **Opravy odeslané do upstreamu**
  - „Remember PS5 pairing“: párování, které PS5 odmítne, se odloží a aplikace se
    spáruje znovu, místo aby při každém spuštění selhala s „download backend
    exited with status 1“
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), v GarlicTransfer 0.4.23).
  - Nahrávání už neselže s „save manifest for entry … contains no files“, když
    PS5 po vašem stažení přečíslovala uložené hry
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), z [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Sestavení pro macOS mají vlastní Python a autorizace instalace funguje, i když
    se prohlížeč neotevře ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue GarlicSaves v Nastavení**: podívejte se, zda má váš účet
  prioritu, tarif, zbývající dny, datum konce a obnovení, a pořiďte si ji,
  obnovte, spravujte nebo zrušte v okně aplikace, jako kartu podporovatele v
  aplikaci pro iPhone.
- **Jasné chyby orákula klíčů**: když GarlicWorker na PS5 s jailbreakem nepošle
  žádné klíče („0/40 bytes“), aplikace orákulum klíčů pojmenuje a poradí ho
  zkontrolovat nebo znovu zapnout **Použít vzdálené orákulum**; Nastavení →
  Oracle říká, odkud klíče pocházejí, když je vypnuté.
- **Android**: jeden podpisový klíč pro všechny verze (aktualizace se od 0.5.0
  instalují přes stávající), vlastní ID aplikace vedle upstreamu, **Zálohovat
  vše** do ZIPu a zpět, stahování pokračující s vypnutou obrazovkou a APK o
  velikosti 1,4 MB.
- **Android**: krok s vypínacím tlačítkem funguje na firmwaru PS5 14.40 a
  novějším a **Technické podrobnosti** v záznamu relace (s **Kopírovat záznam**)
  ukazují, kde se přenos zastaví.
- **Android pro začátečníky**: stránka **Nápověda** vysvětluje každý krok na
  označených snímcích obrazovky; na rootnutém telefonu **Udělit root** otevře
  žádost Magisk, KernelSU nebo APatch, kterou nahrávání potřebuje; PS5 se najdou i
  z virtuálního počítače s Androidem (zapamatované PS5, pak každá adresa sítě).
- **Nahrávání přes IPv4** do PS5 s hardware ID 3, jejíž síťový adaptér nemá IPv6
  ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Stabilnější úlohy GarlicSaves**: vytížený nebo krátce nedostupný server už
  neukončí relaci Data Transfer. Požadavky se opakují s časovým limitem a chybové
  stránky HTML se zkrátí na jeden čitelný řádek.
- **Běží vedle oficiální aplikace** s vlastní datovou složkou, instalátory a
  kanálem aktualizací; vaše nastavení importuje jednou a nikdy nenabídne verzi
  z upstreamu jako „aktualizaci“.
- **Karta podpory v Nastavení** se stránkami Ko-fi lidí, kteří za projektem
  stojí.
- **Diagnostika**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) porovná dvě stažení
  stejné uložené hry, nyní se současnou strukturou `Saves/` +
  `Transfer-Metadata/`.
- **Nativní verze pro iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) a verze pro Android vedle
  desktopové aplikace.
- **Pro vývojáře**: `npm run verify` (kontrola syntaxe, ESLint, kontrola
  sdílených globálních proměnných rendereru, testy Node, Pythonu a nativního
  workeru), [průvodce architekturou](../docs/ARCHITECTURE.md) a
  [seznam změn](../CHANGELOG.md).

## Funkce

- Vyhledání konzolí PS5 v síti nebo ruční zadání IP adresy.
- Jednorázové spárování PS5 a pak procházení jejích uložených her z domovské
  obrazovky.
- Stažení jedné nebo více uložených her; relace může zůstat otevřená pro další.
- Nahrání více uložených her najednou vybranému uživateli.
- Místní knihovna s vyhledáváním, importem, exportem a exportem dešifrovaného
  ZIPu.
- Editor uložených her: dešifrování, úprava souborů, šifrování, nové podepsání
  pro jiný účet, ReRegion.
- **Cloudové zálohy** (PC, Android, iOS): členové GarlicSaves Priority Queue mají 25 GB na
  šifrované uložené hry online, bez PlayStation Plus. Soubory jdou na
  GarlicSaves, nikdy k Sony.
- **Výběr pozic**: na stránce Stahování zobrazí „Vybrat pozice…“ uložené pozice
  hry a stáhne jen ty, které chcete. **Animované návody** ukazují, co udělat na
  PS5, a **ukazatel průběhu** nahoře (i na Androidu a iOS) sleduje každý krok.
- Stránka **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (uložené hry PS4 a PS5).
  Atributy, všechny předměty s 3D obrázkem, truhla, bossové, dovednosti a
  rychlé změny: režim boha, nekonečná munice, co vyžaduje trofej. Každá změna
  je v seznamu a lze ji před zápisem vrátit. Podle editorů od
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) a
  [@alfizari](https://github.com/alfizari); ostatní jsou naše, viz
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: auta z garáže ve 3D (přidat, díly, lak, značka) a vzhled
    jiných postav. **God of War**: runy s upravitelnými statistikami.
    **Bloodborne**: krvavé drahokamy, Gem Forge, kalichy.
  - **GTA V**: peníze, zbraně, oblečení, 809 vozidel (i z GTA Online) s lakem
    a díly, mise, Strangers and Freaks, režim režiséra.
  - Uložené pozice z Knihovny jsou seřazené podle účtu a pozice, se jménem
    uživatele PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Toto je upravená verze, ne oficiální: její autor ji nevytváří, nekontroluje ani nepodporuje.
- Stránka **Uložená hra s průvodcem**: nahraďte uloženou hru z PS5 hrou od
  komunity (Save DB na GarlicSaves) nebo vlastní, po záloze originálu. S
  lokálním workerem (PS5 s jailbreakem) zůstane vše ve vaší síti a účet
  GarlicSaves není potřeba; s GarlicSaves se spojí jen hledání komunitních
  uložených her, a až poté, co o něj požádáte.
- Vzhledy (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) a
  doplňky komunity, viz [SKINS.md](../docs/SKINS.md).
- Rozhraní ve 25 jazycích: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil a Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 a 繁體中文.
- Názvy her PS4/PS5 offline díky
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: seznam předmětů v truhle, brašnách a výbavách každého
  lovce jen pro čtení po otevření `data001Slot.bin` v editoru uložených her
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), bez asistenta
  Ollama).

## Stažení

Nejnovější verzi najdete na [stránce vydání](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Systém | Soubor |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (instalátor) nebo `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (bez instalace, spustitelný z libovolné složky; první spuštění verze ji jednou rozbalí, další jsou okamžitá) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (nahrávání vyžaduje root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, podepsáno ad hoc: nainstalujte přes SideStore, AltStore, Sideloadly nebo iloader) |

Aplikace pro iOS se sestavuje z [`ios/`](../ios/README.md). Začal ji [@jxzvyy](https://github.com/jxzvyy) (dříve jxz4y), který s prací na ní v prosinci 2026 skončil: od verze 0.6.4 se udržuje zde ([průvodce správce](../ios/MAINTAINER_GUIDE.md)). Má stejné číslo verze jako ostatní aplikace a aktualizace hledá ve vydáních tohoto repozitáře. Angel Garlic a Enhanced Garlic jsou k dispozici jako alternativní ikony.

> **Máte verzi 0.6.3 nebo starší?** Nainstalujte přes ni jednou verzi 0.6.4: aplikace hledala aktualizace v repozitáři, který už neexistuje. Uložené pozice i nastavení zůstanou.

Chcete-li dostávat aktualizace na iPhonu, otevřete na něm jedno z těchto
tlačítek a přidejte zdroj do své podepisovací aplikace:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Adresa zdroje k ručnímu zkopírování</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Pokud je starý zdroj jxz4y stále ve vaší podepisovací aplikaci, odeberte ho: už neodpovídá a podepisovací aplikace může odmítnout druhý zdroj pro stejnou aplikaci.
- AltStore PAL není podporován; použijte AltStore Classic nebo SideStore.
- Sideloadly a iloader místo toho nainstalují IPA z vydání (bez zdroje).

</details>

Instalátor pro Windows, přenosný exe a AppImage / `.deb` / macOS se aktualizují samy z výzvy při
spuštění nebo přes **Zkontrolovat aktualizace** dole v Nastavení.

Potřebujete PS5 a počítač ve stejné místní síti a buď účet GarlicSaves, nebo PS5
s jailbreakem pro místní orákulum.

> **GarlicSaves**: Do bezplatné fronty se vejde až 500 čekajících úloh, společně
> pro všechny. Když se zaplní, na chvíli se zavře a pak se sama otevře.
> Prioritní úlohy používají samostatnou frontu. Párování a přenosy používají
> klíče PPR: zatím je 15 zdarma každých 12 hodin. Stránka Account na GarlicSaves
> ukazuje, kolik zbývá. Cloud patří k měsíčnímu plánu s obnovováním a k plánům
> na 65 dní, 4 měsíce a 1 rok. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Rychlý start

Kontrolní seznam **Začínáme** na stránce Konzole vás provede těmito kroky a každý
dokončený krok označí zeleně:

1. V **Nastavení → Oracle** klikněte na **Autorizovat tuto instalaci** a
   potvrďte ji svým účtem [GarlicSaves](https://garlicsaves.com/register).
2. Na stránce **Konzole** klikněte na **Najít PlayStation**, vyberte svou konzoli
   a spárujte ji.
3. Pomocí **Stahování** kopírujte uložené hry do počítače a pomocí **Nahrávání**
   je posílejte zpět. Chcete-li nahradit uloženou hru, která už v PS5 je, použijte
   **Nahradit uloženou hru, která už je v mé PS5** na stránce Nahrávání.

**V Androidu** klepněte nahoře na **?** (nebo na **Jste tu nově? Jak to funguje**
na stránce Objevit): stránka Nápověda projde každý krok na označených snímcích.
Stahování funguje bez rootu; nahrávání root vyžaduje a **Udělit root** na stránce
Nahrávání otevře žádost o root (Magisk, KernelSU nebo APatch). Ve virtuálním
počítači s Androidem zadejte IP adresu PS5, pokud vyhledávání nic nenajde.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Uživatelská příručka](../docs/USER-GUIDE.md) popisuje každý krok, Account ID a
možnosti párování, nahrávání, místní knihovnu a řešení potíží.

<details>
<summary><b>Záznam činnosti</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Bezplatná fronta GarlicSaves živě</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Nastavení: Priority Queue GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Nastavení → Oracle: nastavení PS5 s jailbreakem</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Statistiky GarlicSaves (každých 5 sekund)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Nastavení: podpořte projekt</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Sestavení ze zdrojového kódu

Požadavky: Rust, Node.js 22+ (doporučeno 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Příkaz | Účel |
| --- | --- |
| `npm run verify` | Vše níže, stejně jako CI. |
| `npm run lint` | ESLint a kontrola sdílených globálních proměnných rendereru. |
| `npm test` | Testy Node, PowerShellu (je-li nainstalován), Pythonu a nativního workeru. |
| `npm run preview` | Rozhraní v prohlížeči na http://127.0.0.1:4173/ se simulovanými konzolemi a uloženými hrami (`?language=cs`, `&page=settings`, `&skin=cmp`; jiný port: `npm run preview -- 4174`). Nikdy se nepřipojí k PS5 a nezapíše `config.ini`. |
| `npm run dist` / `dist:portable` | Instalátory (viz [build/windows/build.bat](../build/windows/build.bat) pro přibalený Python pro Windows). |

V Linuxu nahrávání otevírá porty 1004–1006 přes `pkexec` (PolicyKit);
nespouštějte celou aplikaci jako root.

Struktura projektu:

| Složka | Obsah |
| --- | --- |
| `src-tauri/`, `src/` | Desktopová aplikace; `src/enhanced/` obsahuje vše, co přidává GarlicTransfer Enhanced |
| `poc/` | Backend v Pythonu (protokol Data Transfer, knihovna, editor uložených her) |
| `android/`, `ios/` | Mobilní verze |
| `build/` | Zdroje pro balení (ikony, Linux, macOS, `build/windows/`) |
| `scripts/` | Kontroly, nástroje pro překlady, spouštění testů |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Testy; `tests/TESTING-COMMUNITY.md` je list pro testery |
| `readme/` | Toto README v dalších 24 jazycích aplikace |
| `examples/` | Příklady a šablona vzhledů |
| `docs/` | Uživatelská příručka, architektura, formát vzhledů, zprávy |

Vaše nastavení, přihlašovací údaje GarlicSaves, uložené hry a záznamy
(`config.ini`, `dt_downloads/`, `*.log`) Git ignoruje, takže se nikdy nedostanou
do commitu.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) vysvětluje, jak spolu fungují
aplikace Tauri, backend v Pythonu a orákula a jak slučovat nové verze
GarlicTransfer.

## Podpořte projekt

GarlicTransfer Enhanced je zdarma. Pokud zachránil váš postup, můžete podpořit
lidi, díky kterým existuje:

| Kdo | Co dělá | Podpora |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves a jeho hosting | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Fronta dobrovolných workerů | [Priority Queue](https://garlicsaves.com/donate/priority) (rychlejší úlohy; v aplikaci: Nastavení → Priority Queue GarlicSaves) |

Stejné odkazy jsou v **Nastavení → Podpořte projekt**.

## Poděkování

GarlicTransfer Enhanced existuje díky GarlicTransfer a lidem níže. Každé vydání
je také uvádí.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves a síť dobrovolných workerů
  ([Ko-fi](https://ko-fi.com/earthonion)). Ikona aplikace je modernizované
  překreslení česneku GarlicSaves z
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): vzhledy, rozložení CMP, editor uložených her a mnoho
  dalšího v upstreamu, k tomu
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) v Enhanced
  (Spárovat / Spárovat znovu / Zapomenout, soubory editoru mimo AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): aplikace pro iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) až do verze 0.4.30 v [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) a průvodce k její údržbě; nyní ji udržuje [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), který používá aplikace pro iOS.
- **nobunaga_ita** (Discord): testuje místní worker na PS5 s jailbreakem.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Přispěvatelé upstreamu: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) a všichni, kdo na Discordu hlásili problémy nebo posílali záznamy.
- Pull requesty sloučené do Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), čtečka inventáře Wilds z
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Názvy předmětů Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) od [@kvasszn](https://github.com/kvasszn).
- Editory pozic: Dark Souls I, II a III, Elden Ring a Nightreign od [@alfizari](https://github.com/alfizari) (Apache-2.0 a MIT), přepsané v `src-tauri/core/src/save_editors/`.
- Data titulů PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) od [@andshrew](https://github.com/andshrew) (MIT).

## Licence

GPL-3.0, stejně jako GarlicTransfer. Viz [LICENSE](../LICENSE). Přibalená data titulů
mají vlastní licenci MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
