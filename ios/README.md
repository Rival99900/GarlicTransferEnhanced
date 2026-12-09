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

> **Release status:** Stable 0.4.23 release in preparation. This is a standalone native Swift/SwiftUI port of [GarlicTransfer](https://github.com/earthonion/GarlicTransfer). The initial iOS contribution was merged upstream in [PR #70](https://github.com/earthonion/GarlicTransfer/pull/70), this standalone repository continues to develop and distribute its own builds. Public IPA downloads and source links become available when the corresponding release is published.

## Features

| Feature | Description |
| --- | --- |
| **PS5 transfers** | Discover and pair your console, download original saves and upload compatible saves over your local network. |
| **Save processing** | Decrypt, encrypt and resign through authorized GarlicSaves workers, with automatic compatible batching and recoverable queues. |
| **Save library** | Organize saves by game and session, import/export ZIPs, edit decrypted workspaces in Files and manage original backups. |
| **PSN accounts** | Detect PSN profiles, save account IDs and select target accounts. |
| **ReRegion · Experimental** | Prepare saves for alternate PPSA title IDs, with optional destination samples. |
| **Local JB Worker · Experimental** | Select local save processing and the transfer Oracle independently on compatible jailbroken consoles. |
| **Personalization** | Custom skins, fonts, appearance, Privacy Mode and multilingual support. |
| **Updates and activity** | Built-in public release updater, queue progress, activity logs and diagnostics. |

## Installation

> [!WARNING]
> **PS5 firmware and network requirements**
>
> For standard PS5 Data Transfer, your PS5 must:
> - Run the **latest available PlayStation system software**.
> - Be able to **connect to PlayStation servers**.
> - **Not use a DNS configuration that blocks PlayStation servers.**
>
> Standard Data Transfer may fail if these requirements are not met.
>
> These requirements apply to the standard transfer console only. Do not update a separate experimental jailbroken worker console to meet them.

### Requirements

- iPhone or iPad running iOS or iPadOS 17 or newer.
- A compatible PS5 on the same local network. The console can use Wi-Fi or Ethernet. Allow Local Network access on iOS.
- A GarlicSaves account with the required authorization for remote processing or transfer keys.
- A trusted signing method such as [SideStore](https://sidestore.io/), [AltStore Classic](https://faq.altstore.io/altstore-classic/your-altstore) or [Sideloadly](https://sideloadly.io/).

A jailbreak is not required on the destination PS5 for supported remote-worker transfers. The experimental local backend requires a compatible jailbroken PS5.

### Manual installation

1. Open [Releases](https://github.com/jxz4y/GarlicTransfer-iOS/releases) and download the available public `GarlicTransfer-iOS-<version>.ipa`.
2. Sign and install the IPA using your preferred trusted installation method.
3. Open GarlicTransfer and allow Local Network access.

The IPA is ad-hoc signed and does not include an Apple provisioning profile. Re-sign as required by your installation method. Preserve the existing app data container when updating. Public update checks do not require a GitHub token.

### Sideload sources (Experimental)

Use the buttons at the top to add the source through [AltDirect](https://github.com/StikDebug/altdirect) in a compatible installed signing app. Alternatively, copy this URL into a compatible source manager:

```text
https://github.com/jxz4y/GarlicTransfer-iOS/releases/latest/download/sideload-source.json
```

Sources list stable releases only and require a published release containing the source asset. Compatibility with ESign, KSign, Scarlet, LiveContainer and other signing apps may vary. Manual IPA installation remains available once an IPA is published.

## Getting started

### 1. Connect and authorize

Locate your PS5 or enter its IP address, then pair with the console. Open **Settings → Oracle** and authorize GarlicSaves using your account and the displayed approval code. Local save processing and the transfer Oracle can be configured independently.

### 2. Download saves

Open **Download Saves**, select your saves and follow the console instructions. Finish the session when complete. Original encrypted saves are available in the app library and Files. You can also save detected PSN profiles without downloading saves.

### 3. Process saves

Choose **Decrypt**, **Encrypt** or **Resign** in Saves. Import supported files or select existing saves, choose the target PSN account where required and start the queue in Activity. Decrypted workspaces can be accessed through Files.

Compatible GarlicSaves jobs batch automatically. The release candidate supports up to 20 saves per job and a 1 GiB client-side combined archive limit, subject to device resources, compatibility and server restrictions. Larger inputs have not yet been verified against the live service or on the lowest-memory supported iOS device. Local worker jobs remain individual, with an 80 MiB input ceiling. Remote inputs above 80 MiB use chunked uploads.

**Hosted free queue:** GarlicSaves limits the shared free queue to 250 queued jobs. When fresh free-queue statistics reach that limit, new free hosted submissions wait for space. Already accepted jobs remain recoverable, local saves stay intact, and verified Priority accounts are not subject to this free-tier limit. The server makes the final admission decision. Queue availability refreshes while the app is active (normally every 15 seconds, every 10 seconds near capacity, with backoff on errors). This is a read-only check, not automatic job submission. Interrupted jobs require a manual Start / resume queue action. Accepted job IDs and recovery checkpoints remain saved.

### 4. Upload saves

> [!CAUTION]
> Standard PS5 Data Transfer requires the latest PS5 system software and access to PlayStation servers without blocking DNS.

Select compatible encrypted or resigned results for one title and target account, or eligible original saves from the same download session. You can also import raw encrypted PS5 images or encrypted ZIPs directly in Upload Saves (up to 80 MiB per image). Imports preserve the encrypted bytes and do not resign saves or verify their embedded account or title. Confirm the original account and enter the correct destination title before transferring. Review the destination title and account, confirm the transfer and follow the PS5 prompts under **Settings → System → System Software → Data Transfer**. Keep the app open during the transfer.

> **Important:** Uploads can overwrite or remove console saves. Keep backups and verify the result in-game before deleting any original files.

## Experimental features

### ReRegion

Choose a decrypted save, destination PPSA title ID and target account. The app prepares a separate workspace and queues encryption while preserving the original save. The default method changes regional metadata and retains the source keystone. A destination sample or keystone may be supplied when needed.

ReRegion is not a universal game-specific conversion or cryptographic re-key. Compatibility varies by game.

<details>
<summary><strong>Local JB Worker — setup and compatibility</strong></summary>

The [GarlicSaves server worker](https://github.com/earthonion/garlic-worker) (`garlic-worker-ps5.elf`) is not the local helper. GarlicTransfer iOS bundles the separate [GarlicTransfer local helper](https://github.com/earthonion/GarlicTransfer/tree/dad7aa1d01efaa408ffa85910e44985a1c5a0b11/poc/local_worker) (`garlic-local-worker.elf`). Loading the server worker alone will not make the local backend discoverable. Release-candidate builds recompile the pinned personal helper with the runtime process name `GarlicLocal.elf` for easier identification. The payload resource remains `garlic-local-worker.elf`. The official volunteer worker is unchanged. The renamed build requires PS5 hardware validation.

1. On your own compatible jailbroken PS5, start an ELF loader.
2. In Configure JB Worker, locate the console or enter its IP and firmware and choose **Connect directly by IP**.
3. Enable automatic deployment and choose **Start local helper**. The app deploys its bundled helper if the worker connection is refused.
4. Run JB diagnostics again. A valid local worker greeting on TCP 9023 verifies the protocol, while TCP 9022 and 9024 check Oracle and shutdown reachability.

If TCP 9021 (or your configured loader port) is reachable but 9023 is not verified, the loader is responding but the correct local helper has not been verified. Diagnostics alone never send a payload. Export the diagnostic report including the startup result if the helper does not respond. Firmware eligibility alone does not establish compatibility.

The **Local save processing** switch controls decrypt, encrypt and resign. **Local transfer Oracle** controls pairing and the session-key derivation used by Download Saves and Upload Saves. Turning the transfer switch off uses authorized GarlicSaves for transfer keys only; local save jobs remain local. Firmware 5.50 testing confirmed local decrypt/resign and an OFW upload using GarlicSaves transfer keys. Local transfer key derivation and CoW encryption on this firmware still need investigation. No automatic remote fallback occurs.


</details>

## Compatibility and privacy

- Hardware and firmware coverage is not universal. Experimental features require additional validation.
- Background execution is subject to iOS limits. Keep the app open during console transfers.
- Privacy Mode masks supported information in the interface and reports. It does not encrypt saves or protect every external screen.
- Local deletion does not delete saves on your PS5, remove separate exported copies or cancel hosted jobs.
- Activity logs default to three-hour retention, with a Keep Forever option. Save files, Upload History and queue recovery data are managed separately.

[Privacy Policy](PRIVACY.md) · [Terms of Use](TERMS.md) · [Security](SECURITY.md) · [Third-party notices](THIRD_PARTY_NOTICES.md)

## Support

Report bugs through [GitHub Issues](https://github.com/jxz4y/GarlicTransfer-iOS/issues). Include the app version, device OS, console firmware, operation and relevant redacted logs. Do not share credentials, account IDs, console identifiers or IP addresses. Report security vulnerabilities privately using [SECURITY.md](SECURITY.md).

## Credits

- [GarlicSaves](https://garlicsaves.com) — Save processing service and API.
- [GarlicTransfer](https://github.com/earthonion/GarlicTransfer) — Original project by earthonion and contributors.
- [GarlicTransfer iOS](https://github.com/jxz4y/GarlicTransfer-iOS) — Native iOS and iPadOS port by jxz4y.
- [GarlicTransfer Enhanced](https://github.com/Rival99900/GarlicTransferEnhanced) — Additional project and distribution inspiration.
- [ReRegion Web](https://github.com/m2k7m/re-region-web) — ReRegion workflow inspiration.
- [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) — PS5 title metadata.

## License

Licensed under [GPL-3.0](LICENSE). Bundled components retain their respective licenses and source notices. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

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

The [CI workflow](.github/workflows/ios.yml) also bundles the GPL local worker and verifies its SHA-256. The release candidate builds the name-only variant from pinned source using `Scripts/BuildRenamedLocalHelper.sh`, verifies the generated manifest and retains corresponding source in the CI helper artifact. Other builds use the original checksum-pinned binary. Application and helper licenses and source notices are bundled. Use the same helper steps for equivalent local builds. No private signing credentials are needed for the ad-hoc signing stage. The local build command above compiles without signing, while CI signs nested code and the app with `codesign --sign -`, verifies the result and packages it. Public releases include the ad-hoc signed IPA and its SHA-256 checksum.

The initial upstream integration places iOS alongside desktop and Android. Subsequent standalone changes require a separately reviewed synchronization before claiming upstream parity.

</details>

<details>
<summary><strong>Release packaging and versioning</strong></summary>

Stable releases use `v<version>` and prereleases use `v<version>-beta.1`, `-beta.2` and so on. Existing Git tags are never moved. The gated publication workflow supports a verified newer build under the same managed version tag. Ordinary candidate IPA filenames use `GarlicTransfer-iOS-<version>.ipa`; the prepared stable public workflow uses `GarlicTransfer-iOS-<version>.ipa`. Keep the checksum asset and its display label intact: it records the internal build number and Actions run ID for the updater independently of the editable release title and notes. The updated app also accepts legacy `ios-build-` releases as a fallback when no valid version-tagged public release is available. Older installed clients need to install a compatible build manually before they can discover version-tagged public releases.


</details>

## Release History

<!-- garlic-release-history:start -->
## v0.4.24
Latest build: 529

### Build 529 - Initial release
#### What's Changed

- Support native resizing of existing game files in original CoW experiment
- Require resize-capable experimental helper and update iOS encryption guidance
- Translate variable-size original CoW experiment guidance
- Align marketing version with 0.4.23 and order Actions updates by build number
- Add verified official volunteer payload transport and receipt policy
- Add volunteer consent UI and protect personal jobs from worker conflicts

<!-- garlic-source:d9738731c1f228e86c7d63261a9b7993b25defca -->


## v0.4.23
Latest build: 509

### Build 509 - Initial release
- Validate exact public release proof and run candidate CI

<!-- garlic-source:e97f8ea29aa6fff9bb0439b06a9cddadd3d68adc -->
<!-- garlic-release-history:end -->
