# GarlicTransfer for iOS

GarlicTransfer for iPhone and iPad is a native SwiftUI client for PS5 Data Transfer and authorized GarlicSaves processing. [@jxzvyy](https://github.com/jxzvyy) (formerly jxz4y) started it in [the first iOS contribution to GarlicTransfer](https://github.com/earthonion/GarlicTransfer/pull/70) and in [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS), which stopped with version 0.4.30. GarlicTransfer Enhanced maintains it here since version 0.6.4.

- **Requirements.** iOS or iPadOS 17 or later, Local Network access, and a compatible PS5 on the same network. Hosted processing or key derivation requires an authorized GarlicSaves installation.
- **Save workflows.** Pair and download original saves, use eligible hosted batches for decrypt, encrypt and resign, and review title and account before restoring. Keep independent backups and verify results in the game. Upload can overwrite console data.
- **Experiments.** The personal local helper, local Oracle, Volunteer Worker and ReRegion have separate requirements. A successful build does not establish support for a console firmware, game or signer.
- **Distribution.** The [release workflow](../.github/workflows/build.yml) attaches the unsigned IPA built by the [iOS workflow](../.github/workflows/ios.yml) to every [release](https://github.com/Rival99900/GarlicTransferEnhanced/releases), with an AltStore and SideStore source. The app looks for updates in the same releases. It keeps the `dev.garlictransfer.ios` bundle identifier, so it replaces an older version and keeps its data.

To change the app, start with the [maintainer guide](MAINTAINER_GUIDE.md). For data handling and security reporting, see [privacy](PRIVACY.md), [terms](TERMS.md) and [security](SECURITY.md).

GarlicTransfer is developed by earthonion and contributors. The app, bundled data and helper keep their original license notices. See [GPL-3.0](LICENSE) and [third-party notices](THIRD_PARTY_NOTICES.md).
