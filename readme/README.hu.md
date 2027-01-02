<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Töltse le a PS5 mentéseit a számítógépre, és töltse vissza őket, jailbreak nélkül.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | **Magyar** | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Az [angol README](../README.md) fordítása; eltérés esetén az angol változat az irányadó.*

A GarlicTransfer Enhanced earthonion [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
projektjének forkja. A Sony Data Transfer protokollján kommunikál a PS5-tel:
letölti a mentéstárolókat a számítógépre, lehetővé teszi a szerkesztésüket, majd
visszaküldi őket a legújabb firmware-t futtató konzolra. A PPR-kulcsok a
GarlicSaves önkéntes workereitől vagy a saját jailbreakelt PS5-jéről érkeznek.

> [!NOTE]
> **A PS5-nek a legújabb firmware-t kell futtatnia.** Ne használjon ezzel az
> eszközzel a Sony szervereit blokkoló DNS-t (ugyanaz a megjegyzés, mint a
> GarlicTransfernél).

> [!IMPORTANT]
> Ez kutatási célú szoftver. **Feltöltés előtt készítsen biztonsági mentést a
> mentéseiről.** A feltöltés felülírhatja vagy törölheti a konzolon lévő
> adatokat, és a folyamat először az eredeti mentések törlését kéri. Az alkalmazás
> **Súgó** oldala elmagyarázza, miért.

> [!NOTE]
> A GarlicTransfer Enhanced a hivatalos GarlicTransfer mellé települ. Az első
> indításkor átmásolja a GarlicTransfer beállításait, a mentett fiókneveket és a
> PS5-párosításokat. A mentések a `Documents/GarlicTransferEnhanced` mappába
> kerülnek; a Könyvtár oldal felajánlja a `Documents/GarlicTransfer` mentéseinek
> átmásolását (az eredetiek megmaradnak). Az új telepítést egyszer engedélyezze a
> **Beállítások → Oracle** menüpontban.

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

## Amit az Enhanced hozzáad

A GarlicTransfer 0.4.38-hoz képest. Az Enhanced verziói a GarlicTransfer
számozását követik, és mindig a legújabb verziója fölött maradnak, ezért az első a
**0.4.30**.

- **Kezdőknek készült**
  - Az alapértelmezett téma a Garlic Classic.
  - „Első lépések” ellenőrzőlista a Konzol oldalon, „Hogyan működik” lépések a
    Letöltés és Feltöltés oldalon, és kereshető **Súgó** oldal (első átvitel,
    biztonság, GarlicSaves, OFW és JB, PS4-mentések, Account ID, gyakori üzenetek),
    valamint **Probléma bejelentése** űrlap, amely személyes adatok nélkül exportál
    hibajelentést.
  - Segéd a Feltöltés oldalon a PS5-ön már meglévő mentés cseréjéhez (másolat
    megtartása, törlés a PS5-ön, feltöltés).
  - Olvasható, színes tevékenységnapló: az átvitel minden lépése egyszerű szavakkal
    (mentéslista megérkezett, letöltésre kész, mentések elküldve, a PS5 lezárja a
    Data Transfert), egy világos mondat a gyakori hibákhoz, protokollsorok csak a
    „Technikai részletek megjelenítése” mellett.
  - Megerősítések az alkalmazás saját ablakában, a téma színeiben, a Windows
    üzenetablakai helyett.
  - A felület 25 nyelven.
- **A mentések megtartják a dátumukat**: a PS5-re küldött mentés a valódi dátumát
  mutatja, nem 1970.01.01-et, a letöltés pedig megtartja a fájlon a PS5 dátumát.
- **Külső PS4-mentések a kulcsukkal**: a **Külső mentés hozzáadása…** együtt veszi
  fel a mentést és a `.bin` fájlját, és a kiválasztott mentés melletti `.bin`
  fájlt magától hozzáadja, behúzáskor is.
- **A sorra váró párosítás**: **Beállítások → A párosítás legfeljebb ennyit vár**
  5–30 perc, számítógépen, Androidon és iOS-en; egy hosszú GarlicSaves-sor már nem
  szakítja meg.
- **Küldés egyenként**: minden mentés külön átvitel, a sikertelen nem állítja le a
  következőket, és az Előzmények csoportosítja a sort.
- **Összevetés a Könyvtárral** a Tallózás után (csak a PS5-ön, csak ezen a gépen,
  mindkettőn) és **A hiányzók letöltése**; Könyvtár-szűrők (PS5 / PS4, méret) és
  rendezés; a mentés csillaga és jegyzete a Könyvtár listájában és az
  Előzményekben.
- **Tesztelő mód** a Súgóban az új verziók tesztelőinek (lásd a
  [tesztelői lapot](../tests/TESTING-COMMUNITY.md)); Chromebookon az alkalmazás
  elmagyarázza, hogy a PS5 nem éri el a Linux-alkalmazásokat, és az Android
  alkalmazásra mutat.
- **A GarlicSaves ingyenes sora élőben**: egy sor a Letöltés, Feltöltés és
  Súgó oldalon jelzi, hogy az ingyenes sor zárva, nyitva vagy tele van-e, és
  mikor nyit újra egy teli sor; a kártyák zöldre váltanak, amikor újra
  megnyílik. Amíg zárva van, az átvitelek azonnal leállnak egy érthető
  üzenettel (a Priority Queue tagjai folytatják). A **Beállítások → Oracle →
  Jailbreakelt PS5 beállítása…** elküldi a segédprogramot egy jailbreakelt
  PS5-re, teszteli a kulcsait és mentési szolgáltatásait, majd átállítja rá az
  alkalmazást.
- **Nem található a PS5?** A Súgó öt lépésben ellenőriz (ugyanaz a hálózat, mint a
  PS5-é, tűzfal, szabad portok, IPv6 link-local, VPN), mindegyik zöld, narancs vagy
  piros a hozzá tartozó művelettel, és ellenőrzi a PS5-öt a címén; Windowson a
  **Hálózat javítása** egyetlen rendszergazdai jóváhagyással megszünteti a szokásos
  okokat (Mégse a Windows tűzfal ablakában, nyilvános hálózat, hordozható verziók
  régi szabályai). Ha a router eldobja a teljes hálózatra kiterjedő keresést, az
  alkalmazás a hálózat minden címét egyenként kérdezi meg. Lásd:
  [docs/network-setup.md](../docs/network-setup.md).
- **Hibák, amelyek megmondják, mit tegyen**: egyszerű cím és lépések a felület
  nyelvén, valamint Súgó-válasz a gyakori hibákra; az **Egy kód a PS5 képernyőjén?**
  elmagyarázza a Súgóba beírt PS5-kódot, és a
  [GarlicSaves hibakeresőjére](https://garlicsaves.com/tools/error-lookup) mutat.
  A tevékenységnapló lemezre is mentődik, indításonként egy fájl, és az összeomlást
  a következő indításkor jelzi.
- **A frissítések maguktól települnek** (Windows-telepítő, hordozható Windows-exe,
  Linux AppImage / .deb, macOS): az alkalmazás letölti az új verziót, ellenőrzi az
  ellenőrzőösszegét, telepíti és újraindul.
- **Követi a PS5-öt**: minden átvitel után és tétlenségben 30 másodpercenként
  ellenőrzi, hogy a kiválasztott PS5 még válaszol-e, így a párosítás a PS5
  újraindítása után azonnal újra működik.
- **Gyorsabban indul és kevesebb helyet foglal**: a 0.6.0 óta az alkalmazás
  Tauri, Rust és TypeScript alapú az Electron helyett. A hordozható Windows
  exe 113 MB-ról 26 MB-ra csökkent.
- **Nincs több elakadt feltöltés**: a mentések elküldése után a Data Transfert
  lezáró PS5 befejezi a feltöltést, ahelyett hogy „another transfer is already
  running” üzenettel blokkolná az alkalmazást. Az alkalmazás által átvitel közben
  emulált konzol már nem jelenik meg második PS5-ként.
- **Gyorsabb mentés és küldés**: **Az összes mentés biztonsági mentése** egy
  kattintással, és húzzon mentésfájlt, mappát vagy ZIP-et a Feltöltés oldalra, akár
  a Feltöltés előkészítése előtt is. A PS5 által küldött minden fájlnév megmarad
  (Phasmophobia, „.txt”, „.json”…), nem csak néhány ismert végződés. A külső
  mentések PS5 (PPSA) vagy PS4 (CUSA) játékazonosítót fogadnak el, és mutatják
  fájljaikat és méretüket; egy mentés-ZIP mappában is tarthatja a fájljait. Ha
  feltöltés előkészítése közben visszalép a Letöltésre, a mentéslista nyitva marad.
- **Értelmes feltöltési lista**: a mentések PS5-felhasználónként csoportosítva, egy
  másik fiók könyvtárbeli mentései annak a fióknak a neve alatt, és a
  **Felhasználók frissítése** beolvassa a PS5-re épp hozzáadott felhasználót.
- Minden letöltés és feltöltés **Előzményei** (PS5, felhasználó, mentések, idő,
  hiba oka) a **Mentések újraletöltése / újraküldése** lehetőséggel.
- **Az Ön PS5-je, az Ön nevei**: név és szín minden PS5-höz, valamint a
  **GarlicSaves állapota** (váró feladatok az Ön sorában, online workerek) az
  oldalsávon, egy kattintásra egy teljes, 5 másodpercenként frissülő
  statisztikapanellel: az ingyenes sor (váró feladatok a 500-as korláthoz képest,
  pirosan, ha tele van vagy zárva) vagy a Priority Queue-val az Ön elsőbbségi
  feladatai, plusz a GarlicSaves összes adata. Az oldalsáv és a panel ugyanazt a
  sort mutatja.
- **Megmagyarázott PS5-hibák**: ha a PS5 hibával zárja az átvitelt, a napló és egy
  ablak megmutatja a kódot (például NW-102264), a jelentését és a teendőt. Egy
  másik fiókhoz újraaláírt mentés feltöltése előbb megerősítést kér.
- **Beállítások egy másik gépre** (exportálás és importálás, soha nem a GarlicSaves
  kulcsa vagy a párosítások), bármely **kézzel hozzáadott Account ID**,
  billentyűparancsok és kereshető, szűrhető napló.
- **Könyvtár bármilyen meghajtón**: FAT32 vagy exFAT meghajtón (pendrive, SD-kártya)
  lévő Könyvtár is működik; ahol a meghajtó nem tud fájlokat összekapcsolni, ott a
  mentések másolódnak.
- **Upstreambe küldött javítások**
  - „Remember PS5 pairing”: a PS5 által elutasított párosítás félre kerül, és az
    alkalmazás újra párosít, ahelyett hogy minden indításkor „download backend
    exited with status 1” hibával leállna
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), a GarlicTransfer 0.4.23-ban).
  - A feltöltés már nem hiúsul meg a „save manifest for entry … contains no
    files” hibával, ha a PS5 a letöltés után újraszámozta a mentéseit
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), a [#65](https://github.com/earthonion/GarlicTransfer/pull/65) alapján).
  - A macOS-es buildek saját Pythont tartalmaznak, és a telepítés engedélyezése
    akkor is működik, ha a böngésző nem nyílik meg
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSaves Priority Queue a Beállításokban**: nézze meg, van-e elsőbbsége a
  fiókjának, a csomagot, a hátralévő napokat, a lejárat dátumát és a megújítást,
  és vegye meg, újítsa meg, kezelje vagy mondja le az alkalmazás egy ablakában, az
  iPhone-alkalmazás támogatói kártyájához hasonlóan.
- **Érthető kulcsorákulum-hibák**: ha a jailbreakelt PS5-ön futó GarlicWorker nem
  küld kulcsot („0/40 bytes”), az alkalmazás megnevezi a kulcsorákulumot, és azt
  javasolja, ellenőrizze, vagy kapcsolja vissza a **Távoli orákulum használata**
  lehetőséget; kikapcsolt állapotban a Beállítások → Oracle megmondja, honnan
  jönnek a kulcsok.
- **Android**: egyetlen aláírókulcs minden verzióhoz (a frissítések 0.5.0-tól
  rátelepíthetők), saját alkalmazásazonosító az upstreamé mellett, **Minden
  biztonsági mentése** ZIP-be és vissza, kikapcsolt képernyővel is folytatódó
  letöltések és 1,4 MB-os APK.
- **Android**: a bekapcsológombos lépés a 14.40-es és újabb PS5-firmware-en
  működik, és a munkamenet-napló **Technikai részletei** (a **Napló másolása**
  gombbal) megmutatják, hol áll meg egy átvitel.
- **Android kezdőknek**: a **Súgó** oldal jelölt képernyőképekkel magyaráz el
  minden lépést; rootolt telefonon a **Root engedélyezése** megnyitja a feltöltéshez
  szükséges Magisk, KernelSU vagy APatch kérést; a PS5 akár Android virtuális
  gépről is megtalálható (megjegyzett PS5-ök, majd a hálózat minden címe).
- **Feltöltés IPv4-en** egy 3-as hardverazonosítójú PS5-re, amelynek
  hálózati adapterén nincs IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Stabilabb GarlicSaves-feladatok**: egy leterhelt vagy rövid ideig elérhetetlen
  szerver már nem zárja le a Data Transfer-munkamenetet. A kérések időkorláttal
  ismétlődnek, a HTML-hibaoldalak pedig egyetlen olvasható sorrá rövidülnek.
- **A hivatalos alkalmazás mellett fut** saját adatmappával, telepítőkkel és
  frissítési csatornával; a beállításokat egyszer importálja, és soha nem kínál
  upstream-buildet „frissítésként”.
- **Támogatói kártya a Beállításokban** a projekt mögött álló emberek Ko-fi
  oldalaival.
- **Diagnosztika**: a `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) ugyanannak a mentésnek
  két letöltését hasonlítja össze, most már a jelenlegi `Saves/` +
  `Transfer-Metadata/` szerkezettel.
- **Natív iOS-változat** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) és Android-változat az asztali
  alkalmazás mellett.
- **Fejlesztőknek**: `npm run verify` (szintaxis-ellenőrzés, ESLint, a renderer
  közös globális változóinak ellenőrzése, Node-, Python- és natívworker-tesztek),
  [architektúra-útmutató](../docs/ARCHITECTURE.md) és [változásnapló](../CHANGELOG.md).

## Funkciók

- PS5 konzolok keresése a hálózaton, vagy IP-cím kézi megadása.
- A PS5 egyszeri párosítása, majd a mentései böngészése a kezdőképernyőről.
- Egy vagy több mentés letöltése; a munkamenet nyitva maradhat a továbbiakhoz.
- Több mentés feltöltése egyszerre a kiválasztott felhasználónak.
- Helyi könyvtár kereséssel, importálással, exportálással és visszafejtett ZIP
  exportálásával.
- Mentésszerkesztő: visszafejtés, fájlok szerkesztése, titkosítás, újraaláírás
  másik fiókhoz, ReRegion.
- **Felhőmentések** (PC, Android, iOS): a GarlicSaves Priority Queue tagjai 25 GB-ot kapnak
  titkosított mentéseik online tárolására, PlayStation Plus nélkül. A fájlok a
  GarlicSaveshez kerülnek, soha nem a Sonyhoz.
- **Mentések kiválasztása**: a Letöltés oldalon a „Mentések kiválasztása…”
  megmutatja egy játék mentéseit, és csak a kívántakat tölti le. **Animált
  útmutatók** mutatják, mit kell tenni a PS5-ön, a felső **folyamatjelző**
  (Androidon és iOS-en is) minden lépést követ.
- **Save Editor** oldal: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4- és PS5-mentések).
  Tulajdonságok, minden tárgy 3D-képpel, tároló, főellenségek, képességek és
  gyors módosítások: istenmód, végtelen lőszer, amit egy trófea kér. Minden
  módosítás listában látszik, és írás előtt visszavonható.
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) és
  [@alfizari](https://github.com/alfizari) szerkesztői alapján; a többi a
  sajátunk, lásd:
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: a garázs autói 3D-ben (hozzáadás, alkatrészek, fényezés,
    rendszám) és más szereplők külseje. **God of War**: rúnák szerkeszthető
    értékekkel. **Bloodborne**: vérkövek, Gem Forge, kelyhek.
  - **GTA V**: pénz, fegyverek, ruhák, 809 jármű (a GTA Online járművei is)
    fényezéssel és alkatrészekkel, küldetések, Strangers and Freaks, Director
    Mode.
  - A Könyvtár mentései fiók és mentési hely szerint vannak rendezve, a
    PS5-felhasználó nevével.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Ez egy módosított változat, nem a hivatalos: a szerzője nem készíti, nem ellenőrzi és nem támogatja.
- **Vezetett mentés** oldal: cserélj le egy PS5-mentést egy közösségire (a
  GarlicSaves Save DB-jéből) vagy a sajátodra, miután elkészült az eredeti
  másolata. Helyi workerrel (jailbreakelt PS5) minden a hálózatodon marad,
  GarlicSaves-fiók nélkül; csak a közösségi mentések keresése fordul a
  GarlicSaveshez, és csak akkor, ha te kéred.
- Témák (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) és a
  közösség bővítményei, lásd: [SKINS.md](../docs/SKINS.md).
- Felület 25 nyelven: English, Čeština, Dansk, Deutsch, Ελληνικά, Español, Suomi,
  Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk bokmål,
  Nederlands, Polski, Português (Brasil és Portugal), Română, Русский, Svenska,
  Türkçe, Українська, 简体中文 és 繁體中文.
- PS4/PS5 játéknevek internet nélkül a
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) jóvoltából.
- Monster Hunter Wilds: minden vadász tárgyládájának, tarisznyáinak és
  felszerelés-összeállításainak csak olvasható tárgylistája, amikor megnyitja a
  `data001Slot.bin` fájlt a mentésszerkesztőben
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), az Ollama-asszisztens
  nélkül).

## Letöltés

A legújabb verziót a [kiadások oldalán](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest) találja:

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Rendszer | Fájl |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (telepítő) vagy `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (telepítés nélkül, bármely mappából futtatható; egy verzió első indítása egyszer kicsomagolja, a későbbiek azonnaliak) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (a feltöltéshez root kell) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ad hoc aláírással: telepítse SideStore, AltStore, Sideloadly vagy iloader segítségével) |

Az iOS-alkalmazás a(z) [`ios/`](../ios/README.md) mappából készül. [@jxzvyy](https://github.com/jxzvyy) (korábban jxz4y) kezdte el, és 2026 decemberében hagyta abba: a 0.6.4-es verzió óta itt tartjuk karban ([karbantartói útmutató](../ios/MAINTAINER_GUIDE.md)). Ugyanaz a verziószáma, mint a többi alkalmazásnak, és ennek a tárolónak a kiadásaiban keresi a frissítéseit. Az Angel Garlic és az Enhanced Garlic alternatív ikonként választható.

> **A 0.6.3-as vagy régebbi verziót használja?** Telepítse rá egyszer a 0.6.4-et: az alkalmazás egy már nem létező tárolóban kereste a frissítéseket. A mentések és a beállítások megmaradnak.

A frissítések iPhone-on való megkapásához nyissa meg az iPhone-on az alábbi gombok
egyikét, és adja hozzá a forrást az aláíró alkalmazásához:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Kézzel másolható forrás-URL</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Ha jxz4y régi forrása még szerepel az aláíró alkalmazásban, távolítsa el: már nem válaszol, és az aláíró alkalmazás elutasíthat egy második forrást ugyanahhoz az alkalmazáshoz.
- Az AltStore PAL nem támogatott; használja az AltStore Classicot vagy a
  SideStore-t.
- A Sideloadly és az iloader ehelyett a kiadás IPA-fájlját telepíti (forrás
  nélkül).

</details>

A Windows-telepítő, a hordozható exe és az AppImage / `.deb` / macOS magától frissül az induláskor
megjelenő ajánlatból vagy a Beállítások alján található **Frissítések keresése**
gombbal.

Szüksége van egy PS5-re és egy számítógépre ugyanazon a helyi hálózaton, valamint
egy GarlicSaves-fiókra vagy egy jailbreakelt PS5-re a helyi orákulumhoz.

> **GarlicSaves**: Az ingyenes sorban legfeljebb 500 feladat várakozhat,
> mindenkié közösen. Ha megtelik, egy időre bezár, majd magától újra kinyit. Az
> elsőbbségi feladatok külön sort használnak. A párosítás és az átvitelek
> PPR-kulcsokat használnak: egyelőre 12 óránként 15 ingyenes. A GarlicSaves
> Account oldala mutatja, mennyi maradt. A felhő a megújuló havi csomaghoz,
> valamint a 65 napos, 4 hónapos és 1 éves csomaghoz jár. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Gyors kezdés

A Konzol oldal **Első lépések** ellenőrzőlistája végigvezeti ezeken a lépéseken,
és mindegyiket zöldre váltja, ha elkészült:

1. A **Beállítások → Oracle** menüben kattintson a **Telepítés engedélyezése**
   gombra, és hagyja jóvá a [GarlicSaves](https://garlicsaves.com/register)-fiókjával.
2. A **Konzol** oldalon kattintson a **PlayStationök keresése** gombra, válassza ki
   a konzolt, és párosítsa.
3. A **Letöltéssel** a mentéseket a számítógépre másolhatja, a **Feltöltéssel**
   visszaküldheti őket. A PS5-ön már meglévő mentés cseréjéhez használja a
   Feltöltés oldalon a **PS5-ömön már meglévő mentés cseréje** lehetőséget.

**Androidon** koppintson a felső **?** gombra (vagy a Felfedezés oldalon az **Új
itt? Nézze meg, hogyan működik** hivatkozásra): a Súgó oldal jelölt
képernyőképekkel vezeti végig a lépéseken. A letöltés root nélkül is működik; a
feltöltéshez root kell, és a Feltöltés oldal **Root engedélyezése** gombja
megnyitja a root-kérést (Magisk, KernelSU vagy APatch). Android virtuális gépen
írja be a PS5 IP-címét, ha a keresés nem talál semmit.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

A [felhasználói útmutató](../docs/USER-GUIDE.md) leír minden lépést, az Account ID-t
és a párosítási lehetőségeket, a feltöltéseket, a helyi könyvtárat és a
hibaelhárítást.

<details>
<summary><b>Tevékenységnapló</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>A GarlicSaves ingyenes sora élőben</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Beállítások: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Beállítások → Oracle: jailbreakelt PS5 beállítása</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves-statisztika (5 másodpercenként)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Beállítások: a projekt támogatása</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Fordítás forráskódból

Követelmények: Rust, Node.js 22+ (ajánlott a 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Parancs | Célja |
| --- | --- |
| `npm run verify` | Minden, ami lent van, ahogy a CI is. |
| `npm run lint` | ESLint és a renderer közös globális változóinak ellenőrzése. |
| `npm test` | Node-, PowerShell- (ha telepítve van), Python- és natívworker-tesztek. |
| `npm run preview` | A felület böngészőben a http://127.0.0.1:4173/ címen, szimulált konzolokkal és mentésekkel (`?language=hu`, `&page=settings`, `&skin=cmp`; másik port: `npm run preview -- 4174`). Soha nem csatlakozik PS5-höz, és nem írja a `config.ini` fájlt. |
| `npm run dist` / `dist:portable` | Telepítők (a mellékelt Windows-Pythonhoz lásd: [build/windows/build.bat](../build/windows/build.bat)). |

Linuxon a feltöltés a `pkexec` (PolicyKit) segítségével nyitja meg az 1004–1006-os
portokat; ne futtassa az egész alkalmazást rootként.

A projekt felépítése:

| Mappa | Tartalom |
| --- | --- |
| `src-tauri/`, `src/` | Asztali alkalmazás; az `src/enhanced/` mindent tartalmaz, amit a GarlicTransfer Enhanced hozzáad |
| `poc/` | Python-háttérrendszer (Data Transfer protokoll, könyvtár, mentésszerkesztő) |
| `android/`, `ios/` | Mobilváltozatok |
| `build/` | Csomagolási erőforrások (ikonok, Linux, macOS, `build/windows/`) |
| `scripts/` | Ellenőrzések, fordítási eszközök, tesztfuttatók |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tesztek; a `tests/TESTING-COMMUNITY.md` a tesztelők lapja |
| `readme/` | Ez a README az alkalmazás további 24 nyelvén |
| `examples/` | Témapéldák és sablon |
| `docs/` | Felhasználói útmutató, architektúra, témaformátum, jelentések |

A beállításait, a GarlicSaves hitelesítő adatait, a mentéseit és a naplóit
(`config.ini`, `dt_downloads/`, `*.log`) a Git figyelmen kívül hagyja, így soha
nem kerülnek commitba.

A [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) elmagyarázza, hogyan működik együtt
az Tauri-alkalmazás, a Python-háttérrendszer és az orákulumok, és hogyan kell
beolvasztani a GarlicTransfer új verzióit.

## A projekt támogatása

A GarlicTransfer Enhanced ingyenes. Ha megmentette az előrehaladását, támogathatja
azokat, akik lehetővé teszik:

| Ki | Mit csinál | Támogatás |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves és annak üzemeltetése | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Önkéntes workerek sora | [Priority Queue](https://garlicsaves.com/donate/priority) (gyorsabb feladatok; az alkalmazásban: Beállítások → GarlicSaves Priority Queue) |

Ugyanezek a hivatkozások megtalálhatók a **Beállítások → A projekt támogatása**
menüpontban.

## Köszönetnyilvánítás

A GarlicTransfer Enhanced a GarlicTransfernek és az alábbi embereknek köszönhetően
létezik. Minden kiadás is felsorolja őket.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves és az önkéntes workerek hálózata
  ([Ko-fi](https://ko-fi.com/earthonion)). Az alkalmazás ikonja a GarlicSaves
  fokhagymájának modernizált újrarajzolása a
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  projektből (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): témák, a CMP-elrendezés, a mentésszerkesztő és sok
  más az upstreamben, valamint a
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) az Enhancedben
  (Párosítás / Újrapárosítás / Elfelejtés, a szerkesztő fájljai az AppDatán kívül).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): az iOS-alkalmazás ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) a [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) 0.4.30-as verziójáig, és a karbantartási útmutató; most [@Rival99900](https://github.com/Rival99900) tartja karban.
- [@m2k7m](https://github.com/m2k7m): a [ReRegion](https://github.com/m2k7m/re-region-web), amelyet az iOS-alkalmazás használ.
- **nobunaga_ita** (Discord): a helyi workert teszteli egy jailbreakelt PS5-ön.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstream közreműködők: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911), valamint mindenki, aki a Discordon hibát jelentett vagy naplót küldött.
- Az Enhancedbe beolvasztott pull requestek: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), a Wilds-leltárolvasó a
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73)-ból.
- A Monster Hunter Wilds tárgynevei: [@kvasszn](https://github.com/kvasszn) [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) projektje.
- Mentésszerkesztők: Dark Souls I, II és III, Elden Ring és Nightreign, készítette [@alfizari](https://github.com/alfizari) (Apache-2.0 és MIT), újraírva a `src-tauri/core/src/save_editors/` mappában.
- PS4/PS5 címadatok: [@andshrew](https://github.com/andshrew) [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) projektje (MIT).

## Licenc

GPL-3.0, mint a GarlicTransfer. Lásd: [LICENSE](../LICENSE). A mellékelt címadatok
megtartják saját MIT-licencüket
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
