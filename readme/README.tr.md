<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**PS5 kayıtlarınızı jailbreak olmadan bilgisayarınıza indirin ve geri yükleyin.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | **Türkçe** | [Українська](README.uk.md)

</div>

*[İngilizce README](../README.md) dosyasının çevirisidir; farklılık olursa İngilizce sürüm geçerlidir.*

GarlicTransfer Enhanced, earthonion'ın [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
projesinin bir çatalıdır. Sony'nin Data Transfer protokolüyle PS5 ile konuşarak
kayıt kapsayıcılarını bilgisayara indirir, düzenlemenizi sağlar ve en güncel
yazılımdaki bir konsola geri gönderir. PPR anahtarları GarlicSaves'in gönüllü
worker'larından ya da kendi jailbreak'li PS5'inizden gelir.

> [!NOTE]
> **PS5'in en güncel sistem yazılımında olması gerekir.** Bu araçla Sony'nin
> sunucularını engelleyen bir DNS kullanmayın (GarlicTransfer'deki notun aynısı).

> [!IMPORTANT]
> Bu bir araştırma yazılımıdır. **Yüklemeden önce kayıtlarınızı yedekleyin.** Bir
> yükleme konsoldaki kayıt verilerinin üzerine yazabilir veya onları silebilir ve
> işlem sizden önce orijinal kayıtları silmenizi ister. Uygulamadaki **Yardım**
> sayfası nedenini açıklar.

> [!NOTE]
> GarlicTransfer Enhanced, resmi GarlicTransfer'in yanına kurulur. İlk açılışta
> GarlicTransfer ayarlarınızı, kayıtlı hesap adlarını ve PS5 eşleştirmelerini
> kopyalar. Kayıtlar `Documents/GarlicTransferEnhanced` klasörüne gider; Kitaplık
> sayfası `Documents/GarlicTransfer` içindeki kayıtları kopyalamayı önerir
> (orijinaller korunur). Yeni kurulumu bir kez **Ayarlar → Oracle** bölümünden
> yetkilendirin.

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

## Enhanced'in ekledikleri

GarlicTransfer 0.4.38 ile karşılaştırıldığında. Enhanced sürümleri GarlicTransfer'in
numaralandırmasını izler ve onun en son sürümünün üzerinde kalır; bu yüzden ilk
sürüm **0.4.30**'dur.

- **Yeni başlayanlar için**
  - Varsayılan tema Garlic Classic'tir.
  - Konsol sayfasında "Başlarken" kontrol listesi, İndirme ve Yükleme
    sayfalarında "Nasıl çalışır" adımları, arama özellikli bir **Yardım** sayfası
    (ilk aktarım, güvenlik, GarlicSaves, OFW ve JB, PS4 kayıtları, Account ID, sık
    görülen mesajlar) ve kişisel bilgi içermeyen bir hata raporu dışa aktaran
    **Sorun bildir** formu.
  - Yükleme sayfasında, PS5'te zaten bulunan bir kaydı değiştirmek için bir
    yardımcı (bir kopya sakla, PS5'te sil, yükle).
  - Okunaklı, renkli bir etkinlik günlüğü: aktarımın her adımı sade sözcüklerle
    (kayıt listesi alındı, indirmeye hazır, kayıtlar gönderildi, PS5 Data
    Transfer'i kapatıyor), sık görülen hatalar için açık bir cümle, protokol
    satırları yalnızca "Teknik ayrıntıları göster" ile.
  - Windows mesaj kutuları yerine temanın renklerinde, uygulamanın kendi onay
    penceresi.
  - 25 dilde arayüz.
- **Kayıtlar tarihlerini korur**: PS5'e gönderilen bir kayıt artık 01.01.1970
  değil gerçek tarihini gösterir ve bir indirme dosyada PS5'teki tarihi korur.
- **Anahtarıyla birlikte harici PS4 kayıtları**: **Harici kayıt ekle…** kaydı ve
  `.bin` dosyasını birlikte alır, seçilen kaydın yanındaki `.bin` dosyasını
  kendiliğinden ekler; sürükleyip bıraktığınızda da.
- **Kuyruğu bekleyen eşleştirme**: **Ayarlar → Eşleştirme en fazla şu kadar
  bekler** 5 ile 30 dakika arası, bilgisayar, Android ve iOS'ta; uzun bir
  GarlicSaves kuyruğu artık onu kesmez.
- **Tek tek gönder**: her kayıt ayrı bir aktarımdır, başarısız olan sonrakileri
  durdurmaz ve Geçmiş kuyruğu gruplar.
- Göz atmadan sonra **Kitaplıkla karşılaştır** (yalnızca PS5'te, yalnızca bu
  bilgisayarda, ikisinde de) ve **Eksik olanları indir**; Kitaplık filtreleri
  (PS5 / PS4, boyut) ve sıralama; bir kaydın yıldızı ve notu Kitaplık listesinde
  ve Geçmiş'te.
- Yeni sürümleri test edenler için Yardım'da **Test kullanıcısı modu**
  ([test sayfasına](../tests/TESTING-COMMUNITY.md) bakın); bir Chromebook'ta
  uygulama, PS5'in Linux uygulamalarına ulaşamadığını açıklar ve Android
  uygulamasına bağlantı verir.
- **GarlicSaves ücretsiz kuyruğu canlı**: İndirme, Yükleme ve Yardım
  sayfalarındaki bir satır, ücretsiz kuyruğun kapalı, açık ya da dolu olduğunu
  ve dolu bir kuyruğun ne zaman yeniden açılacağını söyler; yeniden
  açıldığında kartlar yeşile döner. Kapalıyken aktarımlar açık bir mesajla
  hemen durur (Priority Queue üyeleri devam eder). **Ayarlar → Oracle →
  Jailbreak'li bir PS5 kur…** yardımcıyı jailbreak'li bir PS5'e gönderir,
  anahtarlarını ve kayıt hizmetlerini test eder, sonra uygulamayı ona geçirir.
- **PS5 bulunamıyor mu?** Yardım beş adımda kontrol eder (PS5 ile aynı ağ,
  güvenlik duvarı, boş bağlantı noktaları, IPv6 link-local, VPN); her biri
  kendi işlemiyle yeşil, turuncu veya kırmızıdır; ayrıca PS5'i adresinde
  denetler. Windows'ta **Ağı onar**, olağan nedenleri (Windows Güvenlik Duvarı
  penceresinde İptal, Ortak ağ, taşınabilir sürümlerin eski kuralları) tek bir
  yönetici onayıyla düzeltir. Yönlendirici ağ genelindeki aramaları düşürdüğünde
  uygulama ağdaki her adrese tek tek sorar. Bkz.
  [docs/network-setup.md](../docs/network-setup.md).
- **Ne yapılacağını söyleyen hatalar**: arayüz dilinde sade bir başlık ve adımlar,
  sık görülen hatalar için bir Yardım yanıtı; **PS5 ekranında bir kod mu var?**
  Yardım'a yazılan bir PS5 kodunu açıklar ve
  [GarlicSaves hata arama](https://garlicsaves.com/tools/error-lookup) sayfasına
  bağlantı verir. Etkinlik günlüğü diske de kaydedilir, her açılış için bir dosya;
  bir çökme bir sonraki açılışta bildirilir.
- **Güncellemeler kendiliğinden kurulur** (Windows kurulumu, Windows taşınabilir
  exe, Linux AppImage / .deb, macOS): uygulama yeni sürümü indirir, sağlama toplamını denetler,
  kurar ve yeniden başlar.
- **PS5'i izler**: her aktarımdan sonra ve boştayken 30 saniyede bir, uygulama
  seçilen PS5'in hâlâ yanıt verip vermediğini denetler; böylece PS5 yeniden
  başladıktan hemen sonra eşleştirme yine çalışır.
- **Daha hızlı açılır, daha az yer kaplar**: 0.6.0'dan beri uygulama Electron
  yerine Tauri, Rust ve TypeScript ile yapılıyor. Taşınabilir Windows exe 113
  MB'tan 26 MB'a indi.
- **Takılan yüklemelere son**: kayıtlar gönderildikten sonra Data Transfer'i
  kapatan bir PS5, uygulamayı "another transfer is already running" ile
  kilitlemek yerine yüklemeyi bitirir. Uygulamanın aktarım sırasında taklit ettiği
  konsol artık ikinci bir PS5 olarak görünmez.
- **Daha hızlı yedekleme ve gönderme**: tek tıkla **Tüm kayıtları yedekle** ve bir
  kayıt dosyasını, klasörü ya da ZIP'i Yükleme sayfasına bırakın, hatta Yüklemeyi
  hazırla'dan önce bile. PS5'in gönderdiği her dosya adı korunur (Phasmophobia,
  ".txt", ".json"…), yalnızca bilinen birkaç uzantı değil. Harici kayıtlar bir PS5
  (PPSA) veya PS4 (CUSA) oyun kimliği alır ve dosyalarını ile boyutunu gösterir;
  bir kayıt ZIP'i dosyalarını bir klasörde tutabilir. Bir yükleme hazırlanırken
  İndirme'ye dönmek kayıt listesini açık tutar.
- **Mantıklı bir yükleme listesi**: kayıtlar PS5 kullanıcısına göre gruplanır,
  başka bir hesabın Kitaplık kayıtları o hesabın adı altında durur ve
  **Kullanıcıları yenile** PS5'e yeni eklenen bir kullanıcıyı okur.
- Her indirme ve yüklemenin **Geçmişi** (PS5, kullanıcı, kayıtlar, saat, hata
  nedeni) ve **Bu kayıtları yeniden indir / gönder**.
- **Sizin PS5'iniz, sizin adlarınız**: her PS5 için bir ad ve renk, kenar
  çubuğunda **GarlicSaves durumu** (kuyruğunuzda bekleyen işler, çevrimiçi
  worker'lar) ve bir tık uzaklıkta, 5 saniyede bir yenilenen tam bir istatistik
  paneli: ücretsiz kuyruk (500 iş sınırına karşı bekleyen işler, dolu veya kapalı
  olduğunda kırmızı) ya da Priority Queue ile öncelikli işleriniz, artı tüm
  GarlicSaves rakamları. Kenar çubuğu ve panel aynı kuyruğu gösterir.
- **Açıklanan PS5 hataları**: PS5 bir aktarımı hatayla bitirdiğinde günlük ve bir
  pencere kodu (NW-102264 gibi), ne anlama geldiğini ve ne yapılacağını gösterir.
  Başka bir hesap için yeniden imzalanmış bir kaydın yüklenmesi önce onay ister.
- **Ayarları başka bir bilgisayara taşıma** (dışa ve içe aktarma, asla GarlicSaves
  anahtarı veya eşleştirmeler değil), **elle eklenen** herhangi bir **Account
  ID**, klavye kısayolları ve arama ile filtreli bir günlük.
- **Her sürücüde Kitaplık**: FAT32 veya exFAT bir sürücüdeki (USB bellek, SD kart)
  Kitaplık çalışır; sürücünün dosya bağlayamadığı yerlerde kayıtlar kopyalanır.
- **Upstream'e gönderilen düzeltmeler**
  - "Remember PS5 pairing": PS5'in reddettiği bir eşleştirme bir kenara konur ve
    uygulama her açılışta "download backend exited with status 1" ile başarısız
    olmak yerine yeniden eşleşir
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), GarlicTransfer 0.4.23'te).
  - PS5 indirmenizden sonra kayıtlarını yeniden numaralandırdığında yükleme artık
    "save manifest for entry … contains no files" ile başarısız olmaz
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), [#65](https://github.com/earthonion/GarlicTransfer/pull/65) üzerinden).
  - macOS derlemeleri kendi Python'unu içerir ve tarayıcı açılamasa da bir
    kurulumu yetkilendirmek çalışır
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Ayarlarda GarlicSaves Priority Queue**: hesabınızın önceliği olup olmadığını,
  planı, kalan günleri, bitiş tarihini ve yenilemeyi görün; iPhone uygulamasının
  destekçi kartı gibi, uygulamanın bir penceresinde alın, yenileyin, yönetin veya
  iptal edin.
- **Anlaşılır anahtar oracle'ı hataları**: jailbreak'li bir PS5'teki GarlicWorker
  hiç anahtar göndermediğinde ("0/40 bytes"), uygulama anahtar oracle'ını adıyla
  belirtir ve onu denetlemenizi ya da **Uzak oracle kullan** seçeneğini yeniden
  açmanızı söyler; kapalıyken Ayarlar → Oracle anahtarların nereden geldiğini
  söyler.
- **Android**: tüm sürümler için tek bir imzalama anahtarı (0.5.0'dan itibaren
  güncellemeler üzerine kurulur), upstream'inkinin yanında kendi uygulama kimliği,
  bir ZIP'e **Her şeyi yedekle** ve geri yükleme, ekran kapalıyken devam eden
  indirmeler ve 1,4 MB'lık bir APK.
- **Android**: güç düğmesi adımı PS5 sistem yazılımı 14.40 ve sonrasında çalışır;
  oturum günlüğündeki **Teknik ayrıntılar** (**Günlüğü kopyala** ile) bir
  aktarımın nerede durduğunu gösterir.
- **Yeni başlayanlar için Android**: bir **Yardım** sayfası her adımı işaretli ekran
  görüntüleriyle açıklar; root'lu bir telefonda **Root izni ver**, yüklemenin
  gerektirdiği Magisk, KernelSU veya APatch isteğini açar; PS5'ler bir Android
  sanal makinesinden bile bulunur (hatırlanan PS5'ler, sonra ağdaki her adres).
- Ağ bağdaştırıcısında IPv6 olmayan, donanım kimliği 3 olan bir PS5'e **IPv4
  üzerinden yükleme** ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Daha kararlı GarlicSaves işleri**: meşgul veya kısa süre ulaşılamayan bir
  sunucu artık Data Transfer oturumunu bitirmez. İstekler zaman sınırıyla yeniden
  denenir ve HTML hata sayfaları okunabilir tek bir satıra indirilir.
- **Resmi uygulamanın yanında çalışır**: kendi veri klasörü, kurulum dosyaları ve
  güncelleme kanalı vardır; ayarlarınızı bir kez içe aktarır ve asla bir upstream
  sürümünü "güncelleme" olarak önermez.
- Projenin arkasındaki kişilerin Ko-fi sayfalarıyla **Ayarlarda destek kartı**.
- **Tanılama**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) aynı kaydın iki indirmesini
  karşılaştırır, artık güncel `Saves/` + `Transfer-Metadata/` yapısıyla.
- Masaüstü uygulamasının yanında **yerel iOS sürümü** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) ve Android
  sürümü.
- **Geliştiriciler için**: `npm run verify` (sözdizimi denetimi, ESLint,
  oluşturucunun paylaşılan genel değişkenlerinin denetimi, Node, Python ve yerel
  worker testleri), bir [mimari kılavuzu](../docs/ARCHITECTURE.md) ve bir
  [değişiklik günlüğü](../CHANGELOG.md).

## Özellikler

- Ağınızdaki PS5 konsollarını bulma veya bir IP adresini elle girme.
- Bir PS5'i bir kez eşleştirip ardından kayıtlarına ana ekrandan göz atma.
- Bir veya birçok kaydı indirme; oturumu daha fazlası için açık tutma.
- Seçtiğiniz kullanıcıya aynı anda birkaç kayıt yükleme.
- Arama, içe aktarma, dışa aktarma ve şifresi çözülmüş ZIP dışa aktarma özellikli
  yerel kitaplık.
- Kayıt düzenleyici: şifre çözme, dosyaları düzenleme, şifreleme, başka bir hesap
  için yeniden imzalama, ReRegion.
- **Bulut yedekleri** (PC, Android, iOS): GarlicSaves Priority Queue üyeleri, PlayStation Plus
  olmadan şifreli kayıtlarını çevrimiçi saklamak için 25 GB alır. Dosyalar
  GarlicSaves’e gider, asla Sony’ye gitmez.
- **Kayıtları seçme**: İndirme sayfasındaki “Kayıtları seç…” bir oyunun
  kayıtlarını gösterir ve yalnızca istediklerini indirir. **Animasyonlu
  kılavuzlar** PS5’te ne yapılacağını gösterir; üstteki **ilerleme çubuğu**
  (Android ve iOS’ta da) her adımı izler.
- **Save Editor** sayfası: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4 ve PS5 kayıtları).
  Özellikler, 3D resimleriyle tüm eşyalar, depo sandığı, boss'lar, yetenekler
  ve hızlı değişiklikler: tanrı modu, sınırsız mermi, bir kupanın istedikleri.
  Her değişiklik listelenir ve yazılmadan önce geri alınabilir.
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) ve
  [@alfizari](https://github.com/alfizari) editörlerine dayanır; diğerleri
  bize aittir, bkz.
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: garajdaki arabalar 3D (ekleme, parçalar, boya, plaka) ve başka
    karakterlerin görünümü. **God of War**: değerleri düzenlenebilen rünler.
    **Bloodborne**: kan taşları, Gem Forge, kadehler.
  - **GTA V**: para, silahlar, kıyafetler, boya ve parçalarıyla 809 araç (GTA
    Online araçları da), görevler, Strangers and Freaks, Yönetmen Modu.
  - Kitaplık'taki kayıtlar, PS5 kullanıcısının adıyla birlikte hesaba ve
    yuvaya göre sıralanır.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Bu, resmî sürüm değil, değiştirilmiş bir sürümdür: yazarı onu yapmaz, denetlemez ve desteklemez.
- **Rehberli kayıt** sayfası: bir PS5 kaydını topluluktan bir kayıtla
  (GarlicSaves Save DB) veya kendi kaydınla değiştir; önce orijinalin yedeği
  alınır. Yerel bir worker ile (jailbreak yapılmış PS5) her şey ağında kalır,
  GarlicSaves hesabı gerekmez; GarlicSaves'e yalnızca topluluk kayıtlarını
  aradığında bağlanılır.
- Temalar (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) ve
  topluluk eklentileri, bkz. [SKINS.md](../docs/SKINS.md).
- 25 dilde arayüz: English, Čeština, Dansk, Deutsch, Ελληνικά, Español, Suomi,
  Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk bokmål,
  Nederlands, Polski, Português (Brasil ve Portugal), Română, Русский, Svenska,
  Türkçe, Українська, 简体中文 ve 繁體中文.
- [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) sayesinde
  çevrimdışı PS4/PS5 oyun adları.
- Monster Hunter Wilds: kayıt düzenleyicide `data001Slot.bin` açıldığında her
  avcının eşya kutusundaki, çantalarındaki ve teçhizat setlerindeki eşyaların salt
  okunur listesi ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  Ollama yardımcısı olmadan).

## İndir

En son sürümü [sürümler sayfasından](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest) alın:

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Sistem | Dosya |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (kurulum) veya `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (kurulumsuz, herhangi bir klasörden çalıştırın; bir sürümün ilk açılışı onu bir kez açar, sonraki açılışlar anında olur) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (yükleme root gerektirir) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ad hoc imzalı: SideStore, AltStore, Sideloadly veya iloader ile kurun) |

iOS uygulaması [`ios/`](../ios/README.md) klasöründen derlenir. Uygulamayı [@jxzvyy](https://github.com/jxzvyy) (eski adıyla jxz4y) başlattı ve Aralık 2026'da çalışmayı bıraktı: 0.6.4 sürümünden beri burada sürdürülüyor ([bakım kılavuzu](../ios/MAINTAINER_GUIDE.md)). Sürüm numarası diğer uygulamalarla aynıdır ve güncellemelerini bu deponun sürümlerinde bulur. Angel Garlic ve Enhanced Garlic alternatif simge olarak seçilebilir.

> **0.6.3 veya daha eski bir sürüm mü kullanıyorsunuz?** Üzerine bir kez 0.6.4'ü kurun: uygulama güncellemeleri artık var olmayan bir depoda arıyordu. Kayıtlarınız ve ayarlarınız kalır.

Güncellemeleri iPhone'da almak için iPhone'da bu düğmelerden birini açın ve
kaynağı imzalama uygulamanıza ekleyin:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Elle kopyalanacak kaynak URL'si</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- jxz4y'nin eski kaynağı imzalama uygulamanızda hâlâ duruyorsa kaldırın: artık yanıt vermiyor ve bir imzalama uygulaması aynı uygulama için ikinci bir kaynağı reddedebilir.
- AltStore PAL desteklenmez; AltStore Classic veya SideStore kullanın.
- Sideloadly ve iloader bunun yerine IPA'yı sürümden doğrudan kurar (kaynaksız).

</details>

Windows kurulumu, taşınabilir exe ve AppImage / `.deb` / macOS, açılışta gösterilen istemden veya
Ayarlar'ın en altındaki **Güncellemeleri denetle** ile kendini günceller.

Aynı yerel ağda bir PS5 ve bir bilgisayar ile bir GarlicSaves hesabına ya da
yerel oracle için jailbreak'li bir PS5'e ihtiyacınız var.

> **GarlicSaves**: Ücretsiz sıra, herkesin paylaştığı en fazla 500 bekleyen iş
> alır. Dolunca bir süre kapanır, sonra kendiliğinden açılır. Öncelikli işler
> ayrı bir sıra kullanır. Eşleştirme ve aktarımlar PPR anahtarı kullanır:
> şimdilik her 12 saatte 15 tanesi ücretsiz. Kalanı GarlicSaves’in Account
> sayfası gösterir. Bulut, yenilenen aylık planda ve 65 günlük, 4 aylık ve 1
> yıllık planlarda vardır. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Hızlı başlangıç

Konsol sayfasındaki **Başlarken** kontrol listesi bu adımlarda size yol gösterir
ve tamamlanan her adımı yeşile çevirir:

1. **Ayarlar → Oracle** bölümünde **Bu kurulumu yetkilendir**'e tıklayın ve
   [GarlicSaves](https://garlicsaves.com/register) hesabınızla onaylayın.
2. **Konsol**'da **PlayStation'ları bul**'a tıklayın, konsolunuzu seçin ve
   eşleştirin.
3. Kayıtları bilgisayara kopyalamak için **İndir**'i, geri göndermek için
   **Yükle**'yi kullanın. PS5'te zaten bulunan bir kaydı değiştirmek için Yükleme
   sayfasındaki **PS5'imde zaten bulunan bir kaydı değiştir** seçeneğini kullanın.

**Android'de** üstteki **?** simgesine (veya Keşfet'teki **Yeni misiniz? Nasıl
çalıştığını görün** bağlantısına) dokunun: Yardım sayfası her adımı işaretli
ekran görüntüleriyle anlatır. İndirme root olmadan çalışır; yükleme root
gerektirir ve Yükleme sayfasındaki **Root izni ver** root isteğini (Magisk,
KernelSU veya APatch) açar. Bir Android sanal makinesinde arama hiçbir şey
bulamazsa PS5'in IP adresini yazın.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Kullanım kılavuzu](../docs/USER-GUIDE.md) her adımı, Account ID ve eşleştirme
seçeneklerini, yüklemeleri, yerel kitaplığı ve sorun gidermeyi anlatır.

<details>
<summary><b>Etkinlik günlüğü</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves ücretsiz kuyruğu canlı</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Ayarlar: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Ayarlar → Oracle: jailbreak'li bir PS5 kurma</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves istatistikleri (5 saniyede bir)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Ayarlar: projeyi destekleyin</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Kaynaktan derleme

Gereksinimler: Rust, Node.js 22+ (22 önerilir), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Komut | Amaç |
| --- | --- |
| `npm run verify` | Aşağıdakilerin hepsi, CI'daki gibi. |
| `npm run lint` | ESLint ve oluşturucunun paylaşılan genel değişkenlerinin denetimi. |
| `npm test` | Node, PowerShell (kuruluysa), Python ve yerel worker testleri. |
| `npm run preview` | Taklit edilen konsollar ve kayıtlarla, tarayıcıda http://127.0.0.1:4173/ adresinde arayüz (`?language=tr`, `&page=settings`, `&skin=cmp`; başka bağlantı noktası: `npm run preview -- 4174`). Hiçbir zaman bir PS5'e bağlanmaz ve `config.ini` yazmaz. |
| `npm run dist` / `dist:portable` | Kurulum dosyaları (paketlenmiş Windows Python'u için bkz. [build/windows/build.bat](../build/windows/build.bat)). |

Linux'ta yüklemeler 1004–1006 bağlantı noktalarını `pkexec` (PolicyKit) ile açar;
tüm uygulamayı root olarak çalıştırmayın.

Proje yapısı:

| Klasör | İçerik |
| --- | --- |
| `src-tauri/`, `src/` | Masaüstü uygulaması; `src/enhanced/` GarlicTransfer Enhanced'in eklediği her şeyi içerir |
| `poc/` | Python arka ucu (Data Transfer protokolü, kitaplık, kayıt düzenleyici) |
| `android/`, `ios/` | Mobil sürümler |
| `build/` | Paketleme kaynakları (simgeler, Linux, macOS, `build/windows/`) |
| `scripts/` | Denetimler, çeviri araçları, test çalıştırıcıları |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Testler; `tests/TESTING-COMMUNITY.md` test edenler için sayfadır |
| `readme/` | Bu README'nin uygulamanın diğer 24 dilindeki hâli |
| `examples/` | Tema örnekleri ve şablonu |
| `docs/` | Kullanım kılavuzu, mimari, tema biçimi, raporlar |

Ayarlarınız, GarlicSaves kimlik bilgileriniz, kayıtlarınız ve günlükleriniz
(`config.ini`, `dt_downloads/`, `*.log`) Git tarafından yok sayılır, bu yüzden asla
bir commit'e girmez.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md), Tauri uygulamasının, Python arka
ucunun ve oracle'ların nasıl birlikte çalıştığını ve GarlicTransfer'in yeni
sürümlerinin nasıl birleştirileceğini açıklar.

## Projeyi destekleyin

GarlicTransfer Enhanced ücretsizdir. İlerlemenizi kurtardıysa, bunu mümkün kılan
kişileri destekleyebilirsiniz:

| Kim | Ne yapıyor | Destek |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves ve barındırması | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Gönüllü worker kuyruğu | [Priority Queue](https://garlicsaves.com/donate/priority) (daha hızlı işler; uygulamada: Ayarlar → GarlicSaves Priority Queue) |

Aynı bağlantılar **Ayarlar → Projeyi destekleyin** bölümünde de var.

## Teşekkürler

GarlicTransfer Enhanced, GarlicTransfer ve aşağıdaki kişiler sayesinde var. Her
sürüm de onları listeler.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves ve gönüllü worker ağı
  ([Ko-fi](https://ko-fi.com/earthonion)). Uygulama simgesi,
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  projesindeki GarlicSaves sarımsağının modernleştirilmiş yeniden çizimidir
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): upstream'de temalar, CMP düzeni, kayıt düzenleyici ve
  çok daha fazlası, ayrıca Enhanced'de
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) (Eşleştir / Yeniden
  eşleştir / Unut, düzenleyici dosyaları AppData dışında).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): iOS uygulaması ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)), [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) 0.4.30 sürümüne kadar, ve bakım kılavuzu; şimdi [@Rival99900](https://github.com/Rival99900) tarafından sürdürülüyor.
- [@m2k7m](https://github.com/m2k7m): iOS uygulamasının kullandığı [ReRegion](https://github.com/m2k7m/re-region-web).
- **nobunaga_ita** (Discord): yerel worker'ı jailbreak'li bir PS5'te test ediyor.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Upstream katkıcıları: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) ve Discord'da sorun bildiren veya günlük gönderen herkes.
- Enhanced'e birleştirilen pull request'ler: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)),
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73) üzerinden Wilds envanter okuyucusu.
- Monster Hunter Wilds eşya adları: [@kvasszn](https://github.com/kvasszn) tarafından [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor).
- Kayıt düzenleyicileri: [@alfizari](https://github.com/alfizari) tarafından Dark Souls I, II ve III, Elden Ring ve Nightreign (Apache-2.0 ve MIT), `src-tauri/core/src/save_editors/` içinde yeniden yazıldı.
- PS4/PS5 oyun verileri: [@andshrew](https://github.com/andshrew) tarafından [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) (MIT).

## Lisans

GarlicTransfer gibi GPL-3.0. Bkz. [LICENSE](../LICENSE). Paketlenen oyun verileri kendi
MIT lisansını korur
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
