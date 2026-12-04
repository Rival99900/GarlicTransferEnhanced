<div align="center">

<img src="electron/icon.png" alt="GarlicTransfer Enhanced" width="128">

# GarlicTransfer Enhanced

**Download PS5 saves to your PC and upload them back, without a jailbreak.**

[![Downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)
[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=release)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
[![Based on GarlicTransfer](https://img.shields.io/badge/based%20on-GarlicTransfer%200.4.22-8a5cf6)](https://github.com/earthonion/GarlicTransfer)

[![Support me on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/rival960)

[English](README.md) | [简体中文](README.zh-CN.md)

</div>

GarlicTransfer Enhanced is a fork of [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
by earthonion. It talks to the PS5 through Sony's Data Transfer protocol to
download save containers to a PC, edit them, and send them back to a console on
the latest firmware. The PPR keys come from GarlicSaves volunteer workers or
from your own jailbroken PS5.

> [!IMPORTANT]
> This is research software. **Back up your saves before uploading.** An upload
> can overwrite or remove save data on the console, and the workflow asks you to
> delete the original saves first.

> [!NOTE]
> GarlicTransfer Enhanced installs beside the official GarlicTransfer. On its
> first launch it copies your GarlicTransfer settings, saved account names and
> PS5 pairings, and it uses the same `Documents/GarlicTransfer` save library.
> Authorize the new installation once in **Settings → Oracle**.

<p align="center">
  <img src="docs/images/console-chill-onion.png" alt="Locate PS5 page with the Chill Onion skin" width="49%">
  <img src="docs/images/console-classic.png" alt="Console page with the Garlic Classic skin" width="49%">
</p>

## What Enhanced adds

Compared with GarlicTransfer 0.4.22:

- **Fixes from pending pull requests**
  - Upload no longer fails with "save manifest for entry … contains no files"
    when the PS5 renumbered its saves after your download
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), from [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS builds bundle their own Python, and authorizing an installation
    still works when the browser cannot open ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Steadier GarlicSaves jobs**: a busy or briefly unreachable server no longer
  ends the Data Transfer session. Requests are retried, time-limited, and HTML
  error pages are reduced to one readable line.
- **Runs beside the official app** with its own data folder, installers and
  update channel; it imports your settings once and never offers an upstream
  build as an "update".
- **Support card in Settings** with the Ko-fi pages of the people behind the
  project.
- **Diagnostics**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) compares two downloads of the
  same save, now with the current `Saves/` + `Transfer-Metadata/` layout.
- **Native iOS port** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alpha) and the Android port, alongside the desktop
  app.
- **For developers**: `npm run verify` (syntax check, ESLint, shared-globals
  check of the renderer, Node, Python and native worker tests), an
  [architecture guide](docs/ARCHITECTURE.md) and a [changelog](CHANGELOG.md).

## Features

- Find PS5 consoles on your network, or enter an IP address by hand.
- Pair a PS5 once, then browse its saves from the home screen.
- Download one or many saves; keep the session open for more.
- Upload several saves at once to the user you choose.
- Local library with search, import, export and decrypted ZIP export.
- Save editor: decrypt, edit files, encrypt, resign for another account,
  ReRegion.
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) and
  community add-ins, see [SKINS.md](SKINS.md).
- English and Simplified Chinese interface.
- Offline PS4/PS5 game names from
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).

## Download

Get the latest build from the [releases page](https://github.com/Rival99900/GarlicTransferEnhanced/releases):

| System | File |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-win-x64.exe` |
| macOS | `GarlicTransferEnhanced-<version>-mac-universal.dmg` |
| Linux | `.AppImage` or `.deb` |
| Android | `GarlicTransferEnhanced-<version>-android.apk` (upload needs root) |

The iOS port is built from [`ios/`](ios/README.md); unsigned builds are
published by its author at [jxz4y/GarlicTransfer-iOS](https://github.com/jxz4y/GarlicTransfer-iOS/releases).

You need a PS5 and a PC on the same local network, and either a GarlicSaves
account (free) or a jailbroken PS5 for the local oracle.

## Quick start

1. In **Settings → Oracle**, click **Authorize this installation** and approve
   it with your [GarlicSaves](https://garlicsaves.com/register) account.
2. On **Locate PS5**, click **Find PlayStations**, choose your console and pair
   it.
3. Use **PS5 to PC** to download saves and **PC to PS5** to send them back.

The [user guide](docs/USER-GUIDE.md) covers every step, the account ID and
pairing options, uploads, the local library and troubleshooting notes.

<details>
<summary><b>Settings: support the project</b></summary>
<br>
<img src="docs/images/settings-support.png" alt="Support the project card in Settings">
</details>

## Build from source

Requirements: Node.js 18+ (22 recommended), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Command | Purpose |
| --- | --- |
| `npm run verify` | Everything below, as CI does. |
| `npm run check` | Syntax check of every JavaScript file. |
| `npm run lint` | ESLint and the renderer shared-globals check. |
| `npm test` | Node, Python and native worker tests. |
| `npm run dist:win` / `dist:mac` / `dist:linux` | Installers (see [build.bat](build.bat) for the bundled Windows Python). |

On Linux, uploads bind ports 1004–1006 through `pkexec` (PolicyKit); do not run
the whole app as root.

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how the Electron app, the
Python backend and the oracles fit together, and how to merge new versions of
upstream GarlicTransfer.

## Support the project

GarlicTransfer Enhanced is free. If it saved your progress, you can support the
people who make it possible:

| Who | What they do | Support |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves and its hosting | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Volunteer worker queue | [Priority queue](https://garlicsaves.com/donate/priority) (faster jobs, no API rate limits) |

The same links are in **Settings → Support the project**.

## Credits

- **earthonion**: GarlicTransfer, GarlicSaves and the volunteer worker network.
- Upstream contributors: Skiller (SkillerCMP: skins, CMP layout, editor and much
  more), XingChenWa, Mohammed Tangestani, YonghaoZhao722, alfizari, Gregory
  Grande, Aaron Pinto, BawsDeep, Carlos Moura, Kimi-Arthur, owendswang and
  everyone who reported issues.
- Pull requests merged in Enhanced: Gregory Grande ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), Aaron Pinto ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  meek72911 ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), XingChenWa ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), jxz4y ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), iOS port).
- PS4/PS5 title data: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) (MIT).

## License

GPL-3.0, like GarlicTransfer. See [LICENSE](LICENSE). The bundled title data
keeps its own MIT license ([data/PlayStation-Titles-LICENSE.txt](data/PlayStation-Titles-LICENSE.txt)).
