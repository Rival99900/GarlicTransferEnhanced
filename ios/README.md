<h1 align="center">GarlicTransfer iOS</h1>

<p align="center">
  <strong>PS5 save management for iPhone and iPad.</strong><br>
  Download, manage, decrypt, encrypt, resign and transfer your saves.
</p>

<p align="center">
  <a href="https://github.com/jxz4y/GarlicTransfer-iOS/releases"><img src="https://img.shields.io/github/v/release/jxz4y/GarlicTransfer-iOS?style=flat" alt="Release"></a>
  <a href="https://github.com/jxz4y/GarlicTransfer-iOS/releases"><img src="https://img.shields.io/github/downloads/jxz4y/GarlicTransfer-iOS/total?style=flat&amp;color=brightgreen" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/iOS%20%2F%20iPadOS-17%2B-3478F6?style=flat" alt="iOS and iPadOS 17+">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/jxz4y/GarlicTransfer-iOS?style=flat&amp;color=blueviolet" alt="License"></a>
</p>

<p align="center">
  <a href="https://github.com/jxz4y/GarlicTransfer-iOS/releases"><img src="https://img.shields.io/badge/Download-IPA-24292f?style=for-the-badge" alt="Download IPA from Releases"></a>
  <a href="https://garlicsaves.com"><img src="https://img.shields.io/badge/GarlicSaves-Website-475569?style=for-the-badge" alt="GarlicSaves"></a>
</p>

<p align="center">
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=flat-square" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=flat-square" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=flat-square" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=flat-square" alt="Add source to LiveContainer"></a>
</p>

<p align="center">
  <a href="https://ko-fi.com/G3D32BVGRW"><img src="https://ko-fi.com/img/githubbutton_sm.svg" alt="Support jxz4y on Ko-fi"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> · <a href="#features">Features</a> · <a href="#getting-started">Getting started</a> · <a href="#credits">Credits</a>
</p>

## Features

| Feature | Description |
| --- | --- |
| **PS5 transfers** | Discover and pair your PS5, download original saves and upload compatible saves. |
| **Save processing** | Decrypt, encrypt and resign saves using authorized workers. |
| **Save library** | Organize saves, import and export ZIPs, edit decrypted saves in Files and keep original backups. |
| **PSN accounts** | Detect profiles, save account IDs and choose target accounts. |
| **ReRegion (Experimental)** | Prepare saves for different PPSA title IDs. |
| **Local JB Worker (Experimental)** | Use a compatible jailbroken PS5 for save processing or transfer keys. |
| **Personalization** | Custom themes, skins, fonts, Privacy Mode and five supported languages. |
| **Updates and activity** | Check for updates, manage your queue, view logs and access diagnostics. |

## Installation

> [!WARNING]
> **PS5 firmware and network requirements**
>
> Standard PS5 Data Transfer requires the latest PlayStation system software and access to PlayStation servers without blocking DNS.
>
> Do not update a separate jailbroken worker console to meet these requirements.

### Requirements

- iPhone or iPad running iOS or iPadOS 17 or newer.
- A compatible PS5 connected to the same local network through Wi-Fi or Ethernet.
- A GarlicSaves account with the necessary authorization if using remote services.
- A trusted signing app such as [SideStore](https://sidestore.io/), [AltStore Classic](https://faq.altstore.io/altstore-classic/your-altstore) or [Sideloadly](https://sideloadly.io/).

Your transfer console does not need to be jailbroken. The experimental local worker requires a compatible jailbroken PS5.

### Manual installation

1. Download the IPA from [Releases](https://github.com/jxz4y/GarlicTransfer-iOS/releases).
2. Sign and install it using your preferred signing method.
3. Open GarlicTransfer and allow Local Network access.

The IPA requires signing for your device. When updating, preserve the existing app data to keep your saves and settings.

Public update checks do not require a GitHub token.

### Sideload sources

Use the buttons at the top of this page to add the source through [AltDirect](https://github.com/StikDebug/altdirect), or copy the following URL into a compatible signing app:

```text
https://github.com/jxz4y/GarlicTransfer-iOS/releases/latest/download/sideload-source.json
```

The source lists public stable releases. Compatibility with ESign, KSign, Scarlet, LiveContainer and other signing apps may vary.

You can always download the IPA manually from Releases.

**AltStore PAL:** Not supported. The source is intended for AltStore Classic and compatible signing apps.

## Getting started

### 1. Connect and authorize

Locate your PS5 or enter its IP address manually. Follow the pairing instructions on your console.

Open **Settings → Oracle** and authorize GarlicSaves using your account and the displayed approval code.

Local save processing and the transfer Oracle can be configured independently.

### 2. Download saves

Open **Download Saves**, select the saves you want to back up and follow the instructions on your PS5.

Finish the transfer session when downloading is complete.

Original saves are stored in the app library and can be accessed through Files. You can also save detected PSN profiles without downloading saves.

### 3. Process saves

Choose an operation in **Saves**:

- **Decrypt:** Prepare an encrypted save for editing.
- **Encrypt:** Prepare a decrypted save for use with a target account.
- **Resign:** Prepare a compatible encrypted save for a different account.

Import your files or select existing saves, then choose the target PSN account where required.

Open **Activity** and start the queue. Decrypted saves can be accessed and edited through Files.

Compatible GarlicSaves jobs batch automatically. Processing limits depend on the app version, selected worker, available device resources and server restrictions.

#### Hosted queue

New free jobs may wait when the shared GarlicSaves queue is full or closed. Verified Priority accounts are not subject to the free-tier capacity limit, but the server determines admission.

Queue availability refreshes while the app is active. Interrupted queues can be resumed manually from Activity.

Accepted jobs and local saves are preserved for recovery.

### 4. Upload saves

> [!CAUTION]
> Standard PS5 Data Transfer requires the latest PS5 system software and access to PlayStation servers without blocking DNS.

Select compatible saves from your upload library. Depending on your app version, these are organized as:

- **Imported from Files:** Encrypted saves imported directly.
- **Processed in GarlicTransfer:** Encrypted or resigned results.
- **Originals from PS5:** Unmodified backups eligible for restoration to their original console and account.

Imported encrypted saves are transferred without resigning. Confirm their ownership and compatibility before uploading.

Review the destination title ID and target account before starting the transfer.

Follow the PS5 prompts under **Settings → System → System Software → Data Transfer** and keep GarlicTransfer open until the transfer finishes.

Save size limits depend on the installed app version, available device resources and save compatibility.

> **Important:** Uploads can overwrite or remove console saves. Keep backups and verify the result in-game before deleting any original files.

## Experimental features

### ReRegion

Choose a decrypted save, destination PPSA title ID and target account.

GarlicTransfer creates a separate copy of the save and queues encryption while preserving the original save.

The default method changes regional metadata and retains the source keystone. You can provide a destination sample or keystone when needed.

ReRegion compatibility varies by game. It does not guarantee that every save can be converted between regions.

### Local JB Worker

Use a compatible jailbroken PS5 for local save processing or transfer key derivation.

The two options can be configured independently:

- **Local save processing:** Decrypt, encrypt and resign through your local worker.
- **Local transfer Oracle:** Handle pairing and transfer key derivation through your local helper.

Turning off the local transfer Oracle uses authorized GarlicSaves for transfer keys while keeping local processing enabled. There is no automatic remote fallback.

<details>
<summary><strong>Local worker setup and troubleshooting</strong></summary>

The bundled [GarlicTransfer local helper](https://github.com/earthonion/GarlicTransfer/tree/dad7aa1d01efaa408ffa85910e44985a1c5a0b11/poc/local_worker) (`garlic-local-worker.elf`) is different from the [GarlicSaves server worker](https://github.com/earthonion/garlic-worker) (`garlic-worker-ps5.elf`).

1. Start an ELF loader on your compatible jailbroken PS5.
2. Open **Configure JB Worker** and locate the console, or enter its IP address and firmware.
3. Select **Connect directly by IP**, enable automatic deployment and choose **Start local helper**.
4. Run JB diagnostics to verify the connection.

| Port | Purpose |
| --- | --- |
| TCP 9021 | Default ELF loader |
| TCP 9022 | Transfer Oracle |
| TCP 9023 | Local worker |
| TCP 9024 | Helper shutdown |

A reachable loader does not confirm that the helper is running. Diagnostics do not deploy payloads on their own.

Firmware 5.50 testing confirmed local decryption, resigning and an upload to an official-firmware PS5 using GarlicSaves transfer keys. Local transfer key derivation and CoW encryption on that firmware still require investigation.

If the helper does not respond, export a diagnostic report with the startup result. Compatibility depends on firmware and helper support.

</details>

## Compatibility and privacy

### Compatibility

GarlicTransfer supports iPhone and iPad, but not every console firmware, save or experimental feature is verified.

Keep the app open during PS5 transfers. Background execution is limited by iOS and iPadOS.

### Privacy and save management

**Privacy Mode** masks supported sensitive information in the app and reports. It does not encrypt your saves or protect external screens.

Deleting a local save does not delete the copy on your PS5, remove separately exported files or cancel hosted jobs.

Activity logs are retained for three hours by default. You can select **Keep Forever** if needed. Saves, Upload History and queue recovery data are managed separately.

[Privacy Policy](PRIVACY.md) · [Terms of Use](TERMS.md) · [Security](SECURITY.md) · [Third-party notices](THIRD_PARTY_NOTICES.md)

## Support

Report issues through [GitHub Issues](https://github.com/jxz4y/GarlicTransfer-iOS/issues).

Include your app version, device OS, PS5 firmware, affected operation, any displayed diagnostic code and relevant redacted logs.

Do not share credentials, account IDs, console identifiers or IP addresses.

Report security vulnerabilities privately using [SECURITY.md](SECURITY.md).

## Credits

- [GarlicSaves](https://garlicsaves.com) — Save processing service and API.
- [GarlicTransfer](https://github.com/earthonion/GarlicTransfer) — Original project by earthonion and contributors.
- [GarlicTransfer iOS](https://github.com/jxz4y/GarlicTransfer-iOS) — Native iOS and iPadOS port by jxz4y.
- [GarlicTransfer Enhanced](https://github.com/Rival99900/GarlicTransferEnhanced) — Additional project and distribution inspiration.
- [ReRegion Web](https://github.com/m2k7m/re-region-web) — ReRegion workflow inspiration.
- [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) — PS5 title metadata.

## License

GarlicTransfer iOS is licensed under [GPL-3.0](LICENSE).

Bundled components retain their respective licenses and source notices. See [Third-party notices](THIRD_PARTY_NOTICES.md).

Game covers, artwork, logos and trademarks belong to their respective owners. GarlicTransfer iOS is an unofficial community project and is not affiliated with Sony Interactive Entertainment.

<details>
<summary><strong>Building from source</strong></summary>

The port uses SwiftUI for the native application and a Swift package for shared protocol, archive, account and queue logic.

| Path | Purpose |
| --- | --- |
| `App/` | iOS application, native transfer transport and SwiftUI views |
| `Sources/GarlicCore/` | Swift protocol and save-processing library |
| `Tests/GarlicCoreTests/` | Automated core tests |
| `Scripts/` | Build-time resource generation |
| `project.yml` | XcodeGen application project |
| `.github/workflows/ios.yml` | Ad-hoc signed arm64 IPA build and release workflow |

On macOS with a compatible Xcode and XcodeGen:

```sh
swift test
brew install xcodegen
swift Scripts/GenerateAppIcon.swift
xcodegen generate
xcodebuild -project GarlicTransferIOS.xcodeproj -scheme GarlicTransferIOS \
  -configuration Release -sdk iphoneos -destination 'generic/platform=iOS' \
  CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO ARCHS=arm64 build
```

The [CI workflow](.github/workflows/ios.yml) builds and packages the IPA, verifies the bundled local helper and includes the required licenses and source notices.

The local build command above compiles without signing. CI applies ad-hoc signing to nested code and the app before packaging.

Public releases include the IPA and its SHA-256 checksum.

The initial iOS contribution was merged into [GarlicTransfer](https://github.com/earthonion/GarlicTransfer/pull/70). This standalone repository maintains its own development and releases. Upstream and standalone versions may differ.

</details>

<details>
<summary><strong>Release packaging and versioning</strong></summary>

Stable releases use `v<version>`. Prereleases use `v<version>-beta.1`, `-beta.2` and so on.

IPA filenames use `GarlicTransfer-iOS-<version>.ipa`. Keep the checksum asset and its label intact because the updater uses them to identify the internal build and Actions run.

Existing Git tags are not moved. Publication of a newer build under a managed version tag requires the gated verification workflow.

Older clients may require a manual update before they can discover version-tagged public releases.

</details>

## Release History

<!-- garlic-release-history:start -->
## v0.4.27
Latest build: 656

### Build 656 - Initial release
#### What's Changed

- No user-facing changes recorded.

<!-- garlic-source:656677360abe02cddda0262679d1534c8f2dd3ec -->

<!-- garlic-release-history:end -->
