<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Scarica i salvataggi della PS5 sul PC e ricaricali sulla console, senza jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | **Italiano** | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Traduzione del [README in inglese](../README.md); in caso di differenze vale la versione inglese.*

GarlicTransfer Enhanced è un fork di [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
di earthonion. Comunica con la PS5 tramite il protocollo Data Transfer di Sony
per scaricare i contenitori dei salvataggi su un PC, modificarli e rimandarli a
una console con il firmware più recente. Le chiavi PPR arrivano dai worker
volontari di GarlicSaves o dalla tua PS5 con jailbreak.

> [!NOTE]
> **La PS5 deve avere il firmware più recente.** Non usare con questo strumento
> un DNS che blocca i server di Sony (stessa avvertenza di GarlicTransfer).

> [!IMPORTANT]
> È un software di ricerca. **Fai un backup dei salvataggi prima di caricarli.**
> Un caricamento può sovrascrivere o rimuovere dati sulla console, e la procedura
> ti chiede di eliminare prima i salvataggi originali. La pagina **Aiuto**
> dell'app spiega perché.

> [!NOTE]
> GarlicTransfer Enhanced si installa accanto al GarlicTransfer ufficiale. Al
> primo avvio copia le impostazioni di GarlicTransfer, i nomi degli account
> salvati e gli abbinamenti PS5. I salvataggi vanno in
> `Documents/GarlicTransferEnhanced`; la pagina Libreria propone di copiare quelli
> di `Documents/GarlicTransfer` (gli originali restano). Autorizza la nuova
> installazione una volta in **Impostazioni → Oracle**.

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

## Cosa aggiunge Enhanced

Rispetto a GarlicTransfer 0.4.38. Le versioni di Enhanced seguono la numerazione
di GarlicTransfer e restano sopra la sua ultima versione, quindi la prima è la
**0.4.30**.

- **Pensato per i principianti**
  - Garlic Classic è lo skin predefinito.
  - Una lista «Per iniziare» nella pagina Console, i passaggi «Come funziona» in
    Download e Caricamento, e una pagina **Aiuto** con ricerca (primo
    trasferimento, sicurezza, GarlicSaves, OFW e JB, salvataggi PS4, Account
    ID, messaggi comuni) e un modulo **Segnala un problema** che esporta una
    segnalazione senza dati personali.
  - Un assistente nella pagina Caricamento per sostituire un salvataggio già
    presente sulla PS5 (tenerne una copia, eliminarlo sulla PS5, caricarlo).
  - Un registro attività leggibile e a colori: ogni passaggio del trasferimento
    in parole semplici (elenco dei salvataggi ricevuto, pronto per il download,
    salvataggi inviati, la PS5 chiude Data Transfer), una frase chiara per gli
    errori comuni, le righe del protocollo solo con «Mostra dettagli tecnici».
  - Conferme in una finestra dell'app, con i colori dello skin, invece delle
    finestre di messaggio di Windows.
  - L'interfaccia in 25 lingue.
- **I salvataggi mantengono la data**: un salvataggio inviato alla PS5 mostra la
  sua data reale e non più l'1/1/1970, e un download mantiene sul file la data
  della PS5.
- **Salvataggi PS4 esterni con la loro chiave**: **Aggiungi salvataggio
  esterno…** prende insieme il salvataggio e il suo `.bin`, e aggiunge da solo il
  `.bin` accanto al salvataggio scelto, anche trascinandolo.
- **Un abbinamento che aspetta la coda**: **Impostazioni → L'abbinamento attende
  fino a** 5–30 minuti, su PC, Android e iOS; una lunga coda di GarlicSaves non
  lo interrompe più.
- **Invia uno alla volta**: ogni salvataggio è un trasferimento a sé, un errore
  non ferma i successivi e la Cronologia raggruppa la coda.
- **Confronta con la Libreria** dopo Sfoglia (solo sulla PS5, solo su questo PC,
  su entrambi) con **Scarica ciò che manca**; filtri della Libreria (PS5 / PS4,
  dimensione) e ordinamento; la stella e la nota di un salvataggio nell'elenco
  della Libreria e nella Cronologia.
- **Modalità tester** nell'Aiuto per chi prova le nuove versioni (vedi la
  [scheda del tester](../tests/TESTING-COMMUNITY.md)); su un Chromebook l'app
  spiega che la PS5 non può raggiungere le app Linux e propone l'app Android.
- **Coda gratuita di GarlicSaves in tempo reale**: una riga in Download,
  Caricamento e Aiuto indica se la coda gratuita è chiusa, aperta o piena, e
  quando una coda piena riapre; le schede diventano verdi alla riapertura.
  Finché è chiusa, i trasferimenti si fermano subito con un messaggio chiaro
  (i membri della Priority Queue continuano). **Impostazioni → Oracle →
  Configura una PS5 con jailbreak…** invia l'helper a una PS5 con jailbreak,
  ne prova le chiavi e i servizi dei salvataggi, poi vi sposta l'app.
- **La PS5 non si trova?** L'Aiuto controlla in cinque passaggi (stessa rete
  della PS5, firewall, porte libere, IPv6 link-local, VPN), ognuno verde,
  arancione o rosso con la sua azione, e la PS5 al suo indirizzo; su Windows,
  **Ripara la rete** corregge le cause comuni (un Annulla nella finestra del
  firewall di Windows, una rete pubblica, vecchie regole delle versioni
  portatili) con una sola approvazione da amministratore. Quando il router
  scarta le ricerche su tutta la rete, l'app interroga ogni indirizzo. Vedi
  [docs/network-setup.md](../docs/network-setup.md).
- **Errori che dicono cosa fare**: un titolo semplice e i passaggi, nella lingua
  dell'interfaccia, e una risposta dell'Aiuto sugli errori comuni; **Un codice
  sullo schermo della PS5?** spiega un codice PS5 digitato nell'Aiuto, con un
  link alla [ricerca errori di GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Il registro attività è salvato anche su disco, un file per avvio, e un arresto
  anomalo viene segnalato all'avvio successivo.
- **Gli aggiornamenti si installano da soli** (setup Windows, exe portatile
  Windows, AppImage / .deb Linux, macOS): l'app scarica la nuova versione, ne verifica il
  checksum, la installa e si riavvia.
- **Segue la PS5**: dopo ogni trasferimento e ogni 30 secondi a riposo, l'app
  controlla che la PS5 scelta risponda ancora, così l'abbinamento funziona di
  nuovo subito dopo il riavvio della PS5.
- **Si avvia prima e occupa meno spazio**: dalla 0.6.0 l'app è fatta con
  Tauri, Rust e TypeScript invece di Electron. L'exe portatile Windows è
  passato da 113 MB a 26 MB.
- **Niente più caricamenti bloccati**: una volta inviati i salvataggi, una PS5
  che chiude Data Transfer termina il caricamento invece di bloccare l'app con
  «another transfer is already running». La console che l'app emula durante un
  trasferimento non compare più come seconda PS5.
- **Backup e invii più rapidi**: **Backup di tutti i salvataggi** con un clic, e
  trascina un file di salvataggio, una cartella o uno ZIP sulla pagina
  Caricamento, anche prima di Prepara caricamento. Ogni nome di file inviato
  dalla PS5 viene mantenuto (Phasmophobia, «.txt», «.json»…), non solo alcuni
  suffissi noti. I salvataggi esterni accettano un ID gioco PS5 (PPSA) o PS4
  (CUSA) e mostrano file e dimensione; uno ZIP può tenere i file in una
  cartella. Tornare su Download mentre si prepara un caricamento lascia aperto
  l'elenco dei salvataggi.
- **Un elenco di caricamento sensato**: salvataggi raggruppati per utente PS5,
  quelli della Libreria di un altro account sotto il nome di quell'account, e
  **Aggiorna utenti** per leggere un utente appena aggiunto alla PS5.
- **Cronologia** di ogni download e caricamento (PS5, utente, salvataggi, ora,
  motivo di un errore) con **Scarica / Invia di nuovo questi salvataggi**.
- **La tua PS5, i tuoi nomi**: un nome e un colore per ogni PS5, e lo **stato di
  GarlicSaves** (job in attesa nella tua coda, worker online) nella barra
  laterale, con un pannello di statistiche completo a un clic, aggiornato ogni 5
  secondi: la coda gratuita (job in attesa rispetto al limite di 500, in rosso
  quando è piena o chiusa) oppure, con la Priority Queue, i tuoi job
  prioritari, più tutti i numeri di GarlicSaves. Barra laterale e pannello
  mostrano la stessa coda.
- **Errori della PS5 spiegati**: quando la PS5 termina un trasferimento con un
  errore, il registro e una finestra mostrano il codice (come NW-102264), cosa
  significa e cosa fare. Il caricamento di un salvataggio ri-firmato per un
  altro account chiede prima conferma.
- **Impostazioni su un altro PC** (esporta e importa, mai la chiave GarlicSaves
  né gli abbinamenti), qualsiasi **Account ID aggiunto a mano**, scorciatoie da
  tastiera e un registro con ricerca e filtri.
- **Libreria su qualsiasi disco**: una Libreria su un disco FAT32 o exFAT
  (chiavetta USB, scheda SD) funziona; i salvataggi vengono copiati dove il
  disco non può collegare i file.
- **Correzioni inviate a upstream**
  - «Remember PS5 pairing»: un abbinamento rifiutato dalla PS5 viene messo da
    parte e l'app si abbina di nuovo, invece di fallire a ogni avvio con
    «download backend exited with status 1»
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), in GarlicTransfer 0.4.23).
  - Il caricamento non fallisce più con «save manifest for entry … contains no
    files» quando la PS5 ha rinumerato i salvataggi dopo il tuo download
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), da [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Le build per macOS includono il proprio Python, e l'autorizzazione di
    un'installazione funziona anche quando il browser non si apre
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue di GarlicSaves nelle Impostazioni**: vedi se il tuo account
  ha la priorità, il piano, i giorni rimasti, la data di fine e il rinnovo, e
  attivala, rinnovala, gestiscila o annullala in una finestra dell'app, come la
  scheda sostenitore dell'app per iPhone.
- **Errori chiari dell'oracolo delle chiavi**: quando GarlicWorker su una PS5
  con jailbreak non invia chiavi («0/40 bytes»), l'app indica l'oracolo delle
  chiavi e consiglia di controllarlo o di riattivare **Usa l'oracolo remoto**;
  Impostazioni → Oracle dice da dove arrivano le chiavi quando è disattivato.
- **Android**: una sola chiave di firma per tutte le versioni (gli
  aggiornamenti si installano sopra dalla 0.5.0), un proprio ID app accanto a
  quello di upstream, **Backup di tutto** in uno ZIP e ripristino, download che
  continuano a schermo spento e un APK da 1,4 MB.
- **Android**: il passaggio del tasto di accensione funziona con il firmware PS5
  14.40 e successivi, e i **Dettagli tecnici** nel registro della sessione (con
  **Copia registro**) mostrano dove si ferma un trasferimento.
- **Android per principianti**: una pagina **Aiuto** spiega ogni passaggio con
  schermate annotate; su un telefono con root, **Concedi root** apre la
  richiesta di Magisk, KernelSU o APatch necessaria al caricamento; le PS5
  vengono trovate anche da una VM Android (PS5 memorizzate, poi ogni indirizzo
  della rete).
- **Caricamento via IPv4** verso una PS5 con hardware ID 3 la cui scheda di rete
  non ha IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Job di GarlicSaves più stabili**: un server occupato o brevemente
  irraggiungibile non chiude più la sessione Data Transfer. Le richieste vengono
  ripetute con un limite di tempo e le pagine di errore HTML ridotte a una riga
  leggibile.
- **Funziona accanto all'app ufficiale** con propria cartella dati, propri
  installer e proprio canale di aggiornamento; importa le tue impostazioni una
  volta e non propone mai una build di upstream come «aggiornamento».
- **Scheda di supporto nelle Impostazioni** con le pagine Ko-fi delle persone
  dietro al progetto.
- **Diagnostica**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) confronta due download
  dello stesso salvataggio, ora con la struttura attuale `Saves/` +
  `Transfer-Metadata/`.
- **Port nativo per iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alpha) e il port Android, accanto all'app
  desktop.
- **Per gli sviluppatori**: `npm run verify` (controllo della sintassi, ESLint,
  controllo dei globali condivisi del renderer, test Node, Python e del worker
  nativo), una [guida all'architettura](../docs/ARCHITECTURE.md) e un
  [changelog](../CHANGELOG.md).

## Funzionalità

- Trova le console PS5 della rete o inserisci un indirizzo IP a mano.
- Abbina una PS5 una volta, poi sfoglia i suoi salvataggi dalla schermata
  principale.
- Scarica uno o più salvataggi; tieni aperta la sessione per altri.
- Carica più salvataggi insieme sull'utente che scegli.
- Libreria locale con ricerca, importazione, esportazione ed esportazione ZIP
  decifrata.
- Editor dei salvataggi: decifra, modifica i file, cifra, ri-firma per un altro
  account, ReRegion.
- **Backup nel cloud** (PC, Android, iOS): i membri della Priority Queue di GarlicSaves hanno 25
  GB per tenere online i salvataggi cifrati, senza PlayStation Plus. I file
  vanno a GarlicSaves, mai a Sony.
- **Scegliere i salvataggi**: nella pagina Download, «Scegli i salvataggi…»
  mostra i salvataggi di un gioco e scarica solo quelli che vuoi. **Guide
  animate** mostrano cosa fare sulla PS5, e la **barra di avanzamento** in alto
  (anche su Android e iOS) segue ogni passaggio.
- Pagina **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (salvataggi PS4 e PS5).
  Attributi, tutti gli oggetti con un'immagine 3D, deposito, boss, abilità e
  modifiche rapide: modalità dio, munizioni infinite, ciò che chiede un
  trofeo. Ogni modifica è elencata e si può annullare prima della scrittura.
  Dagli editor di [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) e
  [@alfizari](https://github.com/alfizari); gli altri sono nostri, vedi
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: le auto del garage in 3D (aggiunta, pezzi, finitura, targa) e
    l'aspetto di altri personaggi. **God of War**: rune con statistiche
    modificabili. **Bloodborne**: gemme del sangue, Gem Forge, calici.
  - **GTA V**: denaro, armi, vestiti, 809 veicoli (anche di GTA Online) con
    vernice e parti, missioni, Strangers and Freaks, modalità Regista.
  - I salvataggi della Libreria sono ordinati per account e per slot, con il
    nome dell'utente PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Questa è una versione modificata, non quella ufficiale: il suo autore non la realizza, non la controlla e non la supporta.
- Pagina **Salvataggio guidato**: sostituisci un salvataggio della PS5 con uno
  della community (Save DB di GarlicSaves) o con il tuo, dopo un backup
  dell'originale. Con un worker locale (una PS5 con jailbreak) tutto resta
  sulla tua rete, senza account GarlicSaves; solo la ricerca dei salvataggi
  della community contatta GarlicSaves, e solo quando la chiedi.
- Skin (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) e
  componenti aggiuntivi della community, vedi [SKINS.md](../docs/SKINS.md).
- Interfaccia in 25 lingue: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil e Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 e 繁體中文.
- Nomi dei giochi PS4/PS5 offline grazie a
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: un elenco in sola lettura degli oggetti della cassa,
  delle borse e degli equipaggiamenti di ogni cacciatore, quando apri
  `data001Slot.bin` nell'editor dei salvataggi
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), senza
  l'assistente Ollama).

## Download

Scarica l'ultima versione dalla [pagina delle release](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Sistema | File |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (setup) o `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (senza installazione, avviabile da qualsiasi cartella; il primo avvio di una versione la estrae una volta, i successivi sono immediati) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (il caricamento richiede il root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alpha, firmato ad hoc: installalo con SideStore, AltStore, Sideloadly o iloader) |

L'app iOS viene compilata da [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (prima jxz4y) l'ha iniziata e ha smesso di lavorarci a dicembre 2026: è mantenuta qui dalla versione 0.6.4 ([guida per chi la mantiene](../ios/MAINTAINER_GUIDE.md)). Ha lo stesso numero di versione delle altre app e trova i suoi aggiornamenti nelle release di questo repository. Angel Garlic ed Enhanced Garlic sono disponibili come icone alternative.

> **Hai la 0.6.3 o una versione precedente?** Installa una volta la 0.6.4 sopra: l'app cercava gli aggiornamenti in un repository che non esiste più. Salvataggi e impostazioni restano.

Per ricevere gli aggiornamenti sull'iPhone, apri sull'iPhone uno di questi
pulsanti per aggiungere la sorgente alla tua app di firma:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL della sorgente da copiare a mano</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Se la vecchia fonte di jxz4y è ancora nella tua app di firma, rimuovila: non risponde più, e un'app di firma può rifiutare una seconda fonte per la stessa app.
- AltStore PAL non è supportato; usa AltStore Classic o SideStore.
- Sideloadly e iloader installano invece l'IPA della release (senza sorgente).

</details>

Il setup Windows, l'exe portatile e l'AppImage / `.deb` / macOS si aggiornano da soli dal
messaggio mostrato all'avvio o da **Cerca aggiornamenti** in fondo alle
Impostazioni.

Ti servono una PS5 e un PC sulla stessa rete locale, e un account GarlicSaves o
una PS5 con jailbreak per l'oracolo locale.

> **GarlicSaves**: La coda gratuita contiene fino a 500 lavori in attesa,
> condivisi tra tutti. Quando è piena, chiude per un po’ e poi riapre da sola. I
> lavori prioritari usano una coda separata. L’abbinamento e i trasferimenti
> usano chiavi PPR: per ora 15 sono gratuite ogni 12 ore. La pagina Account di
> GarlicSaves mostra quante ne restano. Il cloud è incluso nel piano mensile che
> si rinnova e nei piani da 65 giorni, 4 mesi e 1 anno. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Avvio rapido

La lista **Per iniziare** nella pagina Console ti guida in questi passaggi e
colora ognuno di verde quando è fatto:

1. In **Impostazioni → Oracle**, fai clic su **Autorizza questa installazione** e
   approvala con il tuo account [GarlicSaves](https://garlicsaves.com/register).
2. In **Console**, fai clic su **Trova PlayStation**, scegli la tua console e
   abbinala.
3. Usa **Download** per copiare i salvataggi sul PC e **Caricamento** per
   rimandarli. Per sostituire un salvataggio già presente sulla PS5, usa
   **Sostituisci un salvataggio già sulla mia PS5** nella pagina Caricamento.

**Su Android**, tocca il **?** in alto (o **Sei nuovo? Scopri come funziona** in
Scopri): la pagina Aiuto spiega ogni passaggio con schermate annotate. Il
download funziona senza root; il caricamento richiede il root, e **Concedi
root** nella pagina Caricamento apre la richiesta di root (Magisk, KernelSU o
APatch). In una VM Android, digita l'indirizzo IP della PS5 se la ricerca non
trova nulla.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

La [guida utente](../docs/USER-GUIDE.md) copre ogni passaggio, l'Account ID e le
opzioni di abbinamento, i caricamenti, la libreria locale e la risoluzione dei
problemi.

<details>
<summary><b>Registro attività</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Coda gratuita di GarlicSaves in tempo reale</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Impostazioni: Priority Queue di GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Impostazioni → Oracle: configura una PS5 con jailbreak</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Statistiche di GarlicSaves (ogni 5 secondi)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Impostazioni: sostieni il progetto</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Compilare dai sorgenti

Requisiti: Rust, Node.js 22+ (22 consigliato), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Comando | Scopo |
| --- | --- |
| `npm run verify` | Tutto quanto segue, come la CI. |
| `npm run lint` | ESLint e il controllo dei globali condivisi del renderer. |
| `npm test` | Test Node, PowerShell (se installato), Python e del worker nativo. |
| `npm run preview` | L'interfaccia in un browser su http://127.0.0.1:4173/ con console e salvataggi simulati (`?language=it`, `&page=settings`, `&skin=cmp`; altra porta: `npm run preview -- 4174`). Non si collega mai a una PS5 e non scrive `config.ini`. |
| `npm run dist` / `dist:portable` | Installer (vedi [build/windows/build.bat](../build/windows/build.bat) per il Python di Windows incluso). |

Su Linux, i caricamenti aprono le porte 1004–1006 tramite `pkexec` (PolicyKit);
non avviare l'intera app come root.

Struttura del progetto:

| Cartella | Contenuto |
| --- | --- |
| `src-tauri/`, `src/` | App desktop; `src/enhanced/` contiene tutto ciò che aggiunge GarlicTransfer Enhanced |
| `poc/` | Backend Python (protocollo Data Transfer, libreria, editor dei salvataggi) |
| `android/`, `ios/` | Port mobili |
| `build/` | Risorse di pacchettizzazione (icone, Linux, macOS, `build/windows/`) |
| `scripts/` | Controlli, strumenti di traduzione, esecutori dei test |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Test; `tests/TESTING-COMMUNITY.md` è la scheda per i tester |
| `readme/` | Questo README nelle altre 24 lingue dell'app |
| `examples/` | Esempi e modello di skin |
| `docs/` | Guida utente, architettura, formato degli skin, report |

Le tue impostazioni, le credenziali GarlicSaves, i salvataggi e i registri
(`config.ini`, `dt_downloads/`, `*.log`) sono ignorati da Git, quindi non
finiscono mai in un commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) spiega come funzionano insieme l'app
Tauri, il backend Python e gli oracoli, e come unire le nuove versioni di
GarlicTransfer.

## Sostieni il progetto

GarlicTransfer Enhanced è gratuito. Se ha salvato i tuoi progressi, puoi
sostenere le persone che lo rendono possibile:

| Chi | Cosa fa | Supporto |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves e il suo hosting | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Coda di worker volontari | [Priority Queue](https://garlicsaves.com/donate/priority) (job più veloci; nell'app: Impostazioni → Priority Queue di GarlicSaves) |

Gli stessi link sono in **Impostazioni → Sostieni il progetto**.

## Riconoscimenti

GarlicTransfer Enhanced esiste grazie a GarlicTransfer e alle persone qui sotto.
Ogni release le cita.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves e la rete di worker volontari
  ([Ko-fi](https://ko-fi.com/earthonion)). L'icona dell'app è un ridisegno
  moderno dell'aglio di GarlicSaves da
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skin, il layout CMP, l'editor dei salvataggi e
  molto altro in upstream, più
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) in Enhanced
  (Abbina / Abbina di nuovo / Dimentica, file dell'editor fuori da AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): l'app iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) fino alla versione 0.4.30 di [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) e la guida per mantenerla; ora è mantenuta da [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), usato dall'app iOS.
- **nobunaga_ita** (Discord): prova il worker locale su una PS5 con jailbreak.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Contributori upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) e tutti quelli che hanno segnalato problemi o inviato registri su Discord.
- Pull request unite in Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), il lettore dell'inventario di Wilds da
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Nomi degli oggetti di Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) di [@kvasszn](https://github.com/kvasszn).
- Editor dei salvataggi: Dark Souls I, II e III, Elden Ring e Nightreign di [@alfizari](https://github.com/alfizari) (Apache-2.0 e MIT), riscritti in `src-tauri/core/src/save_editors/`.
- Dati dei titoli PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) di [@andshrew](https://github.com/andshrew) (MIT).

## Licenza

GPL-3.0, come GarlicTransfer. Vedi [LICENSE](../LICENSE). I dati dei titoli inclusi
mantengono la propria licenza MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
