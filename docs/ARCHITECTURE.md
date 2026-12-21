# How GarlicTransfer Enhanced is built

This page maps the code so you can find where something happens before you
change it. GarlicTransfer Enhanced keeps upstream's file layout on purpose:
updates from [earthonion/GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
merge with a plain `git merge`. Fork-only code lives in `electron/enhanced/`
(see [Fork additions](#fork-additions)).

## Repository layout

```text
electron/            Desktop app: main process (.cjs), renderer (.js), index.html
  enhanced/          GarlicTransfer Enhanced additions (identity, log, dialogs,
                     guides, updates…); upstream files only call into it
  locales/           The 25 interface languages (generated, see its README)
  skins/             Bundled skins (skin.json + WebP mascot)
poc/                 Python backend (Data Transfer protocol, library, editor)
  local_worker/      Native PPR worker for a jailbroken PS5 (C, vendored)
save-editors/        Save Editor page: one Python editor per game, run by
                     run.py (see its README; based on alfizari's editors,
                     Lies of P is ours)
data/                PS4/PS5 title names (andshrew/PlayStation-Titles)
android/, ios/       Mobile ports
build/               Packaging: icons, Linux scripts, macOS signing and Python,
  windows/           build.bat, embedded-Python config, firewall helper, splash
scripts/             Developer tools: checks, i18n, Python test runner
tests/node/          JavaScript tests (node --test) and their fixtures
tests/python/        Python backend tests (unittest)
examples/            Skin examples and the skin template
docs/                Guides, skin format, field reports, upstream history
```

`.gitignore` keeps personal data out of the repository: `config.ini`
(settings and the GarlicSaves credential), `dt_downloads/` (saves), logs and
local `Skins/`.

## The big picture

```text
┌──────────────────────── Desktop app (Electron) ────────────────────────┐
│ Renderer (electron/index.html + classic scripts)                       │
│   pages, skins, library, save editor                                   │
│        │  window.saveTransfer / saveEditor / saveAccounts /            │
│        │  garlicEnhanced  (preload.cjs, contextIsolation + sandbox)    │
│        ▼                                                               │
│ Main process (electron/main.cjs and *.cjs helpers)                     │
│   IPC handlers, settings, pairing store, oracle relay, updates         │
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
| Decrypt / encrypt / resign | `save-editor:*` (`save_editor.cjs`) | `poc.dt_save_editor`, `poc.dt_resign` | Jobs run on GarlicSaves workers or the local worker. |
| Decrypted ZIP export | `dialog:export-zip` | `poc.dt_export_zip` | |

Every Python module reads its options as one JSON line on standard input and
answers with JSON lines such as `{"type": "status", "message": "…"}`. Secrets
(account IDs, keys) never go on the command line.

### The PPR oracle

Data Transfer needs a key derivation that only a PS5 can do. Two choices:

- **Volunteer workers**: `electron/remote_oracle.cjs` opens a local TCP relay.
  The Python backend sends it 32 bytes; the relay submits a `ppr_derive` job to
  GarlicSaves (`/api/v1/jobs`), polls it, and returns 40 bytes of keys.
  Transient server errors are retried (see the tests in
  `tests/node/remote_oracle.test.cjs`).
- **Local oracle**: a jailbroken PS5 runs `poc/local_worker/garlic-local-worker.elf`
  (sent to its payload listener on port 9021). Port 9022 answers PPR requests
  and port 9023 runs decrypt, encrypt and resign jobs
  (`electron/local_helper.cjs`, `electron/local_worker.cjs`).

## Where files are stored

| What | Where |
| --- | --- |
| Settings | `<userData>/config.ini` (`electron/config.cjs`) |
| Saved account names | `<userData>/account-list.json` (`electron/account_store.cjs`) |
| PS5 pairings | `<userData>/pairings/` (`electron/pairing_store.cjs`) |
| Save library | `Documents/GarlicTransferEnhanced/<console-host-id>/` by default (`dt_downloads/` in a source checkout) |
| Library copy decision | `<userData>/library-migration.json` (`electron/enhanced/library_migration.cjs`) |
| Refused pairings | `<userData>/pairings/…/pairing-prefix.refused-<time>.bin` (`electron/enhanced/pairing_recovery.cjs`) |
| Transfer history | `<userData>/transfer-history.json`, 200 entries at most (`electron/enhanced/transfer_watch.cjs`) |
| Temporary files | `<temp>/GarlicTransferEnhanced/session-<pid>-<start>/` (`uploads/`, `downloads/`, `pairing/`, `save-editor/`), removed at close (`electron/enhanced/temp_session.cjs`) |
| Save Editor log | `<userData>/logs/save-editor.log`, 512 KB then rotated (`electron/enhanced/save_editors.cjs`) |
| Save Editor backups | `<userData>/save-editor/backups/<editor>/<time>/`, the save files before each edit |
| Downloaded updates | `<temp>/GarlicTransferEnhanced/update/`, removed after three days |
| Portable exe files | `%LOCALAPPDATA%\GarlicTransferEnhanced\portable\<build id>\` (`build/windows/portable.nsi`) |

`<userData>` is named after `name` in package.json: `%APPDATA%\garlic-transfer-enhanced`
on Windows, `~/Library/Application Support/garlic-transfer-enhanced` on macOS and
`~/.config/garlic-transfer-enhanced` on Linux. The official app uses
`garlic-transfer`; `electron/enhanced/upstream_import.cjs` reads it once on the first launch.

Inside a console profile:

```text
<console-host-id>/
  Saves/<user-id>/<PPSA-or-CUSA-title-id>/<encrypted save files>
  Transfer-Metadata/metadata.db, manifest.json, <entry-id>/manifest.json, …
  Other Needed Data/<entry-id>/…, Backups/<entry-id>/…
```

Folder rules are implemented twice and must stay in step:
`poc/dt_layout.py` (Python) and `electron/download_layout.cjs` +
`electron/folder_paths.js` (JavaScript). Both read the older layout
(one numbered folder per entry) as well.

## Desktop code by folder

### `electron/` main process (`.cjs`)

| File | Role |
| --- | --- |
| `main.cjs` | Window, every `ipcMain.handle`, Python process management. |
| `preload.cjs` | The only bridge to the renderer (`contextBridge`). |
| `config.cjs` | `config.ini` read and write. |
| `paths.cjs` | Resource, Python and download paths; finds a usable Python. |
| `remote_oracle.cjs`, `device_auth.cjs`, `proxy.cjs` | GarlicSaves relay, installation authorization, optional proxy. |
| `pairing_store.cjs`, `console_names.cjs`, `discovery.cjs` | Console identity and pairing. |
| `save_editor.cjs`, `workspace_io.cjs`, `workspace_saves.cjs`, `save_temps.cjs` | Save editor jobs and safe file replacement. |
| `local_pc.cjs`, `local_folder.cjs`, `external_save.cjs` | Saves that come from the PC instead of a download. |
| `local_helper.cjs`, `local_worker.cjs`, `local_protocol.cjs` | Jailbroken-PS5 helper. |
| `skins.cjs`, `skin_protocol.cjs`, `skin_theme.cjs` | Skins and the `garlic-skin:` protocol. |
| `updates.cjs` | Update check against this fork's GitHub releases; the portable Windows exe is offered the portable asset, installed copies the installer. |
| `windows_network.cjs`, `windows_firewall.cjs` (+ `.ps1`) | Windows network profile and temporary firewall rules. |

### `electron/` renderer (`.js`, loaded by `index.html` in order)

The renderer scripts are classic scripts that share globals, so their load
order in `index.html` matters. `npm run lint` checks them together.

| File | Role |
| --- | --- |
| `i18n.js`, `locales/*.js` | Translations (English is the source text). |
| `renderer.js` | Console, download, upload and settings pages. |
| `my_saves.js` | Library page and save editor. |
| `cmp_skin.js`, `skin_appearance.js`, `theme_layout.js` | Skins, tree layout and layout themes. |
| `workspace_tree.js`, `paged_editor.js`, `editor_*.js` | Editor tree and text/byte editors. |
| `console_info.js`, `console_locator.js` | Console table and locating a PS5. |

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
- `ios/`: Swift/SwiftUI app started by jxz4y (upstream pull request #70).
  jxz4y's account and the standalone GarlicTransfer-iOS repository are gone
  (December 2026), so GarlicTransfer Enhanced maintains the iOS app: `ios/` is
  a copy of the `ios/` folder of earthonion/GarlicTransfer.
  `node scripts/sync-ios.cjs <GarlicTransfer checkout>` refreshes it, applies
  `build/ios-overrides/` (the Enhanced icon as `Branding/ChristmasGarlic.png`, the
  app's default icon) and our patches (`build/ios-patches/`), and writes the
  commit, the `project.yml` version and the GarlicTransfer release in
  `ios/UPSTREAM.json`. `ios.yml` builds with that release version
  (`MARKETING_VERSION`) and runs the app's `VerifyAppIcons.py`. It cannot be built or tested on Linux; see `ios/README.md`.

## Tests and checks

| Command | What it runs |
| --- | --- |
| `npm run check` | `node --check` on every JavaScript file. |
| `npm run lint` | ESLint, then a shared-globals check of the renderer scripts. |
| `npm run test:node` | `tests/node/*.test.cjs`, four files at a time (jsdom for renderer tests). |
| `npm run test:python` | `tests/test_*.py`. |
| `npm run test:worker` | Native worker tests in `poc/local_worker/tests`. |
| `npm run verify` | All of the above. |

Renderer tests load `index.html` in jsdom, which cannot parse nested CSS:
keep stylesheets flat. `tests/node/locales.test.cjs` fails when a language misses a
text or a placeholder: after adding an English text, run
`node scripts/i18n-build.cjs --missing <code>` for each language.

CI (`.github/workflows`): a commit to `main` starts nothing. A `v*` tag (or a
manual run) starts `identity-check.yml`, which runs `npm run verify` on
Windows, macOS and Linux plus the Android core tests (pull requests run it
too), and `build.yml`, which builds every package (Windows installer and
portable exe, macOS dmg, Linux AppImage and deb, Android apk, ad-hoc signed
iOS IPA and its AltStore/SideStore source), installs the Windows and macOS
builds to smoke-test them, then publishes the release with
`.github/release-notes/<tag>.md` (it must have a `### In short` section).
`ios.yml` runs `swift test` and builds the IPA when `build.yml` calls it or by
hand.

## Fork additions

Everything specific to GarlicTransfer Enhanced, kept apart so upstream
changes merge cleanly:

| File | Purpose |
| --- | --- |
| `electron/enhanced/project.cjs` | Product name, update repository, support links, upstream base version. |
| `electron/enhanced/upstream_import.cjs` | First-launch import of settings, account names and pairings from GarlicTransfer (not the skin: Garlic Classic is the default). |
| `electron/enhanced/library_migration.cjs` | Offer to copy `Documents/GarlicTransfer` into the Enhanced library, never replacing a file. |
| `electron/enhanced/pairing_recovery.cjs` | Sets aside a saved pairing the PS5 refuses so the app pairs again. |
| `electron/enhanced/ui.js`, `electron/enhanced/style.css` | Settings support card, edition badge, Library copy offer, Upload replace assistant. |
| `electron/enhanced/activity_log.js` | Readable activity log: levels, plain sentences for known errors, transfer steps, technical details on demand. |
| `electron/enhanced/backend_text.js` | Translated wording of backend status lines and main-process errors; removes Electron's "Error invoking remote method" wrapper. |
| `electron/enhanced/app_dialog.js` | In-app confirmation dialog that replaces the native message box (in the app only; the jsdom tests keep the native path). |
| `electron/enhanced/auto_update.cjs` | Downloads, checks (SHA-256 / SHA-512) and installs updates for the Windows setup, the portable exe and the AppImage. |
| `electron/enhanced/guide.js` | Getting started checklist and page guides; reads the settings form and console controls, no IPC. |
| `electron/enhanced/upload_watch.cjs` | Upload watchdog: warns after a minute and stops after six when the PS5 goes silent before any save data is sent. |
| `electron/enhanced/private_text.js` | Privacy mode: finds paths, addresses, IDs, e-mails and known names inside free text; wraps them in blurred spans, redacts "Copy". |
| `electron/enhanced/private_dialogs.cjs` | Privacy mode: system open and save windows start in the saves folder. |
| `electron/enhanced/temp_session.cjs`, `child_env.cjs` | One temporary folder per run, swept at the next start; Python gets it through TMP/TEMP/TMPDIR. |
| `electron/enhanced/release_notes.js` | Safe Markdown rendering of release notes, "In short" summary, What's new dialog. |
| `electron/enhanced/transfer_watch.cjs` | Transfer history, taskbar progress and the notification at the end of a transfer. |
| `electron/enhanced/saves_folder.cjs` | Before an upload reads the PS5 user list again, checks the saves folder and finds the one that knows the PS5. |
| `electron/enhanced/bug_report.cjs` | Help → Export a bug report: redacted ZIP (report, activity log, history). |
| `build/windows/portable.nsi`, `scripts/portable-template.cjs` | Portable exe launcher that unpacks once per build and closes without an installer window. |
| `scripts/sync-ios.cjs`, `scripts/altstore-source.cjs` | Copy of GarlicTransfer's iOS app into `ios/`; AltStore/SideStore source for the release IPA. |
| `electron/locales/*.js`, `locales/all.cjs`, `locales/source.json` | The 25 languages; see [the locale README](../electron/locales/README.md). |
| `scripts/` | Syntax check, renderer globals check, Python test runner, `i18n-keys.cjs` and `i18n-build.cjs`. |
| `eslint.config.mjs` | Lint rules (style rules off to keep upstream diffs small). |

Upstream files changed by the fork are listed in [CHANGELOG.md](../CHANGELOG.md).

## Updating from upstream

```bash
git remote add upstream https://github.com/earthonion/GarlicTransfer.git  # once
git fetch upstream
git merge upstream/main
npm ci && npm run verify
```

Expected conflicts are small: `package.json` (name, version, scripts),
`README.md`, and the few lines that use `PROJECT` from `electron/enhanced/project.cjs`.
After a merge, update `upstreamVersion` in `electron/enhanced/project.cjs`.
