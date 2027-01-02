<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**脱獄なしで、PS5 のセーブデータを PC にダウンロードし、また PS5 に戻せます。**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | **日本語** | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*[英語版 README](../README.md) の翻訳です。内容に違いがある場合は英語版が優先されます。*

GarlicTransfer Enhanced は、earthonion による [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
のフォークです。Sony のデータ転送（Data Transfer）プロトコルで PS5 と通信し、
セーブコンテナを PC にダウンロードして編集し、最新ファームウェアのコンソールへ
送り返します。PPR キーは GarlicSaves のボランティアワーカー、またはあなた自身の
脱獄済み PS5 から取得します。

> [!NOTE]
> **PS5 は最新ファームウェアである必要があります。** このツールでは Sony の
> サーバーをブロックする DNS を使わないでください（GarlicTransfer と同じ注意です）。

> [!IMPORTANT]
> これは研究用ソフトウェアです。**アップロード前にセーブデータをバックアップ
> してください。** アップロードはコンソール上のデータを上書き・削除することがあり、
> 手順の中で先に元のセーブデータを削除するよう求められます。理由はアプリの
> **ヘルプ** ページで説明しています。

> [!NOTE]
> GarlicTransfer Enhanced は公式の GarlicTransfer と並べてインストールできます。
> 初回起動時に、GarlicTransfer の設定、保存済みのアカウント名、PS5 のペアリングを
> コピーします。セーブデータは `Documents/GarlicTransferEnhanced` に保存され、
> ライブラリページで `Documents/GarlicTransfer` のセーブデータをコピーできます
> （元のファイルは残ります）。新しいインストールは **設定 → Oracle** で一度
> 認証してください。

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

## Enhanced で追加されたもの

GarlicTransfer 0.4.38 との比較です。Enhanced のバージョンは GarlicTransfer の番号に
合わせ、その最新版より上になるようにしているため、最初のバージョンは
**0.4.30** です。

- **初心者向け**
  - 既定のスキンは Garlic Classic です。
  - コンソールページの「はじめに」チェックリスト、ダウンロードとアップロードの
    「しくみ」の手順、検索付きの **ヘルプ** ページ（初めての転送、安全性、
    GarlicSaves、OFW と JB、PS4 セーブ、アカウント ID、よくあるメッセージ）、
    個人情報を含まないバグレポートを書き出す **問題を報告** フォーム。
  - PS5 上に既にあるセーブデータを置き換えるための、アップロードページの
    アシスタント（コピーを残す、PS5 で削除する、アップロードする）。
  - 読みやすいカラーのアクティビティログ：転送の各ステップをわかりやすい言葉で
    表示（セーブ一覧を受信、ダウンロード準備完了、セーブを送信、PS5 がデータ転送を
    終了）。よくあるエラーには明確な一文、プロトコルの行は「技術的な詳細を表示」
    のときだけ。
  - Windows のメッセージボックスではなく、スキンの色に合わせたアプリ独自の
    確認ダイアログ。
  - 25 言語のインターフェース。
- **セーブデータの日付を保持**：PS5 に送ったセーブデータは 1970/1/1 ではなく本来の
  日付を表示し、ダウンロードしたファイルにも PS5 上の日付が残ります。
- **PS4 の外部セーブをキーと一緒に**：**外部セーブを追加…** はセーブデータと
  その `.bin` をまとめて受け取り、選んだセーブの隣にある `.bin` を自動で追加
  します。ドラッグ＆ドロップでも同じです。
- **キューを待てるペアリング**：**設定 → ペアリングの最大待ち時間** を 5〜30 分に
  設定できます（PC、Android、iOS）。GarlicSaves のキューが長くてもペアリングが
  途中で切れなくなりました。
- **1 つずつ送信**：セーブごとに別々の転送になり、失敗しても次のセーブは
  止まりません。履歴ではキューがまとめて表示されます。
- 参照後の **ライブラリと比較**（PS5 のみ、この PC のみ、両方）と
  **足りないものをダウンロード**。ライブラリのフィルター（PS5 / PS4、サイズ）と
  並べ替え。セーブのスターとメモをライブラリ一覧と履歴にも表示。
- 新しいバージョンをテストする人のための、ヘルプの **テスターモード**
  （[テスター向けシート](../tests/TESTING-COMMUNITY.md) を参照）。Chromebook では、
  PS5 から Linux アプリには接続できないことを説明し、Android アプリへのリンクを
  表示します。
- **GarlicSaves 無料キューをリアルタイム表示**：ダウンロード、アップロード、ヘルプの各ページに、無料キューが閉鎖中・開放中・満杯のどれか、満杯のキューがいつ再開するかを表示し、再開するとカードが緑になります。閉鎖中は転送がすぐに止まり、わかりやすいメッセージが出ます（Priority Queue メンバーは続行）。**設定 → Oracle → 脱獄済み PS5 を設定…** はヘルパーを脱獄済み PS5 に送り、キーとセーブサービスをテストしてから、アプリをそちらに切り替えます。
- **PS5 が見つからない？** ヘルプが 5 つのステップ（PS5 と同じネットワーク、
  ファイアウォール、空きポート、IPv6 リンクローカル、VPN）で確認し、それぞれを
  緑・オレンジ・赤と対応する操作で示し、指定したアドレスの PS5 も確認します。
  Windows では **ネットワークを修復** が、よくある原因（Windows ファイアウォールの
  画面でキャンセルした、パブリックネットワーク、ポータブル版の古いルール）を
  1 回の管理者承認で直します。ルーターがネットワーク全体の検索を落とす場合は、
  ネットワーク内の各アドレスに順に問い合わせます。
  [docs/network-setup.md](../docs/network-setup.md) を参照してください。
- **何をすればよいかがわかるエラー**：インターフェースの言語で簡単なタイトルと
  手順を表示し、よくあるエラーにはヘルプの回答もあります。**PS5 の画面に
  コードが出た？** では、ヘルプに入力した PS5 のコードを説明し、
  [GarlicSaves のエラー検索](https://garlicsaves.com/tools/error-lookup) への
  リンクも表示します。アクティビティログは起動ごとに 1 ファイルとしてディスクにも
  保存され、クラッシュは次回起動時に報告されます。
- **アップデートを自動インストール**（Windows インストーラー版、Windows
  ポータブル exe、Linux AppImage / .deb, macOS）：新しいバージョンをダウンロードし、
  チェックサムを確認してインストールし、再起動します。
- **PS5 を追跡**：転送のたび、また待機中は 30 秒ごとに、選んだ PS5 が応答するか
  確認するので、PS5 を再起動した直後でもすぐにペアリングできます。
- **起動が速く、サイズも小さく**：0.6.0 から、Electron の代わりに Tauri、Rust、TypeScript で作られています。Windows のポータブル exe は 113 MB から 26 MB になりました。
- **アップロードが止まらない**：セーブ送信後に PS5 がデータ転送を閉じると、
  「another transfer is already running」でアプリが固まるのではなく、
  アップロードが終了します。転送中にアプリがエミュレートするコンソールが、
  2 台目の PS5 として表示されることもなくなりました。
- **バックアップと送信をもっと速く**：ワンクリックで **すべてのセーブを
  バックアップ**。セーブファイル、フォルダー、ZIP をアップロードページに
  ドロップでき、「アップロードを準備」の前でも使えます。PS5 が送るファイル名は
  一部の既知の拡張子だけでなく、すべて保持されます（Phasmophobia、「.txt」、
  「.json」…）。外部セーブは PS5（PPSA）または PS4（CUSA）のゲーム ID を受け付け、
  ファイルとサイズを表示します。セーブ ZIP はフォルダー内にファイルがあっても
  構いません。アップロード準備中にダウンロードへ戻っても、セーブ一覧は開いた
  ままです。
- **わかりやすいアップロード一覧**：セーブを PS5 ユーザーごとにまとめ、別の
  アカウントのライブラリのセーブはそのアカウント名の下に表示し、
  **ユーザーを更新** で PS5 に追加したばかりのユーザーを読み込めます。
- ダウンロードとアップロードすべての **履歴**（PS5、ユーザー、セーブ、時刻、
  失敗の理由）と、**これらのセーブを再ダウンロード / 再送信**。
- **あなたの PS5 に、あなたの名前を**：PS5 ごとに名前と色を設定でき、サイドバーに
  **GarlicSaves の状態**（あなたのキューで待機中のジョブ、オンラインのワーカー）
  を表示。クリックひとつで 5 秒ごとに更新される統計パネルを開けます：無料キュー
  （待機中のジョブと上限 500 件の比較、満杯または閉鎖中は赤）、または
  Priority Queue 利用時はあなたの優先ジョブ、さらに GarlicSaves のすべての数値。
  サイドバーとパネルは同じキューを表示します。
- **PS5 のエラーを解説**：PS5 がエラーで転送を終えると、ログとウィンドウに
  コード（NW-102264 など）、その意味、対処方法を表示します。別のアカウント用に
  再署名したセーブをアップロードする前には確認が入ります。
- **設定を別の PC へ**（エクスポートとインポート。GarlicSaves のキーとペアリング
  は含みません）、**手入力で追加したアカウント ID**、キーボードショートカット、
  検索とフィルター付きのログ。
- **どのドライブでもライブラリ**：FAT32 や exFAT のドライブ（USB メモリ、SD
  カード）上のライブラリも使えます。ファイルをリンクできないドライブでは
  セーブをコピーします。
- **上流に送った修正**
  - 「Remember PS5 pairing」：PS5 が拒否したペアリングは脇に置かれ、アプリが
    ペアリングし直します。起動のたびに「download backend exited with status 1」
    で失敗することはなくなりました
    （[#74](https://github.com/earthonion/GarlicTransfer/pull/74)、GarlicTransfer 0.4.23 に収録）。
  - ダウンロード後に PS5 がセーブの番号を振り直した場合でも、「save manifest for
    entry … contains no files」でアップロードが失敗しなくなりました
    （[#45](https://github.com/earthonion/GarlicTransfer/issues/45)、[#65](https://github.com/earthonion/GarlicTransfer/pull/65) より）。
  - macOS 版は独自の Python を同梱し、ブラウザーが開けなくてもインストールを
    認証できます（[#66](https://github.com/earthonion/GarlicTransfer/pull/66)）。
- **設定内の GarlicSaves Priority Queue**：アカウントに優先権があるか、プラン、
  残り日数、終了日、更新を確認でき、iPhone アプリのサポーターカードのように
  アプリのウィンドウ内で購入・更新・管理・解約できます。
- **わかりやすいキーオラクルのエラー**：脱獄済み PS5 上の GarlicWorker がキーを
  返さない（「0/40 bytes」）とき、キーオラクルの問題だと示し、確認するか
  **リモートオラクルを使用** を再度オンにするよう案内します。オフのときは
  設定 → Oracle にキーの取得元が表示されます。
- **Android**：すべてのバージョンで同じ署名キー（0.5.0 以降は上書きで
  アップデート可能）、上流とは別のアプリ ID、ZIP への **すべてをバックアップ**
  と復元、画面オフでも続くダウンロード、1.4 MB の APK。
- **Android**：電源ボタンの手順は PS5 ファームウェア 14.40 以降で動作し、
  セッションログの **技術的な詳細**（**ログをコピー** 付き）で転送が止まった
  場所がわかります。
- **初心者向けの Android**：**ヘルプ** ページが印付きのスクリーンショットで各手順を
  説明します。root 化した端末では **root を許可** で、アップロードに必要な
  Magisk、KernelSU、APatch の確認画面を開きます。Android の仮想マシンからでも
  PS5 を見つけられます（記憶した PS5、次にネットワーク内の各アドレス）。
- ネットワークアダプターに IPv6 がないハードウェア ID 3 の PS5 へ
  **IPv4 でアップロード**（[#72](https://github.com/earthonion/GarlicTransfer/issues/72)）。
- **より安定した GarlicSaves ジョブ**：サーバーが混雑していたり一時的に接続
  できなかったりしても、データ転送のセッションは終わりません。リクエストは
  時間制限付きで再試行され、HTML のエラーページは読みやすい 1 行にまとめられます。
- **公式アプリと共存**：独自のデータフォルダー、インストーラー、更新チャンネルを
  持ち、設定のインポートは一度だけ。上流の版を「アップデート」として案内する
  ことはありません。
- プロジェクトを支える人たちの Ko-fi ページを載せた、設定内の **サポートカード**。
- **診断ツール**：`poc/dt_roundtrip_diff.py`（[#5](https://github.com/earthonion/GarlicTransfer/pull/5)）で同じセーブの 2 回の
  ダウンロードを比較できます。現在の `Saves/` + `Transfer-Metadata/` 構成に対応。
- デスクトップアプリと並ぶ **ネイティブ iOS 版**（[#70](https://github.com/earthonion/GarlicTransfer/pull/70)、アルファ）と
  Android 版。
- **開発者向け**：`npm run verify`（構文チェック、ESLint、レンダラーの共有
  グローバルのチェック、Node・Python・ネイティブワーカーのテスト）、
  [アーキテクチャガイド](../docs/ARCHITECTURE.md)、[変更履歴](../CHANGELOG.md)。

## 機能

- ネットワーク上の PS5 を探す、または IP アドレスを手入力。
- PS5 を一度ペアリングすれば、ホーム画面からセーブを参照可能。
- 1 つまたは複数のセーブをダウンロード。セッションを開いたまま続けられます。
- 選んだユーザーへ複数のセーブを一度にアップロード。
- 検索、インポート、エクスポート、復号済み ZIP のエクスポートができる
  ローカルライブラリ。
- セーブエディター：復号、ファイル編集、暗号化、別アカウント用の再署名、
  ReRegion。
- **クラウドバックアップ**（PC、Android、iOS）：GarlicSaves の Priority Queue メンバーは、PlayStation Plus がなくても、暗号化されたセーブを 25 GB までオンラインに保存できます。送り先は GarlicSaves で、Sony ではありません。
- **セーブを選んでダウンロード**：ダウンロードページの「セーブを選ぶ…」でゲーム内のセーブを表示し、欲しいものだけをダウンロードできます。**アニメーションのガイド**がPS5での操作を示し、上部の**進行バー**（AndroidとiOSにも対応）が各手順を表示します。
- **Save Editor** ページ：Grand Theft Auto VI, V, Need for Speed Rivals, Hot Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered, Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring, Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero, Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag Resynced), 7 Days to Die, The Witcher 3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4 (2005 + remake), 5, 6, 7, Village, Requiem（PS4・PS5のセーブデータ）。能力値、3D画像付きの全アイテム、保管箱、ボス、スキル、そして無敵・弾薬無限・トロフィーの条件などのクイック変更。変更はすべて一覧に表示され、書き込む前に取り消せます。[@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) と [@alfizari](https://github.com/alfizari) のエディターが元で、ほかは自作です。[save-editors](../src-tauri/core/data/save-editors/README.md) を参照。
  - **GTA VI**：ガレージの車を3Dで表示（追加、パーツ、塗装の仕上げ、ナンバープレート）、ほかの人物の見た目。**God of War**：能力値を編集できるルーン。**Bloodborne**：血晶石、Gem Forge、聖杯。
  - **GTA V**：お金、武器、服、809台の乗り物（GTAオンラインのものも）の塗装とパーツ、ミッション、不審者と変人、ディレクターモード。
  - ライブラリのセーブは、PS5ユーザーの名前付きで、アカウントとスロットごとに並びます。
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). これは改変版で、公式版ではありません。原作者は制作、確認、サポートを行っていません。
- **ガイド付きセーブ** ページ：PS5のセーブデータを、コミュニティのもの（GarlicSavesのSave DB）や自分のものに置き換えます。先に元のデータをバックアップします。ローカルワーカー（ジェイルブレイク済みPS5）を使うと、GarlicSavesアカウントなしですべてがネットワーク内で完結します。GarlicSavesに接続するのは、自分でコミュニティのセーブデータを検索したときだけです。
- スキン（Spicy Garlic、Chill Onion、Onion、Green Onion、Evil Onion、Classic）と
  コミュニティのアドイン。[SKINS.md](../docs/SKINS.md) を参照。
- 25 言語のインターフェース：English、Čeština、Dansk、Deutsch、Ελληνικά、
  Español、Suomi、Français、Magyar、Bahasa Indonesia、Italiano、日本語、한국어、
  Norsk bokmål、Nederlands、Polski、Português（Brasil と Portugal）、Română、
  Русский、Svenska、Türkçe、Українська、简体中文、繁體中文。
- [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) による
  オフラインの PS4/PS5 ゲーム名。
- モンスターハンターワイルズ：セーブエディターで `data001Slot.bin` を開くと、
  各ハンターのアイテムボックス、ポーチ、装備セットのアイテムを読み取り専用で一覧
  表示（[#73](https://github.com/earthonion/GarlicTransfer/pull/73)、Ollama
  アシスタントは除く）。

## ダウンロード

最新版は [リリースページ](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest) から入手できます：

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| システム | ファイル |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe`（インストーラー）または `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe`（インストール不要、どのフォルダーからでも実行可能。各バージョンの初回起動時に一度だけ展開し、以降はすぐに起動） |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk`（アップロードには root が必要） |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa`（アルファ、ad-hoc 署名：SideStore、AltStore、Sideloadly、iloader でインストール） |

iOS アプリは [`ios/`](../ios/README.md) からビルドされます。[@jxzvyy](https://github.com/jxzvyy)（旧 jxz4y）が始めたもので、2026年12月に開発を終えました。バージョン 0.6.4 からはここで保守しています（[メンテナー向けガイド](../ios/MAINTAINER_GUIDE.md)）。バージョン番号はほかのアプリと同じで、更新はこのリポジトリのリリースから取得します。Angel Garlic と Enhanced Garlic は代替アイコンとして選べます。

> **0.6.3 以前をお使いですか？** 一度だけ 0.6.4 を上書きインストールしてください。アプリはすでに存在しないリポジトリで更新を探していました。セーブデータと設定は残ります。

iPhone でアップデートを受け取るには、iPhone で次のいずれかのボタンを開き、
署名アプリにソースを追加してください：

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>手動でコピーするソース URL</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- 署名アプリに jxz4y の古いソースが残っている場合は削除してください。もう応答せず、同じアプリの 2 つ目のソースを署名アプリが拒否することがあります。
- AltStore PAL には対応していません。AltStore Classic か SideStore を使って
  ください。
- Sideloadly と iloader は、ソースを使わずリリースの IPA を直接インストールします。

</details>

Windows のインストーラー版、ポータブル exe、AppImage / `.deb` / macOS は、起動時の案内または設定の
一番下にある **アップデートを確認** から自動で更新されます。

PS5 と PC を同じローカルネットワークに置き、GarlicSaves アカウントか、ローカル
オラクル用の脱獄済み PS5 のどちらかが必要です。

> **GarlicSaves**: 無料キューに入る待機中のジョブは全員で最大 500 件です。いっぱいになるとしばらく閉じ、自動で再開します。優先ジョブは別のキューを使います。ペアリングと転送は PPR キーを使います。今は 12 時間ごとに 15 個が無料です。残りは GarlicSaves の Account ページで確認できます。クラウドは、自動更新の月額プランと、65 日、4 か月、1 年のプランに付いています。 [Priority Queue](https://garlicsaves.com/donate/priority).

## クイックスタート

コンソールページの **はじめに** チェックリストが次の手順を案内し、完了した
手順を緑にします：

1. **設定 → Oracle** で **このインストールを認証** をクリックし、
   [GarlicSaves](https://garlicsaves.com/register) アカウントで承認します。
2. **コンソール** で **PlayStation を探す** をクリックし、コンソールを選んで
   ペアリングします。
3. **ダウンロード** でセーブを PC にコピーし、**アップロード** で送り返します。
   PS5 上に既にあるセーブを置き換えるには、アップロードページの
   **PS5 に既にあるセーブを置き換える** を使ってください。

**Android では**、上部の **?**（または「見つける」の **はじめての方へ：使い方を
見る**）をタップしてください。ヘルプページが印付きのスクリーンショットで各手順を
説明します。ダウンロードは root なしで動作します。アップロードには root が必要で、
アップロードページの **root を許可** で root の確認画面（Magisk、KernelSU、
APatch）が開きます。Android の仮想マシンでは、検索で見つからない場合に PS5 の
IP アドレスを入力してください。

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[ユーザーガイド](../docs/USER-GUIDE.md) では、各手順、アカウント ID とペアリングの
オプション、アップロード、ローカルライブラリ、トラブルシューティングを説明して
います。

<details>
<summary><b>アクティビティログ</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves 無料キューのリアルタイム表示</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>設定：GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>設定 → Oracle：脱獄済み PS5 の設定</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves の統計（5 秒ごと）</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>設定：プロジェクトを支援</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## ソースからビルド

必要なもの：Rust、Node.js 22 以上（22 推奨）、Python 3.10 以上。

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| コマンド | 用途 |
| --- | --- |
| `npm run verify` | 以下すべて（CI と同じ）。 |
| `npm run lint` | ESLint とレンダラーの共有グローバルのチェック。 |
| `npm test` | Node、PowerShell（インストール済みの場合）、Python、ネイティブワーカーのテスト。 |
| `npm run preview` | シミュレートしたコンソールとセーブで、ブラウザー（http://127.0.0.1:4173/）にインターフェースを表示（`?language=ja`、`&page=settings`、`&skin=cmp`。別のポート：`npm run preview -- 4174`）。PS5 には接続せず、`config.ini` も書き込みません。 |
| `npm run dist` / `dist:portable` | インストーラー（同梱の Windows 用 Python は [build/windows/build.bat](../build/windows/build.bat) を参照）。 |

Linux では、アップロード時に `pkexec`（PolicyKit）で 1004〜1006 番ポートを
使います。アプリ全体を root で実行しないでください。

プロジェクト構成：

| フォルダー | 内容 |
| --- | --- |
| `src-tauri/`, `src/` | デスクトップアプリ。`src/enhanced/` に GarlicTransfer Enhanced の追加分がすべて入っています |
| `poc/` | Python バックエンド（データ転送プロトコル、ライブラリ、セーブエディター） |
| `android/`、`ios/` | モバイル版 |
| `build/` | パッケージング用リソース（アイコン、Linux、macOS、`build/windows/`） |
| `scripts/` | チェック、翻訳ツール、テストランナー |
| `tests/node/`、`tests/python/`、`tests/powershell/` | テスト。`tests/TESTING-COMMUNITY.md` はテスター向けシート |
| `readme/` | この README のアプリの他 24 言語版 |
| `examples/` | スキンの例とテンプレート |
| `docs/` | ユーザーガイド、アーキテクチャ、スキン形式、レポート |

設定、GarlicSaves の認証情報、セーブ、ログ（`config.ini`、`dt_downloads/`、
`*.log`）は Git で無視されるので、コミットに含まれることはありません。

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) では、Tauri アプリ、Python
バックエンド、オラクルの関係と、上流 GarlicTransfer の新しいバージョンを
マージする方法を説明しています。

## プロジェクトを支援

GarlicTransfer Enhanced は無料です。進行状況を救えたなら、これを可能にしている
人たちを支援できます：

| 誰 | 担当 | 支援 |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer、GarlicSaves とそのホスティング | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | ボランティアワーカーのキュー | [Priority Queue](https://garlicsaves.com/donate/priority)（ジョブが速くなります。アプリ内：設定 → GarlicSaves Priority Queue） |

同じリンクは **設定 → プロジェクトを支援** にもあります。

## クレジット

GarlicTransfer Enhanced は GarlicTransfer と以下の方々のおかげで存在しています。
各リリースにも記載しています。

- [@earthonion](https://github.com/earthonion)：GarlicTransfer、GarlicSaves、ボランティアワーカーのネットワーク
  （[Ko-fi](https://ko-fi.com/earthonion)）。アプリアイコンは
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion) の
  GarlicSaves のニンニクを現代風に描き直したものです
  （`build/branding/garlic-enhanced.svg`）。
- [@SkillerCMP](https://github.com/SkillerCMP)（Skiller）：上流のスキン、CMP レイアウト、セーブエディターなど多数、
  さらに Enhanced の [#71](https://github.com/earthonion/GarlicTransfer/pull/71)
  （ペアリング / 再ペアリング / 削除、エディターのファイルを AppData の外へ）。
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y)：iOS アプリ（[#70](https://github.com/earthonion/GarlicTransfer/pull/70)、[jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) の 0.4.30 まで）と保守ガイドの作者。現在は [@Rival99900](https://github.com/Rival99900) が保守しています。
- [@m2k7m](https://github.com/m2k7m)：iOS アプリで使われている [ReRegion](https://github.com/m2k7m/re-region-web)。
- **nobunaga_ita**（Discord）：脱獄済み PS5 でローカルワーカーをテスト。
- [@Rival99900](https://github.com/Rival99900)：GarlicTransfer Enhanced（[Ko-fi](https://ko-fi.com/rival960)）。
- 上流のコントリビューター：[@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911)、そして Discord で問題を報告したりログを送ったりしてくれたすべての方。
- Enhanced に取り込んだプルリクエスト：[@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71))、
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73) のワイルズのインベントリ読み取り。
- モンスターハンターワイルズのアイテム名：[@kvasszn](https://github.com/kvasszn) の [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor)。
- セーブエディター：[@alfizari](https://github.com/alfizari) の Dark Souls I・II・III、Elden Ring、Nightreign 用エディター（Apache-2.0 と MIT）。`src-tauri/core/src/save_editors/` に書き直しています。
- PS4/PS5 のタイトルデータ：[@andshrew](https://github.com/andshrew) の [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles)（MIT）。

## ライセンス

GarlicTransfer と同じく GPL-3.0 です。[LICENSE](../LICENSE) を参照してください。
同梱のタイトルデータは独自の MIT ライセンスのままです
（[data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)）。
