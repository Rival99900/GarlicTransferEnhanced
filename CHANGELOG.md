# Changelog

GarlicTransfer Enhanced versions. Each one names the upstream
[GarlicTransfer](https://github.com/earthonion/GarlicTransfer) release it is
based on; upstream changes themselves are listed in upstream's releases.

## 0.1.0 (based on GarlicTransfer 0.4.22)

First release of the fork.

### Additions

- Runs beside the official GarlicTransfer: own product name
  (`GarlicTransferEnhanced`), application ID, data folder, installer names and
  Linux polkit action.
- First launch imports GarlicTransfer's settings, saved account names and PS5
  pairings. The GarlicSaves credential is not copied; authorize the new
  installation once.
- Settings → **Support the project**: Ko-fi for Rival960 and earthonion, the
  GarlicSaves priority queue, and the repository. Settings also shows the
  upstream version the build is based on.
- "Enhanced" badge next to the Classic brand; skins show "GarlicTransfer
  Enhanced" under their mascot.
- Native iOS port (upstream pull request #70 by jxz4y, alpha, not built in
  this repository's CI).
- `poc/dt_roundtrip_diff.py` (upstream pull request #5 by Gregory Grande):
  read-only comparison of two downloads of the same save, extended to the
  current `Saves/` + `Transfer-Metadata/` layout (`--before-id`, `--after-id`).
- macOS 14.23 GTA VI field report (upstream pull request #31 by Aaron Pinto).
- Developer commands: `npm run verify`, `npm run lint`, `npm test`,
  `npm run test:node`, `npm run test:python`, `npm run test:worker`.
- Documentation: [architecture guide](docs/ARCHITECTURE.md) and
  [user guide](docs/USER-GUIDE.md).

### Modifications

- Updates are checked against `Rival99900/GarlicTransferEnhanced` releases
  only, so the app never offers an upstream build.
- GarlicSaves oracle relay: status polls and result downloads retry network
  errors, timeouts and HTTP 429/5xx with a growing delay; a job submission is
  repeated only when it never reached the job server (connection refused,
  name not resolved, or a 429/502/503/504 gateway answer); every
  request stops after 30 seconds; HTML error pages are reduced to their title.
- macOS builds bundle a portable Python and the CI checks the relocated app
  (upstream pull request #66 by XingChenWa).
- `npm run check` finds every JavaScript file itself instead of using a
  hand-written list that had missed four files.
- CI also runs on pushes to `main` and adds a lint step.

### Fixes

- Upload no longer fails with "save manifest for entry … contains no files"
  when the PS5 renumbered its Data Transfer entries after the download
  (upstream issue #45, pull request #65 by meek72911).
- Authorizing an installation no longer fails when the default browser cannot
  open: the app keeps waiting and shows the link to copy (upstream pull
  request #66).
- When no volunteer worker finished within 10 minutes, the relay now reports
  it instead of requesting an unfinished result.
- The relay stops polling GarlicSaves once it is stopped or its connection is
  reset.
- Linux `.deb`: chrome-sandbox is setuid again and `garlic-transfer-enhanced`
  is added to `/usr/bin`. Upstream's custom post-install script had replaced
  electron-builder's, so Electron could not start where unprivileged user
  namespaces are blocked (Ubuntu 24.04). The package also declares its
  license.
- Three duplicate keys removed from the Simplified Chinese translation.
- The user guide links to the local worker notes instead of a missing
  `LOCAL-WORKER.md`.

### Upstream files changed by the fork

To make upstream merges predictable, these upstream files carry fork edits:
`package.json`, `README.md`, `build.bat`, `Garlic-Firewall-Helper.bat`,
`build/linux/postinst.sh` and the polkit policy, `.github/workflows/*.yml`,
`electron/main.cjs`, `electron/preload.cjs`, `electron/index.html`,
`electron/config.cjs`, `electron/i18n.js`, `electron/updates.cjs`,
`electron/remote_oracle.cjs`, `electron/account_close.cjs`,
`electron/save_editor.cjs`, `electron/skin_appearance.js`,
`electron/workspace_io.cjs` (lint comment), `electron/locales/zh-CN.js`,
`poc/dt_resign.py` (unused imports), `tests/updates.test.cjs` and
`tests/remote_oracle.test.cjs`.
