<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Lataa PS5:n tallennukset tietokoneelle ja lähetä ne takaisin, ilman jailbreakia.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | **Suomi** | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Käännös [englanninkielisestä README-tiedostosta](../README.md); eroissa englanninkielinen versio on ratkaiseva.*

GarlicTransfer Enhanced on haara earthonionin
[GarlicTransferista](https://github.com/earthonion/GarlicTransfer). Se keskustelee
PS5:n kanssa Sonyn Data Transfer -protokollan kautta: se lataa
tallennussäiliöt tietokoneelle, muokkaa niitä ja lähettää ne takaisin uusimmalla
laiteohjelmistolla toimivaan konsoliin. PPR-avaimet tulevat GarlicSavesin
vapaaehtoisilta workereilta tai omalta jailbreakatulta PS5:ltäsi.

> [!NOTE]
> **PS5:ssä on oltava uusin laiteohjelmisto.** Älä käytä tämän työkalun kanssa
> DNS:ää, joka estää Sonyn palvelimet (sama huomautus kuin GarlicTransferissa).

> [!IMPORTANT]
> Tämä on tutkimusohjelmisto. **Varmuuskopioi tallennuksesi ennen lähettämistä.**
> Lähetys voi korvata tai poistaa konsolin tallennustietoja, ja työnkulku pyytää
> sinua poistamaan alkuperäiset tallennukset ensin. Sovelluksen **Ohje**-sivu
> kertoo miksi.

> [!NOTE]
> GarlicTransfer Enhanced asentuu virallisen GarlicTransferin rinnalle.
> Ensimmäisellä käynnistyskerralla se kopioi GarlicTransfer-asetuksesi,
> tallennetut tilien nimet ja PS5-paritukset. Tallennukset menevät kansioon
> `Documents/GarlicTransferEnhanced`; Kirjasto-sivu tarjoutuu kopioimaan kansion
> `Documents/GarlicTransfer` tallennukset (alkuperäiset säilyvät). Valtuuta uusi
> asennus kerran kohdassa **Asetukset → Oracle**.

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

## Mitä Enhanced lisää

Verrattuna GarlicTransfer 0.4.38:aan. Enhancedin versiot noudattavat
GarlicTransferin numerointia ja pysyvät sen uusimman version yläpuolella, joten
ensimmäinen on **0.4.30**.

- **Tehty aloittelijoille**
  - Garlic Classic on oletusteema.
  - ”Aloitus”-tarkistuslista Konsoli-sivulla, ”Näin se toimii” -vaiheet
    Lataus- ja Lähetys-sivuilla sekä **Ohje**-sivu hakuineen (ensimmäinen
    siirto, turvallisuus, GarlicSaves, OFW ja JB, PS4-tallennukset, Account ID,
    yleiset viestit) ja **Ilmoita ongelmasta** -lomake, joka vie virheraportin
    ilman henkilötietoja.
  - Lähetys-sivun avustaja, jolla korvataan PS5:llä jo oleva tallennus (pidä
    kopio, poista se PS5:ltä, lähetä).
  - Luettava, värillinen toimintaloki: jokainen siirron vaihe selkokielellä
    (tallennuslista vastaanotettu, valmis lataamaan, tallennukset lähetetty,
    PS5 sulkee Data Transferin), selkeä lause yleisille virheille ja
    protokollarivit vain kohdassa ”Näytä tekniset tiedot”.
  - Vahvistukset sovelluksen omassa ikkunassa teeman väreissä Windowsin
    viestiruutujen sijaan.
  - Käyttöliittymä 25 kielellä.
- **Tallennukset säilyttävät päivämääränsä**: PS5:lle lähetetty tallennus näyttää
  oikean päivämääränsä eikä enää 1.1.1970, ja lataus säilyttää PS5:n päivämäärän
  tiedostossa.
- **Ulkoiset PS4-tallennukset avaimineen**: **Lisää ulkoinen tallennus…** ottaa
  tallennuksen ja sen `.bin`-tiedoston yhdessä ja lisää valitun tallennuksen
  vieressä olevan `.bin`-tiedoston itse, myös vedettäessä.
- **Paritus, joka odottaa jonoa**: **Asetukset → Paritus odottaa enintään** 5–30
  minuuttia tietokoneella, Androidilla ja iOS:llä; pitkä GarlicSaves-jono ei enää
  keskeytä sitä.
- **Lähetä yksi kerrallaan**: jokainen tallennus on oma siirtonsa, epäonnistunut
  ei pysäytä seuraavia, ja Historia ryhmittelee jonon.
- **Vertaa kirjastoon** selaamisen jälkeen (vain PS5:llä, vain tällä
  tietokoneella, molemmissa) ja **Lataa puuttuvat**; kirjaston suodattimet (PS5 /
  PS4, koko) ja lajittelu; tallennuksen tähti ja muistiinpano kirjaston listassa
  ja Historiassa.
- **Testaajatila** Ohjeessa uusia versioita testaaville (katso
  [testaajan ohje](../tests/TESTING-COMMUNITY.md)); Chromebookilla sovellus kertoo,
  ettei PS5 tavoita Linux-sovelluksia, ja ohjaa Android-sovellukseen.
- **GarlicSavesin ilmainen jono reaaliajassa**: rivi Lataus-, Lähetys- ja
  Ohje-sivuilla kertoo, onko ilmainen jono suljettu, auki vai täynnä, ja
  milloin täysi jono avautuu uudelleen; kortit muuttuvat vihreiksi, kun se
  avautuu. Kun jono on suljettu, siirrot pysähtyvät heti selkeällä viestillä
  (Priority Queue -jäsenet jatkavat). **Asetukset → Oracle → Määritä
  jailbreakattu PS5…** lähettää apuohjelman jailbreakatulle PS5:lle, testaa
  sen avaimet ja tallennuspalvelut ja vaihtaa sitten sovelluksen käyttämään
  sitä.
- **PS5:tä ei löydy?** Ohje tarkistaa viidessä vaiheessa (sama verkko kuin PS5:llä,
  palomuuri, vapaat portit, IPv6 link-local, VPN), kukin vihreänä, oranssina tai
  punaisena omine toimintoineen, sekä PS5:n sen osoitteessa; Windowsissa
  **Korjaa verkko** korjaa tavalliset syyt (Peruuta Windowsin palomuuri-ikkunassa,
  julkinen verkko, kannettavien versioiden vanhat säännöt) yhdellä
  järjestelmänvalvojan hyväksynnällä. Kun reititin hylkää koko verkon haut,
  sovellus kysyy jokaiselta verkon osoitteelta. Katso
  [docs/network-setup.md](../docs/network-setup.md).
- **Virheet, jotka kertovat mitä tehdä**: yksinkertainen otsikko ja vaiheet
  käyttöliittymän kielellä sekä Ohjeen vastaus tavallisiin virheisiin; **Koodi
  PS5:n näytöllä?** selittää Ohjeeseen kirjoitetun PS5-koodin ja linkittää
  [GarlicSavesin virhehakuun](https://garlicsaves.com/tools/error-lookup).
  Toimintaloki tallennetaan myös levylle, yksi tiedosto käynnistystä kohden, ja
  kaatumisesta ilmoitetaan seuraavalla käynnistyksellä.
- **Päivitykset asentuvat itse** (Windowsin asennusohjelma, kannettava
  Windows-exe, Linuxin AppImage / .deb, macOS): sovellus lataa uuden version, tarkistaa sen
  tarkistussumman, asentaa sen ja käynnistyy uudelleen.
- **Seuraa PS5:tä**: jokaisen siirron jälkeen ja 30 sekunnin välein
  joutokäynnillä sovellus tarkistaa, että valittu PS5 vastaa yhä, joten paritus
  toimii taas heti PS5:n uudelleenkäynnistyksen jälkeen.
- **Käynnistyy nopeammin ja vie vähemmän tilaa**: versiosta 0.6.0 alkaen
  sovellus on tehty Taurilla, Rustilla ja TypeScriptillä Electronin sijaan.
  Kannettava Windows-exe pieneni 113 megatavusta 26 megatavuun.
- **Ei enää jumittuvia lähetyksiä**: kun tallennukset on lähetetty, Data
  Transferin sulkeva PS5 päättää lähetyksen sen sijaan, että sovellus jumittuisi
  viestiin ”another transfer is already running”. Konsoli, jota sovellus
  emuloi siirron aikana, ei enää näy toisena PS5:nä.
- **Nopeammat varmuuskopiot ja lähetykset**: **Varmuuskopioi kaikki
  tallennukset** yhdellä napsautuksella, ja vedä tallennustiedosto, kansio tai
  ZIP Lähetys-sivulle jo ennen kohtaa Valmistele lähetys. Jokainen PS5:n
  lähettämä tiedostonimi säilyy (Phasmophobia, ”.txt”, ”.json”…), ei vain
  muutama tunnettu pääte. Ulkoiset tallennukset ottavat PS5- (PPSA) tai PS4-
  (CUSA) pelitunnuksen ja näyttävät tiedostonsa ja kokonsa; tallennus-ZIPin
  tiedostot saavat olla kansiossa. Paluu Lataus-sivulle lähetyksen valmistelun
  aikana pitää tallennuslistan auki.
- **Järkevä lähetyslista**: tallennukset ryhmitelty PS5-käyttäjittäin, toisen
  tilin kirjastotallennukset kyseisen tilin nimen alle, ja **Päivitä käyttäjät**
  lukee PS5:lle juuri lisätyn käyttäjän.
- **Historia** jokaisesta latauksesta ja lähetyksestä (PS5, käyttäjä,
  tallennukset, aika, epäonnistumisen syy) ja **Lataa / Lähetä nämä tallennukset
  uudelleen**.
- **Sinun PS5:si, sinun nimesi**: nimi ja väri jokaiselle PS5:lle sekä
  **GarlicSavesin tila** (odottavat työt jonossasi, verkossa olevat workerit)
  sivupalkissa, ja täysi tilastopaneeli yhden napsautuksen päässä, päivittyen 5
  sekunnin välein: ilmainen jono (odottavat työt suhteessa 500 työn rajaan,
  punaisena kun jono on täynnä tai suljettu) tai Priority Queuen kanssa omat
  priorisoidut työsi sekä kaikki GarlicSavesin luvut. Sivupalkki ja paneeli
  näyttävät saman jonon.
- **PS5-virheet selitettyinä**: kun PS5 päättää siirron virheeseen, loki ja
  ikkuna näyttävät koodin (kuten NW-102264), sen merkityksen ja mitä tehdä.
  Toiselle tilille uudelleen allekirjoitetun tallennuksen lähettäminen kysyy
  ensin vahvistuksen.
- **Asetukset toiselle tietokoneelle** (vienti ja tuonti, ei koskaan
  GarlicSaves-avainta tai parituksia), mikä tahansa **käsin lisätty Account
  ID**, pikanäppäimet ja loki hakuineen ja suodattimineen.
- **Kirjasto millä tahansa asemalla**: FAT32- tai exFAT-asemalla (USB-tikku,
  SD-kortti) oleva kirjasto toimii; tallennukset kopioidaan, jos asema ei osaa
  linkittää tiedostoja.
- **Upstreamiin lähetetyt korjaukset**
  - ”Remember PS5 pairing”: PS5:n hylkäämä paritus siirretään sivuun ja
    sovellus parittaa uudelleen sen sijaan, että jokainen käynnistys
    epäonnistuisi virheeseen ”download backend exited with status 1”
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), mukana GarlicTransfer 0.4.23:ssa).
  - Lähetys ei enää epäonnistu virheeseen ”save manifest for entry … contains
    no files”, kun PS5 on numeroinut tallennuksensa uudelleen latauksesi jälkeen
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), lähde [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS-versioissa on oma Python, ja asennuksen valtuutus toimii, vaikka selain
    ei aukeaisi ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSavesin Priority Queue asetuksissa**: näe, onko tililläsi prioriteetti,
  tilaus, jäljellä olevat päivät, päättymispäivä ja uusiminen, ja ota se käyttöön,
  uusi, hallitse tai peru se sovelluksen ikkunassa iPhone-sovelluksen
  tukijakortin tapaan.
- **Selkeät avainoraakkelin virheet**: kun GarlicWorker jailbreakatulla PS5:llä
  ei lähetä avaimia (”0/40 bytes”), sovellus nimeää avainoraakkelin ja neuvoo
  tarkistamaan sen tai ottamaan **Käytä etäoraakkelia** taas käyttöön; Asetukset
  → Oracle kertoo, mistä avaimet tulevat, kun se on pois päältä.
- **Android**: yksi allekirjoitusavain kaikille versioille (päivitykset asentuvat
  päälle versiosta 0.5.0 alkaen), oma sovellustunnus upstreamin rinnalla,
  **Varmuuskopioi kaikki** ZIP-tiedostoon ja takaisin, lataukset jatkuvat näytön
  ollessa pois päältä ja 1,4 Mt:n APK.
- **Android**: virtapainikkeen vaihe toimii PS5:n laiteohjelmistossa 14.40 ja
  uudemmissa, ja istuntolokin **Tekniset tiedot** (ja **Kopioi loki**) näyttävät,
  missä siirto pysähtyy.
- **Android aloittelijoille**: **Ohje**-sivu selittää jokaisen vaiheen merkityin
  kuvakaappauksin; rootatulla puhelimella **Myönnä root** avaa Magiskin,
  KernelSU:n tai APatchin pyynnön, jota lähetys tarvitsee; PS5:t löytyvät jopa
  Android-virtuaalikoneesta (muistetut PS5:t, sitten verkon jokainen osoite).
- **Lähetys IPv4:n kautta** laitteistotunnuksen 3 PS5:lle, jonka verkkosovittimessa
  ei ole IPv6:ta ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Vakaammat GarlicSaves-työt**: kiireinen tai hetkellisesti tavoittamaton
  palvelin ei enää päätä Data Transfer -istuntoa. Pyynnöt yritetään uudelleen
  aikarajan kanssa, ja HTML-virhesivut lyhennetään yhdeksi luettavaksi riviksi.
- **Toimii virallisen sovelluksen rinnalla** omalla datakansiolla,
  asennusohjelmilla ja päivityskanavalla; tuo asetuksesi kerran eikä koskaan
  tarjoa upstream-versiota ”päivityksenä”.
- **Tukikortti asetuksissa** projektin takana olevien ihmisten Ko-fi-sivuineen.
- **Diagnostiikka**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) vertaa saman
  tallennuksen kahta latausta, nyt nykyisellä rakenteella `Saves/` +
  `Transfer-Metadata/`.
- **Natiivi iOS-versio** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) ja Android-versio
  työpöytäsovelluksen rinnalla.
- **Kehittäjille**: `npm run verify` (syntaksin tarkistus, ESLint, rendererin
  jaettujen globaalien tarkistus, Node-, Python- ja natiivi-worker-testit),
  [arkkitehtuuriopas](../docs/ARCHITECTURE.md) ja [muutosloki](../CHANGELOG.md).

## Ominaisuudet

- Etsi PS5-konsolit verkosta tai syötä IP-osoite käsin.
- Pariuta PS5 kerran ja selaa sen tallennuksia aloitusnäytöltä.
- Lataa yksi tai monta tallennusta; pidä istunto auki lisää varten.
- Lähetä useita tallennuksia kerralla valitsemallesi käyttäjälle.
- Paikallinen kirjasto hakuineen, tuonteineen, vienteineen ja salauksesta
  purettuna ZIP-vientinä.
- Tallennuseditori: pura salaus, muokkaa tiedostoja, salaa, allekirjoita
  uudelleen toiselle tilille, ReRegion.
- **Pilvivarmuuskopiot** (PC, Android, iOS): GarlicSavesin Priority Queue -jäsenet saavat 25 Gt
  tilaa salatuille tallennuksille verkossa ilman PlayStation Plussaa.
  Tiedostot menevät GarlicSavesiin, eivät koskaan Sonylle.
- **Tallennusten valinta**: Lataus-sivulla ”Valitse tallennukset…” näyttää pelin
  tallennukset ja lataa vain haluamasi. **Animoidut ohjeet** näyttävät, mitä
  PS5:llä tehdään, ja yläreunan **edistymispalkki** (myös Androidilla ja
  iOS:llä) seuraa jokaista vaihetta.
- **Save Editor** -sivu: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4- ja PS5-tallennukset).
  Ominaisuudet, kaikki esineet 3D-kuvineen, varasto, pomot, taidot ja
  pikamuutokset: jumalatila, loputtomat ammukset, trofeen vaatimukset.
  Jokainen muutos näkyy luettelossa ja sen voi kumota ennen kirjoittamista.
  Perustuu [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM)n ja
  [@alfizari](https://github.com/alfizari)n editoreihin; muut ovat omiamme,
  katso [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: autotallin autot 3D:nä (lisää, osat, maalipinta,
    rekisterikilpi) ja muiden hahmojen ulkonäkö. **God of War**: riimut,
    joiden arvoja voi muokata. **Bloodborne**: verikivet, Gem Forge, maljat.
  - **GTA V**: raha, aseet, vaatteet, 809 ajoneuvoa (myös GTA Onlinen)
    maaleineen ja osineen, tehtävät, Strangers and Freaks, Director Mode.
  - Kirjaston tallennukset on ryhmitelty tilin ja paikan mukaan, ja mukana on
    PS5-käyttäjän nimi.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Tämä on muokattu versio, ei virallinen: alkuperäinen tekijä ei tee, tarkista eikä tue sitä.
- **Ohjattu tallennus** -sivu: korvaa PS5-tallennus yhteisön tallennuksella
  (GarlicSavesin Save DB) tai omallasi, kun alkuperäisestä on ensin tehty
  varmuuskopio. Paikallisella workerilla (jailbreakattu PS5) kaikki pysyy
  verkossasi ilman GarlicSaves-tiliä; vain yhteisön tallennusten haku ottaa
  yhteyttä GarlicSavesiin, ja vasta kun pyydät sitä.
- Teemat (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) ja
  yhteisön lisäosat, katso [SKINS.md](../docs/SKINS.md).
- Käyttöliittymä 25 kielellä: English, Čeština, Dansk, Deutsch, Ελληνικά,
  Español, Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어,
  Norsk bokmål, Nederlands, Polski, Português (Brasil ja Portugal), Română,
  Русский, Svenska, Türkçe, Українська, 简体中文 ja 繁體中文.
- PS4/PS5-pelien nimet ilman verkkoyhteyttä
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles)-datan
  ansiosta.
- Monster Hunter Wilds: vain luku -lista jokaisen metsästäjän Item Boxin,
  laukkujen ja varustusten esineistä, kun avaat `data001Slot.bin`-tiedoston
  tallennuseditorissa ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  ilman Ollama-avustajaa).

## Lataa

Hae uusin versio [julkaisusivulta](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Järjestelmä | Tiedosto |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (asennusohjelma) tai `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (ei asennusta, aja mistä tahansa kansiosta; version ensimmäinen käynnistys purkaa sen kerran, myöhemmät käynnistyvät heti) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (lähetys vaatii rootin) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ad hoc -allekirjoitettu: asenna SideStorella, AltStorella, Sideloadlyllä tai iloaderilla) |

iOS-sovellus käännetään kansiosta [`ios/`](../ios/README.md). Sen aloitti [@jxzvyy](https://github.com/jxzvyy) (aiemmin jxz4y), joka lopetti sen kehittämisen joulukuussa 2026: sitä ylläpidetään täällä versiosta 0.6.4 alkaen ([ylläpitäjän opas](../ios/MAINTAINER_GUIDE.md)). Sillä on sama versionumero kuin muilla sovelluksilla, ja se hakee päivitykset tämän repositorion julkaisuista. Angel Garlic ja Enhanced Garlic ovat valittavissa vaihtoehtoisiksi kuvakkeiksi.

> **Onko käytössäsi 0.6.3 tai vanhempi?** Asenna 0.6.4 kerran sen päälle: sovellus etsi päivityksiä repositoriosta, jota ei enää ole. Tallennukset ja asetukset säilyvät.

Saadaksesi päivitykset iPhoneen avaa iPhonella jokin näistä painikkeista ja lisää
lähde allekirjoitussovellukseesi:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Lähteen URL käsin kopioitavaksi</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Jos jxz4y:n vanha lähde on yhä allekirjoitussovelluksessasi, poista se: se ei enää vastaa, ja allekirjoitussovellus voi hylätä toisen lähteen samalle sovellukselle.
- AltStore PAL ei ole tuettu; käytä AltStore Classicia tai SideStorea.
- Sideloadly ja iloader asentavat sen sijaan julkaisun IPA-tiedoston (ilman
  lähdettä).

</details>

Windowsin asennusohjelma, kannettava exe ja AppImage / `.deb` / macOS päivittyvät itse
käynnistyksen yhteydessä näkyvästä kehotteesta tai Asetusten alareunan kohdasta
**Tarkista päivitykset**.

Tarvitset PS5:n ja tietokoneen samassa lähiverkossa sekä joko GarlicSaves-tilin
tai jailbreakatun PS5:n paikallista oraakkelia varten.

> **GarlicSaves**: Ilmaiseen jonoon mahtuu enintään 500 odottavaa työtä,
> yhteisesti kaikille. Kun se täyttyy, se sulkeutuu hetkeksi ja avautuu taas
> itsestään. Etuoikeutetut työt käyttävät erillistä jonoa. Pariliitos ja siirrot
> käyttävät PPR-avaimia: toistaiseksi 15 on ilmaisia 12 tunnin välein.
> GarlicSavesin Account-sivu näyttää, mitä on jäljellä. Pilvi kuuluu uusiutuvaan
> kuukausitilaukseen sekä 65 päivän, 4 kuukauden ja 1 vuoden tilauksiin.
> [Priority Queue](https://garlicsaves.com/donate/priority).

## Pika-aloitus

Konsoli-sivun **Aloitus**-tarkistuslista opastaa nämä vaiheet ja muuttaa
jokaisen vihreäksi, kun se on tehty:

1. Valitse **Asetukset → Oracle** ja napsauta **Valtuuta tämä asennus**; hyväksy
   se [GarlicSaves](https://garlicsaves.com/register)-tililläsi.
2. Napsauta **Konsoli**-sivulla **Etsi PlayStationit**, valitse konsolisi ja
   pariuta se.
3. Käytä **Lataa**-toimintoa tallennusten kopioimiseen tietokoneelle ja
   **Lähetä**-toimintoa niiden lähettämiseen takaisin. Korvataksesi PS5:llä jo
   olevan tallennuksen käytä Lähetys-sivun kohtaa **Korvaa PS5:lläni jo oleva
   tallennus**.

**Androidilla** napauta ylhäällä olevaa **?**-kuvaketta (tai Löydä-sivun
**Uusi täällä? Näin se toimii**): Ohje-sivu käy jokaisen vaiheen läpi merkityin
kuvakaappauksin. Lataaminen toimii ilman rootia; lähettäminen vaatii rootin, ja
Lähetys-sivun **Myönnä root** avaa root-pyynnön (Magisk, KernelSU tai APatch).
Android-virtuaalikoneessa kirjoita PS5:n IP-osoite, jos haku ei löydä mitään.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Käyttöopas](../docs/USER-GUIDE.md) kattaa jokaisen vaiheen, Account ID:n ja
paritusasetukset, lähetykset, paikallisen kirjaston ja vianmäärityksen.

<details>
<summary><b>Toimintaloki</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSavesin ilmainen jono reaaliajassa</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Asetukset: GarlicSavesin Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Asetukset → Oracle: määritä jailbreakattu PS5</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves-tilastot (5 sekunnin välein)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Asetukset: tue projektia</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Käännä lähdekoodista

Vaatimukset: Rust, Node.js 22+ (suositus 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Komento | Tarkoitus |
| --- | --- |
| `npm run verify` | Kaikki alla oleva, kuten CI:ssä. |
| `npm run lint` | ESLint ja rendererin jaettujen globaalien tarkistus. |
| `npm test` | Node-, PowerShell- (jos asennettu), Python- ja natiivi-worker-testit. |
| `npm run preview` | Käyttöliittymä selaimessa osoitteessa http://127.0.0.1:4173/ simuloiduilla konsoleilla ja tallennuksilla (`?language=fi`, `&page=settings`, `&skin=cmp`; toinen portti: `npm run preview -- 4174`). Ei koskaan yhdistä PS5:een eikä kirjoita tiedostoa `config.ini`. |
| `npm run dist` / `dist:portable` | Asennusohjelmat (katso [build/windows/build.bat](../build/windows/build.bat) mukana tulevaa Windows-Pythonia varten). |

Linuxissa lähetykset avaavat portit 1004–1006 `pkexec`-komennolla (PolicyKit);
älä aja koko sovellusta rootina.

Projektin rakenne:

| Kansio | Sisältö |
| --- | --- |
| `src-tauri/`, `src/` | Työpöytäsovellus; `src/enhanced/` sisältää kaiken, mitä GarlicTransfer Enhanced lisää |
| `poc/` | Python-taustajärjestelmä (Data Transfer -protokolla, kirjasto, tallennuseditori) |
| `android/`, `ios/` | Mobiiliversiot |
| `build/` | Paketointiresurssit (kuvakkeet, Linux, macOS, `build/windows/`) |
| `scripts/` | Tarkistukset, käännöstyökalut, testien ajajat |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Testit; `tests/TESTING-COMMUNITY.md` on testaajien ohje |
| `readme/` | Tämä README sovelluksen 24 muulla kielellä |
| `examples/` | Teemaesimerkit ja -pohja |
| `docs/` | Käyttöopas, arkkitehtuuri, teemamuoto, raportit |

Git ohittaa asetuksesi, GarlicSaves-tunnuksesi, tallennuksesi ja lokisi
(`config.ini`, `dt_downloads/`, `*.log`), joten ne eivät koskaan päädy
committiin.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) selittää, miten Tauri-sovellus,
Python-taustajärjestelmä ja oraakkelit sopivat yhteen ja miten GarlicTransferin
uudet versiot yhdistetään.

## Tue projektia

GarlicTransfer Enhanced on ilmainen. Jos se pelasti edistymisesi, voit tukea
ihmisiä, jotka tekevät sen mahdolliseksi:

| Kuka | Mitä he tekevät | Tuki |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves ja sen ylläpito | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Vapaaehtoisten workerien jono | [Priority Queue](https://garlicsaves.com/donate/priority) (nopeammat työt; sovelluksessa: Asetukset → GarlicSavesin Priority Queue) |

Samat linkit löytyvät kohdasta **Asetukset → Tue projektia**.

## Kiitokset

GarlicTransfer Enhanced on olemassa GarlicTransferin ja alla mainittujen
ihmisten ansiosta. Jokainen julkaisu mainitsee heidät myös.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves ja vapaaehtoisten workerien verkko
  ([Ko-fi](https://ko-fi.com/earthonion)). Sovelluksen kuvake on modernisoitu
  uudelleenpiirros GarlicSavesin valkosipulista projektista
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): teemat, CMP-asettelu, tallennuseditori ja paljon muuta
  upstreamissa sekä [#71](https://github.com/earthonion/GarlicTransfer/pull/71)
  Enhancedissa (Pariuta / Pariuta uudelleen / Unohda, editorin tiedostot pois
  AppDatasta).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): iOS-sovellus ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) versioon 0.4.30 asti ([jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS)) ja opas sen ylläpitoon; nyt sitä ylläpitää [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), jota iOS-sovellus käyttää.
- **nobunaga_ita** (Discord): testaa paikallista workeria jailbreakatulla PS5:llä.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstreamin avustajat: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) sekä kaikki, jotka ilmoittivat ongelmista tai lähettivät lokeja Discordissa.
- Enhancediin yhdistetyt pull requestit: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), Wildsin inventaarion lukija pull requestista
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Monster Hunter Wildsin esineiden nimet: [@kvasszn](https://github.com/kvasszn):n [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor).
- Tallennuseditorit: Dark Souls I, II ja III, Elden Ring ja Nightreign, tekijä [@alfizari](https://github.com/alfizari) (Apache-2.0 ja MIT), kirjoitettu uudelleen kansioon `src-tauri/core/src/save_editors/`.
- PS4/PS5-nimiketiedot: [@andshrew](https://github.com/andshrew):n [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) (MIT).

## Lisenssi

GPL-3.0, kuten GarlicTransfer. Katso [LICENSE](../LICENSE). Mukana tulevilla
nimiketiedoilla on oma MIT-lisenssinsä
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
