<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Laden Sie PS5-Spielstände auf Ihren PC herunter und wieder hoch, ohne Jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | **Deutsch** | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Übersetzung der [englischen README](../README.md); bei Abweichungen gilt die englische Fassung.*

GarlicTransfer Enhanced ist ein Fork von [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
von earthonion. Es spricht über Sonys Data-Transfer-Protokoll mit der PS5, um
Spielstand-Container auf einen PC herunterzuladen, sie zu bearbeiten und an eine
Konsole mit der neuesten Firmware zurückzusenden. Die PPR-Schlüssel kommen von
den freiwilligen Workern von GarlicSaves oder von Ihrer eigenen gejailbreakten
PS5.

> [!NOTE]
> **Die PS5 muss die neueste Firmware haben.** Verwenden Sie mit diesem Tool
> kein DNS, das Sonys Server sperrt (derselbe Hinweis wie bei GarlicTransfer).

> [!IMPORTANT]
> Dies ist Forschungssoftware. **Sichern Sie Ihre Spielstände vor dem Hochladen.**
> Ein Upload kann Spielstanddaten auf der Konsole überschreiben oder entfernen,
> und der Ablauf verlangt, dass Sie die Originale zuerst löschen. Die Seite
> **Hilfe** in der App erklärt, warum.

> [!NOTE]
> GarlicTransfer Enhanced wird neben dem offiziellen GarlicTransfer installiert.
> Beim ersten Start übernimmt es Ihre GarlicTransfer-Einstellungen, gespeicherten
> Kontonamen und PS5-Kopplungen. Spielstände landen in
> `Documents/GarlicTransferEnhanced`; die Bibliothek bietet an, die Spielstände
> aus `Documents/GarlicTransfer` zu kopieren (die Originale bleiben erhalten).
> Autorisieren Sie die neue Installation einmal unter **Einstellungen → Oracle**.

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

## Was Enhanced hinzufügt

Im Vergleich zu GarlicTransfer 0.4.38. Enhanced-Versionen folgen der Nummerierung
von GarlicTransfer und bleiben über dessen neuester Version, deshalb ist die
erste **0.4.30**.

- **Für Einsteiger gemacht**
  - Garlic Classic ist der Standard-Skin.
  - Eine Checkliste „Erste Schritte“ auf der Konsolen-Seite, „So funktioniert's“
    auf Download und Upload und eine **Hilfe**-Seite mit Suche (erste
    Übertragung, Sicherheit, GarlicSaves, OFW und JB, PS4-Spielstände,
    Account-ID, häufige Meldungen) sowie ein Formular **Problem melden**, das
    einen Fehlerbericht ohne persönliche Daten exportiert.
  - Ein Assistent auf der Upload-Seite, um einen Spielstand zu ersetzen, der
    schon auf der PS5 ist (Kopie behalten, auf der PS5 löschen, hochladen).
  - Ein lesbares, farbiges Aktivitätsprotokoll: jeder Übertragungsschritt in
    einfachen Worten (Spielstandliste empfangen, bereit zum Download,
    Spielstände gesendet, die PS5 beendet Data Transfer), ein klarer Satz für
    häufige Fehler, Protokollzeilen nur mit „Technische Details anzeigen“.
  - Bestätigungen im eigenen Dialog der App in den Farben des Skins statt
    Windows-Meldungsfenstern.
  - Die Oberfläche in 25 Sprachen.
- **Spielstände behalten ihr Datum**: ein an die PS5 gesendeter Spielstand zeigt
  sein echtes Datum statt 1.1.1970, und ein Download behält das Datum der PS5
  auf der Datei.
- **Externe PS4-Spielstände mit ihrem Schlüssel**: **Externen Spielstand
  hinzufügen…** nimmt den Spielstand und seine `.bin` zusammen und fügt die
  `.bin` neben einem gewählten Spielstand von selbst hinzu, auch beim Ziehen
  und Ablegen.
- **Kopplung, die auf die Warteschlange wartet**: **Einstellungen → Kopplung
  wartet bis zu** 5 bis 30 Minuten, auf PC, Android und iOS; eine lange
  GarlicSaves-Warteschlange bricht sie nicht mehr ab.
- **Einzeln senden**: jeder Spielstand ist eine eigene Übertragung, ein Fehler
  stoppt die folgenden nicht, und der Verlauf fasst die Warteschlange zusammen.
- **Mit Bibliothek vergleichen** nach Durchsuchen (nur auf der PS5, nur auf
  diesem PC, auf beiden) mit **Fehlende herunterladen**; Bibliotheksfilter
  (PS5 / PS4, Größe) und Sortierung; Stern und Notiz eines Spielstands in der
  Bibliotheksliste und im Verlauf.
- **Testermodus** in der Hilfe für alle, die neue Versionen testen (siehe das
  [Testerblatt](../tests/TESTING-COMMUNITY.md)); auf einem Chromebook erklärt die
  App, dass die PS5 Linux-Apps nicht erreichen kann, und verlinkt die
  Android-App.
- **Kostenlose GarlicSaves-Warteschlange live**: eine Zeile auf Download,
  Upload und Hilfe zeigt, ob die kostenlose Warteschlange geschlossen, offen
  oder voll ist und wann eine volle wieder öffnet; die Karten werden grün,
  wenn sie wieder öffnet. Solange sie geschlossen ist, stoppen Übertragungen
  sofort mit einer klaren Meldung (Priority-Queue-Mitglieder machen weiter).
  **Einstellungen → Oracle → Gejailbreakte PS5 einrichten…** sendet den Helper
  an eine gejailbreakte PS5, testet ihre Schlüssel und Spielstanddienste und
  stellt die App dann darauf um.
- **Die PS5 wird nicht gefunden?** Die Hilfe prüft in fünf Schritten (gleiches
  Netzwerk wie die PS5, Firewall, freie Ports, IPv6 link-local, VPN), jeweils
  grün, orange oder rot mit der passenden Aktion, und die PS5 unter ihrer
  Adresse; unter Windows behebt **Netzwerk reparieren** die üblichen Ursachen
  (ein Abbrechen im Windows-Firewall-Fenster, ein öffentliches Netzwerk, alte
  Regeln portabler Versionen) mit einer einzigen Administratorfreigabe. Wenn der
  Router netzwerkweite Suchen verwirft, fragt die App jede Adresse des
  Netzwerks einzeln ab. Siehe [docs/network-setup.md](../docs/network-setup.md).
- **Fehler, die sagen, was zu tun ist**: ein einfacher Titel und die Schritte in
  der Sprache der Oberfläche, dazu eine Hilfe-Antwort zu den üblichen Fehlern;
  **Ein Code auf dem PS5-Bildschirm?** erklärt einen in der Hilfe eingegebenen
  PS5-Code und verlinkt die
  [GarlicSaves-Fehlersuche](https://garlicsaves.com/tools/error-lookup). Das
  Aktivitätsprotokoll wird auch auf der Festplatte gespeichert, eine Datei pro
  Start, und ein Absturz wird beim nächsten Start gemeldet.
- **Updates installieren sich selbst** (Windows-Setup, portable Windows-exe,
  Linux-AppImage / .deb, macOS): die App lädt die neue Version herunter, prüft die
  Prüfsumme, installiert sie und startet neu.
- **Folgt der PS5**: nach jeder Übertragung und im Leerlauf alle 30 Sekunden
  prüft die App, ob die gewählte PS5 noch antwortet, sodass die Kopplung direkt
  nach einem PS5-Neustart wieder funktioniert.
- **Startet schneller und ist kleiner**: seit 0.6.0 basiert die App auf Tauri,
  Rust und TypeScript statt auf Electron. Die portable Windows-exe schrumpfte
  von 113 MB auf 26 MB.
- **Keine hängenden Uploads mehr**: sind die Spielstände gesendet, beendet eine
  PS5, die Data Transfer schließt, den Upload, statt die App mit „another
  transfer is already running“ zu blockieren. Die Konsole, die die App während
  einer Übertragung emuliert, erscheint nicht mehr als zweite PS5.
- **Schneller sichern und senden**: **Alle Spielstände sichern** mit einem
  Klick, und ziehen Sie eine Spielstanddatei, einen Ordner oder ein ZIP auf die
  Upload-Seite, sogar vor „Upload vorbereiten“. Jeder Dateiname, den die PS5
  sendet, bleibt erhalten (Phasmophobia, „.txt“, „.json“…), nicht nur einige
  bekannte Endungen. Externe Spielstände nehmen eine PS5- (PPSA) oder PS4-
  (CUSA) Spiel-ID und zeigen ihre Dateien und Größe; ein Spielstand-ZIP darf
  seine Dateien in einem Ordner haben. Zurück zu Download, während ein Upload
  vorbereitet wird, lässt die Spielstandliste offen.
- **Eine sinnvolle Upload-Liste**: Spielstände nach PS5-Benutzer gruppiert,
  Bibliotheksspielstände eines anderen Kontos unter dessen Namen, und
  **Benutzer aktualisieren** liest einen gerade auf der PS5 hinzugefügten
  Benutzer.
- **Verlauf** jedes Downloads und Uploads (PS5, Benutzer, Spielstände, Zeit,
  Grund eines Fehlschlags) mit **Diese Spielstände erneut herunterladen /
  senden**.
- **Ihre PS5, Ihre Namen**: ein Name und eine Farbe für jede PS5 und der
  **GarlicSaves-Status** (wartende Jobs in Ihrer Warteschlange, Worker online)
  in der Seitenleiste, mit einem vollständigen Statistikbereich nur einen Klick
  entfernt, alle 5 Sekunden aktualisiert: die kostenlose Warteschlange
  (wartende Jobs gegenüber ihrem Limit von 500, rot wenn voll oder
  geschlossen) oder mit der Priority Queue Ihre priorisierten Jobs, dazu alle
  GarlicSaves-Zahlen. Seitenleiste und Bereich zeigen dieselbe Warteschlange.
- **PS5-Fehler erklärt**: beendet die PS5 eine Übertragung mit einem Fehler,
  zeigen das Protokoll und ein Fenster den Code (etwa NW-102264), was er
  bedeutet und was zu tun ist. Der Upload eines für ein anderes Konto neu
  signierten Spielstands fragt vorher nach.
- **Einstellungen auf einen anderen PC** (Export und Import, nie der
  GarlicSaves-Schlüssel oder die Kopplungen), jede **von Hand hinzugefügte
  Account-ID**, Tastenkürzel und ein Protokoll mit Suche und Filtern.
- **Bibliothek auf jedem Laufwerk**: eine Bibliothek auf einem FAT32- oder
  exFAT-Laufwerk (USB-Stick, SD-Karte) funktioniert; Spielstände werden kopiert,
  wo das Laufwerk keine Dateien verknüpfen kann.
- **Upstream eingereichte Korrekturen**
  - „Remember PS5 pairing“: eine von der PS5 abgelehnte Kopplung wird
    beiseitegelegt und die App koppelt neu, statt bei jedem Start mit
    „download backend exited with status 1“ zu scheitern
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), in GarlicTransfer 0.4.23).
  - Der Upload scheitert nicht mehr mit „save manifest for entry … contains no
    files“, wenn die PS5 ihre Spielstände nach Ihrem Download neu nummeriert
    hat ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), aus [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS-Builds bringen ihr eigenes Python mit, und eine Installation lässt
    sich auch autorisieren, wenn sich der Browser nicht öffnet
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSaves Priority Queue in den Einstellungen**: sehen Sie, ob Ihr Konto
  Priorität hat, den Tarif, die verbleibenden Tage, das Enddatum und die
  Verlängerung, und buchen, verlängern, verwalten oder kündigen Sie sie in
  einem Fenster der App, wie die Unterstützerkarte der iPhone-App.
- **Klare Fehler des Schlüssel-Oracles**: sendet GarlicWorker auf einer
  gejailbreakten PS5 keine Schlüssel („0/40 bytes“), nennt die App das
  Schlüssel-Oracle und rät, es zu prüfen oder **Remote-Oracle verwenden** wieder
  einzuschalten; Einstellungen → Oracle sagt, woher die Schlüssel kommen, wenn
  es aus ist.
- **Android**: ein Signaturschlüssel für alle Versionen (Updates installieren
  sich ab 0.5.0 drüber), eine eigene App-ID neben der von upstream, **Alles
  sichern** in ein ZIP und zurück, Downloads, die bei ausgeschaltetem
  Bildschirm weiterlaufen, und eine APK von 1,4 MB.
- **Android**: der Schritt mit der Power-Taste funktioniert ab PS5-Firmware
  14.40, und die **Technischen Details** im Sitzungsprotokoll (mit **Protokoll
  kopieren**) zeigen, wo eine Übertragung stoppt.
- **Android für Einsteiger**: eine **Hilfe**-Seite erklärt jeden Schritt mit
  markierten Screenshots; auf einem gerooteten Telefon öffnet **Root gewähren**
  die Abfrage von Magisk, KernelSU oder APatch, die der Upload braucht; PS5s
  werden selbst aus einer Android-VM gefunden (gemerkte PS5s, dann jede Adresse
  des Netzwerks).
- **Upload über IPv4** zu einer PS5 mit Hardware-ID 3, deren Netzwerkadapter
  kein IPv6 hat ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Stabilere GarlicSaves-Jobs**: ein ausgelasteter oder kurz nicht
  erreichbarer Server beendet die Data-Transfer-Sitzung nicht mehr. Anfragen
  werden wiederholt und zeitlich begrenzt, HTML-Fehlerseiten werden auf eine
  lesbare Zeile gekürzt.
- **Läuft neben der offiziellen App** mit eigenem Datenordner, eigenen
  Installern und eigenem Update-Kanal; es übernimmt Ihre Einstellungen einmal
  und bietet nie eine upstream-Version als „Update“ an.
- **Unterstützerkarte in den Einstellungen** mit den Ko-fi-Seiten der Menschen
  hinter dem Projekt.
- **Diagnose**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) vergleicht zwei Downloads
  desselben Spielstands, jetzt mit der aktuellen Struktur `Saves/` +
  `Transfer-Metadata/`.
- **Nativer iOS-Port** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), Alpha) und der Android-Port neben der
  Desktop-App.
- **Für Entwickler**: `npm run verify` (Syntaxprüfung, ESLint, Prüfung der
  gemeinsamen Globals des Renderers, Node-, Python- und Worker-Tests), ein
  [Architekturleitfaden](../docs/ARCHITECTURE.md) und ein [Changelog](../CHANGELOG.md).

## Funktionen

- PS5-Konsolen im Netzwerk finden oder eine IP-Adresse von Hand eingeben.
- Eine PS5 einmal koppeln und dann ihre Spielstände vom Startbildschirm aus
  durchsuchen.
- Einen oder viele Spielstände herunterladen; die Sitzung für mehr offen
  lassen.
- Mehrere Spielstände auf einmal an den gewählten Benutzer hochladen.
- Lokale Bibliothek mit Suche, Import, Export und entschlüsseltem ZIP-Export.
- Spielstand-Editor: entschlüsseln, Dateien bearbeiten, verschlüsseln, für ein
  anderes Konto neu signieren, ReRegion.
- **Cloud-Sicherungen** (PC, Android, iOS): Mitglieder der GarlicSaves Priority Queue bekommen 25
  GB für verschlüsselte Spielstände online, ohne PlayStation Plus. Die Dateien
  gehen an GarlicSaves, nie an Sony.
- **Spielstände wählen**: auf der Seite Download zeigt „Spielstände wählen…“ die
  Spielstände eines Spiels und lädt nur die gewünschten. **Animierte
  Anleitungen** zeigen, was auf der PS5 zu tun ist, und die
  **Fortschrittsleiste** oben (auch auf Android und iOS) folgt jedem Schritt.
- Seite **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4- und PS5-Spielstände).
  Attribute, alle Gegenstände mit 3D-Bild, Lagerkiste, Bosse, Fertigkeiten und
  schnelle Änderungen: Gottmodus, unendliche Munition, was eine Trophäe
  verlangt. Jede Änderung wird aufgelistet und lässt sich vor dem Schreiben
  zurücknehmen. Nach den Editoren von [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) und
  [@alfizari](https://github.com/alfizari); die anderen sind unsere eigenen,
  siehe [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: die Autos der Garage in 3D (hinzufügen, Teile, Lack,
    Kennzeichen) und das Aussehen anderer Figuren. **God of War**: Runen mit
    änderbaren Werten. **Bloodborne**: Blutsteine, Gem Forge, Kelche.
  - **GTA V**: Geld, Waffen, Kleidung, 809 Fahrzeuge (auch aus GTA Online) mit
    Lack und Teilen, Missionen, Fremde und Freaks, Regisseurmodus.
  - Die Spielstände der Bibliothek sind nach Konto und Speicherplatz geordnet,
    mit dem Namen des PS5-Benutzers.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Dies ist eine veränderte Version, nicht die offizielle: Ihr Autor erstellt, prüft und unterstützt sie nicht.
- Seite **Geführter Spielstand**: Ersetze einen PS5-Spielstand durch einen aus
  der Community (Save DB von GarlicSaves) oder durch deinen eigenen; das
  Original wird vorher gesichert. Mit einem lokalen Worker (gejailbreakte PS5)
  bleibt alles in deinem Netzwerk, ganz ohne GarlicSaves-Konto; nur die Suche
  nach Community-Spielständen fragt GarlicSaves, und erst, wenn du sie
  startest.
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic)
  und Community-Add-ins, siehe [SKINS.md](../docs/SKINS.md).
- Oberfläche in 25 Sprachen: English, Čeština, Dansk, Deutsch, Ελληνικά,
  Español, Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어,
  Norsk bokmål, Nederlands, Polski, Português (Brasil und Portugal), Română,
  Русский, Svenska, Türkçe, Українська, 简体中文 und 繁體中文.
- PS4/PS5-Spielnamen offline dank
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: eine schreibgeschützte Liste der Gegenstände in der
  Item-Box, den Beuteln und Ausrüstungssets jedes Jägers, wenn Sie
  `data001Slot.bin` im Spielstand-Editor öffnen
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), ohne den
  Ollama-Assistenten).

## Download

Die neueste Version gibt es auf der [Release-Seite](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| System | Datei |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (Setup) oder `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (ohne Installation, aus jedem Ordner startbar; der erste Start einer Version entpackt sie einmal, spätere Starts sind sofort da) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (Upload braucht Root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (Alpha, ad hoc signiert: mit SideStore, AltStore, Sideloadly oder iloader installieren) |

Die iOS-App wird aus [`ios/`](../ios/README.md) gebaut. [@jxzvyy](https://github.com/jxzvyy) (früher jxz4y) hat sie begonnen und im Dezember 2026 aufgehört: Seit Version 0.6.4 wird sie hier gepflegt ([Leitfaden für Maintainer](../ios/MAINTAINER_GUIDE.md)). Sie hat dieselbe Versionsnummer wie die anderen Apps und findet ihre Updates in den Releases dieses Repositorys. Angel Garlic und Enhanced Garlic gibt es als alternative Symbole.

> **Du kommst von 0.6.3 oder älter?** Installiere 0.6.4 einmal darüber: Die App suchte ihre Updates in einem Repository, das es nicht mehr gibt. Spielstände und Einstellungen bleiben.

Um die Updates auf dem iPhone zu bekommen, öffnen Sie auf dem iPhone einen dieser
Knöpfe, um die Quelle zu Ihrer Signier-App hinzuzufügen:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Quell-URL zum Kopieren von Hand</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Wenn die alte Quelle von jxz4y noch in Ihrer Signier-App steht, entfernen Sie sie: Sie antwortet nicht mehr, und eine Signier-App kann eine zweite Quelle für dieselbe App ablehnen.
- AltStore PAL wird nicht unterstützt; verwenden Sie AltStore Classic oder
  SideStore.
- Sideloadly und iloader installieren stattdessen die IPA aus dem Release (ohne
  Quelle).

</details>

Das Windows-Setup, die portable exe und das AppImage / `.deb` / macOS aktualisieren sich selbst
über die Meldung beim Start oder **Nach Updates suchen** unten in den
Einstellungen.

Sie brauchen eine PS5 und einen PC im selben lokalen Netzwerk sowie entweder
ein GarlicSaves-Konto oder eine gejailbreakte PS5 für das lokale Oracle.

> **GarlicSaves**: Die kostenlose Warteschlange fasst bis zu 500 wartende Jobs,
> für alle zusammen. Ist sie voll, schließt sie eine Weile und öffnet von selbst
> wieder. Prioritätsjobs nutzen eine eigene Warteschlange. Kopplung und
> Übertragungen nutzen PPR-Schlüssel: Zurzeit sind 15 alle 12 Stunden kostenlos.
> Die Seite Account von GarlicSaves zeigt, was übrig ist. Die Cloud gehört zum
> Monatsabo mit Verlängerung und zu den Angeboten für 65 Tage, 4 Monate und 1
> Jahr. [Priority Queue](https://garlicsaves.com/donate/priority).

## Schnellstart

Die Checkliste **Erste Schritte** auf der Konsolen-Seite führt Sie durch diese
Schritte und färbt jeden grün, sobald er erledigt ist:

1. Klicken Sie unter **Einstellungen → Oracle** auf **Diese Installation
   autorisieren** und bestätigen Sie mit Ihrem
   [GarlicSaves](https://garlicsaves.com/register)-Konto.
2. Klicken Sie auf **Konsole** auf **PlayStations suchen**, wählen Sie Ihre
   Konsole und koppeln Sie sie.
3. Mit **Download** kopieren Sie Spielstände auf den PC, mit **Upload** senden
   Sie sie zurück. Um einen Spielstand zu ersetzen, der schon auf der PS5 ist,
   nutzen Sie **Einen Spielstand ersetzen, der schon auf meiner PS5 ist** auf
   der Upload-Seite.

**Auf Android** tippen Sie oben auf **?** (oder auf **Neu hier? So
funktioniert's** unter Entdecken): die Hilfe-Seite erklärt jeden Schritt mit
markierten Screenshots. Herunterladen geht ohne Root; Hochladen braucht Root,
und **Root gewähren** auf der Upload-Seite öffnet die Root-Abfrage (Magisk,
KernelSU oder APatch). In einer Android-VM geben Sie die IP-Adresse der PS5 ein,
wenn die Suche nichts findet.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

Die [Anleitung](../docs/USER-GUIDE.md) behandelt jeden Schritt, die Account-ID und
die Kopplungsoptionen, Uploads, die lokale Bibliothek und Hinweise zur
Fehlerbehebung.

<details>
<summary><b>Aktivitätsprotokoll</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Kostenlose GarlicSaves-Warteschlange live</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Einstellungen: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Einstellungen → Oracle: gejailbreakte PS5 einrichten</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves-Statistik (alle 5 Sekunden)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Einstellungen: das Projekt unterstützen</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Aus dem Quellcode bauen

Voraussetzungen: Rust, Node.js 22+ (22 empfohlen), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Befehl | Zweck |
| --- | --- |
| `npm run verify` | Alles Folgende, wie in der CI. |
| `npm run lint` | ESLint und die Prüfung der gemeinsamen Globals des Renderers. |
| `npm test` | Node-, PowerShell- (falls installiert), Python- und Worker-Tests. |
| `npm run preview` | Die Oberfläche im Browser unter http://127.0.0.1:4173/ mit simulierten Konsolen und Spielständen (`?language=de`, `&page=settings`, `&skin=cmp`; anderer Port: `npm run preview -- 4174`). Verbindet sich nie mit einer PS5 und schreibt keine `config.ini`. |
| `npm run dist` / `dist:portable` | Installer (siehe [build/windows/build.bat](../build/windows/build.bat) für das mitgelieferte Windows-Python). |

Unter Linux öffnen Uploads die Ports 1004–1006 über `pkexec` (PolicyKit); starten
Sie nicht die ganze App als root.

Projektaufbau:

| Ordner | Inhalt |
| --- | --- |
| `src-tauri/`, `src/` | Desktop-App; `src/enhanced/` enthält alles, was GarlicTransfer Enhanced hinzufügt |
| `poc/` | Python-Backend (Data-Transfer-Protokoll, Bibliothek, Spielstand-Editor) |
| `android/`, `ios/` | Mobile Ports |
| `build/` | Paketierungsressourcen (Symbole, Linux, macOS, `build/windows/`) |
| `scripts/` | Prüfungen, Übersetzungswerkzeuge, Testläufer |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tests; `tests/TESTING-COMMUNITY.md` ist das Blatt für Tester |
| `readme/` | Diese README in den 24 anderen Sprachen der App |
| `examples/` | Skin-Beispiele und Vorlage |
| `docs/` | Anleitung, Architektur, Skin-Format, Berichte |

Ihre Einstellungen, GarlicSaves-Zugangsdaten, Spielstände und Protokolle
(`config.ini`, `dt_downloads/`, `*.log`) werden von Git ignoriert und landen nie
in einem Commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) erklärt, wie die Tauri-App, das
Python-Backend und die Oracles zusammenspielen und wie neue Versionen von
GarlicTransfer eingespielt werden.

## Das Projekt unterstützen

GarlicTransfer Enhanced ist kostenlos. Wenn es Ihren Fortschritt gerettet hat,
können Sie die Menschen unterstützen, die es möglich machen:

| Wer | Was sie tun | Unterstützung |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves und dessen Hosting | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Warteschlange freiwilliger Worker | [Priority Queue](https://garlicsaves.com/donate/priority) (schnellere Jobs; in der App: Einstellungen → GarlicSaves Priority Queue) |

Dieselben Links stehen unter **Einstellungen → Das Projekt unterstützen**.

## Danksagung

GarlicTransfer Enhanced gibt es dank GarlicTransfer und der Menschen unten.
Jedes Release nennt sie ebenfalls.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves und das Netz freiwilliger Worker
  ([Ko-fi](https://ko-fi.com/earthonion)). Das App-Symbol ist eine modernisierte
  Neuzeichnung des GarlicSaves-Knoblauchs aus
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): Skins, das CMP-Layout, der Spielstand-Editor und
  vieles mehr upstream, dazu
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) in Enhanced
  (Koppeln / Neu koppeln / Vergessen, Editor-Dateien außerhalb von AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): die iOS-App ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) bis Version 0.4.30 von [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) und der Leitfaden zu ihrer Pflege; jetzt gepflegt von [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), von der iOS-App genutzt.
- **nobunaga_ita** (Discord): testet den lokalen Worker auf einer gejailbreakten
  PS5.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstream-Mitwirkende: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) und alle, die auf Discord Probleme gemeldet oder Protokolle geschickt haben.
- In Enhanced übernommene Pull Requests: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), der Wilds-Inventarleser aus
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Gegenstandsnamen von Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) von [@kvasszn](https://github.com/kvasszn).
- Save-Editoren: Dark Souls I, II und III, Elden Ring und Nightreign von [@alfizari](https://github.com/alfizari) (Apache-2.0 und MIT), neu geschrieben in `src-tauri/core/src/save_editors/`.
- PS4/PS5-Titeldaten: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) von [@andshrew](https://github.com/andshrew) (MIT).

## Lizenz

GPL-3.0, wie GarlicTransfer. Siehe [LICENSE](../LICENSE). Die mitgelieferten
Titeldaten behalten ihre eigene MIT-Lizenz
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
