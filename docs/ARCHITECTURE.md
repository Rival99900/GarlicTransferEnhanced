# How GarlicTransfer Enhanced is built

This page maps the code so you can find where something happens before you
change it. Since 0.6.0 the desktop app is made with Tauri v2: Rust behind,
TypeScript in the window. The Python backend (`poc/`) and the mobile ports are
still those of [earthonion/GarlicTransfer](https://github.com/earthonion/GarlicTransfer).

## Repository layout

```text
src-tauri/           Desktop app: the window (Tauri v2, Rust)
  core/              gte-core: everything else, without any window code
    src/save_editors/  Save Editor page: one module per game
    data/            Texts, PowerShell scripts, items of the save editors
src/                 The interface (TypeScript), index.html
  enhanced/          Pages and parts added by GarlicTransfer Enhanced
  locales/           The 25 interface languages (generated, see its README)
data/skins/          Bundled skins (skin.json + WebP mascot)
poc/                 Python backend (Data Transfer protocol, library, editor)
  gta6/              GTA VI save editor: engine/ is vendored from Save Garage
  local_worker/      Native PPR worker for a jailbroken PS5 (C, vendored)
data/                PS4/PS5 title names (andshrew/PlayStation-Titles)
android/, ios/       Mobile ports
build/               Packaging: icons, Linux policy, macOS Python and entitlements,
  windows/           build.bat, setup hooks, firewall helper
scripts/             Developer tools: checks, i18n, Python test runner
src-tauri/core/tests/  Rust tests of whole jobs (fake GarlicSaves, fake backend)
tests/node/          Interface tests (node --test, jsdom)
tests/python/        Python backend tests (unittest)
tools/item-pictures/ Draws the 3D pictures of the Save Editor (C++, run by hand)
examples/            Skin examples and the skin template
docs/                Guides, skin format, field reports, upstream history
```

`.gitignore` keeps personal data out of the repository: `config.ini`
(settings and the GarlicSaves credential), `dt_downloads/` (saves), logs and
local `Skins/`.

## The big picture

```text
┌───────────────────────── Desktop app (Tauri) ──────────────────────────┐
│ Interface (src/index.html + classic scripts, built by esbuild)         │
│   pages, skins, library, save editor                                   │
│        │  window.saveTransfer / saveEditor / saveAccounts /            │
│        │  garlicEnhanced  (bridge.ts: one command, one event channel)  │
│        ▼                                                               │
│ Rust (src-tauri/src: window, dialogs; src-tauri/core: the rest)        │
│   commands, settings, pairings, oracle relay, updates, save editors    │
│        │  spawns Python modules, one JSON event per stdout line        │
│        ▼                                                               │
│ Python backend (poc/dt_*.py)                                           │
│   Data Transfer protocol, metadata, library, FTP, editor jobs          │
└────────┬──────────────────────────────────────────────┬───────────────┘
         │ LAN: DDP UDP 1006, TCP 1004/1005             │ HTTPS or LAN
         ▼                                              ▼
     PS5 (retail)                         PPR oracle: GarlicSaves volunteer
                                          workers, or a jailbroken PS5 running
                                          poc/local_worker (ports 9021-9023)
```

The folder is still called `poc/` (proof of concept) because upstream uses
that name; it is the production backend.

## Main flows

| Flow | Starts in | Python module | Notes |
| --- | --- | --- | --- |
| Find consoles | `transfer:discover` | `poc.dt_discovery` | DDP `SRCH` broadcast on UDP 1006. |
| Pair a PS5 | `transfer:pair` | `poc.dt_pair` | Saves a 32-byte prefix in `<userData>/pairings/<HOSTID>-<FIRMWARE>/`. |
| PS5 → PC download | `transfer:download` | `poc.dt_backend download` | Uses `dt_download.py` (`DtChannel`, `download_metadata`, `download_entry`). |
| PC → PS5 upload | `transfer:upload` | `poc.dt_source` | The PC advertises itself as a source console. Ports below 1024 need `pkexec` on Linux. |
| Local library | `local:*`, `storage:*` | `poc.dt_local_saves`, `poc.dt_storage`, `poc.dt_console_manifest` | Inventory, import and export of downloaded saves. |
| Decrypt / encrypt / resign | `save-editor:*` (`editor.rs`) | `poc.dt_save_editor`, `poc.dt_resign` | Jobs run on GarlicSaves workers or the local worker. |
| Decrypted ZIP export | `dialog:export-zip` | `poc.dt_export_zip` | |

Every Python module reads its options as one JSON line on standard input and
answers with JSON lines such as `{"type": "status", "message": "…"}`. Secrets
(account IDs, keys) never go on the command line.

### The PPR oracle

Data Transfer needs a key derivation that only a PS5 can do. Two choices:

- **Volunteer workers**: `oracle.rs` opens a local TCP relay.
  The Python backend sends it 32 bytes; the relay submits a `ppr_derive` job to
  GarlicSaves (`/api/v1/jobs`), polls it, and returns 40 bytes of keys.
  Transient server errors are retried (see its tests).
- **Local oracle**: a jailbroken PS5 runs `poc/local_worker/garlic-local-worker.elf`
  (part of the app, sent to its payload listener on port 9021). Port 9022 answers PPR requests
  and port 9023 runs decrypt, encrypt and resign jobs
  (`worker.rs`).

## Where files are stored

| What | Where |
| --- | --- |
| Settings | `<userData>/config.ini` (`settings.rs`) |
| Saved account names | `<userData>/account-list.json` (`accounts.rs`) |
| PS5 pairings | `<userData>/pairings/` (`pairings.rs`) |
| Save library | `Documents/GarlicTransferEnhanced/<console-host-id>/` by default (`dt_downloads/` in a source checkout) |
| Library copy decision | `<userData>/library-migration.json` (`migration.rs`) |
| Refused pairings | `<userData>/pairings/…/pairing-prefix.refused-<time>.bin` (`pairings.rs`) |
| Transfer history | `<userData>/transfer-history.json`, 200 entries at most (`watch.rs`) |
| Temporary files | `<temp>/GarlicTransferEnhanced/session-<pid>-<start>/` (`uploads/`, `downloads/`, `pairing/`, `save-editor/`), removed at close (`temp.rs`) |
| Save Editor log | `<userData>/logs/save-editor.log`, 512 KB then rotated (`save_editors/mod.rs`) |
| Save Editor backups | `<userData>/save-editor/backups/<editor>/<time>/`, the save files before each edit |
| Downloaded updates | `<temp>/GarlicTransferEnhanced/update/`, removed after three days |
| Portable exe files | `%LOCALAPPDATA%\GarlicTransferEnhanced-portable\<version>-<hash>\` (`src-tauri/src/portable.rs`) |

`<userData>` is the folder of the versions made with Electron: `%APPDATA%\garlic-transfer-enhanced`
on Windows, `~/Library/Application Support/garlic-transfer-enhanced` on macOS and
`~/.config/garlic-transfer-enhanced` on Linux. The official app uses
`garlic-transfer`; `migration.rs` reads it once on the first launch.

Inside a console profile:

```text
<console-host-id>/
  Saves/<user-id>/<PPSA-or-CUSA-title-id>/<encrypted save files>
  Transfer-Metadata/metadata.db, manifest.json, <entry-id>/manifest.json, …
  Other Needed Data/<entry-id>/…, Backups/<entry-id>/…
```

Folder rules are implemented twice and must stay in step:
`poc/dt_layout.py` (Python) and `layout.rs` + `src/folder_paths.ts`. Both read the older layout
(one numbered folder per entry) as well.

## Desktop code by folder

### `src-tauri/src/`: the window

| File | Role |
| --- | --- |
| `main.rs`, `window.rs`, `close.rs` | Window, its size and zoom, dropped files, closing. |
| `shell.rs` | What gte-core asks of the system (`Host`): dialogs, links, notifications, taskbar; the `garlic-skin:` protocol. |
| `places.rs`, `portable.rs` | Where the files of the app are; the portable exe unpacks its own once per version. |
| `preferences.rs` | Reads once the preferences kept by the versions made with Electron. |

### `src-tauri/core/src/`: gte-core

`App::call(command, args)` answers every command of the interface. No window
is needed: the tests and `gte-cli` use it directly.

| File | Role |
| --- | --- |
| `app.rs`, `transfer.rs`, `editor.rs`, `extra.rs` | The commands: transfers, Decrypt / Encrypt / Resign, everything else. |
| `python.rs`, `process.rs` | Finds Python, runs its modules, reads their events. |
| `oracle.rs`, `garlic.rs`, `hosted.rs`, `queue.rs`, `worker.rs`, `http.rs` | GarlicSaves relay, status, jobs and free queue; the helper of a jailbroken PS5. |
| `settings.rs`, `accounts.rs`, `pairings.rs`, `console.rs`, `migration.rs` | Settings, account names, pairings, consoles, first-launch imports. |
| `storage.rs`, `layout.rs`, `workspace.rs`, `extras.rs`, `titles.rs` | Library, external saves, editor workspaces, game names. |
| `watch.rs`, `session_log.rs`, `report.rs`, `temp.rs` | History and progress, log of each launch, bug report, temporary folders. |
| `network.rs`, `platform.rs` | Network check, Windows firewall. |
| `updates.rs` | Finds, checks and installs updates: Windows setup and portable exe, macOS app, AppImage, `.deb`. |
| `save_editors/` | Save Editor page, see [its README](../src-tauri/core/data/save-editors/README.md). |
| `project.rs` | Product name, update repository, support links, GarlicTransfer version it is based on. |

### `src/`: the interface (loaded by `index.html` in order)

The scripts are classic scripts that share globals, so their order in
`index.html` matters; `npm run types` checks them together.

| File | Role |
| --- | --- |
| `bridge.ts` | The only link with Rust: `window.saveTransfer`, `saveEditor`, `saveAccounts`, `garlicEnhanced`. |
| `i18n.ts`, `locales/*.ts` | Translations (English is the source text). |
| `renderer.ts` | Console, download, upload and settings pages. |
| `my_saves.ts` | Library page and Decrypt / Encrypt / Resign. |
| `cmp_skin.ts`, `skin_appearance.ts`, `theme_layout.ts` | Skins, tree layout and layout themes. |
| `workspace_tree.ts`, `paged_editor.ts`, `editor_*.ts` | Editor tree and text/byte editors. |
| `enhanced/activity_log.ts`, `backend_text.ts`, `error_catalog.ts`, `ps5_errors.ts` | Plain sentences for log lines and errors. |
| `guided_mode.ts` | Guided Save page; its checks are in Rust (`core/src/guided.rs`). |
| `status_strip.ts` | The strip at the top: running transfer or job, progress, time left. |
| `enhanced/save_editor_page.ts`, `save_editor_items.ts`, `save_editor_views.ts` | Save Editor page. |
| `enhanced/save_editor_library.ts`, `save_editor_support.ts` | Saves of the Library by account and slot (the names of the files of each game are there); the people behind the editors. |
| `enhanced/save_editor_vice.ts`, `save_editor_five.ts`, `save_editor_cars.ts` | GTA VI: garage and looks; GTA V: parking places; the cars in 3D (WebGL, our own shapes). |
| `enhanced/cloud_backups.ts` | Library: the Cloud backups card (`core/src/cloud.rs` sends, checks and restores them). |
| `enhanced/save_editor_models.ts`, `save_editor_pictures.ts`, `save_editor_icons.ts` | Picture of each item, themes of the games. |
| `enhanced/ui.ts`, `guide.ts`, `app_dialog.ts`, `release_notes.ts`, `private_text.ts`, … | Support card, guides, dialogs, What's new, privacy mode. |

### `poc/` Python backend

| File | Role |
| --- | --- |
| `dt_backend.py` | Entry point for download sessions (networking, metadata, registry). |
| `dt_download.py` | Download channel and file transfer. |
| `dt_source.py` | Upload: the PC acting as a source console. |
| `dt_discovery.py`, `dt_pair.py`, `dt_ppr_client.py`, `dt_ppr_power.py`, `dt_psk_client.py` | Discovery, pairing, oracle client, power signal, session crypto. |
| `dt_metadata.py`, `dt_layout.py`, `dt_console_manifest.py`, `dt_console_upload.py`, `dt_storage.py`, `dt_local_saves.py` | Metadata databases, manifests and the save library. |
| `dt_resign.py`, `dt_save_editor.py`, `dt_export_zip.py` | Resign, editor workspaces and ZIP export. |
| `dt_ftp_server.py` | Command-line read-only FTP server (127.0.0.1:2121 by default) over Data Transfer files. |
| `dt_roundtrip_diff.py` | Read-only comparison of two downloads of a save (diagnostics). |
| `local_worker/` | Native PS4/PS5 worker (C), shipped prebuilt with `SHA256SUMS`. |

### Other platforms

- `android/`: Kotlin port. `:core` is a pure-Kotlin protocol library tested
  on the JVM against an emulated console; `:app` is the Jetpack Compose app.
- `ios/`: Swift/SwiftUI app started by [@jxzvyy](https://github.com/jxzvyy) (upstream
  pull request #70) and maintained here since 0.6.4. Change its files directly:
  `ios/MAINTAINER_GUIDE.md` explains the code, the tests and the IPA, and
  `ios/UPSTREAM.json` names the commits it started from. `Sources/GarlicCore`
  builds and tests on Linux too (`swift test`); the SwiftUI app needs a Mac.
  `ios.yml` builds it with the version of `package.json`.

## Tests and checks

| Command | What it runs |
| --- | --- |
| `npm run lint` | ESLint, TypeScript, Clippy without any warning. |
| `npm run test:rust` | Unit tests of gte-core and whole jobs against fake servers. |
| `npm run test:node` | `tests/node/*.test.cjs`, four files at a time (jsdom). |
| `npm run test:python` | `tests/python/test_*.py`, save editors included (through `gte-cli`). |
| `npm run test:worker` | Native worker tests in `poc/local_worker/tests`. |
| `npm run verify` | All of the above. |

Interface tests load `index.html` in jsdom, which cannot parse nested CSS:
keep stylesheets flat. `tests/node/locales.test.cjs` fails when a language misses a
text or a placeholder: after adding an English text, run
`node scripts/i18n-build.cjs --missing <code>` for each language.

CI (`.github/workflows`): a commit to `main` starts nothing. A `v*` tag (or a
manual run) starts `identity-check.yml` (pull requests run it too): lint, types,
interface tests and Clippy once, on Linux, the Rust and Python tests on Linux,
Windows and macOS. It also starts `build.yml`, which builds every package (Windows installer and
portable exe, macOS dmg, Linux AppImage and deb, Android apk, ad-hoc signed
iOS IPA and its AltStore/SideStore source), installs and opens the
builds on Windows, macOS, Debian 12 and Ubuntu. `publish.yml` adds the files of
each platform to the release as soon as they are ready, without waiting for the
others, with `.github/release-notes/<tag>.md` (it must have a `### In short`
section) and a line that names the platforms still being built.
`ios.yml` runs `swift test` and builds the IPA when `build.yml` calls it or by
hand.

What keeps them quick:

- **Macs**: GitHub needs 5 to 15 minutes to find one, or gives up. The dmg is
  checked by the job that built it, and `retry.yml` asks again, for about ten
  hours, when no Mac was found (never after a real failure).
- **Downloads**: `.github/scripts/build-app.sh` starts the packaging again when a tool of
  the bundler could not be downloaded (GitHub answered 502 for the 0.6.5 on Linux).
- **One platform only**: run `build.yml` by hand on `main` with the release tag and the
  platform. The other files of the release stay as they are.
- **Compiled dependencies**: a tag can only read the cache of `main`, which a
  manual run of `build.yml` on `main` fills. GitHub drops it after 7 days
  without use; the builds then take about twice as long.
- **Rust version**: fixed in `rust-toolchain.toml`. Before raising it, run
  `npm run verify` with the new one.
- **The setup and the portable exe** are compiled at the same time, with thin
  link-time optimization.

## Packages

| System | Made by | Updates itself |
| --- | --- | --- |
| Windows setup | `tauri build` (NSIS), `build/windows/installer.nsh` removes the version made with Electron | yes |
| Windows portable exe | `scripts/build-portable.mjs` | yes |
| macOS dmg (Intel and Apple silicon) | `tauri build --target universal-apple-darwin`, signed ad hoc | yes, once in Applications |
| Linux AppImage, `.deb` | `tauri build`, on Ubuntu 22.04 so that older systems can run it | yes (`.deb`: asks for the password) |

Keeping them small:

- `build/python/slim_python.py` removes from the bundled Python (Windows, macOS) what
  the backend never loads. A new import in `poc/` may need a part it removes:
  `tests/python/test_slim_python.py` fails then.
- `scripts/shrink-packages.mjs`, after `tauri build` on Linux and macOS, packs
  the `.deb` (xz), the AppImage (zstd, 1 MB blocks) and the dmg (LZMA) again.
- `build/python/slim_engine.py` removes the comments of the GTA VI engine from the
  packages, and checks that the code stays the same. The sources keep them.
- `src-tauri/core/build.rs` packs `data/**/*.json` (3 MB) into one block of 0.3 MB,
  read by `src/data.rs`.
- The pictures of the items are 96 pixels WebP files, 2 KB each.
- The portable exe holds one `.xz` file (`build/python/pack_resources.py`), unpacked
  at the first start.
- `node scripts/compress-titles.cjs` writes `data/titles.tsv.gz`, the only list
  of titles in the app, from the two `.tsv` files.

The AppImage stays the largest (about 80 MB): it carries WebKitGTK, which the
`.deb` (about 12 MB) takes from the system.

`scripts/release-files.mjs` gives them the names of our releases and writes
`latest.yml` and `latest-linux.yml`, which the versions before 0.6.0 read. The
common settings are in `src-tauri/tauri.conf.json`, those of one system in
`tauri.<system>.conf.json`. Linux on a Chromebook is Debian 12: use the `.deb`.

## Updating from upstream

```bash
git remote add upstream https://github.com/earthonion/GarlicTransfer.git  # once
git fetch upstream
git merge upstream/main
npm ci && npm run verify
```

`poc/`, `android/` and `data/` merge as before. Upstream's desktop app is
still in `electron/`, which no longer exists here: each change there conflicts
as "deleted by us" and is carried over by hand to `src/` (interface) or
`src-tauri/core/src/` (the `.cjs` files). `ios/` is maintained here: carry over
by hand what is useful. Then update `UPSTREAM_VERSION` in `src-tauri/core/src/project.rs`.
