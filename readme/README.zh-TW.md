<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**無需越獄，把 PS5 存檔下載到電腦，再上傳回主機。**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | **繁體中文** | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*本文譯自[英文 README](../README.md)，如有出入，以英文版為準。*

GarlicTransfer Enhanced 是 earthonion 的 [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
的分支版本。它透過 Sony 的資料傳輸（Data Transfer）通訊協定與 PS5 通訊，把存檔容器
下載到電腦、進行編輯，再傳送回執行最新韌體的主機。PPR 金鑰來自 GarlicSaves
的志願工作節點，或你自己已越獄的 PS5。

> [!NOTE]
> **PS5 必須執行最新韌體。** 使用本工具時，請勿使用遮蔽 Sony 伺服器的 DNS
> （與 GarlicTransfer 的說明相同）。

> [!IMPORTANT]
> 本軟體仍處於實驗階段。**上傳前請先備份存檔。** 上傳可能覆蓋或移除主機上的
> 存檔資料，並且流程會要求你先刪除原有存檔。應用內的**說明**頁面會說明原因。

> [!NOTE]
> GarlicTransfer Enhanced 可與官方 GarlicTransfer 同時安裝。首次啟動時，它會
> 複製你的 GarlicTransfer 設定、已儲存的帳號名稱和 PS5 配對。存檔儲存在
> `Documents/GarlicTransferEnhanced`；存檔庫頁面會提議複製
> `Documents/GarlicTransfer` 中的存檔（原檔案保留）。請在**設定 → Oracle**
> 中為新安裝授權一次。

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

## Enhanced 新增的內容

與 GarlicTransfer 0.4.38 相比。Enhanced 的版本號沿用 GarlicTransfer 的編號，
並始終高於其最新版本，因此第一個版本是 **0.4.30**。

- **為新手設計**
  - 預設皮膚為 Garlic Classic。
  - 主機頁面上的「入門」清單，下載和上傳頁面上的「工作原理」步驟，以及帶搜尋的
    **說明**頁面（首次傳輸、安全、GarlicSaves、OFW 與 JB、PS4 存檔、帳號 ID、
    常見訊息），還有可匯出不含個人資訊的錯誤報告的**報告問題**表單。
  - 上傳頁面上的助手，用於替換 PS5 上已有的存檔（保留副本、在 PS5 上刪除、
    再上傳）。
  - 易讀的彩色活動日誌：每個傳輸步驟都用通俗的話描述（已收到存檔列表、可以
    下載、存檔已傳送、PS5 關閉資料傳輸），常見錯誤用一句話說明，通訊協定細節只在
    「顯示技術細節」中出現。
  - 確認提示使用應用自己的對話方塊，配色跟隨皮膚，而不是 Windows 訊息框。
  - 介面支援 25 種語言。
- **存檔保留日期**：傳送到 PS5 的存檔顯示真實日期，而不是 1/1/1970；下載時
  檔案也會保留 PS5 上的日期。
- **PS4 外部存檔連同金鑰一起新增**：**新增外部存檔…** 可同時選擇存檔和它的
  `.bin`，並會自動加入所選存檔旁邊的 `.bin`，拖放時也一樣。
- **配對會等待佇列**：**設定 → 配對最長等待** 5 到 30 分鐘，適用於電腦、
  Android 和 iOS；GarlicSaves 佇列很長時也不會再中斷配對。
- **逐個傳送**：每個存檔單獨傳輸，失敗的不會中斷後面的，歷史記錄會把這一組
  歸在一起。
- 瀏覽後可**與存檔庫比較**（僅在 PS5 上、僅在本電腦上、兩邊都有），並可
  **下載缺少的存檔**；存檔庫篩選（PS5 / PS4、大小）和排序；存檔的星標和備註
  顯示在存檔庫列表和歷史記錄中。
- 說明中的**測試者模式**，供測試新版本的使用者使用（見
  [測試者說明](../tests/TESTING-COMMUNITY.md)）；在 Chromebook 上，應用會說明
  PS5 無法連線到 Linux 應用，並提供 Android 應用的連結。
- **GarlicSaves 免費佇列即時狀態**：下載、上傳和說明頁面上的一行文字會顯示
  免費佇列是關閉、開放還是已滿，以及已滿的佇列何時重新開放；重新開放時卡片
  會變成綠色。佇列關閉期間，傳輸會立即停止並給出清楚的提示（優先佇列成員不
  受影響）。
  **設定 → Oracle → 設定已越獄的 PS5…** 會把輔助程式傳送到已越獄的 PS5，
  測試其金鑰和存檔服務，然後讓應用切換過去。
- **找不到 PS5？** 說明頁面分五步檢查（與 PS5 同一網路、防火牆、埠空閒、
  IPv6 鏈路本地地址、VPN），每一步顯示綠色、橙色或紅色以及對應操作，並檢查
  指定地址的 PS5；在 Windows 上，**修復網路**只需一次管理員確認即可解決常見
  原因（在 Windows 防火牆視窗中點了取消、公用網路、便攜版留下的舊規則）。
  當路由器攔截全網搜尋時，應用會逐個詢問網路中的地址。見
  [docs/network-setup.md](../docs/network-setup.md)。
- **告訴你該怎麼做的錯誤提示**：用介面語言給出簡單的標題和步驟，說明頁面也有
  常見錯誤的解答；**PS5 螢幕上有錯誤代碼？** 可解釋在說明中輸入的 PS5 代碼，
  並連結到 [GarlicSaves 錯誤查詢](https://garlicsaves.com/tools/error-lookup)。
  活動日誌也會儲存到磁碟，每次啟動一個檔案，崩潰會在下次啟動時報告。
- **自動安裝更新**（Windows 安裝版、Windows 便攜版 exe、Linux AppImage / .deb, macOS）：
  應用會下載新版本、校驗其校驗和、安裝並重啟。
- **持續跟蹤 PS5**：每次傳輸後以及空閒時每 30 秒，應用都會檢查所選 PS5 是否
  仍有響應，因此 PS5 重啟後馬上就能再次配對。
- **啟動更快，體積更小**：自 0.6.0 起，應用程式改用 Tauri、Rust 和 TypeScript 製作，不再使用 Electron。Windows 便攜版 exe 從 113 MB 減小到 26 MB。
- **不再卡住的上傳**：存檔傳送完成後，PS5 關閉資料傳輸即結束上傳，不會再出現
  「another transfer is already running」而卡住應用。應用在傳輸期間模擬的主機
  也不會再顯示為第二臺 PS5。
- **更快地備份和傳送**：一鍵**備份全部存檔**，並可把存檔檔案、資料夾或 ZIP
  拖到上傳頁面，甚至在「準備上傳」之前。PS5 傳送的每個存檔檔名都會保留
  （Phasmophobia、「.txt」、「.json」…），而不只是幾個已知字尾。外部存檔接受
  PS5（PPSA）或 PS4（CUSA）遊戲 ID，並顯示其檔案和大小；存檔 ZIP 可以把檔案
  放在資料夾中。準備上傳時返回下載頁面，存檔列表仍保持開啟。
- **合理的上傳列表**：存檔按 PS5 使用者分組，存檔庫中其他帳號的存檔歸在該帳號
  名下，**重新整理使用者**可讀取剛新增到 PS5 的使用者。
- 每次下載和上傳的**歷史記錄**（PS5、使用者、存檔、時間、失敗原因），並可
  **再次下載 / 再次傳送這些存檔**。
- **你的 PS5，你來命名**：為每臺 PS5 設定名稱和顏色；側邊欄顯示
  **GarlicSaves 狀態**（你所在佇列中等待的任務、線上工作節點），點選即可開啟
  每 5 秒重新整理的完整統計面板：免費佇列（等待任務與 500 個任務上限的對比，已滿
  或關閉時顯示紅色），或使用優先佇列時你的優先任務，以及 GarlicSaves 的所有
  資料。側邊欄和面板顯示同一個佇列。
- **PS5 錯誤說明**：當 PS5 因錯誤結束傳輸時，日誌和視窗會顯示錯誤代碼（如
  NW-102264）、含義以及處理方法。上傳為其他帳號重新簽名的存檔前會先詢問。
- **設定遷移到另一臺電腦**（匯出和匯入，從不包含 GarlicSaves 金鑰和配對），
  可**手動新增任意帳號 ID**，支援鍵盤快捷鍵，日誌帶搜尋和篩選。
- **任意磁碟上的存檔庫**：位於 FAT32 或 exFAT 磁碟（U 盤、SD 卡）上的存檔庫
  也能使用；磁碟無法連結檔案時會改為複製存檔。
- **已提交到上游的修復**
  - 「Remember PS5 pairing」：PS5 拒絕的配對會被擱置，應用重新配對，而不是每次
    啟動都以「download backend exited with status 1」失敗
    （[#74](https://github.com/earthonion/GarlicTransfer/pull/74)，已包含在 GarlicTransfer 0.4.23）。
  - PS5 在你下載後重新編號存檔時，上傳不再以「save manifest for entry …
    contains no files」失敗
    （[#45](https://github.com/earthonion/GarlicTransfer/issues/45)，來自 [#65](https://github.com/earthonion/GarlicTransfer/pull/65)）。
  - macOS 版本自帶 Python，瀏覽器無法開啟時仍可授權安裝
    （[#66](https://github.com/earthonion/GarlicTransfer/pull/66)）。
- **設定中的 GarlicSaves 優先佇列**：檢視帳號是否有優先權、方案、剩餘天數、
  結束日期和續訂情況，並可在應用視窗中開通、續訂、管理或取消，就像 iPhone
  應用的支持者卡片一樣。
- **清楚的金鑰 Oracle 錯誤**：當已越獄 PS5 上的 GarlicWorker 沒有返回金鑰
  （「0/40 bytes」）時，應用會指出是金鑰 Oracle 的問題，並建議檢查它或重新開啟
  **使用遠端 Oracle**；關閉時，設定 → Oracle 會說明金鑰來自哪裡。
- **Android**：所有版本使用同一個簽名金鑰（從 0.5.0 起可直接覆蓋安裝更新），
  擁有與上游不同的應用 ID，可把**全部備份**到 ZIP 並恢復，熄屏時下載繼續進行，
  APK 僅 1.4 MB。
- **Android**：電源鍵步驟適用於 PS5 韌體 14.40 及更高版本，會話日誌中的
  **技術細節**（以及**複製日誌**）會顯示傳輸在哪裡停止。
- **適合新手的 Android 版**：**說明**頁面用帶標註的截圖講解每個步驟；在已
  root 的手機上，**授予 root** 會彈出上傳所需的 Magisk、KernelSU 或 APatch
  請求；即使在 Android 虛擬機器中也能找到 PS5（先找記住的 PS5，再逐個嘗試網路
  中的地址）。
- 對網路介面卡不支援 IPv6 的硬體 ID 3 PS5，**透過 IPv4 上傳**
  （[#72](https://github.com/earthonion/GarlicTransfer/issues/72)）。
- **更穩定的 GarlicSaves 任務**：伺服器繁忙或短暫無法訪問時不再結束資料傳輸
  會話。請求會重試並有時間限制，HTML 錯誤頁面會被簡化為一行可讀文字。
- **與官方應用並存**：擁有獨立的資料資料夾、安裝包和更新渠道；只匯入一次你的
  設定，也絕不會把上游版本當作「更新」推送。
- **設定中的支援卡片**，附有專案背後各位的 Ko-fi 頁面。
- **診斷工具**：`poc/dt_roundtrip_diff.py`（[#5](https://github.com/earthonion/GarlicTransfer/pull/5)）比較同一存檔的兩次下載，
  現已支援當前的 `Saves/` + `Transfer-Metadata/` 結構。
- **原生 iOS 移植**（[#70](https://github.com/earthonion/GarlicTransfer/pull/70)，alpha）和 Android 移植，與桌面應用並行。
- **面向開發者**：`npm run verify`（語法檢查、ESLint、渲染程序共享全域性變數
  檢查，以及 Node、Python 和原生工作程式測試）、
  [架構指南](../docs/ARCHITECTURE.md)和[更新日誌](../CHANGELOG.md)。

## 功能

- 在區域網中查詢 PS5 主機，或手動輸入 IP 地址。
- 只需配對一次 PS5，之後即可從主介面瀏覽其存檔。
- 下載一個或多個存檔；保持會話開啟以繼續下載。
- 一次把多個存檔上傳給你選擇的使用者。
- 本地存檔庫，支援搜尋、匯入、匯出和解密後的 ZIP 匯出。
- 存檔編輯器：解密、編輯檔案、加密、為其他帳號重新簽名、ReRegion。
- **雲端備份**（PC、Android、iOS）：GarlicSaves Priority Queue 會員可獲得 25 GB 空間線上保存加密存檔，無需 PlayStation Plus。檔案只傳送到 GarlicSaves，絕不會傳給索尼。
- **選擇存檔**：下載頁面的「選擇存檔…」會顯示遊戲裡的存檔，只下載你想要的。**動畫指南**示範在 PS5 上的操作，頂部的**進度條**（Android 和 iOS 也有）顯示每一步。
- **Save Editor** 頁面：Grand Theft Auto VI, V, Need for Speed Rivals, Hot Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered, Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring, Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero, Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag Resynced), 7 Days to Die, The Witcher 3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4 (2005 + remake), 5, 6, 7, Village, Requiem（PS4 和 PS5 存檔）。屬性、附 3D 圖片的全部物品、儲物箱、首領、技能，以及快速變更：無敵、無限彈藥、獎盃所需條件。每項變更都會列出，寫入前可以復原。以 [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) 和 [@alfizari](https://github.com/alfizari) 的編輯器為基礎；其餘為我們自製，見 [save-editors](../src-tauri/core/data/save-editors/README.md)。
  - **GTA VI**：3D 顯示車庫裡的汽車（新增、改裝件、漆面、車牌），以及其他角色的外觀。**戰神**：可編輯屬性的符文。**血源詛咒**：血晶石、Gem Forge、聖杯。
  - **GTA V**：金錢、武器、服裝、809 輛載具（含 GTA 線上模式的載具）的噴漆與改裝件、任務、Strangers and Freaks、導演模式。
  - 收藏庫中的存檔按帳號和存檔位排列，並顯示 PS5 使用者的名稱。
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). 這是修改版，不是官方版本：原作者沒有製作、檢查或支援它。
- **引導式存檔** 頁面：用社群存檔（GarlicSaves 的 Save DB）或自己的存檔替換 PS5 存檔，並先備份原存檔。使用本地工作機（已越獄的 PS5）時，一切都留在你的網路中，無需 GarlicSaves 帳號；只有在你主動查找社群存檔時才會連接 GarlicSaves。
- 皮膚（Spicy Garlic、Chill Onion、Onion、Green Onion、Evil Onion、Classic）
  和社群外掛，見 [SKINS.md](../docs/SKINS.md)。
- 介面支援 25 種語言：English、Čeština、Dansk、Deutsch、Ελληνικά、Español、
  Suomi、Français、Magyar、Bahasa Indonesia、Italiano、日本語、한국어、
  Norsk bokmål、Nederlands、Polski、Português（巴西和葡萄牙）、Română、
  Русский、Svenska、Türkçe、Українська、簡體中文和繁體中文。
- 離線顯示 PS4/PS5 遊戲名稱，資料來自
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles)。
- Monster Hunter Wilds：在存檔編輯器中開啟 `data001Slot.bin` 時，以只讀方式
  列出每位獵人的道具箱、道具袋和裝備組合中的物品
  （[#73](https://github.com/earthonion/GarlicTransfer/pull/73)，不含 Ollama 助手）。

## 下載

在[釋出頁面](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)獲取最新版本：

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| 系統 | 檔案 |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe`（安裝版）或 `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe`（免安裝，可從任意資料夾執行；每個版本首次啟動時解壓一次，之後立即啟動） |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk`（上傳需要 root） |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa`（alpha，ad-hoc 簽名：用 SideStore、AltStore、Sideloadly 或 iloader 安裝） |

iOS 應用程式由 [`ios/`](../ios/README.md) 建置。它由 [@jxzvyy](https://github.com/jxzvyy)（原 jxz4y）開創，作者已於 2026 年 12 月停止開發：從 0.6.4 版本起在此維護（[維護者指南](../ios/MAINTAINER_GUIDE.md)）。它與其他應用程式使用相同的版本號，並從本儲存庫的發行版取得更新。Angel Garlic 和 Enhanced Garlic 可作為備用圖示。

> **還在使用 0.6.3 或更早版本？** 請直接覆蓋安裝一次 0.6.4：舊版應用程式在一個已不存在的儲存庫中尋找更新。你的存檔和設定會保留。

要在 iPhone 上獲取更新，請在 iPhone 上開啟以下任一按鈕，把來源新增到你的簽名
應用：

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>手動複製的來源位址</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- 如果簽署應用程式中仍有 jxz4y 的舊來源，請將其移除：它已不再回應，而且簽署應用程式可能會拒絕同一應用程式的第二個來源。
- 不支援 AltStore PAL；請使用 AltStore Classic 或 SideStore。
- Sideloadly 和 iloader 則直接安裝釋出頁面中的 IPA（無需來源）。

</details>

Windows 安裝版、便攜版 exe 和 AppImage / `.deb` / macOS 會透過啟動時的提示，或設定底部的
**檢查更新**自動更新。

你需要讓 PS5 和電腦處於同一區域網，並擁有 GarlicSaves 帳號或用於本地 Oracle
的已越獄 PS5。

> **GarlicSaves**: 免費佇列最多容納 500 個等待中的任務，由所有人共享。排滿後會關閉一段時間，然後自動重新開放。優先任務使用獨立佇列。配對和傳輸使用 PPR 金鑰：目前每 12 小時有 15 個免費。剩餘數量見 GarlicSaves 的 Account 頁面。雲空間包含在自動續訂的月度方案以及 65 天、4 個月和 1 年方案中。 [Priority Queue](https://garlicsaves.com/donate/priority).

## 快速開始

主機頁面上的**入門**清單會引導你完成以下步驟，每完成一步就變成綠色：

1. 在**設定 → Oracle**中點選**授權此安裝**，並用你的
   [GarlicSaves](https://garlicsaves.com/register) 帳號確認。
2. 在**主機**頁面點選**查詢 PlayStation**，選擇你的主機並配對。
3. 用**下載**把存檔複製到電腦，用**上傳**把它們傳送回去。要替換 PS5 上已有的
   存檔，請使用上傳頁面上的**替換 PS5 上已有的存檔**。

**在 Android 上**，點選頂部的 **?**（或發現頁面上的**新使用者？瞭解使用方法**）：
說明頁面會用帶標註的截圖講解每個步驟。下載無需 root；上傳需要 root，上傳頁面
上的**授予 root**會彈出 root 請求（Magisk、KernelSU 或 APatch）。在 Android
虛擬機器中，如果搜尋不到，請輸入 PS5 的 IP 地址。

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[使用者指南](../docs/USER-GUIDE.md)涵蓋每個步驟、帳號 ID 與配對選項、上傳、本地
存檔庫以及故障排除說明。

<details>
<summary><b>活動日誌</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves 免費佇列即時狀態</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>設定：GarlicSaves 優先佇列</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>設定 → Oracle：設定已越獄的 PS5</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves 統計（每 5 秒重新整理）</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>設定：支援專案</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## 從原始碼構建

要求：Rust, Node.js 22+（推薦 22）、Python 3.10+。

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| 命令 | 用途 |
| --- | --- |
| `npm run verify` | 執行以下全部檢查，與 CI 相同。 |
| `npm run lint` | ESLint 和渲染程序共享全域性變數檢查。 |
| `npm test` | Node、PowerShell（如已安裝）、Python 和原生工作程式測試。 |
| `npm run preview` | 在瀏覽器中透過 http://127.0.0.1:4173/ 預覽介面，使用模擬的主機和存檔（`?language=zh-TW`、`&page=settings`、`&skin=cmp`；換埠：`npm run preview -- 4174`）。不會連線 PS5，也不會寫入 `config.ini`。 |
| `npm run dist` / `dist:portable` | 安裝包（內建的 Windows Python 見 [build/windows/build.bat](../build/windows/build.bat)）。 |

在 Linux 上，上傳會透過 `pkexec`（PolicyKit）繫結 1004–1006 埠；請勿以 root
身份執行整個應用。

專案結構：

| 資料夾 | 內容 |
| --- | --- |
| `src-tauri/`, `src/` | 桌面應用；`src/enhanced/` 包含 GarlicTransfer Enhanced 新增的全部內容 |
| `poc/` | Python 後端（資料傳輸通訊協定、存檔庫、存檔編輯器） |
| `android/`、`ios/` | 移動端移植 |
| `build/` | 打包資源（圖示、Linux、macOS、`build/windows/`） |
| `scripts/` | 檢查、翻譯工具、測試執行器 |
| `tests/node/`、`tests/python/`、`tests/powershell/` | 測試；`tests/TESTING-COMMUNITY.md` 是測試者說明 |
| `readme/` | 本 README 的其他 24 種語言版本 |
| `examples/` | 皮膚示例和模板 |
| `docs/` | 使用者指南、架構、皮膚格式、報告 |

你的設定、GarlicSaves 憑據、存檔和日誌（`config.ini`、`dt_downloads/`、
`*.log`）都會被 Git 忽略，因此不會出現在提交中。

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) 說明了 Tauri 應用、Python 後端
和 Oracle 如何協同工作，以及如何合併上游 GarlicTransfer 的新版本。

## 支援專案

GarlicTransfer Enhanced 是免費的。如果它保住了你的進度，你可以支援讓它成為
可能的人：

| 誰 | 做了什麼 | 支援 |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer、GarlicSaves 及其託管 | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | 志願工作節點佇列 | [優先佇列](https://garlicsaves.com/donate/priority)（任務更快；應用內：設定 → GarlicSaves 優先佇列） |

同樣的連結也在**設定 → 支援專案**中。

## 致謝

GarlicTransfer Enhanced 的存在離不開 GarlicTransfer 和以下各位。每次釋出也會
列出他們。

- [@earthonion](https://github.com/earthonion)：GarlicTransfer、GarlicSaves 和志願工作節點網路
  （[Ko-fi](https://ko-fi.com/earthonion)）。應用圖示是對
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  中 GarlicSaves 大蒜圖案的現代化重繪（`build/branding/garlic-enhanced.svg`）。
- [@SkillerCMP](https://github.com/SkillerCMP)（Skiller）：上游的皮膚、CMP 佈局、存檔編輯器等眾多內容，
  以及 Enhanced 中的 [#71](https://github.com/earthonion/GarlicTransfer/pull/71)
  （配對 / 重新配對 / 移除配對，存檔編輯器檔案移出 AppData）。
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y)：iOS 應用程式（[#70](https://github.com/earthonion/GarlicTransfer/pull/70)，至 [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) 的 0.4.30 版本）及其維護指南的作者；現由 [@Rival99900](https://github.com/Rival99900) 維護。
- [@m2k7m](https://github.com/m2k7m)：[ReRegion](https://github.com/m2k7m/re-region-web)，供 iOS 應用使用。
- **nobunaga_ita**（Discord）：在已越獄的 PS5 上測試本地工作程式。
- [@Rival99900](https://github.com/Rival99900)：GarlicTransfer Enhanced（[Ko-fi](https://ko-fi.com/rival960)）。
- 上游貢獻者：[@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911)，以及所有在 Discord 上報告問題或傳送日誌的人。
- 合併到 Enhanced 的拉取請求：[@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71))，以及來自
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73) 的 Wilds 物品讀取功能。
- Monster Hunter Wilds 物品名稱：[@kvasszn](https://github.com/kvasszn) 的 [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor)。
- 存檔編輯器：[@alfizari](https://github.com/alfizari) 的 Dark Souls I、II、III，Elden Ring 和 Nightreign 編輯器（Apache-2.0 和 MIT），在 `src-tauri/core/src/save_editors/` 中重寫。
- PS4/PS5 遊戲資料：[@andshrew](https://github.com/andshrew) 的 [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles)（MIT）。

## 許可證

GPL-3.0，與 GarlicTransfer 相同。見 [LICENSE](../LICENSE)。隨附的遊戲名稱資料保留其
自己的 MIT 許可證（[data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)）。
