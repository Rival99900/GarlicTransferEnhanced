<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**无需越狱，把 PS5 存档下载到电脑，再上传回主机。**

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

[English](../README.md) | **简体中文** | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*本文译自[英文 README](../README.md)，如有出入，以英文版为准。*

GarlicTransfer Enhanced 是 earthonion 的 [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
的分支版本。它通过 Sony 的数据传输（Data Transfer）协议与 PS5 通信，把存档容器
下载到电脑、进行编辑，再发送回运行最新固件的主机。PPR 密钥来自 GarlicSaves
的志愿工作节点，或你自己已越狱的 PS5。

> [!NOTE]
> **PS5 必须运行最新固件。** 使用本工具时，请勿使用屏蔽 Sony 服务器的 DNS
> （与 GarlicTransfer 的说明相同）。

> [!IMPORTANT]
> 本软件仍处于实验阶段。**上传前请先备份存档。** 上传可能覆盖或移除主机上的
> 存档数据，并且流程会要求你先删除原有存档。应用内的**帮助**页面会说明原因。

> [!NOTE]
> GarlicTransfer Enhanced 可与官方 GarlicTransfer 同时安装。首次启动时，它会
> 复制你的 GarlicTransfer 设置、已保存的账号名称和 PS5 配对。存档保存在
> `Documents/GarlicTransferEnhanced`；存档库页面会提议复制
> `Documents/GarlicTransfer` 中的存档（原文件保留）。请在**设置 → Oracle**
> 中为新安装授权一次。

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

## Enhanced 新增的内容

与 GarlicTransfer 0.4.38 相比。Enhanced 的版本号沿用 GarlicTransfer 的编号，
并始终高于其最新版本，因此第一个版本是 **0.4.30**。

- **为新手设计**
  - 默认皮肤为 Garlic Classic。
  - 主机页面上的“入门”清单，下载和上传页面上的“工作原理”步骤，以及带搜索的
    **帮助**页面（首次传输、安全、GarlicSaves、OFW 与 JB、PS4 存档、账号 ID、
    常见消息），还有可导出不含个人信息的错误报告的**报告问题**表单。
  - 上传页面上的助手，用于替换 PS5 上已有的存档（保留副本、在 PS5 上删除、
    再上传）。
  - 易读的彩色活动日志：每个传输步骤都用通俗的话描述（已收到存档列表、可以
    下载、存档已发送、PS5 关闭数据传输），常见错误用一句话说明，协议细节只在
    “显示技术细节”中出现。
  - 确认提示使用应用自己的对话框，配色跟随皮肤，而不是 Windows 消息框。
  - 界面支持 25 种语言。
- **存档保留日期**：发送到 PS5 的存档显示真实日期，而不是 1/1/1970；下载时
  文件也会保留 PS5 上的日期。
- **PS4 外部存档连同密钥一起添加**：**添加外部存档…** 可同时选择存档和它的
  `.bin`，并会自动加入所选存档旁边的 `.bin`，拖放时也一样。
- **配对会等待队列**：**设置 → 配对最长等待** 5 到 30 分钟，适用于电脑、
  Android 和 iOS；GarlicSaves 队列很长时也不会再中断配对。
- **逐个发送**：每个存档单独传输，失败的不会中断后面的，历史记录会把这一组
  归在一起。
- 浏览后可**与存档库比较**（仅在 PS5 上、仅在本电脑上、两边都有），并可
  **下载缺少的存档**；存档库筛选（PS5 / PS4、大小）和排序；存档的星标和备注
  显示在存档库列表和历史记录中。
- 帮助中的**测试者模式**，供测试新版本的用户使用（见
  [测试者说明](../tests/TESTING-COMMUNITY.md)）；在 Chromebook 上，应用会说明
  PS5 无法连接到 Linux 应用，并提供 Android 应用的链接。
- **GarlicSaves 免费队列实时状态**：下载、上传和帮助页面上的一行文字会显示
  免费队列是关闭、开放还是已满，以及已满的队列何时重新开放；重新开放时卡片
  会变成绿色。队列关闭期间，传输会立即停止并给出清楚的提示（优先队列成员不
  受影响）。
  **设置 → Oracle → 设置已越狱的 PS5…** 会把辅助程序发送到已越狱的 PS5，
  测试其密钥和存档服务，然后让应用切换过去。
- **找不到 PS5？** 帮助页面分五步检查（与 PS5 同一网络、防火墙、端口空闲、
  IPv6 链路本地地址、VPN），每一步显示绿色、橙色或红色以及对应操作，并检查
  指定地址的 PS5；在 Windows 上，**修复网络**只需一次管理员确认即可解决常见
  原因（在 Windows 防火墙窗口中点了取消、公用网络、便携版留下的旧规则）。
  当路由器拦截全网搜索时，应用会逐个询问网络中的地址。见
  [docs/network-setup.md](../docs/network-setup.md)。
- **告诉你该怎么做的错误提示**：用界面语言给出简单的标题和步骤，帮助页面也有
  常见错误的解答；**PS5 屏幕上有错误代码？** 可解释在帮助中输入的 PS5 代码，
  并链接到 [GarlicSaves 错误查询](https://garlicsaves.com/tools/error-lookup)。
  活动日志也会保存到磁盘，每次启动一个文件，崩溃会在下次启动时报告。
- **自动安装更新**（Windows 安装版、Windows 便携版 exe、Linux AppImage / .deb, macOS）：
  应用会下载新版本、校验其校验和、安装并重启。
- **持续跟踪 PS5**：每次传输后以及空闲时每 30 秒，应用都会检查所选 PS5 是否
  仍有响应，因此 PS5 重启后马上就能再次配对。
- **启动更快，体积更小**：自 0.6.0 起，应用改用 Tauri、Rust 和 TypeScript 制作，不再使用 Electron。Windows 便携版 exe 从 113 MB 减小到 26 MB。
- **不再卡住的上传**：存档发送完成后，PS5 关闭数据传输即结束上传，不会再出现
  “another transfer is already running”而卡住应用。应用在传输期间模拟的主机
  也不会再显示为第二台 PS5。
- **更快地备份和发送**：一键**备份全部存档**，并可把存档文件、文件夹或 ZIP
  拖到上传页面，甚至在“准备上传”之前。PS5 发送的每个存档文件名都会保留
  （Phasmophobia、“.txt”、“.json”…），而不只是几个已知后缀。外部存档接受
  PS5（PPSA）或 PS4（CUSA）游戏 ID，并显示其文件和大小；存档 ZIP 可以把文件
  放在文件夹中。准备上传时返回下载页面，存档列表仍保持打开。
- **合理的上传列表**：存档按 PS5 用户分组，存档库中其他账号的存档归在该账号
  名下，**刷新用户**可读取刚添加到 PS5 的用户。
- 每次下载和上传的**历史记录**（PS5、用户、存档、时间、失败原因），并可
  **再次下载 / 再次发送这些存档**。
- **你的 PS5，你来命名**：为每台 PS5 设置名称和颜色；侧边栏显示
  **GarlicSaves 状态**（你所在队列中等待的任务、在线工作节点），点击即可打开
  每 5 秒刷新的完整统计面板：免费队列（等待任务与 500 个任务上限的对比，已满
  或关闭时显示红色），或使用优先队列时你的优先任务，以及 GarlicSaves 的所有
  数据。侧边栏和面板显示同一个队列。
- **PS5 错误说明**：当 PS5 因错误结束传输时，日志和窗口会显示错误代码（如
  NW-102264）、含义以及处理方法。上传为其他账号重新签名的存档前会先询问。
- **设置迁移到另一台电脑**（导出和导入，从不包含 GarlicSaves 密钥和配对），
  可**手动添加任意账号 ID**，支持键盘快捷键，日志带搜索和筛选。
- **任意磁盘上的存档库**：位于 FAT32 或 exFAT 磁盘（U 盘、SD 卡）上的存档库
  也能使用；磁盘无法链接文件时会改为复制存档。
- **已提交到上游的修复**
  - “Remember PS5 pairing”：PS5 拒绝的配对会被搁置，应用重新配对，而不是每次
    启动都以“download backend exited with status 1”失败
    （[#74](https://github.com/earthonion/GarlicTransfer/pull/74)，已包含在 GarlicTransfer 0.4.23）。
  - PS5 在你下载后重新编号存档时，上传不再以“save manifest for entry …
    contains no files”失败
    （[#45](https://github.com/earthonion/GarlicTransfer/issues/45)，来自 [#65](https://github.com/earthonion/GarlicTransfer/pull/65)）。
  - macOS 版本自带 Python，浏览器无法打开时仍可授权安装
    （[#66](https://github.com/earthonion/GarlicTransfer/pull/66)）。
- **设置中的 GarlicSaves 优先队列**：查看账号是否有优先权、方案、剩余天数、
  结束日期和续订情况，并可在应用窗口中开通、续订、管理或取消，就像 iPhone
  应用的支持者卡片一样。
- **清楚的密钥 Oracle 错误**：当已越狱 PS5 上的 GarlicWorker 没有返回密钥
  （“0/40 bytes”）时，应用会指出是密钥 Oracle 的问题，并建议检查它或重新打开
  **使用远程 Oracle**；关闭时，设置 → Oracle 会说明密钥来自哪里。
- **Android**：所有版本使用同一个签名密钥（从 0.5.0 起可直接覆盖安装更新），
  拥有与上游不同的应用 ID，可把**全部备份**到 ZIP 并恢复，熄屏时下载继续进行，
  APK 仅 1.4 MB。
- **Android**：电源键步骤适用于 PS5 固件 14.40 及更高版本，会话日志中的
  **技术细节**（以及**复制日志**）会显示传输在哪里停止。
- **适合新手的 Android 版**：**帮助**页面用带标注的截图讲解每个步骤；在已
  root 的手机上，**授予 root** 会弹出上传所需的 Magisk、KernelSU 或 APatch
  请求；即使在 Android 虚拟机中也能找到 PS5（先找记住的 PS5，再逐个尝试网络
  中的地址）。
- 对网络适配器不支持 IPv6 的硬件 ID 3 PS5，**通过 IPv4 上传**
  （[#72](https://github.com/earthonion/GarlicTransfer/issues/72)）。
- **更稳定的 GarlicSaves 任务**：服务器繁忙或短暂无法访问时不再结束数据传输
  会话。请求会重试并有时间限制，HTML 错误页面会被简化为一行可读文字。
- **与官方应用并存**：拥有独立的数据文件夹、安装包和更新渠道；只导入一次你的
  设置，也绝不会把上游版本当作“更新”推送。
- **设置中的支持卡片**，附有项目背后各位的 Ko-fi 页面。
- **诊断工具**：`poc/dt_roundtrip_diff.py`（[#5](https://github.com/earthonion/GarlicTransfer/pull/5)）比较同一存档的两次下载，
  现已支持当前的 `Saves/` + `Transfer-Metadata/` 结构。
- **原生 iOS 移植**（[#70](https://github.com/earthonion/GarlicTransfer/pull/70)，alpha）和 Android 移植，与桌面应用并行。
- **面向开发者**：`npm run verify`（语法检查、ESLint、渲染进程共享全局变量
  检查，以及 Node、Python 和原生工作程序测试）、
  [架构指南](../docs/ARCHITECTURE.md)和[更新日志](../CHANGELOG.md)。

## 功能

- 在局域网中查找 PS5 主机，或手动输入 IP 地址。
- 只需配对一次 PS5，之后即可从主界面浏览其存档。
- 下载一个或多个存档；保持会话打开以继续下载。
- 一次把多个存档上传给你选择的用户。
- 本地存档库，支持搜索、导入、导出和解密后的 ZIP 导出。
- 存档编辑器：解密、编辑文件、加密、为其他账号重新签名、ReRegion。
- **云备份**（PC、Android、iOS）：GarlicSaves Priority Queue 会员可获得 25 GB 空间在线保存加密存档，无需 PlayStation Plus。文件只发送到 GarlicSaves，绝不会发给索尼。
- **选择存档**：下载页面的“选择存档…”会显示游戏里的存档，只下载你想要的。**动画指南**演示在 PS5 上的操作，顶部的**进度条**（Android 和 iOS 也有）显示每一步。
- **Save Editor** 页面：Grand Theft Auto VI, V, Need for Speed Rivals, Hot Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered, Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring, Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero, Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag Resynced), 7 Days to Die, The Witcher 3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4 (2005 + remake), 5, 6, 7, Village, Requiem（PS4 和 PS5 存档）。属性、带 3D 图片的全部物品、储物箱、首领、技能，以及快速更改：无敌、无限弹药、奖杯所需条件。每项更改都会列出，写入前可以撤销。基于 [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) 和 [@alfizari](https://github.com/alfizari) 的编辑器；其余为我们自制，见 [save-editors](../src-tauri/core/data/save-editors/README.md)。
  - **GTA VI**：3D 显示车库里的汽车（添加、改装件、漆面、车牌），以及其他角色的外观。**战神**：可编辑属性的符文。**血源诅咒**：血晶石、Gem Forge、圣杯。
  - **GTA V**：金钱、武器、服装、809 辆载具（含 GTA 在线模式的载具）的喷漆与改装件、任务、Strangers and Freaks、导演模式。
  - 库中的存档按账户和存档位排列，并显示 PS5 用户的名称。
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). 这是修改版，不是官方版本：原作者没有制作、检查或支持它。
- **引导式存档** 页面：用社区存档（GarlicSaves 的 Save DB）或自己的存档替换 PS5 存档，并先备份原存档。使用本地工作机（已越狱的 PS5）时，一切都留在你的网络中，无需 GarlicSaves 账号；只有在你主动查找社区存档时才会连接 GarlicSaves。
- 皮肤（Spicy Garlic、Chill Onion、Onion、Green Onion、Evil Onion、Classic）
  和社区插件，见 [SKINS.md](../docs/SKINS.md)。
- 界面支持 25 种语言：English、Čeština、Dansk、Deutsch、Ελληνικά、Español、
  Suomi、Français、Magyar、Bahasa Indonesia、Italiano、日本語、한국어、
  Norsk bokmål、Nederlands、Polski、Português（巴西和葡萄牙）、Română、
  Русский、Svenska、Türkçe、Українська、简体中文和繁體中文。
- 离线显示 PS4/PS5 游戏名称，数据来自
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles)。
- Monster Hunter Wilds：在存档编辑器中打开 `data001Slot.bin` 时，以只读方式
  列出每位猎人的道具箱、道具袋和装备组合中的物品
  （[#73](https://github.com/earthonion/GarlicTransfer/pull/73)，不含 Ollama 助手）。

## 下载

在[发布页面](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)获取最新版本：

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| 系统 | 文件 |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe`（安装版）或 `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe`（免安装，可从任意文件夹运行；每个版本首次启动时解压一次，之后立即启动） |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk`（上传需要 root） |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa`（alpha，ad-hoc 签名：用 SideStore、AltStore、Sideloadly 或 iloader 安装） |

iOS 应用由 [`ios/`](../ios/README.md) 构建。它由 [@jxzvyy](https://github.com/jxzvyy)（原 jxz4y）开创，作者已于 2026 年 12 月停止开发：从 0.6.4 版本起在此维护（[维护者指南](../ios/MAINTAINER_GUIDE.md)）。它与其他应用使用相同的版本号，并从本仓库的发行版获取更新。Angel Garlic 和 Enhanced Garlic 可作为备用图标。

> **还在使用 0.6.3 或更早版本？** 请直接覆盖安装一次 0.6.4：旧版应用在一个已不存在的仓库中查找更新。你的存档和设置会保留。

要在 iPhone 上获取更新，请在 iPhone 上打开以下任一按钮，把源添加到你的签名
应用：

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>手动复制的源地址</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- 如果签名应用中仍有 jxz4y 的旧源，请将其删除：它已不再响应，而且签名应用可能会拒绝同一应用的第二个源。
- 不支持 AltStore PAL；请使用 AltStore Classic 或 SideStore。
- Sideloadly 和 iloader 则直接安装发布页面中的 IPA（无需源）。

</details>

Windows 安装版、便携版 exe 和 AppImage / `.deb` / macOS 会通过启动时的提示，或设置底部的
**检查更新**自动更新。

你需要让 PS5 和电脑处于同一局域网，并拥有 GarlicSaves 账号或用于本地 Oracle
的已越狱 PS5。

> **GarlicSaves**: 免费队列最多容纳 500 个等待中的任务，由所有人共享。排满后会关闭一段时间，然后自动重新开放。优先任务使用独立队列。配对和传输使用 PPR 密钥：目前每 12 小时有 15 个免费。剩余数量见 GarlicSaves 的 Account 页面。云空间包含在自动续订的月度方案以及 65 天、4 个月和 1 年方案中。 [Priority Queue](https://garlicsaves.com/donate/priority).

## 快速开始

主机页面上的**入门**清单会引导你完成以下步骤，每完成一步就变成绿色：

1. 在**设置 → Oracle**中点击**授权此安装**，并用你的
   [GarlicSaves](https://garlicsaves.com/register) 账号确认。
2. 在**主机**页面点击**查找 PlayStation**，选择你的主机并配对。
3. 用**下载**把存档复制到电脑，用**上传**把它们发送回去。要替换 PS5 上已有的
   存档，请使用上传页面上的**替换 PS5 上已有的存档**。

**在 Android 上**，点击顶部的 **?**（或发现页面上的**新用户？了解使用方法**）：
帮助页面会用带标注的截图讲解每个步骤。下载无需 root；上传需要 root，上传页面
上的**授予 root**会弹出 root 请求（Magisk、KernelSU 或 APatch）。在 Android
虚拟机中，如果搜索不到，请输入 PS5 的 IP 地址。

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[用户指南](../docs/USER-GUIDE.md)涵盖每个步骤、账号 ID 与配对选项、上传、本地
存档库以及故障排除说明。

<details>
<summary><b>活动日志</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves 免费队列实时状态</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>设置：GarlicSaves 优先队列</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>设置 → Oracle：设置已越狱的 PS5</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves 统计（每 5 秒刷新）</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>设置：支持项目</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## 从源码构建

要求：Rust, Node.js 22+（推荐 22）、Python 3.10+。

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
| `npm run verify` | 执行以下全部检查，与 CI 相同。 |
| `npm run lint` | ESLint 和渲染进程共享全局变量检查。 |
| `npm test` | Node、PowerShell（如已安装）、Python 和原生工作程序测试。 |
| `npm run preview` | 在浏览器中通过 http://127.0.0.1:4173/ 预览界面，使用模拟的主机和存档（`?language=zh-CN`、`&page=settings`、`&skin=cmp`；换端口：`npm run preview -- 4174`）。不会连接 PS5，也不会写入 `config.ini`。 |
| `npm run dist` / `dist:portable` | 安装包（内置的 Windows Python 见 [build/windows/build.bat](../build/windows/build.bat)）。 |

在 Linux 上，上传会通过 `pkexec`（PolicyKit）绑定 1004–1006 端口；请勿以 root
身份运行整个应用。

项目结构：

| 文件夹 | 内容 |
| --- | --- |
| `src-tauri/`, `src/` | 桌面应用；`src/enhanced/` 包含 GarlicTransfer Enhanced 新增的全部内容 |
| `poc/` | Python 后端（数据传输协议、存档库、存档编辑器） |
| `android/`、`ios/` | 移动端移植 |
| `build/` | 打包资源（图标、Linux、macOS、`build/windows/`） |
| `scripts/` | 检查、翻译工具、测试运行器 |
| `tests/node/`、`tests/python/`、`tests/powershell/` | 测试；`tests/TESTING-COMMUNITY.md` 是测试者说明 |
| `readme/` | 本 README 的其他 24 种语言版本 |
| `examples/` | 皮肤示例和模板 |
| `docs/` | 用户指南、架构、皮肤格式、报告 |

你的设置、GarlicSaves 凭据、存档和日志（`config.ini`、`dt_downloads/`、
`*.log`）都会被 Git 忽略，因此不会出现在提交中。

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) 说明了 Tauri 应用、Python 后端
和 Oracle 如何协同工作，以及如何合并上游 GarlicTransfer 的新版本。

## 支持项目

GarlicTransfer Enhanced 是免费的。如果它保住了你的进度，你可以支持让它成为
可能的人：

| 谁 | 做了什么 | 支持 |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer、GarlicSaves 及其托管 | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | 志愿工作节点队列 | [优先队列](https://garlicsaves.com/donate/priority)（任务更快；应用内：设置 → GarlicSaves 优先队列） |

同样的链接也在**设置 → 支持项目**中。

## 致谢

GarlicTransfer Enhanced 的存在离不开 GarlicTransfer 和以下各位。每次发布也会
列出他们。

- [@earthonion](https://github.com/earthonion)：GarlicTransfer、GarlicSaves 和志愿工作节点网络
  （[Ko-fi](https://ko-fi.com/earthonion)）。应用图标是对
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  中 GarlicSaves 大蒜图案的现代化重绘（`build/branding/garlic-enhanced.svg`）。
- [@SkillerCMP](https://github.com/SkillerCMP)（Skiller）：上游的皮肤、CMP 布局、存档编辑器等众多内容，
  以及 Enhanced 中的 [#71](https://github.com/earthonion/GarlicTransfer/pull/71)
  （配对 / 重新配对 / 移除配对，存档编辑器文件移出 AppData）。
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y)：iOS 应用（[#70](https://github.com/earthonion/GarlicTransfer/pull/70)，至 [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) 的 0.4.30 版本）及其维护指南的作者；现由 [@Rival99900](https://github.com/Rival99900) 维护。
- [@m2k7m](https://github.com/m2k7m)：[ReRegion](https://github.com/m2k7m/re-region-web)，供 iOS 应用使用。
- **nobunaga_ita**（Discord）：在已越狱的 PS5 上测试本地工作程序。
- [@Rival99900](https://github.com/Rival99900)：GarlicTransfer Enhanced（[Ko-fi](https://ko-fi.com/rival960)）。
- 上游贡献者：[@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911)，以及所有在 Discord 上报告问题或发送日志的人。
- 合并到 Enhanced 的拉取请求：[@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71))，以及来自
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73) 的 Wilds 物品读取功能。
- Monster Hunter Wilds 物品名称：[@kvasszn](https://github.com/kvasszn) 的 [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor)。
- 存档编辑器：[@alfizari](https://github.com/alfizari) 的 Dark Souls I、II、III，Elden Ring 和 Nightreign 编辑器（Apache-2.0 和 MIT），在 `src-tauri/core/src/save_editors/` 中重写。
- PS4/PS5 游戏数据：[@andshrew](https://github.com/andshrew) 的 [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles)（MIT）。

## 许可证

GPL-3.0，与 GarlicTransfer 相同。见 [LICENSE](../LICENSE)。随附的游戏名称数据保留其
自己的 MIT 许可证（[data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)）。
