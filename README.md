<div align="center">

<img src="docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Download PS5 saves to your PC and upload them back, without a jailbreak.**

[![Total downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?style=for-the-badge&label=downloads&logo=github&color=2ea44f)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)
[![Latest release downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?style=for-the-badge&label=latest%20release&logo=github&color=0a84ff)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?style=for-the-badge&label=version&color=8a5cf6)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)

[![Windows](https://img.shields.io/badge/Windows-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-000000?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-FCC624?style=flat-square&logo=linux&logoColor=black)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Android](https://img.shields.io/badge/Android-3DDC84?style=flat-square&logo=android&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![iOS](https://img.shields.io/badge/iOS%20%2F%20iPadOS-007AFF?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square)](LICENSE)
[![Based on GarlicTransfer](https://img.shields.io/badge/based%20on-GarlicTransfer%200.4.38-8a5cf6?style=flat-square)](https://github.com/earthonion/GarlicTransfer)

[![Support me on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/rival960)

[English](README.md) | [简体中文](readme/README.zh-CN.md) | [繁體中文](readme/README.zh-TW.md) | [Čeština](readme/README.cs.md) | [Dansk](readme/README.da.md) | [Deutsch](readme/README.de.md) | [Ελληνικά](readme/README.el.md) | [Español](readme/README.es.md) | [Suomi](readme/README.fi.md) | [Français](readme/README.fr.md) | [Magyar](readme/README.hu.md) | [Bahasa Indonesia](readme/README.id.md) | [Italiano](readme/README.it.md) | [日本語](readme/README.ja.md) | [한국어](readme/README.ko.md) | [Norsk bokmål](readme/README.nb.md) | [Nederlands](readme/README.nl.md) | [Polski](readme/README.pl.md) | [Português (Brasil)](readme/README.pt-BR.md) | [Português (Portugal)](readme/README.pt-PT.md) | [Română](readme/README.ro.md) | [Русский](readme/README.ru.md) | [Svenska](readme/README.sv.md) | [Türkçe](readme/README.tr.md) | [Українська](readme/README.uk.md)

</div>

GarlicTransfer Enhanced is a fork of [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
by earthonion. It talks to the PS5 through Sony's Data Transfer protocol to
download save containers to a PC, edit them, and send them back to a console on
the latest firmware. The PPR keys come from GarlicSaves volunteer workers or
from your own jailbroken PS5.

> [!NOTE]
> **The PS5 has to be on the latest firmware.** Do not use a DNS that blocks
> Sony's servers with this tool (same note as GarlicTransfer).

> [!IMPORTANT]
> This is research software. **Back up your saves before uploading.** An upload
> can overwrite or remove save data on the console, and the workflow asks you to
> delete the original saves first. The **Help** page in the app explains why.

> [!NOTE]
> GarlicTransfer Enhanced installs beside the official GarlicTransfer. On its
> first launch it copies your GarlicTransfer settings, saved account names and
> PS5 pairings. Saves go to `Documents/GarlicTransferEnhanced`; the Library page
> offers to copy the saves of `Documents/GarlicTransfer` (originals are kept).
> Authorize the new installation once in **Settings → Oracle**.

<p align="center">
  <img src="docs/images/console-classic.webp" alt="Console page: PS5 list with names, pairing and the Getting started checklist (Garlic Classic skin)" width="49%">
  <img src="docs/images/upload-classic.webp" alt="Upload page: saves grouped by account, Refresh users, external save with PS5 or PS4 game ID" width="49%">
</p>
<p align="center">
  <img src="docs/images/help-classic.webp" alt="Help page with search and questions grouped by topic" width="49%">
  <img src="docs/images/console-chill-onion.webp" alt="Console page with the Chill Onion skin" width="49%">
</p>

<p align="center">
  <img src="docs/images/save-editor-items.webp" alt="Save Editor: the items of a Phantom Blade Zero save with their 3D pictures" width="49%">
  <img src="docs/images/guided-save.webp" alt="Guided Save: the games of the PS5 and the community saves of the chosen game" width="49%">
</p>
<p align="center">
  <img src="docs/images/save-editor-library.webp" alt="Save Editor: the GTA VI saves of the Library, by account and by slot" width="49%">
  <img src="docs/images/save-editor-garage.webp" alt="Save Editor: the garage of a GTA VI save, with a car in 3D, its finish, its parts and its plate" width="49%">
  <img src="docs/images/save-editor-storage.webp" alt="Save Editor: the inventory and the storage of a Sekiro save, side by side" width="49%">
  <img src="docs/images/save-editor-gta5.webp" alt="Save Editor: the garage of a GTA V save, with a car in 3D in its real paint, the colours and the parts" width="49%">
  <img src="docs/images/save-editor-creed.webp" alt="Save Editor: the items of an Assassin's Creed Valhalla save" width="49%">
  <img src="docs/images/save-editor-trophies.webp" alt="Save Editor: the Trophies card of a Demon's Souls save, each trophy chosen on its own" width="49%">
  <img src="docs/images/cloud-backups.webp" alt="Library: the Cloud backups card, with the space used and the backups of each game" width="49%">
</p>
<p align="center">
  <img src="docs/images/save-editor-games.webp" alt="Save Editor: the games, each with what its editor can change" width="49%">
  <img src="docs/images/save-editor-hogwarts.webp" alt="Save Editor: the quick changes of a Hogwarts Legacy save" width="49%">
</p>
<p align="center">
  <img src="docs/images/save-editor-pals.webp" alt="Save Editor: the Pals of a Palworld save, a model given to the 36 Pals of a base" width="49%">
  <img src="docs/images/save-editor-spider-man.webp" alt="Save Editor: the quick changes of a Marvel's Spider-Man 2 save" width="49%">
</p>
<p align="center">
  <img src="docs/images/save-editor-workshop.webp" alt="Save Editor: the workshop of a Resident Evil Requiem save, a pistol in 3D with its parts and their levels" width="49%">
  <img src="docs/images/save-editor-map.webp" alt="Save Editor: the map of a GTA III save, with the 99 hidden packages that are left" width="49%">
</p>
<p align="center">
  <img src="docs/images/save-editor-clair-obscur.webp" alt="Save Editor: the expedition of a Clair Obscur: Expedition 33 save and its members" width="49%">
  <img src="docs/images/save-editor-choices.webp" alt="Save Editor: the saves found in a folder, with what each one holds" width="49%">
</p>
<p align="center">
  <img src="docs/images/download-choose.webp" alt="Download page: the saves of a game as they arrive, to keep, skip or stop at" width="49%">
  <img src="docs/images/upload-guide.webp" alt="Animated guide: the menus to open on the PS5 to receive a save" width="49%">
</p>

## What Enhanced adds

Compared with GarlicTransfer 0.4.38. Enhanced versions follow GarlicTransfer's
numbering and stay above its latest release, so the first one is **0.4.30**.

- **Made for beginners**
  - Garlic Classic is the default skin.
  - A "Getting started" checklist on the Console page, "How it works" steps on
    Download and Upload, and a **Help** page with a search (first transfer,
    safety, GarlicSaves, OFW and JB, PS4 saves, Account ID, common messages)
    and a **Report a problem** form that exports a bug report without
    personal details.
  - An assistant on the Upload page for replacing a save that is already on
    the PS5 (keep a copy, delete it on the PS5, upload).
  - A readable activity log in colour: each transfer step in plain words
    (save list received, ready to download, saves sent, the PS5 closing Data
    Transfer), a plain sentence for common errors, protocol lines only with
    "Show technical details".
  - Confirmations in the app's own dialog, in the skin's colours, instead of
    Windows message boxes.
  - The interface in 25 languages.
- **Saves keep their date**: a save sent to the PS5 shows its real date, not
  1/1/1970, and a download keeps the PS5's date on the file.
- **External PS4 saves with their key**: **Add external save…** takes the save
  and its `.bin` together, and adds the `.bin` next to a chosen save by itself,
  also when you drop it.
- **Pairing that waits for the queue**: **Settings → Pairing waits up to** 5 to
  30 minutes, on PC, Android and iOS, so a long GarlicSaves queue no longer
  ends it.
- **Connection lost during a transfer**: the app says it at once, on the page, in the log and with a
  notification. Put the Wi-Fi or the cable back within 3 minutes and the transfer goes on by itself.
- **Send one by one**: each save is its own transfer, one that fails does not
  stop the next ones, and History groups the queue.
- **Compare with Library** after Browse (only on the PS5, only on this PC, on
  both) with **Download what is missing**; Library filters (PS5 / PS4, size)
  and sort; the star and note of a save in the Library list and in History.
- **Tester mode** in Help for people who test new versions (see the
  [tester sheet](tests/TESTING-COMMUNITY.md)); on a Chromebook, the app says
  that Linux apps cannot be reached by the PS5 and links the Android app.
- **GarlicSaves free queue, live**: a line on Download, Upload and Help says
  whether the free queue is closed, open or full, and when a full queue
  reopens; the cards turn green when it opens again. While it is closed,
  transfers stop at once with a plain message (Priority Queue members go on).
  When a GarlicSaves limit is reached, the app says so at once instead of waiting.
  **Settings → Oracle → Set up a jailbroken PS5…** sends the helper to a
  jailbroken PS5, tests its keys and save services, then switches the app
  to it.
- **The PS5 is not found?** Help checks in five steps (same network as the
  PS5, firewall, ports free, IPv6 link-local, VPN), each green, orange or red
  with its action, and the PS5 at its address; on Windows, **Repair the network** fixes the usual
  causes (a Cancel in the Windows firewall window, a Public network, old
  rules of portable versions) with one administrator approval. When the
  router drops network-wide searches, the app asks each address of the
  network. See [docs/network-setup.md](docs/network-setup.md).
- **Errors that say what to do**: a plain title and the steps, in the
  interface language, and a Help answer on the usual errors; **A code on the
  PS5 screen?** explains a PS5 code typed in Help, with a link to the
  [GarlicSaves error lookup](https://garlicsaves.com/tools/error-lookup). The activity log is also saved on disk,
  one file per launch, and a crash is reported at the next start.
- **Updates install themselves** (Windows setup and portable exe, macOS,
  Linux AppImage and `.deb`): the app downloads the new version, checks its
  checksum, installs it and restarts.
- **Follows the PS5**: after each transfer and every 30 seconds while idle,
  the app checks that the chosen PS5 still answers, so pairing works again
  right after the PS5 restarts.
- **Starts faster and installs smaller**: since 0.6.0 the app is made with
  Tauri, Rust and TypeScript instead of Electron. The Windows portable exe
  went from 113 MB to 26 MB.
- **No more stuck uploads**: once the saves are sent, a PS5 that closes Data
  Transfer ends the upload instead of blocking the app with "another transfer
  is already running". The console the app emulates during a transfer no
  longer shows up as a second PS5.
- **Back up and send faster**: **Back Up All Saves** in one click, and drop a
  save file, folder or ZIP on the Upload page, even before Prepare Upload.
  Every save file name the PS5 sends is kept (Phasmophobia, ".txt",
  ".json"…), not only a few known suffixes. External saves take a PS5
  (PPSA) or PS4 (CUSA) game ID and show their files and size; a save ZIP may
  keep its files in a folder. Going back to Download while an
  upload is prepared keeps the save list open.
- **Upload list that makes sense**: saves grouped by PS5 user, Library saves
  of another account grouped under that account's name, and **Refresh users**
  to read a user just added to the PS5.
- **History** of every download and upload (PS5, user, saves, time, reason
  of a failure) with **Download / Send these saves again**.
- **Your PS5, your names**: a name and a color for each PS5, and the
  **GarlicSaves status** (jobs waiting in your queue, workers online) in the
  sidebar, with a full statistics panel one click away, refreshed every 5
  seconds: the free queue (jobs waiting against its 500-job limit, red when
  full or closed) or, with the Priority Queue, your priority jobs, plus every
  GarlicSaves figure. The sidebar and the panel show the same queue.
- **PS5 errors explained**: when the PS5 ends a transfer with an error, the
  log and a window show its code (such as NW-102264), what it means and what
  to do. An upload of a save re-signed for another account asks first.
- **Settings to another PC** (export and import, never the GarlicSaves key or
  the pairings), any **Account ID added by hand**, keyboard shortcuts, and a
  log with search and filters.
- **Library on any drive**: a Library on a FAT32 or exFAT drive (USB stick,
  SD card) works; saves are copied where the drive cannot link files.
- **Fixes sent upstream**
  - "Remember PS5 pairing": a pairing the PS5 refuses is set aside and the
    app pairs again, instead of failing with "download backend exited with
    status 1" on every launch ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), in GarlicTransfer 0.4.23).
  - Upload no longer fails with "save manifest for entry … contains no files"
    when the PS5 renumbered its saves after your download
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), from [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - macOS builds bundle their own Python, and authorizing an installation
    still works when the browser cannot open ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **GarlicSaves Priority Queue in Settings**: see whether your account has
  priority, the plan, the days left, the end date and the renewal, and get,
  renew, manage or cancel it in a window of the app, like the iPhone app's
  supporter card.
- **Clear key-oracle errors**: when GarlicWorker on a jailbroken PS5 sends no
  keys ("0/40 bytes"), the app names the key oracle and says to check it or to
  turn **Use remote oracle** back on; Settings → Oracle says where the keys
  come from when it is off.
- **Android**: one signing key for every release (updates install in place
  from 0.5.0), its own app ID next to upstream's, **Back up everything** to a
  ZIP and back, downloads that go on with the screen off, and a 1.4 MB APK.
- **Android with root**: the ports are opened for a transfer only and always put
  back, even if Android ends the app; what Magisk, KernelSU or APatch answered is
  in the log.
- **Android**: the power button step works on PS5 firmware 14.40 and later,
  and **Technical details** in the session log (with **Copy log**) show where
  a transfer stops.
- **Android for beginners**: a **Help** page explains every step with marked
  screenshots; on a rooted phone, **Grant root** opens the Magisk, KernelSU
  or APatch prompt that Upload needs; PS5s are found even from an Android VM
  (remembered PS5s, then every address of the network).
- **Upload over IPv4** to a hardware-ID-3 PS5 whose network adapter has no
  IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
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
- **Guided Save** page: replace a save of the PS5 with one of the community
  (the Save DB of GarlicSaves) or with your own file, step by step. The
  original is backed up and checked first. From GarlicTransfer 0.4.31. With a
  local worker (a jailbroken PS5), everything stays on your network and no
  GarlicSaves account is needed; only the search for community saves asks
  GarlicSaves, and only when you start it.
- **Choose saves…** on the Download page: see the saves inside a game and download only the
  ones you want. The first time, each save appears as the PS5 sends it: skip it, or stop as
  soon as you have the right one. The app keeps the names for the next time.
- **Animated guides** instead of long messages: when the PS5 waits for you, a short film
  shows the button to press and the menus to open, in your language.
- A **status strip** on every page: the transfer or the save job that runs, the road of its
  steps, its progress, its speed and the time left. Also on Android and iOS.
- **Cloud backups**: with the monthly plan of GarlicSaves that renews, or its 65-day,
  4-month and 1-year plans, keep up to 25 GB of encrypted saves online, without
  PlayStation Plus, on PC, Android and iOS. Choose one or several games in the list, by account; the **Cloud backups** card shows the space
  used, each backup by game (`Astro Bot - PPSA21567`), and restores it, saves it as a
  file or deletes it. The files go to GarlicSaves, never to Sony. From GarlicTransfer
  0.4.32.
- **Save Editor** page: Grand Theft Auto VI and V, Need for Speed Rivals and Hot
  Pursuit Remastered, God of War (2018), Ragnarök with Valhalla and III Remastered, Bloodborne, Sekiro, Demon's Souls (2020), Dark
  Souls I, II and III, Elden Ring, Nightreign, Lies of P, Black Myth: Wukong,
  Phantom Blade Zero, Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D Remake,
  Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 and 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima and Ghost of Yōtei, Dying Light 1 and 2 and
  The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1, 2 and Miles Morales, Silent Hill 2 and f, Forza Horizon 5,
  Solo Leveling: ARISE OVERDRIVE (PC), Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I and II, Palworld, Monster Hunter Rise,
  Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Dragon Ball Xenoverse 1 and 2,
  Dragon Ball FighterZ and Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, fifteen Assassin's Creed games (II to
  Shadows and Black Flag Resynced) and the three Chronicles, 7 Days to Die (PS4 and PS5), The Witcher 3 with its expansions, Devil May Cry 1, 2 and 3
  (HD Collection), 4 Special Edition, 5 and DmC, GTA III, Vice City and San Andreas (The Definitive Edition),
  and Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4 (2005 and the
  remake), 5, 6, 7, Village and Requiem with their DLC, PS4 and PS5 saves.
  - Twenty games a page, by saga (Resident Evil, Grand Theft Auto, Dragon Ball…), with the ones
    the game keeps locked on the side.
  - Each game says what its editor can change: god mode, items, money, level, trophies…
  - Attributes, every item with a 3D picture (add, replace, upgrade, repair,
    remove), the storage box next to the inventory with drag and drop,
    bonfires, bosses, tendency, relics, skills.
  - **GTA VI**: the garage with its cars in 3D (add one of 503 vehicles, parts,
    finish, plate), the look of anyone in the game for Jason and Lucia,
    weapons, clothes, tattoos, cheats, collectibles, world and progress.
  - **GTA V**: money, skills, weapons with their attachments, clothes, 809 vehicles
    to park (GTA Online ones too) with paint, neon, rims, plate and every part of
    the mod shop, missions, Strangers and Freaks, collectibles, Director Mode.
  - **Need for Speed Rivals**: Speed Points, every racer and police car, upgrades,
    pursuit tech, Speedlists, plate.
  - **Assassin's Creed**: health, money, resources, skill points, weapons, outfits,
    collections, and everything a complete game has that yours does not.
  - **Wuchang**: attributes, every weapon, outfit, spell and shrine, trophies one by one.
  - **Hogwarts Legacy** (PS4 and PS5): god mode, one-hit spells, every spell and talent, level
    40, Galleons, gear with its stats and trait, 85 Floo Flames to open or to teleport to,
    collections, potions and ingredients, what the trophies count.
  - **Kingdom Come: Deliverance II**: groschen, attributes and skills, perk points, 1,791 items, combos,
    recipes, the whole map for the fast travel, 600 of carry weight. The first game has its own editor.
  - **Palworld**: gold, technologies, items, the rules of the world (damage, hunger, experience…).
    A page of its own for the **Pals**: party, Palbox, bases and Dimensional Pal Storage as cards,
    with species, level, talents, souls, stars, passive and active skills, work, copies, and models
    to give to several at once. The chests of the bases can be edited too.
  - **Crimson Desert**: money, every bag with 3,036 items to add, gear at its best, abyss gear, skills,
    health, stamina and spirit, the map, travel, a place to start at.
  - **Rise of the Ronin**: gold, silver, items, materials, weapons and gear with their six effects.
  - **Kingdom Hearts III + Re Mind**: munny, items, Keyblades, abilities, party. **Dragon Quest III**: gold,
    bags, level, numbers and spells of each hero. **Detroit: Become Human**: points, extras, flowcharts,
    relationships, choices, who is alive.
  - **Star Wars: Galactic Racer**: money, vehicles, parts, styles, favors, the current run.
    **Aliens: Fireteam Elite 1 and 2**: money, classes, weapons, attachments, perks, missions.
  - **Resident Evil Requiem**: a workshop where each weapon turns in 3D with its parts, their level and its
    rounds. **GTA III, Vice City, San Andreas**: a map of what you have not picked up yet.
  - **Clair Obscur: Expedition 33**: chroma, every weapon, picto, Lumina, outfit and material, level
    99, attributes, skills of each hero, bonds, places to start from.
  - **Ghost of Tsushima** and **Ghost of Yōtei**: resources, ammunition, points, equipment at its
    highest level, longer bars, and the outfits, masks and emotes of Legends.
  - **Dying Light** (Enhanced Edition too), **Dying Light 2** and **The Beast**: money, levels, every
    skill, bag and stash, weapons that never wear, blueprints, outfits. The first two also have a god
    mode, the last two super speed and super jumps.
  - **Marvel's Midnight Suns**: credits, essences, reagents, gifts, outfits, level, friendship and
    stats of each hero. **Satisfactory**: coupons, items, pockets, god mode and flight, free
    buildings, every recipe, travel. **Captain Tsubasa II**: money, the whole shop, every team and move.
  - **Marvel's Spider-Man 1, 2 and Miles Morales**: every suit, skill, suit power and mod, tokens,
    gadgets. The second game also has its level, its meters, New Game+ and places to start from.
  - **Silent Hill 2**: health, supplies, weapons, the photos, notes and maps, the objects of each
    ending, position. **Silent Hill f**: Faith, meters, bag, omamori, letters, journal, endings.
  - **Forza Horizon 5**: credits, skill points, 585 cars for free in the Autoshow.
    **Dynasty Warriors 9 Empires**: gold, supplies, the skills of every weapon.
    **Solo Leveling: ARISE OVERDRIVE** (PC saves, and a copy for the PS5): gold, attributes,
    weapons, outfits, shadows, hunters, skills, artifacts.
  - **Dragon Ball**: Kakarot, Xenoverse 1 and 2 (outfits, Super Souls, skills, quests), FighterZ.
  - **Monster Hunter Rise**, **Onimusha 2**, **Immortals Fenyx Rising**, **PixelJunk Monsters 2**:
    money, weapons, armor, resources, health when the save keeps it.
  - **7 Days to Die**: health, hunger, level, skills, items, clock and rules of the world. PS4:
    what the trophies count. PS5: god mode, perks, crafting, books, challenges, endless
    ammunition, 760 items to add.
  - **God of War**: runes with their stats and numbers to edit, talismans,
    enchantments, armour, resources, bestiary, Valhalla.
  - **Bloodborne**: blood gems and runes with their effects, the Gem Forge,
    chalice altars, lamps, shortcuts and quests, from
    [Bloodborne Save Editor Enhanced](https://github.com/Rival99900/Bloodborne-save-editor-enhanced).
  - **The Witcher 3**: god mode, stamina, a horse that never tires, infinite bombs
    and bolts, crowns, level, 1,200 items, the whole Gwent collection. **GTA: The Trilogy**: money, weapons, collectibles, side
    activities, garages, every statistic. **Devil May Cry**: orbs, weapons, styles,
    moves, ranks.
  - Quick changes fill many values at once: god mode, infinite ammo without
    reloading, difficulty, play time, bonuses, what a trophy asks for, and a
    repair for the Black Myth: Wukong saves whose values are out of the limits
    of the game.
  - **Trophies** have their own card: choose them one by one, or only a part of one (a
    ring, a record, a spell). The game gives the trophy itself when you play on.
  - A whole folder, or several files at once, can be opened: the app says what each one holds and
    which ones are not a save of the game.
  - A **Tips** tab for 20 games: codes of the safes, puzzles, files to open, what the trophies need.
  - The copies made before each change can be turned off, to save space.
  - The saves of the Library are listed by account, with the name of the PS5 user,
    and by slot, for every game. The one you choose is decrypted for you.
  - Each change is listed, and can be undone, before anything is written.
  - Where each editor comes from: [save-editors](src-tauri/core/data/save-editors/README.md).
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) and
  community add-ins, see [SKINS.md](docs/SKINS.md).
- Interface in 25 languages: English, Čeština, Dansk, Deutsch, Ελληνικά,
  Español, Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어,
  Norsk bokmål, Nederlands, Polski, Português (Brasil and Portugal), Română,
  Русский, Svenska, Türkçe, Українська, 简体中文 and 繁體中文.
- Offline PS4/PS5 game names from
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: a read-only list of the items in each hunter's Item
  Box, pouches and loadouts, when you open `data001Slot.bin` in the save editor
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), without the
  Ollama assistant).

## Download

Get the latest build from the [releases page](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| System | File |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (setup) or `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (no install, run it from any folder; the first start of a version unpacks it once, later starts are immediate) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (upload needs root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alpha, ad-hoc signed: install it with SideStore, AltStore, Sideloadly or iloader) |

The iOS app is built from [`ios/`](ios/README.md). [@jxzvyy](https://github.com/jxzvyy)
(formerly jxz4y) started it and stopped working on it in December 2026: it is
maintained here since version 0.6.4 ([maintainer guide](ios/MAINTAINER_GUIDE.md)).
It has the same version number as the other apps, and finds its updates in the
releases of this repository. Angel Garlic and Enhanced Garlic are available as
alternate icons in the app's settings.

> **Coming from an older version?** Up to 0.6.3 the app looked for updates in a
> repository that no longer exists. Install 0.6.4 over it once (your saves and
> settings stay), then **Settings → Updates** works again.

To get its updates on the iPhone, open one of these buttons on the iPhone to add the source
to your signing app:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>Source URL to copy by hand</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- If the old source of jxz4y is still in your signing app, remove it: it no
  longer answers, and a signing app may refuse a second source for the same app.
- AltStore PAL is not supported; use AltStore Classic or SideStore.
- Sideloadly and iloader install the IPA from the release instead (no source).

</details>

The Windows setup, the portable exe, the AppImage, the `.deb` and the macOS app
update themselves from the prompt shown at startup or **Check for updates** at the bottom of
Settings.

You need a PS5 and a PC on the same local network, and either a GarlicSaves
account or a jailbroken PS5 for the local oracle.

> **GarlicSaves, since 28 December 2026.** The free queue holds up to 500
> waiting save jobs, shared by everyone. When it is full it closes for a while
> and reopens by itself: Download, Upload and Help show its state live (closed,
> open or full, and when it reopens). Pairing and transfers use PPR keys: 15
> are free every 12 hours for now, and the account page of GarlicSaves shows
> what is left. The paid [Priority Queue](https://garlicsaves.com/donate/priority)
> skips the free queue, and a jailbroken PS5 can make the keys instead
> (**Settings → Oracle → Set up a jailbroken PS5…**).

## Quick start

The **Getting started** checklist on the Console page walks you through these
steps and turns each one green when it is done:

1. In **Settings → Oracle**, click **Authorize this installation** and approve
   it with your [GarlicSaves](https://garlicsaves.com/register) account.
2. On **Console**, click **Find PlayStations**, choose your console and pair
   it.
3. Use **Download** to copy saves to the PC and **Upload** to send them back.
   To replace a save that is already on the PS5, use **Replace a save that is
   already on my PS5** on the Upload page.

**On Android**, tap the **?** at the top (or **New here? Read how it works**
on Discover): the Help page walks through each step with marked screenshots.
Downloading works without root; uploading needs root, and **Grant root** on
the Upload page opens the root prompt (Magisk, KernelSU or APatch). In an
Android VM, type the PS5's IP address if the search finds nothing.

<img src="docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

The [user guide](docs/USER-GUIDE.md) covers every step, the account ID and
pairing options, uploads, the local library and troubleshooting notes.

<details>
<summary><b>Activity log</b></summary>
<br>
<img src="docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves free queue, live</b></summary>
<br>
<img src="docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Settings: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the plans of GarlicSaves and which ones have the cloud" width="49%">
  <img src="docs/images/priority-queue-active.webp" alt="Priority Queue card: a one-year plan, its days left and its cloud space" width="49%">
</p>
</details>

<details>
<summary><b>Settings → Oracle: set up a jailbroken PS5</b></summary>
<br>
<img src="docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves statistics (every 5 seconds)</b></summary>
<br>
<img src="docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Settings: support the project</b></summary>
<br>
<img src="docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Build from source

Requirements: Rust with [what Tauri needs](https://tauri.app/start/prerequisites/) on your system, Node.js 22+, Python 3.10+.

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
| `npm run lint` | ESLint, TypeScript and Clippy. |
| `npm test` | Rust, Node, PowerShell (where installed), Python and native worker tests. |
| `npm run preview` | The interface in a browser at http://127.0.0.1:4173/ with simulated consoles and saves (`?language=en`, `&page=settings`, `&skin=cmp`; another port: `npm run preview -- 4174`). It never connects to a PS5 or writes `config.ini`. |
| `npm run dist` / `dist:portable` | Installers, or the portable exe for Windows (see [build/windows/build.bat](build/windows/build.bat) for the bundled Windows Python). |

On Linux, uploads bind ports 1004–1006 through `pkexec` (PolicyKit); do not run
the whole app as root.

Project layout:

| Folder | Contents |
| --- | --- |
| `src-tauri/`, `src/` | Desktop app; `src/enhanced/` holds everything GarlicTransfer Enhanced adds |
| `poc/` | Python backend (Data Transfer protocol, library, save editor) |
| `android/`, `ios/` | Mobile ports |
| `build/` | Packaging: icons and logo, the Python bundled with the app (`build/python/`), and what is specific to `windows/`, `macos/`, `linux/` and `ios/` |
| `scripts/` | Checks, translation tools, test runners |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tests; `tests/TESTING-COMMUNITY.md` is the sheet for testers |
| `readme/` | This README in the 24 other languages of the app |
| `examples/` | Skin examples and template |
| `docs/` | User guide, architecture, skin format, reports |

Your settings, GarlicSaves credential, saves and logs (`config.ini`,
`dt_downloads/`, `*.log`) are ignored by Git, so they never end up in a commit.

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how the Tauri app, the
Python backend and the oracles fit together, and how to merge new versions of
upstream GarlicTransfer.

## Support the project

GarlicTransfer Enhanced is free. If it saved your progress, you can support the
people who make it possible:

| Who | What they do | Support |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves and its hosting | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Volunteer worker queue | [Priority queue](https://garlicsaves.com/donate/priority) (faster jobs; in the app: Settings → GarlicSaves Priority Queue) |

The same links are in **Settings → Support the project**.

## Credits

GarlicTransfer Enhanced exists thanks to GarlicTransfer and the people below.
Every release lists them too.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves and the volunteer worker network
  ([Ko-fi](https://ko-fi.com/earthonion)). The app icon is a modernized redraw of the
  GarlicSaves garlic from [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skins, the CMP
  layout, the save editor and much more upstream, plus
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) in Enhanced
  (Pair / Re-Pair / Forget, save editor files out of AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (formerly jxz4y): started the iOS app ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)), copied into `ios/` with
  its local JB worker, updater, save tools and app icons (Angel Garlic, Classic
  and Enhanced), up to version 0.4.30 of
  [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS), and wrote the guide
  to maintain it. [@Rival99900](https://github.com/Rival99900) maintains it now.
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), used by the
  iOS app.
- **nobunaga_ita** (Discord): tests the local worker on a jailbroken PS5.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- [@Moolynx](https://github.com/Moolynx): the status strip ([#117](https://github.com/earthonion/GarlicTransfer/pull/117)).
- Upstream contributors: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911), and everyone who reported issues or sent logs on Discord.
- Pull requests merged in Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), the Wilds inventory reader from
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Monster Hunter Wilds item names: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) by [@kvasszn](https://github.com/kvasszn).
- Save editors: Demon's Souls by [@sekhnat](https://github.com/sekhnat) (MIT), with the learned spells and the storage box from the editor of [@alfizari](https://github.com/alfizari) (Apache-2.0); Dark Souls I, II and III, Elden Ring and Nightreign by [@alfizari](https://github.com/alfizari) (Apache-2.0 and MIT), rewritten in `src-tauri/core/src/save_editors/`;
  Dark Souls II game tables from [DS2S-META](https://github.com/pseudostripy/DS2S-META) by [@Nordgaren](https://github.com/Nordgaren) and [@pseudostripy](https://github.com/pseudostripy) (MIT),
  Dark Souls: Remastered items from [DSR-Gadget](https://github.com/JKAnderson/DSR-Gadget) by [@JKAnderson](https://github.com/JKAnderson) (GPL-3.0).
- Grand Theft Auto VI save editor: **Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage)** (GPL-3.0). The editor here is a modified version, not the official one: [@NotHGM](https://github.com/NotHGM) does not make, check or support it, so report its problems here. What changed is in [save-editors](src-tauri/core/data/save-editors/README.md#grand-theft-auto-vi), its terms in the [NOTICE](poc/gta6/NOTICE). The original can be supported [on its page](https://savegarage.dev/support).
- Bloodborne save editor: [Bloodborne Save Editor Enhanced](https://github.com/Rival99900/Bloodborne-save-editor-enhanced) (GPL-3.0), built on [Bloodborne-save-editor](https://github.com/Noxde/Bloodborne-save-editor) by [@Noxde](https://github.com/Noxde) and Valentino Amato, with the research of [@Argagaes](https://github.com/Argagaes) (GPL-3.0).
- Sekiro save editor: [Sekiro-Save-Editor](https://github.com/alfizari/Sekiro-Save-Editor) by [@alfizari](https://github.com/alfizari) (Apache-2.0); bosses, idols and names from [soulsave](https://github.com/ThisIsAkill/soulsave) by [@ThisIsAkill](https://github.com/ThisIsAkill) (GPL-3.0).
- God of War save editors: item lists of [SaveWizard-Resources](https://github.com/sterben-Dev10/SaveWizard-Resources) (GPL-3.0) by Pj1980, XxUnkn0wnxX, Vicodin10, Skiller and others; weapon levels of God of War III from the patches of [@bucanero](https://github.com/bucanero) (GPL-3.0).
- Resident Evil save editors: the save format from [ree-save-editor](https://github.com/kvasszn/ree-save-editor) by [@kvasszn](https://github.com/kvasszn) and the patches of [@bucanero](https://github.com/bucanero) (GPL-3.0); items, upgrades and the 3D pictures of the items from [RE4-Remake-Save-Editor](https://github.com/distrix11/RE4-Remake-Save-Editor) by [@distrix11](https://github.com/distrix11) (MIT);
  [RE4R-SaveForge](https://github.com/pptt0778-boop/RE4R-SaveForge) by [@pptt0778-boop](https://github.com/pptt0778-boop) (MIT), [BioRand](https://github.com/biorand) by [@IntelOrca](https://github.com/IntelOrca) (MIT), [MultiPresence](https://github.com/Dekirai/MultiPresence) by [@Dekirai](https://github.com/Dekirai) (MIT) and [save-editor-resident-evil-7](https://github.com/unknownv2/save-editor-resident-evil-7) by [@unknownv2](https://github.com/unknownv2) (GPL-3.0).
- Resident Evil 0, HD Remaster, 4 (2005), 5 and 6 save editors: places and tables of the PC saves from [RE0CabbyCodes](https://github.com/SirCabby/RE0CabbyCodes), [RE4OGCabbyCodes](https://github.com/SirCabby/RE4OGCabbyCodes), [RE5CabbyCodes](https://github.com/SirCabby/RE5CabbyCodes) and [RE6CabbyCodes](https://github.com/SirCabby/RE6CabbyCodes) by [@SirCabby](https://github.com/SirCabby) (GPL-3.0), [UniversalSaveEditor](https://github.com/DanCarrillo11/UniversalSaveEditor) by [@DanCarrillo11](https://github.com/DanCarrillo11) (GPL-3.0), [rehdsm](https://github.com/wwlckr/rehdsm) by [@wwlckr](https://github.com/wwlckr) (GPL-3.0),
  [RE5-Save-Editor](https://github.com/shinneider/RE5-Save-Editor) by [@shinneider](https://github.com/shinneider), [re5-new-game](https://github.com/uhTrance/re5-new-game) by [@uhTrance](https://github.com/uhTrance) and [resident-evil-6-save-editor](https://github.com/lightningdotnet/resident-evil-6-save-editor) by [@lightningdotnet](https://github.com/lightningdotnet) (MIT); PS4 checksums from [save-decrypters](https://github.com/bucanero/save-decrypters) by [@bucanero](https://github.com/bucanero) and hzhreal (GPL-3.0).
- Resident Evil Code: Veronica X save editor: the layout of a save and the rules of the items from [recvx-decomp](https://github.com/AshfordFamily/recvx-decomp) by [@AshfordFamily](https://github.com/AshfordFamily) (MIT), the names of the items from [BioRand](https://github.com/IntelOrca/biorand) by [@IntelOrca](https://github.com/IntelOrca) (MIT).
- The Witcher 3 save editor: the save format from [another-life-w3](https://github.com/awarebayes/another-life-w3) by [@awarebayes](https://github.com/awarebayes) (MIT or Apache-2.0); the names of the cheats of the game from the scripts of [w3ee-merges](https://github.com/tmentink/w3ee-merges) by [@tmentink](https://github.com/tmentink) and [w3mods](https://github.com/ehguo/w3mods) by [@ehguo](https://github.com/ehguo) (facts only).
- Devil May Cry save editors: [dmcsaveeditor](https://github.com/joaovitorbf/dmcsaveeditor) by [@joaovitorbf](https://github.com/joaovitorbf), [game-tools-collection](https://github.com/RyudoSynbios/game-tools-collection) by [@RyudoSynbios](https://github.com/RyudoSynbios) and [dmc3-save-converter](https://github.com/xaM9I4uk/dmc3-save-converter) by [@xaM9I4uk](https://github.com/xaM9I4uk) (MIT), [DDMK](https://github.com/serpentiem/ddmk) by [@serpentiem](https://github.com/serpentiem) (zlib), and the patches of [@bucanero](https://github.com/bucanero) (GPL-3.0) (also for Devil May Cry 4 Special Edition). Devil May Cry 5: the names of the values from [RE_RSZ](https://github.com/alphazolam/RE_RSZ) by [@alphazolam](https://github.com/alphazolam) (MIT).
- GTA: The Trilogy save editors: [GTA-Trilogy-Definitive-Edition-SE](https://github.com/clokyyyy/GTA-Trilogy-Definitive-Edition-SE) by [@clokyyyy](https://github.com/clokyyyy) (MIT).
- Grand Theft Auto V save editor: the places of the save, the vehicles, their parts and the names from [GtaVEditor](https://github.com/nikankad/GtaVEditor) by [@nikankad](https://github.com/nikankad) (Apache-2.0, see its [NOTICE](src-tauri/core/data/save-editors/gta-5/NOTICE)), the container of the PS4 save from [save-decrypters](https://github.com/bucanero/save-decrypters) by [@bucanero](https://github.com/bucanero) (GPL-3.0).
- Need for Speed Rivals save editor: the container of the save from [save-decrypters](https://github.com/bucanero/save-decrypters) by [@bucanero](https://github.com/bucanero) (GPL-3.0).
- Assassin's Creed save editors: the format of the saves from [ACBrotherhoodEditor](https://github.com/comradesean/ACBrotherhoodEditor) by [@comradesean](https://github.com/comradesean) (GPL-3.0). What the numbers of the later games mean was learned from the work of [@TpRedNinja](https://github.com/TpRedNinja), [@weicongx](https://github.com/weicongx), [@linzhouyu](https://github.com/linzhouyu), [@Necroarcano](https://github.com/Necroarcano) and [@Jenari-Dev](https://github.com/Jenari-Dev); no code of theirs is here.
- Wuchang: Fallen Feathers save editor: the names of the items from [give_item_cmd_db](https://github.com/mattdavida/give_item_cmd_db) by [@mattdavida](https://github.com/mattdavida) (MIT).
- Hogwarts Legacy save editor: how the save holds its database, and the names of its tables, from the work of [@falker47](https://github.com/falker47/HogwartsLegacy-SaveEditor) (MIT), [@topche-katt](https://github.com/topche-katt/hlsavetool) (MIT) and [@kream0](https://github.com/kream0); the list of the field guide pages from [Legilimens](https://github.com/Malin001/Legilimens) by [@Malin001](https://github.com/Malin001) (MIT, copyright (c) 2023 Malin001).
- 7 Days to Die save editors: the layout of a player from the work of [@Karlovsky120](https://github.com/Karlovsky120), [@gamerpaddy](https://github.com/gamerpaddy) (Unlicense) and [@RussDev7](https://github.com/RussDev7) (GPL-3.0); the names of the items and skills of the Console Edition from the game files collected by [@Insanity404](https://github.com/Insanity404).
- Kingdom Come: Deliverance save editors: the format of the second game and what its values do on a PS5 from [Savesmith](https://github.com/Juanen47/savesmith) by Juan Enrique López Monteagudo ([@Juanen47](https://github.com/Juanen47), GPL-3.0), the checksum of the PC saves from the editor of [@Mizkii](https://github.com/Mizkii) (MIT), the names of the items from [kcd2-cheat](https://github.com/pryans/kcd2-cheat) by [@pryans](https://github.com/pryans), the start of the first game from the notes of [@tristanjahier](https://github.com/tristanjahier/kcd-save-editor).
- Palworld save editor: what the lists of a save hold from [palworld-save-tools](https://github.com/cheahjs/palworld-save-tools) by [@cheahjs](https://github.com/cheahjs) (MIT) and [PalStudio](https://github.com/oMaN-Rod/palworld-save-pal) by [@oMaN-Rod](https://github.com/oMaN-Rod) (GPL-3.0), whose tables name the items, the technologies and the Pals. Palworld and its names belong to Pocketpair, Inc. The skins, the bases and the copies between saves follow [PalworldSaveTools](https://github.com/deafdudecomputers/PalworldSaveTools) by [@deafdudecomputers](https://github.com/deafdudecomputers) (MIT) and what [@uitok](https://github.com/uitok) wrote about the skins.
- Marvel's Spider-Man save editors: the container of the saves from [Overstrike](https://github.com/Tkachov/Overstrike) by [@Tkachov](https://github.com/Tkachov) (GPL-3.0). What the saves hold was found here.
- Forza Horizon 5 save editor: how the profile is encrypted from [Forza-Crypto-Tool](https://github.com/DVS-code/Forza-Crypto-Tool) by [@DVS-code](https://github.com/DVS-code) (GPL-3.0), the names of the cars from [forza-motorsport-car-track-ordinal](https://github.com/bluemanos/forza-motorsport-car-track-ordinal) by [@bluemanos](https://github.com/bluemanos) (MIT).
- Solo Leveling: ARISE OVERDRIVE save editor: the tables and the names from [Solark](https://github.com/GlitchedAdi/Solo-Leveling-Arise-Editor) by [@GlitchedAdi](https://github.com/GlitchedAdi) (GPL-3.0), how the password is made from the work of [@alfizari](https://github.com/alfizari). [@aliend2](https://github.com/aliend2) explained the saves of a new PS5 account and gave the names of 1,126 more things.
- Clair Obscur: Expedition 33 save editor: what the save holds from [universal-save-editor](https://github.com/Lucasifium/universal-save-editor) by [@Lucasifium](https://github.com/Lucasifium) and [CO-E33_Save_editor](https://github.com/Infarctus/CO-E33_Save_editor) by [@Infarctus](https://github.com/Infarctus) (GPL-3.0), the skills from [E33-Randomizer](https://github.com/IhorChornyi314/E33-Randomizer) by [@IhorChornyi314](https://github.com/IhorChornyi314) (MIT).
- Ghost of Tsushima save editor: the header and the checksum from [ghostoftsushima-save-converter](https://github.com/KOVRlN/ghostoftsushima-save-converter) by [@KOVRlN](https://github.com/KOVRlN) (MIT), the resources from universal-save-editor (GPL-3.0). Ghost of Yōtei was read in real saves.
- Dying Light save editors: the names of the items from [DyingLight-Save-Editors](https://github.com/Skeltx/DyingLight-Save-Editors) by [@Skeltx](https://github.com/Skeltx) and [DL2_Save_Editor](https://github.com/Marcel-TO/DL2_Save_Editor) by [@Marcel-TO](https://github.com/Marcel-TO) (MIT), the bag of the first game from universal-save-editor (GPL-3.0).
- Marvel's Midnight Suns save editor: the layers of the file from universal-save-editor (GPL-3.0), how the heroes and the resources are kept from [save-game-editor-for-marvel-midnight-suns](https://github.com/k0pernikus/save-game-editor-for-marvel-midnight-suns) by [@k0pernikus](https://github.com/k0pernikus) (MIT).
- Satisfactory save editor: the format from [satisfactory-file-parser](https://github.com/etothepii4/satisfactory-file-parser) by [@etothepii4](https://github.com/etothepii4) (MIT) and [sat_sav_parse](https://github.com/GreyHak/sat_sav_parse) by [@GreyHak](https://github.com/GreyHak) (GPL-3.0), the names of the values from the headers of the [Satisfactory Modding](https://github.com/satisfactorymodding) community.
- Crimson Desert save editor: the format, the names and the limits from [crimson-desert-save-editor](https://github.com/geonuz/crimson-desert-save-editor) by [@geonuz](https://github.com/geonuz) and [cd-save-editor](https://github.com/AgentKush/cd-save-editor) by [@AgentKush](https://github.com/AgentKush) (MIT).
- Kingdom Hearts III save editor: the places and the names from [kh3-save-editor](https://github.com/thirteenth-order/kh3-save-editor) by [@thirteenth-order](https://github.com/thirteenth-order) (GPL-3.0), on the maps of KHSave by [@Xeeynamo](https://github.com/Xeeynamo).
- Dragon Quest III HD-2D Remake save editor: the names from the data tables published by [@KodywithaK](https://github.com/KodywithaK/Dragon-Quest-III-HD-2D-Remake).
- Aliens: Fireteam Elite save editors: how the save is hidden, and the names of the second game, from [AFE2SaveEditor](https://github.com/gurudennis/AFE2SaveEditor) by [@gurudennis](https://github.com/gurudennis) (MIT).
- Detroit: Become Human save editor: the places of the values, as facts, from what [@pancaje](https://github.com/pancaje/DBHeditor) and [@BouncingElf10](https://github.com/BouncingElf10/DBHEditor) found for the PC version.
- Dragon Ball: Sparking! ZERO save editor: the names from the lists of the [Dragon Ball Z League](https://github.com/DragonBallZLeague/SparkingZero).
- Rise of the Ronin save editor: the names of the weapons and of the effects from the players of the [FearLess Cheat Engine](https://fearlessrevolution.com/viewtopic.php?t=34205) forum. The parts of the Requiem weapons were compared with the [list of Game8](https://game8.co/games/Resident-Evil-Requiem/archives/582586).
- Star Wars: Galactic Racer, DmC Definitive Edition, Assassin's Creed Chronicles and the map of the GTA trilogy were read in real saves.
- Silent Hill 2, Silent Hill f, Dynasty Warriors 9 Empires and Captain Tsubasa II were read in real saves.
- Monster Hunter Rise save editor: the names of the values from [mhrise-save-editor](https://github.com/ChevalGrand/mhrise-save-editor) by [@ChevalGrand](https://github.com/ChevalGrand) (MIT), the numbers of the items from the tables listed by [MHR-Editor](https://github.com/Synthlight/MHR-Editor) by [@Synthlight](https://github.com/Synthlight). The rarities, and what each rank allows, from [mhrice](https://github.com/wwylele/mhrice) by [@wwylele](https://github.com/wwylele) (MIT) and [MHRice_Wrangler](https://github.com/NoswalDev/MHRice_Wrangler) by [@NoswalDev](https://github.com/NoswalDev) (MIT).
- Dragon Ball save editors: Xenoverse from [XV2-Tools](https://github.com/LazyBone152/XV2-Tools) by [@LazyBone152](https://github.com/LazyBone152) (MIT) and the encryption published by [@bawsdeep](https://github.com/bawsdeep), Eternity and [@bucanero](https://github.com/bucanero); Kakarot from [dbz-kakarot-save-syncer](https://github.com/deusgladiorum/dbz-kakarot-save-syncer) by [@deusgladiorum](https://github.com/deusgladiorum) (MIT). FighterZ, PixelJunk Monsters 2 and Onimusha 2 were read in real saves.
- Black Myth: Wukong save editor: the save format, limits and names from [black-myth-wukong-save-editor](https://github.com/ltkien0105/black-myth-wukong-save-editor) by [@ltkien0105](https://github.com/ltkien0105) (MIT), the kinds of items from [wukong-save-editor](https://github.com/CH4M0D/wukong-save-editor) by [@CH4M0D](https://github.com/CH4M0D) (GPL-3.0).
- Phantom Blade Zero save editor: the save format from [SaveSmith](https://github.com/gundamff/SaveSmith) by [@gundamff](https://github.com/gundamff) and [PBZ-Editor](https://github.com/qry6868/PBZ-Editor) by [@qry6868](https://github.com/qry6868) (MIT).
- The 3D pictures of the items of the other games are our own models ([tools/item-pictures](tools/item-pictures/README.md)), not the pictures of the games.
- The images of the games on the Save Editor page belong to their publishers (Sony Interactive Entertainment, FromSoftware, Bandai Namco, Neowiz, Capcom, Game Science, S-GAME, CD PROJEKT RED, Rockstar Games, Electronic Arts, Ubisoft, 505 Games, The Fun Pimps, Warhorse Studios, Pocketpair, Q-Games, Insomniac Games, Marvel, Konami, Xbox Game Studios, Netmarble, Koei Tecmo, Kepler Interactive, Techland, 2K, Coffee Stain). This project is not affiliated with them.
- PS4/PS5 title data: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) by [@andshrew](https://github.com/andshrew) (MIT).

## License

GPL-3.0, like GarlicTransfer. See [LICENSE](LICENSE). The bundled title data
keeps its own MIT license ([data/PlayStation-Titles-LICENSE.txt](data/PlayStation-Titles-LICENSE.txt)).
