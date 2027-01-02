<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Pobieraj zapisy gier z PS5 na komputer i wysyłaj je z powrotem, bez jailbreaka.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | **Polski** | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Tłumaczenie [angielskiego README](../README.md); w razie różnic obowiązuje wersja angielska.*

GarlicTransfer Enhanced to fork [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
autorstwa earthonion. Komunikuje się z PS5 przez protokół Data Transfer firmy
Sony, aby pobierać kontenery zapisów na komputer, edytować je i wysyłać z
powrotem na konsolę z najnowszym firmware. Klucze PPR pochodzą od ochotniczych
workerów GarlicSaves albo z Twojej własnej PS5 z jailbreakiem.

> [!NOTE]
> **PS5 musi mieć najnowszy firmware.** Nie używaj z tym narzędziem DNS-u, który
> blokuje serwery Sony (ta sama uwaga co w GarlicTransfer).

> [!IMPORTANT]
> To oprogramowanie badawcze. **Zrób kopię zapasową zapisów przed wysłaniem.**
> Wysyłanie może nadpisać lub usunąć dane zapisów na konsoli, a procedura prosi
> najpierw o usunięcie oryginalnych zapisów. Strona **Pomoc** w aplikacji
> wyjaśnia dlaczego.

> [!NOTE]
> GarlicTransfer Enhanced instaluje się obok oficjalnego GarlicTransfer. Przy
> pierwszym uruchomieniu kopiuje Twoje ustawienia GarlicTransfer, zapisane nazwy
> kont i parowania PS5. Zapisy trafiają do `Documents/GarlicTransferEnhanced`;
> strona Biblioteka proponuje skopiowanie zapisów z `Documents/GarlicTransfer`
> (oryginały zostają). Autoryzuj nową instalację raz w **Ustawienia → Oracle**.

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

## Co dodaje Enhanced

W porównaniu z GarlicTransfer 0.4.38. Wersje Enhanced idą za numeracją
GarlicTransfer i zawsze są powyżej jego najnowszej wersji, dlatego pierwsza to
**0.4.30**.

- **Dla początkujących**
  - Garlic Classic jest domyślną skórką.
  - Lista „Pierwsze kroki” na stronie Konsola, kroki „Jak to działa” na stronach
    Pobieranie i Wysyłanie oraz strona **Pomoc** z wyszukiwarką (pierwszy
    transfer, bezpieczeństwo, GarlicSaves, OFW i JB, zapisy PS4, Account ID,
    częste komunikaty) i formularzem **Zgłoś problem**, który eksportuje raport
    błędu bez danych osobowych.
  - Asystent na stronie Wysyłanie do zastąpienia zapisu, który już jest na PS5
    (zachowaj kopię, usuń go na PS5, wyślij).
  - Czytelny, kolorowy dziennik aktywności: każdy krok transferu prostymi słowami
    (lista zapisów odebrana, gotowe do pobrania, zapisy wysłane, PS5 zamyka Data
    Transfer), jasne zdanie przy częstych błędach, linie protokołu tylko po
    zaznaczeniu „Pokaż szczegóły techniczne”.
  - Potwierdzenia we własnym oknie aplikacji, w kolorach skórki, zamiast okien
    komunikatów Windows.
  - Interfejs w 25 językach.
- **Zapisy zachowują swoją datę**: zapis wysłany na PS5 pokazuje prawdziwą datę,
  a nie 1.01.1970, a pobieranie zachowuje na pliku datę z PS5.
- **Zewnętrzne zapisy PS4 z kluczem**: **Dodaj zewnętrzny zapis…** bierze zapis
  i jego `.bin` razem, a `.bin` leżący obok wybranego zapisu dodaje sam, także
  przy przeciąganiu.
- **Parowanie, które czeka na kolejkę**: **Ustawienia → Parowanie czeka do** 5–30
  minut, na komputerze, Androidzie i iOS; długa kolejka GarlicSaves już go nie
  przerywa.
- **Wysyłaj po jednym**: każdy zapis to osobny transfer, nieudany nie zatrzymuje
  kolejnych, a Historia grupuje kolejkę.
- **Porównaj z Biblioteką** po Przeglądaniu (tylko na PS5, tylko na tym
  komputerze, w obu miejscach) z opcją **Pobierz brakujące**; filtry Biblioteki
  (PS5 / PS4, rozmiar) i sortowanie; gwiazdka i notatka zapisu na liście
  Biblioteki i w Historii.
- **Tryb testera** w Pomocy dla osób testujących nowe wersje (zobacz
  [kartę testera](../tests/TESTING-COMMUNITY.md)); na Chromebooku aplikacja wyjaśnia,
  że PS5 nie dociera do aplikacji linuksowych, i podaje link do aplikacji na
  Androida.
- **Darmowa kolejka GarlicSaves na żywo**: wiersz na stronach Pobieranie,
  Wysyłanie i Pomoc mówi, czy darmowa kolejka jest zamknięta, otwarta czy
  pełna, i kiedy pełna kolejka się otworzy; karty robią się zielone, gdy znów
  działa. Gdy jest zamknięta, transfery zatrzymują się od razu z jasnym
  komunikatem (członkowie Priority Queue działają dalej). **Ustawienia →
  Oracle → Skonfiguruj PS5 z jailbreakiem…** wysyła helpera na PS5 z
  jailbreakiem, sprawdza jej klucze i usługi zapisów, a potem przełącza na nią
  aplikację.
- **Nie można znaleźć PS5?** Pomoc sprawdza w pięciu krokach (ta sama sieć co
  PS5, zapora, wolne porty, IPv6 link-local, VPN), każdy na zielono,
  pomarańczowo lub czerwono z odpowiednią akcją, oraz PS5 pod jej adresem; w
  Windows **Napraw sieć** usuwa typowe przyczyny (Anuluj w oknie Zapory Windows,
  sieć publiczna, stare reguły wersji przenośnych) jednym zatwierdzeniem
  administratora. Gdy router odrzuca wyszukiwanie w całej sieci, aplikacja pyta
  każdy adres w sieci. Zobacz [docs/network-setup.md](../docs/network-setup.md).
- **Błędy, które mówią, co zrobić**: prosty tytuł i kroki w języku interfejsu
  oraz odpowiedź w Pomocy na typowe błędy; **Kod na ekranie PS5?** wyjaśnia kod
  PS5 wpisany w Pomocy, z linkiem do
  [wyszukiwarki błędów GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Dziennik aktywności jest też zapisywany na dysku, jeden plik na uruchomienie, a
  awaria jest zgłaszana przy następnym starcie.
- **Aktualizacje instalują się same** (instalator Windows, przenośny exe dla
  Windows, AppImage / .deb dla Linuksa, macOS): aplikacja pobiera nową wersję, sprawdza sumę
  kontrolną, instaluje ją i uruchamia się ponownie.
- **Śledzi PS5**: po każdym transferze i co 30 sekund w bezczynności aplikacja
  sprawdza, czy wybrana PS5 nadal odpowiada, więc parowanie znów działa zaraz po
  restarcie PS5.
- **Uruchamia się szybciej i zajmuje mniej miejsca**: od wersji 0.6.0
  aplikacja jest zbudowana na Tauri, Ruście i TypeScripcie zamiast na
  Electronie. Przenośny exe dla Windows zmalał ze 113 MB do 26 MB.
- **Koniec z zawieszonym wysyłaniem**: po wysłaniu zapisów PS5, która zamyka Data
  Transfer, kończy wysyłanie zamiast blokować aplikację komunikatem „another
  transfer is already running”. Konsola emulowana przez aplikację podczas
  transferu nie pojawia się już jako druga PS5.
- **Szybsze kopie i wysyłanie**: **Kopia zapasowa wszystkich zapisów** jednym
  kliknięciem oraz przeciąganie pliku zapisu, folderu lub ZIP-a na stronę
  Wysyłanie, nawet przed Przygotuj wysyłanie. Każda nazwa pliku wysłana przez PS5
  zostaje zachowana (Phasmophobia, „.txt”, „.json”…), nie tylko kilka znanych
  końcówek. Zapisy zewnętrzne przyjmują identyfikator gry PS5 (PPSA) lub PS4
  (CUSA) i pokazują swoje pliki oraz rozmiar; ZIP z zapisem może trzymać pliki w
  folderze. Powrót do Pobierania podczas przygotowywania wysyłki zostawia listę
  zapisów otwartą.
- **Sensowna lista wysyłania**: zapisy pogrupowane według użytkownika PS5, zapisy
  z Biblioteki innego konta pod nazwą tego konta, a **Odśwież użytkowników**
  odczytuje użytkownika świeżo dodanego na PS5.
- **Historia** każdego pobierania i wysyłania (PS5, użytkownik, zapisy, czas,
  przyczyna niepowodzenia) z opcją **Pobierz / Wyślij te zapisy ponownie**.
- **Twoja PS5, Twoje nazwy**: nazwa i kolor dla każdej PS5 oraz **stan
  GarlicSaves** (czekające zadania w Twojej kolejce, workery online) na pasku
  bocznym, z pełnym panelem statystyk jedno kliknięcie dalej, odświeżanym co 5
  sekund: darmowa kolejka (czekające zadania wobec limitu 500, na czerwono, gdy
  jest pełna lub zamknięta) albo, z Priority Queue, Twoje zadania priorytetowe,
  plus wszystkie liczby GarlicSaves. Pasek boczny i panel pokazują tę samą
  kolejkę.
- **Wyjaśnione błędy PS5**: gdy PS5 kończy transfer błędem, dziennik i okno
  pokazują jego kod (np. NW-102264), co oznacza i co zrobić. Wysłanie zapisu
  ponownie podpisanego dla innego konta wymaga najpierw potwierdzenia.
- **Ustawienia na inny komputer** (eksport i import, nigdy klucz GarlicSaves ani
  parowania), dowolny **Account ID dodany ręcznie**, skróty klawiszowe i dziennik
  z wyszukiwaniem i filtrami.
- **Biblioteka na dowolnym dysku**: Biblioteka na dysku FAT32 lub exFAT (pendrive,
  karta SD) działa; zapisy są kopiowane tam, gdzie dysk nie obsługuje dowiązań
  plików.
- **Poprawki wysłane do upstreamu**
  - „Remember PS5 pairing”: parowanie odrzucone przez PS5 zostaje odłożone, a
    aplikacja paruje ponownie, zamiast przy każdym starcie kończyć się błędem
    „download backend exited with status 1”
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), w GarlicTransfer 0.4.23).
  - Wysyłanie nie kończy się już błędem „save manifest for entry … contains no
    files”, gdy PS5 przenumerowała zapisy po Twoim pobraniu
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), z [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Wersje dla macOS mają własnego Pythona, a autoryzacja instalacji działa nawet
    wtedy, gdy przeglądarka się nie otwiera
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue GarlicSaves w Ustawieniach**: sprawdź, czy Twoje konto ma
  priorytet, plan, pozostałe dni, datę końca i odnowienie, oraz wykup, odnów,
  zarządzaj lub anuluj w oknie aplikacji, jak karta wspierającego w aplikacji na
  iPhone'a.
- **Jasne błędy wyroczni kluczy**: gdy GarlicWorker na PS5 z jailbreakiem nie
  wysyła kluczy („0/40 bytes”), aplikacja wskazuje wyrocznię kluczy i radzi ją
  sprawdzić albo ponownie włączyć **Użyj zdalnej wyroczni**; Ustawienia → Oracle
  mówią, skąd pochodzą klucze, gdy jest wyłączona.
- **Android**: jeden klucz podpisu dla wszystkich wersji (aktualizacje instalują
  się na wierzch od 0.5.0), własny identyfikator aplikacji obok upstreamu,
  **Kopia zapasowa wszystkiego** do ZIP-a i z powrotem, pobieranie przy
  wyłączonym ekranie i APK o rozmiarze 1,4 MB.
- **Android**: krok z przyciskiem zasilania działa na firmware PS5 14.40 i
  nowszym, a **Szczegóły techniczne** w dzienniku sesji (z **Kopiuj dziennik**)
  pokazują, gdzie transfer się zatrzymuje.
- **Android dla początkujących**: strona **Pomoc** wyjaśnia każdy krok na
  oznaczonych zrzutach ekranu; na zrootowanym telefonie **Przyznaj root** otwiera
  prośbę Magisk, KernelSU lub APatch, której potrzebuje wysyłanie; PS5 są
  znajdowane nawet z maszyny wirtualnej Androida (zapamiętane PS5, potem każdy
  adres w sieci).
- **Wysyłanie przez IPv4** na PS5 z hardware ID 3, której karta sieciowa nie ma
  IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Stabilniejsze zadania GarlicSaves**: zajęty lub chwilowo niedostępny serwer
  nie kończy już sesji Data Transfer. Żądania są ponawiane z limitem czasu, a
  strony błędów HTML skracane do jednej czytelnej linii.
- **Działa obok oficjalnej aplikacji** z własnym folderem danych, instalatorami i
  kanałem aktualizacji; importuje Twoje ustawienia raz i nigdy nie proponuje
  wersji upstreamu jako „aktualizacji”.
- **Karta wsparcia w Ustawieniach** ze stronami Ko-fi osób stojących za projektem.
- **Diagnostyka**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) porównuje dwa pobrania
  tego samego zapisu, teraz z obecną strukturą `Saves/` + `Transfer-Metadata/`.
- **Natywna wersja na iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) i wersja na Androida, obok
  aplikacji desktopowej.
- **Dla programistów**: `npm run verify` (sprawdzenie składni, ESLint, kontrola
  wspólnych zmiennych globalnych renderera, testy Node, Pythona i natywnego
  workera), [przewodnik po architekturze](../docs/ARCHITECTURE.md) i
  [dziennik zmian](../CHANGELOG.md).

## Funkcje

- Znajdowanie konsol PS5 w sieci lub ręczne wpisanie adresu IP.
- Jednorazowe sparowanie PS5, a potem przeglądanie jej zapisów z ekranu głównego.
- Pobieranie jednego lub wielu zapisów; sesja może zostać otwarta na kolejne.
- Wysyłanie kilku zapisów naraz do wybranego użytkownika.
- Lokalna biblioteka z wyszukiwaniem, importem, eksportem i eksportem
  odszyfrowanego ZIP-a.
- Edytor zapisów: odszyfrowanie, edycja plików, szyfrowanie, ponowne podpisanie
  dla innego konta, ReRegion.
- **Kopie w chmurze** (PC, Android, iOS): członkowie GarlicSaves Priority Queue mają 25 GB na
  zaszyfrowane zapisy online, bez PlayStation Plus. Pliki trafiają do
  GarlicSaves, nigdy do Sony.
- **Wybór zapisów**: na stronie Pobieranie „Wybierz zapisy…” pokazuje zapisy gry
  i pobiera tylko te, które chcesz. **Animowane instrukcje** pokazują, co zrobić
  na PS5, a **pasek postępu** u góry (także na Androidzie i iOS) śledzi każdy
  krok.
- Strona **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (zapisy z PS4 i PS5). Atrybuty,
  wszystkie przedmioty z obrazem 3D, skrzynia, bossowie, umiejętności i
  szybkie zmiany: tryb boga, nieskończona amunicja, to, czego wymaga trofeum.
  Każda zmiana jest na liście i można ją cofnąć przed zapisem. Na podstawie
  edytorów [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) i
  [@alfizari](https://github.com/alfizari); pozostałe są nasze, zobacz
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: samochody z garażu w 3D (dodawanie, części, lakier, tablica) i
    wygląd innych postaci. **God of War**: runy z edytowalnymi statystykami.
    **Bloodborne**: klejnoty krwi, Gem Forge, kielichy.
  - **GTA V**: pieniądze, broń, ubrania, 809 pojazdów (także z GTA Online) z
    lakierem i częściami, misje, Strangers and Freaks, tryb reżysera.
  - Zapisy z Biblioteki są ułożone według konta i slotu, z nazwą użytkownika
    PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). To zmodyfikowana wersja, nie oficjalna: jej autor jej nie tworzy, nie sprawdza ani nie wspiera.
- Strona **Zapis z przewodnikiem**: zastąp zapis z PS5 zapisem społeczności
  (Save DB w GarlicSaves) lub własnym, po wykonaniu kopii oryginału. Z
  lokalnym workerem (PS5 z jailbreakiem) wszystko zostaje w twojej sieci, bez
  konta GarlicSaves; z GarlicSaves łączy się tylko szukanie zapisów
  społeczności i tylko na twoje żądanie.
- Skórki (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) i
  dodatki społeczności, zobacz [SKINS.md](../docs/SKINS.md).
- Interfejs w 25 językach: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil i Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 i 繁體中文.
- Nazwy gier PS4/PS5 offline dzięki
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: lista tylko do odczytu przedmiotów w skrzyni, sakwach i
  zestawach wyposażenia każdego łowcy po otwarciu `data001Slot.bin` w edytorze
  zapisów ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), bez
  asystenta Ollama).

## Pobieranie

Najnowszą wersję znajdziesz na [stronie wydań](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| System | Plik |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (instalator) lub `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (bez instalacji, uruchom z dowolnego folderu; pierwsze uruchomienie wersji rozpakowuje ją raz, kolejne są natychmiastowe) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (wysyłanie wymaga roota) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, podpisany ad hoc: zainstaluj przez SideStore, AltStore, Sideloadly lub iloader) |

Aplikacja iOS jest budowana z [`ios/`](../ios/README.md). Zaczął ją [@jxzvyy](https://github.com/jxzvyy) (dawniej jxz4y), który w grudniu 2026 przestał nad nią pracować: od wersji 0.6.4 jest utrzymywana tutaj ([przewodnik opiekuna](../ios/MAINTAINER_GUIDE.md)). Ma ten sam numer wersji co pozostałe aplikacje i szuka aktualizacji w wydaniach tego repozytorium. Angel Garlic i Enhanced Garlic są dostępne jako alternatywne ikony.

> **Masz wersję 0.6.3 lub starszą?** Zainstaluj raz 0.6.4 na wierzch: aplikacja szukała aktualizacji w repozytorium, które już nie istnieje. Zapisy i ustawienia zostaną.

Aby otrzymywać aktualizacje na iPhonie, otwórz na nim jeden z tych przycisków i
dodaj źródło do swojej aplikacji do podpisywania:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Adres źródła do ręcznego skopiowania</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Jeśli stare źródło jxz4y jest nadal w Twojej aplikacji do podpisywania, usuń je: już nie odpowiada, a aplikacja do podpisywania może odrzucić drugie źródło dla tej samej aplikacji.
- AltStore PAL nie jest obsługiwany; użyj AltStore Classic lub SideStore.
- Sideloadly i iloader instalują zamiast tego plik IPA z wydania (bez źródła).

</details>

Instalator Windows, przenośny exe i AppImage / `.deb` / macOS aktualizują się same z komunikatu
pokazywanego przy starcie lub z **Sprawdź aktualizacje** na dole Ustawień.

Potrzebujesz PS5 i komputera w tej samej sieci lokalnej oraz konta GarlicSaves
albo PS5 z jailbreakiem dla lokalnej wyroczni.

> **GarlicSaves**: Darmowa kolejka mieści do 500 oczekujących zadań, wspólnych
> dla wszystkich. Gdy się zapełni, zamyka się na chwilę i sama otwiera ponownie.
> Zadania priorytetowe korzystają z osobnej kolejki. Parowanie i transfery
> używają kluczy PPR: na razie 15 jest darmowych co 12 godzin. Strona Account w
> GarlicSaves pokazuje, ile zostało. Chmura jest w planie miesięcznym z
> odnawianiem oraz w planach na 65 dni, 4 miesiące i 1 rok. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Szybki start

Lista **Pierwsze kroki** na stronie Konsola prowadzi przez te kroki i oznacza
każdy na zielono po wykonaniu:

1. W **Ustawienia → Oracle** kliknij **Autoryzuj tę instalację** i zatwierdź ją
   kontem [GarlicSaves](https://garlicsaves.com/register).
2. Na stronie **Konsola** kliknij **Znajdź PlayStation**, wybierz konsolę i ją
   sparuj.
3. Używaj **Pobierania**, aby kopiować zapisy na komputer, i **Wysyłania**, aby
   odsyłać je z powrotem. Aby zastąpić zapis, który już jest na PS5, użyj
   **Zastąp zapis, który już jest na mojej PS5** na stronie Wysyłanie.

**Na Androidzie** dotknij **?** na górze (lub **Jesteś tu nowy? Zobacz, jak to
działa** na stronie Odkryj): strona Pomoc omawia każdy krok na oznaczonych
zrzutach ekranu. Pobieranie działa bez roota; wysyłanie wymaga roota, a
**Przyznaj root** na stronie Wysyłanie otwiera prośbę o root (Magisk, KernelSU lub
APatch). W maszynie wirtualnej Androida wpisz adres IP PS5, jeśli wyszukiwanie
niczego nie znajdzie.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Przewodnik użytkownika](../docs/USER-GUIDE.md) opisuje każdy krok, Account ID i
opcje parowania, wysyłanie, lokalną bibliotekę oraz rozwiązywanie problemów.

<details>
<summary><b>Dziennik aktywności</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Darmowa kolejka GarlicSaves na żywo</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Ustawienia: Priority Queue GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Ustawienia → Oracle: konfiguracja PS5 z jailbreakiem</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Statystyki GarlicSaves (co 5 sekund)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Ustawienia: wesprzyj projekt</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Budowanie ze źródeł

Wymagania: Rust, Node.js 22+ (zalecany 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Polecenie | Przeznaczenie |
| --- | --- |
| `npm run verify` | Wszystko poniżej, jak w CI. |
| `npm run lint` | ESLint i kontrola wspólnych zmiennych globalnych renderera. |
| `npm test` | Testy Node, PowerShell (jeśli zainstalowany), Pythona i natywnego workera. |
| `npm run preview` | Interfejs w przeglądarce pod adresem http://127.0.0.1:4173/ z symulowanymi konsolami i zapisami (`?language=pl`, `&page=settings`, `&skin=cmp`; inny port: `npm run preview -- 4174`). Nigdy nie łączy się z PS5 i nie zapisuje `config.ini`. |
| `npm run dist` / `dist:portable` | Instalatory (zobacz [build/windows/build.bat](../build/windows/build.bat) dla dołączonego Pythona dla Windows). |

W Linuksie wysyłanie otwiera porty 1004–1006 przez `pkexec` (PolicyKit); nie
uruchamiaj całej aplikacji jako root.

Struktura projektu:

| Folder | Zawartość |
| --- | --- |
| `src-tauri/`, `src/` | Aplikacja desktopowa; `src/enhanced/` zawiera wszystko, co dodaje GarlicTransfer Enhanced |
| `poc/` | Backend w Pythonie (protokół Data Transfer, biblioteka, edytor zapisów) |
| `android/`, `ios/` | Wersje mobilne |
| `build/` | Zasoby pakowania (ikony, Linux, macOS, `build/windows/`) |
| `scripts/` | Kontrole, narzędzia tłumaczeń, uruchamianie testów |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Testy; `tests/TESTING-COMMUNITY.md` to karta dla testerów |
| `readme/` | To README w 24 pozostałych językach aplikacji |
| `examples/` | Przykłady i szablon skórek |
| `docs/` | Przewodnik użytkownika, architektura, format skórek, raporty |

Twoje ustawienia, dane logowania GarlicSaves, zapisy i dzienniki (`config.ini`,
`dt_downloads/`, `*.log`) są ignorowane przez Git, więc nigdy nie trafią do
commita.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) wyjaśnia, jak współpracują aplikacja
Tauri, backend w Pythonie i wyrocznie oraz jak scalać nowe wersje
GarlicTransfer.

## Wesprzyj projekt

GarlicTransfer Enhanced jest darmowy. Jeśli uratował Twoje postępy, możesz
wesprzeć ludzi, dzięki którym istnieje:

| Kto | Co robi | Wsparcie |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves i jego hosting | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Kolejka ochotniczych workerów | [Priority Queue](https://garlicsaves.com/donate/priority) (szybsze zadania; w aplikacji: Ustawienia → Priority Queue GarlicSaves) |

Te same linki są w **Ustawienia → Wesprzyj projekt**.

## Podziękowania

GarlicTransfer Enhanced istnieje dzięki GarlicTransfer i osobom poniżej. Każde
wydanie również je wymienia.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves i sieć ochotniczych workerów
  ([Ko-fi](https://ko-fi.com/earthonion)). Ikona aplikacji to unowocześniona
  wersja czosnku GarlicSaves z
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skórki, układ CMP, edytor zapisów i wiele więcej w
  upstreamie, a także [#71](https://github.com/earthonion/GarlicTransfer/pull/71)
  w Enhanced (Paruj / Paruj ponownie / Zapomnij, pliki edytora poza AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): aplikacja iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) do wersji 0.4.30 w [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) oraz przewodnik, jak ją utrzymywać; teraz utrzymuje ją [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), używany przez aplikację na iOS.
- **nobunaga_ita** (Discord): testuje lokalnego workera na PS5 z jailbreakiem.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Współtwórcy upstreamu: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) oraz wszyscy, którzy zgłaszali problemy lub wysyłali dzienniki na Discordzie.
- Pull requesty scalone w Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), czytnik ekwipunku Wilds z
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Nazwy przedmiotów Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) autorstwa [@kvasszn](https://github.com/kvasszn).
- Edytory zapisów: Dark Souls I, II i III, Elden Ring i Nightreign autorstwa [@alfizari](https://github.com/alfizari) (Apache-2.0 i MIT), przepisane w `src-tauri/core/src/save_editors/`.
- Dane tytułów PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) autorstwa [@andshrew](https://github.com/andshrew) (MIT).

## Licencja

GPL-3.0, tak jak GarlicTransfer. Zobacz [LICENSE](../LICENSE). Dołączone dane
tytułów mają własną licencję MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
