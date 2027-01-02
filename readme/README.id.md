<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Unduh save PS5 ke PC dan unggah kembali, tanpa jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | **Bahasa Indonesia** | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Terjemahan dari [README bahasa Inggris](../README.md); jika ada perbedaan, versi bahasa Inggris yang berlaku.*

GarlicTransfer Enhanced adalah fork dari [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
karya earthonion. Aplikasi ini berbicara dengan PS5 melalui protokol Data Transfer
milik Sony untuk mengunduh kontainer save ke PC, mengeditnya, lalu mengirimnya
kembali ke konsol dengan firmware terbaru. Kunci PPR berasal dari worker relawan
GarlicSaves atau dari PS5 Anda sendiri yang sudah di-jailbreak.

> [!NOTE]
> **PS5 harus memakai firmware terbaru.** Jangan gunakan DNS yang memblokir server
> Sony bersama alat ini (catatan yang sama seperti GarlicTransfer).

> [!IMPORTANT]
> Ini perangkat lunak riset. **Cadangkan save Anda sebelum mengunggah.** Unggahan
> bisa menimpa atau menghapus data save di konsol, dan alurnya meminta Anda
> menghapus save asli terlebih dahulu. Halaman **Bantuan** di aplikasi menjelaskan
> alasannya.

> [!NOTE]
> GarlicTransfer Enhanced terpasang berdampingan dengan GarlicTransfer resmi. Saat
> pertama kali dibuka, aplikasi ini menyalin pengaturan GarlicTransfer, nama akun
> yang tersimpan, dan pemasangan PS5 Anda. Save disimpan di
> `Documents/GarlicTransferEnhanced`; halaman Pustaka menawarkan untuk menyalin
> save dari `Documents/GarlicTransfer` (file asli tetap ada). Otorisasi instalasi
> baru sekali di **Pengaturan → Oracle**.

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

## Yang ditambahkan Enhanced

Dibandingkan GarlicTransfer 0.4.38. Versi Enhanced mengikuti penomoran
GarlicTransfer dan selalu di atas versi terbarunya, jadi versi pertamanya adalah
**0.4.30**.

- **Dibuat untuk pemula**
  - Garlic Classic adalah skin bawaan.
  - Daftar periksa "Memulai" di halaman Konsol, langkah "Cara kerjanya" di halaman
    Unduh dan Unggah, serta halaman **Bantuan** dengan pencarian (transfer
    pertama, keamanan, GarlicSaves, OFW dan JB, save PS4, Account ID, pesan umum)
    dan formulir **Laporkan masalah** yang mengekspor laporan bug tanpa data
    pribadi.
  - Asisten di halaman Unggah untuk mengganti save yang sudah ada di PS5 (simpan
    salinan, hapus di PS5, unggah).
  - Log aktivitas berwarna yang mudah dibaca: setiap langkah transfer dengan
    kata-kata sederhana (daftar save diterima, siap diunduh, save terkirim, PS5
    menutup Data Transfer), satu kalimat jelas untuk galat umum, baris protokol
    hanya dengan "Tampilkan detail teknis".
  - Konfirmasi di jendela aplikasi sendiri, dengan warna skin, bukan kotak pesan
    Windows.
  - Antarmuka dalam 25 bahasa.
- **Save tetap memakai tanggalnya**: save yang dikirim ke PS5 menampilkan
  tanggal aslinya, bukan 1/1/1970, dan unduhan mempertahankan tanggal dari PS5
  pada file.
- **Save PS4 eksternal beserta kuncinya**: **Tambah save eksternal…** mengambil
  save dan `.bin`-nya sekaligus, dan menambahkan sendiri `.bin` yang ada di
  samping save yang dipilih, juga saat diseret.
- **Pemasangan yang menunggu antrean**: **Pengaturan → Pemasangan menunggu
  hingga** 5 sampai 30 menit, di PC, Android, dan iOS; antrean GarlicSaves yang
  panjang tidak lagi memutusnya.
- **Kirim satu per satu**: setiap save menjadi transfer tersendiri, yang gagal
  tidak menghentikan berikutnya, dan Riwayat mengelompokkan antreannya.
- **Bandingkan dengan Pustaka** setelah Jelajahi (hanya di PS5, hanya di PC ini,
  di keduanya) dengan **Unduh yang belum ada**; filter Pustaka (PS5 / PS4,
  ukuran) dan pengurutan; bintang dan catatan save di daftar Pustaka dan di
  Riwayat.
- **Mode penguji** di Bantuan untuk yang menguji versi baru (lihat
  [lembar penguji](../tests/TESTING-COMMUNITY.md)); di Chromebook, aplikasi
  menjelaskan bahwa PS5 tidak bisa menjangkau aplikasi Linux dan menautkan
  aplikasi Android.
- **Antrean gratis GarlicSaves secara langsung**: satu baris di halaman Unduh,
  Unggah, dan Bantuan menunjukkan apakah antrean gratis tertutup, terbuka,
  atau penuh, dan kapan antrean penuh dibuka lagi; kartu berubah hijau saat
  dibuka kembali. Selama tertutup, transfer langsung berhenti dengan pesan
  yang jelas (anggota Priority Queue tetap jalan). **Pengaturan → Oracle →
  Siapkan PS5 yang di-jailbreak…** mengirim helper ke PS5 yang di-jailbreak,
  menguji kunci dan layanan save-nya, lalu memindahkan aplikasi ke sana.
- **PS5 tidak ditemukan?** Bantuan memeriksa dalam lima langkah (jaringan yang
  sama dengan PS5, firewall, port kosong, IPv6 link-local, VPN), masing-masing
  hijau, oranye, atau merah beserta tindakannya, serta PS5 di alamatnya; di
  Windows, **Perbaiki jaringan** membereskan penyebab umum (Batal di jendela
  Windows Firewall, jaringan Publik, aturan lama dari versi portabel) dengan satu
  persetujuan administrator. Saat router membuang pencarian ke seluruh jaringan,
  aplikasi menanyai setiap alamat di jaringan. Lihat
  [docs/network-setup.md](../docs/network-setup.md).
- **Galat yang memberi tahu apa yang harus dilakukan**: judul sederhana dan
  langkah-langkah dalam bahasa antarmuka, serta jawaban Bantuan untuk galat umum;
  **Ada kode di layar PS5?** menjelaskan kode PS5 yang diketik di Bantuan, dengan
  tautan ke [pencarian galat GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Log aktivitas juga disimpan di disk, satu file per peluncuran, dan crash
  dilaporkan saat aplikasi dibuka berikutnya.
- **Pembaruan terpasang sendiri** (setup Windows, exe portabel Windows, AppImage / .deb
  Linux, macOS): aplikasi mengunduh versi baru, memeriksa checksum-nya, memasangnya, lalu
  memulai ulang.
- **Mengikuti PS5**: setelah setiap transfer dan setiap 30 detik saat diam,
  aplikasi memeriksa apakah PS5 yang dipilih masih menjawab, sehingga pemasangan
  langsung berfungsi lagi setelah PS5 dinyalakan ulang.
- **Lebih cepat dibuka dan lebih kecil**: sejak 0.6.0 aplikasi dibuat dengan
  Tauri, Rust, dan TypeScript, bukan Electron. Exe portabel Windows turun dari
  113 MB menjadi 26 MB.
- **Tak ada lagi unggahan macet**: setelah save terkirim, PS5 yang menutup Data
  Transfer mengakhiri unggahan alih-alih memblokir aplikasi dengan "another
  transfer is already running". Konsol yang ditiru aplikasi selama transfer tidak
  lagi muncul sebagai PS5 kedua.
- **Cadangkan dan kirim lebih cepat**: **Cadangkan semua save** sekali klik, dan
  seret file save, folder, atau ZIP ke halaman Unggah, bahkan sebelum Siapkan
  unggahan. Setiap nama file yang dikirim PS5 dipertahankan (Phasmophobia, ".txt",
  ".json"…), bukan hanya beberapa akhiran yang dikenal. Save eksternal menerima
  ID game PS5 (PPSA) atau PS4 (CUSA) dan menampilkan file serta ukurannya; ZIP
  save boleh menyimpan filenya dalam folder. Kembali ke Unduh saat unggahan
  disiapkan tetap membiarkan daftar save terbuka.
- **Daftar unggahan yang masuk akal**: save dikelompokkan per pengguna PS5, save
  Pustaka milik akun lain di bawah nama akun itu, dan **Muat ulang pengguna**
  membaca pengguna yang baru ditambahkan ke PS5.
- **Riwayat** setiap unduhan dan unggahan (PS5, pengguna, save, waktu, alasan
  kegagalan) dengan **Unduh / Kirim ulang save ini**.
- **PS5 Anda, nama Anda**: nama dan warna untuk setiap PS5, serta **status
  GarlicSaves** (job yang menunggu di antrean Anda, worker online) di bilah sisi,
  dengan panel statistik lengkap sekali klik, diperbarui setiap 5 detik: antrean
  gratis (job yang menunggu dibandingkan batas 500, merah saat penuh atau
  tertutup) atau, dengan Priority Queue, job prioritas Anda, ditambah semua angka
  GarlicSaves. Bilah sisi dan panel menampilkan antrean yang sama.
- **Galat PS5 dijelaskan**: saat PS5 mengakhiri transfer dengan galat, log dan
  sebuah jendela menampilkan kodenya (misalnya NW-102264), artinya, dan apa yang
  harus dilakukan. Mengunggah save yang ditandatangani ulang untuk akun lain
  meminta konfirmasi dulu.
- **Pengaturan ke PC lain** (ekspor dan impor, tanpa kunci GarlicSaves atau
  pemasangan), **Account ID yang ditambahkan manual**, pintasan keyboard, dan log
  dengan pencarian serta filter.
- **Pustaka di drive mana pun**: Pustaka di drive FAT32 atau exFAT (flashdisk,
  kartu SD) berfungsi; save disalin bila drive tidak bisa menautkan file.
- **Perbaikan yang dikirim ke upstream**
  - "Remember PS5 pairing": pemasangan yang ditolak PS5 disisihkan dan aplikasi
    memasang ulang, alih-alih gagal setiap kali dibuka dengan "download backend
    exited with status 1"
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), di GarlicTransfer 0.4.23).
  - Unggahan tidak lagi gagal dengan "save manifest for entry … contains no
    files" saat PS5 menomori ulang save-nya setelah Anda mengunduh
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), dari [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Build macOS membawa Python sendiri, dan otorisasi instalasi tetap bisa
    dilakukan meski browser tidak terbuka
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue GarlicSaves di Pengaturan**: lihat apakah akun Anda punya
  prioritas, paketnya, sisa hari, tanggal berakhir, dan perpanjangannya, lalu
  ambil, perpanjang, kelola, atau batalkan di jendela aplikasi, seperti kartu
  pendukung di aplikasi iPhone.
- **Galat oracle kunci yang jelas**: saat GarlicWorker di PS5 yang di-jailbreak
  tidak mengirim kunci ("0/40 bytes"), aplikasi menyebut oracle kuncinya dan
  menyarankan untuk memeriksanya atau menyalakan lagi **Gunakan oracle jarak
  jauh**; Pengaturan → Oracle memberi tahu asal kunci saat oracle itu mati.
- **Android**: satu kunci tanda tangan untuk semua versi (pembaruan terpasang di
  atasnya sejak 0.5.0), ID aplikasi sendiri di samping milik upstream,
  **Cadangkan semuanya** ke ZIP dan kembali, unduhan yang tetap jalan saat layar
  mati, dan APK 1,4 MB.
- **Android**: langkah tombol daya berfungsi di firmware PS5 14.40 ke atas, dan
  **Detail teknis** di log sesi (dengan **Salin log**) menunjukkan di mana
  transfer berhenti.
- **Android untuk pemula**: halaman **Bantuan** menjelaskan setiap langkah dengan
  tangkapan layar bertanda; di ponsel yang di-root, **Beri akses root** membuka
  permintaan Magisk, KernelSU, atau APatch yang dibutuhkan untuk unggah; PS5
  ditemukan bahkan dari VM Android (PS5 yang diingat, lalu setiap alamat di
  jaringan).
- **Unggah lewat IPv4** ke PS5 hardware ID 3 yang adaptor jaringannya tidak punya
  IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Job GarlicSaves yang lebih stabil**: server yang sibuk atau sesaat tidak bisa
  dijangkau tidak lagi mengakhiri sesi Data Transfer. Permintaan diulang dengan
  batas waktu, dan halaman galat HTML diringkas menjadi satu baris yang mudah
  dibaca.
- **Berjalan berdampingan dengan aplikasi resmi** dengan folder data, installer,
  dan kanal pembaruan sendiri; mengimpor pengaturan Anda sekali dan tidak pernah
  menawarkan build upstream sebagai "pembaruan".
- **Kartu dukungan di Pengaturan** dengan halaman Ko-fi orang-orang di balik
  proyek ini.
- **Diagnostik**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) membandingkan dua unduhan
  dari save yang sama, kini dengan struktur `Saves/` + `Transfer-Metadata/` saat
  ini.
- **Versi iOS native** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) dan versi Android, berdampingan
  dengan aplikasi desktop.
- **Untuk pengembang**: `npm run verify` (pemeriksaan sintaks, ESLint, pemeriksaan
  variabel global bersama renderer, tes Node, Python, dan worker native),
  [panduan arsitektur](../docs/ARCHITECTURE.md), dan [catatan perubahan](../CHANGELOG.md).

## Fitur

- Menemukan konsol PS5 di jaringan, atau mengetik alamat IP secara manual.
- Memasangkan PS5 sekali, lalu menjelajahi save-nya dari layar utama.
- Mengunduh satu atau banyak save; sesi tetap terbuka untuk lainnya.
- Mengunggah beberapa save sekaligus ke pengguna yang Anda pilih.
- Pustaka lokal dengan pencarian, impor, ekspor, dan ekspor ZIP yang sudah
  didekripsi.
- Editor save: dekripsi, edit file, enkripsi, tanda tangan ulang untuk akun lain,
  ReRegion.
- **Cadangan cloud** (PC, Android, iOS): anggota Priority Queue GarlicSaves mendapat 25 GB untuk
  menyimpan save terenkripsi secara online, tanpa PlayStation Plus. File
  dikirim ke GarlicSaves, tidak pernah ke Sony.
- **Memilih simpanan**: di halaman Unduh, "Pilih simpanan…" menampilkan simpanan
  sebuah game dan hanya mengunduh yang kamu mau. **Panduan animasi** menunjukkan
  apa yang dilakukan di PS5, dan **bilah kemajuan** di atas (juga di Android dan
  iOS) mengikuti setiap langkah.
- Halaman **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (save PS4 dan PS5). Atribut,
  semua item dengan gambar 3D, kotak penyimpanan, bos, keterampilan, dan
  perubahan cepat: mode dewa, amunisi tak terbatas, syarat sebuah trofi.
  Setiap perubahan dicantumkan dan bisa dibatalkan sebelum ditulis.
  Berdasarkan editor [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) dan
  [@alfizari](https://github.com/alfizari); yang lain buatan kami, lihat
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: mobil di garasi dalam 3D (tambah, suku cadang, lapisan cat,
    pelat) dan penampilan karakter lain. **God of War**: rune dengan statistik
    yang bisa diubah. **Bloodborne**: permata darah, Gem Forge, piala.
  - **GTA V**: uang, senjata, pakaian, 809 kendaraan (termasuk dari GTA
    Online) dengan cat dan suku cadang, misi, Strangers and Freaks, Director
    Mode.
  - Save di Pustaka dikelompokkan per akun dan slot, dengan nama pengguna PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Ini versi yang dimodifikasi, bukan yang resmi: pembuatnya tidak membuat, memeriksa, atau mendukungnya.
- Halaman **Save terpandu**: ganti save PS5 dengan save komunitas (Save DB di
  GarlicSaves) atau milik Anda, setelah yang asli dicadangkan. Dengan worker
  lokal (PS5 yang di-jailbreak) semuanya tetap di jaringan Anda, tanpa akun
  GarlicSaves; hanya pencarian save komunitas yang menghubungi GarlicSaves,
  dan hanya saat Anda memintanya.
- Skin (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) dan
  add-in komunitas, lihat [SKINS.md](../docs/SKINS.md).
- Antarmuka dalam 25 bahasa: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil dan Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文, dan 繁體中文.
- Nama game PS4/PS5 secara offline berkat
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: daftar baca-saja barang di Item Box, kantong, dan set
  perlengkapan setiap pemburu saat Anda membuka `data001Slot.bin` di editor save
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), tanpa asisten
  Ollama).

## Unduh

Dapatkan versi terbaru di [halaman rilis](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Sistem | File |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (setup) atau `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (tanpa instalasi, jalankan dari folder mana pun; pembukaan pertama setiap versi mengekstraknya sekali, berikutnya langsung terbuka) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (unggah memerlukan root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, ditandatangani ad hoc: pasang dengan SideStore, AltStore, Sideloadly, atau iloader) |

Aplikasi iOS dibangun dari [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (dahulu jxz4y) memulainya dan berhenti mengerjakannya pada Desember 2026: aplikasi ini dirawat di sini sejak versi 0.6.4 ([panduan pengelola](../ios/MAINTAINER_GUIDE.md)). Nomor versinya sama dengan aplikasi lain dan pembaruannya dicari di rilis repositori ini. Angel Garlic dan Enhanced Garlic tersedia sebagai ikon alternatif.

> **Dari versi 0.6.3 atau lebih lama?** Pasang 0.6.4 sekali di atasnya: aplikasi mencari pembaruan di repositori yang sudah tidak ada. Save dan pengaturan Anda tetap ada.

Untuk menerima pembaruan di iPhone, buka salah satu tombol ini di iPhone untuk
menambahkan sumber ke aplikasi penanda tangan Anda:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL sumber untuk disalin manual</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Jika sumber lama milik jxz4y masih ada di aplikasi penanda tangan Anda, hapus: sumber itu tidak lagi menjawab, dan aplikasi penanda tangan bisa menolak sumber kedua untuk aplikasi yang sama.
- AltStore PAL tidak didukung; gunakan AltStore Classic atau SideStore.
- Sideloadly dan iloader langsung memasang IPA dari rilis (tanpa sumber).

</details>

Setup Windows, exe portabel, dan AppImage / `.deb` / macOS memperbarui diri sendiri dari pesan saat
aplikasi dibuka atau dari **Periksa pembaruan** di bagian bawah Pengaturan.

Anda membutuhkan PS5 dan PC di jaringan lokal yang sama, serta akun GarlicSaves
atau PS5 yang di-jailbreak untuk oracle lokal.

> **GarlicSaves**: Antrean gratis menampung hingga 500 tugas menunggu, dipakai
> bersama. Saat penuh, antrean tutup sebentar lalu buka lagi sendiri. Tugas
> prioritas memakai antrean terpisah. Pemasangan dan transfer memakai kunci PPR:
> untuk saat ini 15 gratis setiap 12 jam. Halaman Account GarlicSaves
> menunjukkan sisanya. Cloud tersedia di paket bulanan yang diperpanjang, dan di
> paket 65 hari, 4 bulan, dan 1 tahun. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Mulai cepat

Daftar periksa **Memulai** di halaman Konsol memandu Anda melalui langkah-langkah
ini dan mengubah setiap langkah menjadi hijau setelah selesai:

1. Di **Pengaturan → Oracle**, klik **Otorisasi instalasi ini** dan setujui
   dengan akun [GarlicSaves](https://garlicsaves.com/register) Anda.
2. Di **Konsol**, klik **Cari PlayStation**, pilih konsol Anda, lalu pasangkan.
3. Gunakan **Unduh** untuk menyalin save ke PC dan **Unggah** untuk mengirimnya
   kembali. Untuk mengganti save yang sudah ada di PS5, gunakan **Ganti save yang
   sudah ada di PS5 saya** di halaman Unggah.

**Di Android**, ketuk **?** di bagian atas (atau **Baru di sini? Lihat cara
kerjanya** di Jelajahi): halaman Bantuan menjelaskan setiap langkah dengan
tangkapan layar bertanda. Mengunduh bisa tanpa root; mengunggah memerlukan root,
dan **Beri akses root** di halaman Unggah membuka permintaan root (Magisk,
KernelSU, atau APatch). Di VM Android, ketik alamat IP PS5 jika pencarian tidak
menemukan apa pun.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Panduan pengguna](../docs/USER-GUIDE.md) membahas setiap langkah, Account ID dan
opsi pemasangan, unggahan, pustaka lokal, serta pemecahan masalah.

<details>
<summary><b>Log aktivitas</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Antrean gratis GarlicSaves secara langsung</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Pengaturan: Priority Queue GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Pengaturan → Oracle: menyiapkan PS5 yang di-jailbreak</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Statistik GarlicSaves (setiap 5 detik)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Pengaturan: dukung proyek ini</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Membangun dari sumber

Kebutuhan: Rust, Node.js 22+ (disarankan 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Perintah | Kegunaan |
| --- | --- |
| `npm run verify` | Semua yang di bawah, seperti CI. |
| `npm run lint` | ESLint dan pemeriksaan variabel global bersama renderer. |
| `npm test` | Tes Node, PowerShell (jika terpasang), Python, dan worker native. |
| `npm run preview` | Antarmuka di browser pada http://127.0.0.1:4173/ dengan konsol dan save simulasi (`?language=id`, `&page=settings`, `&skin=cmp`; port lain: `npm run preview -- 4174`). Tidak pernah terhubung ke PS5 dan tidak menulis `config.ini`. |
| `npm run dist` / `dist:portable` | Installer (lihat [build/windows/build.bat](../build/windows/build.bat) untuk Python Windows yang disertakan). |

Di Linux, unggahan membuka port 1004–1006 lewat `pkexec` (PolicyKit); jangan
jalankan seluruh aplikasi sebagai root.

Struktur proyek:

| Folder | Isi |
| --- | --- |
| `src-tauri/`, `src/` | Aplikasi desktop; `src/enhanced/` berisi semua yang ditambahkan GarlicTransfer Enhanced |
| `poc/` | Backend Python (protokol Data Transfer, pustaka, editor save) |
| `android/`, `ios/` | Versi seluler |
| `build/` | Sumber daya pengemasan (ikon, Linux, macOS, `build/windows/`) |
| `scripts/` | Pemeriksaan, alat terjemahan, penjalan tes |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tes; `tests/TESTING-COMMUNITY.md` adalah lembar untuk penguji |
| `readme/` | README ini dalam 24 bahasa lain aplikasi |
| `examples/` | Contoh dan templat skin |
| `docs/` | Panduan pengguna, arsitektur, format skin, laporan |

Pengaturan, kredensial GarlicSaves, save, dan log Anda (`config.ini`,
`dt_downloads/`, `*.log`) diabaikan oleh Git, jadi tidak pernah masuk ke commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) menjelaskan bagaimana aplikasi
Tauri, backend Python, dan oracle saling terhubung, serta cara menggabungkan
versi baru GarlicTransfer.

## Dukung proyek ini

GarlicTransfer Enhanced gratis. Jika aplikasi ini menyelamatkan progres Anda, Anda
bisa mendukung orang-orang yang memungkinkannya:

| Siapa | Apa yang mereka kerjakan | Dukungan |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves, dan hostingnya | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Antrean worker relawan | [Priority Queue](https://garlicsaves.com/donate/priority) (job lebih cepat; di aplikasi: Pengaturan → Priority Queue GarlicSaves) |

Tautan yang sama ada di **Pengaturan → Dukung proyek ini**.

## Kredit

GarlicTransfer Enhanced ada berkat GarlicTransfer dan orang-orang di bawah ini.
Setiap rilis juga mencantumkan mereka.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves, dan jaringan worker relawan
  ([Ko-fi](https://ko-fi.com/earthonion)). Ikon aplikasi adalah gambar ulang
  modern dari bawang putih GarlicSaves di
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skin, tata letak CMP, editor save, dan banyak lagi di
  upstream, serta [#71](https://github.com/earthonion/GarlicTransfer/pull/71) di
  Enhanced (Pasangkan / Pasangkan ulang / Lupakan, file editor di luar AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): aplikasi iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) hingga versi 0.4.30 dari [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS), dan panduan untuk merawatnya; kini dirawat oleh [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), yang dipakai aplikasi iOS.
- **nobunaga_ita** (Discord): menguji worker lokal di PS5 yang di-jailbreak.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Kontributor upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911), dan semua yang melaporkan masalah atau mengirim log di Discord.
- Pull request yang digabung ke Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), pembaca inventaris Wilds dari
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Nama barang Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) karya [@kvasszn](https://github.com/kvasszn).
- Editor save: Dark Souls I, II dan III, Elden Ring dan Nightreign buatan [@alfizari](https://github.com/alfizari) (Apache-2.0 dan MIT), ditulis ulang di `src-tauri/core/src/save_editors/`.
- Data judul PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) karya [@andshrew](https://github.com/andshrew) (MIT).

## Lisensi

GPL-3.0, sama seperti GarlicTransfer. Lihat [LICENSE](../LICENSE). Data judul yang
disertakan tetap memakai lisensi MIT-nya sendiri
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
