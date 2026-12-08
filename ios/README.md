# GarlicTransfer - iOS port

[![Release](https://img.shields.io/github/v/release/jxz4y/GarlicTransfer-iOS?style=flat)](https://github.com/jxz4y/GarlicTransfer-iOS/releases/latest) [![Downloads](https://img.shields.io/github/downloads/jxz4y/GarlicTransfer-iOS/total?style=flat&color=brightgreen)](https://github.com/jxz4y/GarlicTransfer-iOS/releases) [![License](https://img.shields.io/github/license/jxz4y/GarlicTransfer-iOS?style=flat&color=blueviolet)](LICENSE)

Native Swift / SwiftUI port of [GarlicTransfer](https://github.com/earthonion/GarlicTransfer) for iPhone and iPad, developed by jxz4y as a proposed contribution to the upstream project.

**Alpha - native iOS client**

[Latest Release](https://github.com/jxz4y/GarlicTransfer-iOS/releases) · [GarlicSaves](https://garlicsaves.com)

### Sideload - Add Source

<p align="center">
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a><br>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a><br>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a><br>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2Fjxz4y%2FGarlicTransfer-iOS%2Freleases%2Flatest%2Fdownload%2Fsideload-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

[Source URL, compatibility and installation instructions](#sideload-sources-experimental)

GarlicTransfer iOS brings PS5 save downloads, uploads and save processing to iOS using the existing GarlicTransfer Data Transfer protocol and GarlicSaves worker API. It is intended to complement the desktop and Android clients with a native mobile implementation.

This port is pending upstream review. Back up your saves before using Upload: transfers can replace or remove console save data. Firmware and game compatibility vary.

## Features

- PS5 discovery on the local network, manual IP entry, console pairing and save browsing.
- Download original encrypted PS5 saves, with game names, title IDs and user information.
- Decrypt, encrypt and resign saves through authorized GarlicSaves workers.
- Automatic batch decryption for eligible original PS5 saves on GarlicSaves: up to 8 saves from the same download batch per job, with a 128 MiB combined archive limit. Compatible remote resign jobs also batch automatically for the same target account. Local worker processing remains individual. Developer tools include experimental folder-based encryption groups: each save has its own server job.
- Saved PSN accounts, 16-character hexadecimal Account ID entry and byte-order display.
- Multi-save upload selection and a searchable destination title picker.
- Local save library grouped by game, ZIP import/export, editable decrypted workspaces in Files and confirmed individual or group deletion.
- Standard and Fast queue processing, job recovery and verified GarlicSaves supporter status.
- Experimental native PS5 ReRegion with optional destination sample or keystone, plus local JB worker support.
- Privacy Mode, native appearance settings, custom skins and multilingual interface.
- Activity log retention with a three-hour default or Keep Forever option.
- Public release updates with IPA handoff to Feather, LiveContainer or other signing apps.

## Requirements

- iOS or iPadOS 17 or newer.
- A compatible PS5 and iOS device on the same local network, with iOS Local Network permission enabled.
- A GarlicSaves account for remote processing, or a compatible jailbroken PS5 for the experimental local oracle.
- A trusted sideloading method such as [SideStore](https://sidestore.io/), [AltStore Classic](https://faq.altstore.io/altstore-classic/your-altstore) or [Sideloadly](https://sideloadly.io/). Re-sign the IPA as required by your installation method.

A jailbreak is not required on the destination PS5 when using supported remote-worker transfers.

## Install

Download `GarlicTransfer-iOS-<version>.ipa` from [Releases](https://github.com/jxz4y/GarlicTransfer-iOS/releases). These are builds of the proposed iOS port, not official upstream releases.

CI compiles the device app, ad-hoc signs its executable and nested code, verifies the signature and packages the IPA. Ad-hoc signing does not include an Apple Developer certificate or provisioning profile. Re-sign as required by your installation method.

Sign and install the IPA using your preferred trusted sideloading method. Preserve the existing app data container when updating. Public release updates work without a GitHub token. Installation through signing apps remains subject to device compatibility.

### Sideload Sources (Experimental)

Add GarlicTransfer to your preferred signing app for stable releases and updates using the sideload buttons above.

The buttons use [AltDirect](https://github.com/StikDebug/altdirect) to open the signing app from GitHub. Confirm the source in your app, then install GarlicTransfer. A compatible version of the signing app must already be installed.

For ESign, KSign, Scarlet and other compatible signers, copy and paste this source URL into the app's source or repository manager:

```text
https://github.com/jxz4y/GarlicTransfer-iOS/releases/latest/download/sideload-source.json
```

The source includes modern and legacy AltStore-style metadata and is generated from the packaged IPA's version, build number, minimum iOS version, size, checksum and permissions. Only stable releases are included. Source compatibility and installation still require device testing, especially in other signers. The buttons and source URL become usable after the next stable release containing the source is published.

The in-app updater and [manual IPA downloads](https://github.com/jxz4y/GarlicTransfer-iOS/releases/latest) remain available.

## Configuration

Open **Settings → Oracle** to select save processing and the transfer Oracle independently. Existing installations retain their previous choice for both paths until changed explicitly:

- **GarlicSaves:** authorize the installation with your GarlicSaves account.
- **Local JB Worker — Experimental:** configure a compatible jailbroken PS5 with a reachable payload listener. The local helper is based on upstream GarlicTransfer's [local worker](https://github.com/earthonion/GarlicTransfer/blob/main/LOCAL-WORKER.md).

### Local JB Worker setup (experimental)

The [GarlicSaves server worker](https://github.com/earthonion/garlic-worker) (`garlic-worker-ps5.elf`) is not the local helper. GarlicTransfer iOS bundles the separate [GarlicTransfer local helper](https://github.com/earthonion/GarlicTransfer/tree/dad7aa1d01efaa408ffa85910e44985a1c5a0b11/poc/local_worker) (`garlic-local-worker.elf`). Loading the server worker alone will not make the local backend discoverable.

1. On your own compatible jailbroken PS5, start an ELF loader.
2. In Configure JB Worker, locate the console or enter its IP and firmware and choose **Connect directly by IP**.
3. Enable automatic deployment and choose **Start local helper**. The app deploys its bundled helper if the worker connection is refused.
4. Run JB diagnostics again. A valid local worker greeting on TCP 9023 verifies the protocol, while TCP 9022 and 9024 check Oracle and shutdown reachability.

If TCP 9021 (or your configured loader port) is reachable but 9023 is not verified, the loader is responding but the correct local helper has not been verified. Diagnostics alone never send a payload. Export the diagnostic report including the startup result if the helper does not respond. Firmware eligibility alone does not establish compatibility.

The **Local save processing** switch controls decrypt, encrypt and resign. **Local transfer Oracle** controls pairing and the session-key derivation used by Download Saves and Upload Saves. Turning the transfer switch off uses authorized GarlicSaves for transfer keys only; local save jobs remain local. Firmware 5.50 testing confirmed local decrypt/resign and an OFW upload using GarlicSaves transfer keys. Local transfer key derivation and CoW encryption on this firmware still need investigation. No automatic remote fallback occurs.

Use **Settings → PSN Accounts** to manage named target accounts. Enter the correct 16-character hexadecimal Account ID for encryption and resigning. Account IDs are not PSN passwords.

## Download saves

1. Locate and pair the source PS5.
2. Open **Download Saves** to browse its save catalogue. The PSN Profiles section shows profile names and lets you copy the Account ID or add it to PSN Accounts in the format used for Encrypt and Resign without downloading a save.
3. Follow any console power-button prompt and select the saves to download.
4. Finish the session after downloading. Original saves appear in the Saves tab and in Files.

## Process saves

Use **Saves → Decrypt, Encrypt or Resign** to import supported files or process existing results. Select the appropriate target account for Encrypt and Resign, then start the queue from Activity.

Decrypted workspaces are available in the iOS Files app. Keep the original backups when modifying a save. Input size depends on the iOS device's available memory, local archive safety limits and the selected processing backend. Remote processing supports inputs up to 128 MiB when device resources permit, using chunked upload for inputs above 80 MiB. The experimental local worker retains its 80 MiB ceiling. Larger archives and saves may require a desktop client.

## ReRegion — Experimental

Open ReRegion and choose a completed decrypted save, a destination PPSA title ID and a target PSN account. Convert & Encrypt Save prepares a separate workspace and queues encryption through the selected processing backend. The original save is preserved.

The default method modifies regional metadata locally and retains the source keystone. Enable **Use destination sample** to supply a decrypted save from the destination region or its keystone when needed. This is not a universal game-specific conversion or cryptographic re-key. Compatibility varies by game. Remember to resign the result to the desired account if needed before uploading and verify the save in-game.

## Privacy and diagnostics

See **Settings → Legal & Privacy** for the bundled privacy policy, terms of use, data-management guidance, licenses and developer contact. [Privacy Policy](PRIVACY.md) · [Terms of Use](TERMS.md) · [Security](SECURITY.md) · [Third-party notices](THIRD_PARTY_NOTICES.md). Support is optional; check external providers for current pricing, renewal, refunds and server-side deletion. Back up saves and verify compatibility before writes.

Privacy Mode hides sensitive information in supported screens and reports. In **Settings → Experimental Features → Diagnostics**, Activity Log Retention defaults to three hours. Choose Keep Forever to retain activity logs until manually cleared. Upload History, saves and queue recovery data are separate and unaffected by this setting.


## Upload saves

1. Ensure the destination PS5 is paired and its saved catalogue is current.
2. Open **Upload Saves** and select compatible encrypted or resigned results for one title and target account.
3. Choose the destination title manually or from **Choose from PS5 games**. A blank destination is supported for eligible original linked restores.
4. Review the destination and account, then tap Start transfer to PS5. On the PS5, open **Settings → System → System Software → Data Transfer** and select **GarlicTransfer iOS**.
5. Follow the console instructions and keep the iOS app open during transfer.
6. Verify the resulting save on the PS5 and in the game before removing any backups.

Upload can overwrite or remove console saves. Do not assume a completed network transfer proves the save is accepted by the game.

## Development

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

The [CI workflow](.github/workflows/ios.yml) also fetches the pinned GPL local worker, verifies its SHA-256 and bundles the application and helper licenses and source notices. Use the same helper-fetch steps for equivalent local builds. No private signing credentials are needed for the ad-hoc signing stage. The local build command above compiles without signing, while CI signs nested code and the app with `codesign --sign -`, verifies the result and packages it. Public releases include the ad-hoc signed IPA and its SHA-256 checksum.

## Upstream Integration

GarlicTransfer iOS is developed as a standalone client using GarlicTransfer's existing protocol and worker interfaces.

### Development build batching

A push to main still automatically builds the app unless it is documentation-only or the commit message contains GitHub's `[skip ci]` directive. When making a multi-step change, use `[skip ci]` on intermediate commits and leave it off the final commit, or dispatch the iOS workflow manually with distribution set to `none`. Do not skip the final verification build. Skipped commits are included in the next build of main.

New pushes cancel obsolete push-triggered builds, but manually dispatched builds and public release builds have separate concurrency groups. The exact Swift core-test cache is keyed to the toolchain and core/test sources; tests still execute and device IPA compilation/signing always run fresh. Discord notifications wait for compilation to start, suppress superseded push cancellations, and report completion, real failures and non-superseded cancellations with duration and verified build metadata when available.

The proposed upstream integration would place the iOS client alongside the desktop and Android clients, with its own build workflow and release configuration, subject to maintainer approval.

## Current limitations

- Alpha software. Complete hardware and firmware coverage is not established.
- Local JB Worker, ReRegion and LiveContainer remain experimental or require further testing.
- Hardware testing of the latest build, signing-app installation and the public update flow remain necessary.
- iOS background execution is subject to system limits.
- Game cover thumbnails are off by default and can be enabled in Appearance settings. Only cover URLs are bundled, not artwork files.
- Local save deletion preserves separate copies in Files and does not delete PS5 saves or cancel hosted jobs.

See [PRIVACY.md](PRIVACY.md) for data handling and [SECURITY.md](SECURITY.md) for vulnerability reporting. Please redact account identifiers, console metadata, IP addresses and credentials from issue reports.

## Credits and license

GarlicTransfer is originally developed by earthonion and contributors. The iOS port adapts its Data Transfer protocol, worker interfaces and project design in native Swift.

PS5 title names are derived from [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles). The metadata-only ReRegion workflow was inspired by [m2k7m/re-region-web](https://github.com/m2k7m/re-region-web). The local worker and other third-party components retain their upstream license notices. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

### Artwork & Attribution

All game covers, artwork, logos and trademarks belong to their respective owners. GarlicTransfer iOS displays game artwork for identification purposes and does not claim ownership of these assets.

Licensed under GPL-3.0. See [LICENSE](LICENSE).

This contribution is not affiliated with Sony Interactive Entertainment. Upstream acceptance and official release status remain subject to maintainer review.

### Release tags

Stable releases use `v<version>` and prereleases use `v<version>-beta.1`, `-beta.2` and so on. Stable versions cannot be reused, and existing Git tags are never moved. The IPA filename stays `GarlicTransfer-iOS-<version>.ipa`. Keep the checksum asset and its display label intact: it records the internal build number and Actions run ID for the updater independently of the editable release title and notes. The updated app also accepts legacy `ios-build-` releases as a fallback when no valid version-tagged public release is available. Older installed clients need to install a compatible build manually before they can discover version-tagged public releases.
