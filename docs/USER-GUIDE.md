# GarlicTransfer Enhanced user guide

This guide comes from the upstream GarlicTransfer README and applies to
GarlicTransfer Enhanced as well. Page names depend on the skin: Garlic Classic,
the default, shows **Console**, **Download**, **Upload**, **Library** and
**Help**; the other skins show **Locate PS5**, **PS5 to PC**, **PC to PS5** and
**Local files**.

New to the app? Follow the **Getting started** checklist on the Console page:
each step turns green when the app sees it done and has a button that opens
the right setting. The **Help** page answers the common questions (what you
need, safety, GarlicSaves, OFW and JB, the power button, why saves must be
deleted first, where saves are stored, common messages).

> [!IMPORTANT]
> This is research software. Back up your saves before using Upload. Upload can
> overwrite or remove console save data, and the workflow intentionally asks
> you to delete the original saves first.

## Firmware status

Console-to-PC downloading has been exercised on 13.60. On one tested 14.22 console, browsing from the home screen and downloading the save list worked with the decimal PSN account ID. GarlicTransfer accepts that ID directly or reads it from a standard PS4 USB backup folder. The one-time Data Transfer menu pairing alternative is experimental: its listener has automated protocol tests but has not yet completed a live PS5 pairing. Other firmware versions use the inferred major-version mapping and remain unverified.

## Requirements


- Node.js 22 or newer, npm and Rust ([what Tauri needs](https://tauri.app/start/prerequisites/) on your system).
- Python 3.10 or newer.
- The Python packages in `requirements.txt`.
- A PS5 and PC on the same local network.
- An HTOS worker/API key for the volunteer oracle, or a jailbroken PS5 for a local oracle.
- On Linux, `pkexec`/PolicyKit for the Upload backend to bind TCP ports 1004/1005 and UDP port 1006. Only the backend requests elevation; the app runs as the normal user. On Debian/Ubuntu, the package is `policykit-1`.

## Install

### Updates

**Check for updates** at the bottom of Settings (and the prompt shown at startup)
finds new releases of GarlicTransfer Enhanced. The Windows setup, the Windows
portable exe, the macOS app, the Linux AppImage and the `.deb` install them by themselves: **Install
update** downloads the package, checks its SHA-256 (or the SHA-512 of
`latest.yml`), installs it and restarts the app. Nothing is installed when the
checksum is missing or wrong. On macOS, move the app to Applications first. The
`.deb` asks for your password (not on a Chromebook).


```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm install
python3 -m venv .venv
. .venv/bin/activate
pip install -r requirements.txt
```

Activate the Python environment before starting the app so its `python3` can import `cryptography`:

```bash
. .venv/bin/activate
npm start
```

On Linux, if `pkexec` is missing:

```bash
sudo apt install policykit-1
```

Do not run the whole app as root. Upload will display a PolicyKit authentication prompt when privileged ports are required.

## Configuration


Open **Settings** in the app and choose **Save settings** to create `config.ini`. This file may contain your worker key and is deliberately excluded from git. `config.example.ini` documents the available settings.

**Settings → Language** offers Automatic (system language) and 25 languages:
English, Čeština, Dansk, Deutsch, Ελληνικά, Español, Suomi, Français, Magyar,
Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk bokmål, Nederlands, Polski,
Português (Brasil), Português (Portugal), Română, Русский, Svenska, Türkçe,
Українська, 简体中文 and 繁體中文. Saving a different interface language reloads
the Settings view. If a transfer or editing session is open, finish it and
save settings again to apply the language. Automatic uses the operating
system's preferred languages and falls back to English. See
[the locale directory](../src/locales/README.md) to add a translation.

Oracle choices:

- **Volunteer workers:** click **Authorize this installation** in Settings and approve the request with your GarlicSaves account. Each installation receives a separate revocable credential and can access only its own jobs. The server must support `ppr_derive`; the corresponding worker implementation is in garlic-worker 1.1.7 or newer.
- **Local oracle:** disable volunteer workers and enter the jailbroken PS5's IPv4 address. GarlicTransfer deploys `poc/local_worker/garlic-local-worker.elf` through the console's payload listener on port 9021 when needed. The combined helper provides transfer keys on port 9022 and local decrypt, encrypt and resign jobs on port 9023. See [the local worker notes](../poc/local_worker/README.md) for setup.

If pairing or a transfer stops with **"key oracle closed the connection
without keys (0/40 bytes)"**, GarlicWorker on the jailbroken PS5 answered with
no keys: the PS5 could not make them (in the PS5 log, `PFAuthClient` fails
with `ret=0x8041013d` and GarlicWorker exits). Check that GarlicWorker runs at
the local oracle IP, or turn **Use remote oracle** back on and authorize the
installation with GarlicSaves. Settings → Oracle shows this note when the
remote oracle is off.

### GarlicSaves Priority Queue

**Settings → GarlicSaves Priority Queue** shows, for the authorized
installation, whether your GarlicSaves account has priority (priority jobs
start before the free queue), the plan (with or without the cloud), the days left,
the end date, automatic renewal and the next renewal. **Get priority** and
**Renew priority** open the GarlicSaves priority page, **Manage or cancel**
opens your GarlicSaves account page, where a monthly plan is cancelled. Both
open in a window of the app that keeps its own GarlicSaves sign-in; payment
pages from Stripe open there too, any other link opens in your browser. When
you close the window, the card reads the status again. **Refresh status**
reads it at any time.

The GarlicSaves statistics panel (click the status in the sidebar) shows
**Jobs waiting** against the free queue, for example 6/500. The free queue
takes up to 500 waiting jobs; while more wait, the tile turns red, and it goes
back to normal once the queue is under the limit.

### Authorize an installation

1. Create an account at [garlicsaves.com/register](https://garlicsaves.com/register), or sign in at [garlicsaves.com/login](https://garlicsaves.com/login).
2. In GarlicTransfer, open **Settings**, keep **Use volunteer workers** enabled, and click **Authorize this installation**.
3. In the browser, check that the code matches the app and approve the request. If the browser asks you to sign in, sign in and reopen the authorization link.
4. Return to GarlicTransfer after the browser confirms approval. The credential is stored locally in `config.ini`, which is excluded from git.

Advanced users can still paste an HTOS worker/API key generated from the server's Contribute page into **Server key**. This is an HTOS worker key, not a Forgejo token or a PSN credential. You do not need to run a worker console yourself to submit jobs to the volunteer oracle.

Installed builds keep saves in `Documents/GarlicTransferEnhanced` (a source
checkout uses `dt_downloads`). If `Documents/GarlicTransfer` from the official
app has saves, the Library page offers to copy them: files that already exist
are never replaced and the originals stay where they are. You can also keep
using the old folder, or hide the offer. Downloads are separated as:

```text
dt_downloads/<console-host-id>/
  Saves/<user-id>/<PPSA-or-CUSA-title-id>/<encrypted-save-files>
  Transfer-Metadata/
    metadata.db
    manifest.json
    <entry-id>/manifest.json
    generated-metadata.db
    generated-upload-manifest.json
    dt-source.log
  Other Needed Data/
    <entry-id>/<non-save-files>
    Backups/<entry-id>/<editor-backups>
    external-save-<timestamp>/<upload-staging>
```

Save folders contain payloads only. New download manifests are stored separately
under `Transfer-Metadata`. Existing numeric entry folders are still supported
and are not automatically moved. My Saves, Import/Export, the save editor,
uploads, and FTP resolve both layouts. Nested console save directories are
preserved.

Folder lookup is shared by the renderer/main-process helpers and the Python
layout helper. Manifest lookup prefers the organized index and entry, then
the legacy index and entry. Missing index entries fall back to individual
manifests. New downloads always write to the organized layout. Folder-related
functions include short purpose notes.

## Skins and tree layout


Select a skin in the **left sidebar below USER · source saves** for the CMP sidebar, source-user
filter and expandable User → Game → Files trees. The selection saves automatically;
Classic remains available. Tree actions use the existing Garlic transfer and save
workflows. Source filters do not change the selected upload destination.
Tree data uses exact user/title/entry matching and shared indexed adapters.
Selection-only updates keep existing rows. Inventory changes restore scroll,
expanded branches and matching focus, while stale local refreshes are ignored.

Spicy Garlic, Chill Onion, Onion, Green Onion and Evil Onion use one shared
layout. External add-ins contain only `skin.json` and PNG artwork. Click
**Open** in the sidebar, copy in a skin folder, then click **Reload**.
External skins live in `%root%/Skins` beside `GarlicTransferEnhanced.exe`.
See [SKINS.md](SKINS.md) for the format and fallback behavior.

## Download saves


1. Start GarlicTransfer and click **Discover consoles**.
2. Select the source console. The verified first browse on 14.22 used a decimal PSN account ID. Enter that ID, or click **Find in PS4 USB backup** to derive it from the USB drive, its `PS4` or `SAVEDATA` folder, or the 16-hex-digit account folder inside `SAVEDATA`. The USB picker has not been live-tested end to end. GarlicTransfer only reads folder names; it does not import or modify the PS4 save. After a successful browse, the per-console `metadata.db` supplies the ID automatically.
   On Windows, **Pair this PS5 once (experimental)** offers a menu-based alternative that has not yet been verified on a live PS5. Start its listener, then open **Settings → System → System Software → Data Transfer** on the PS5 and select **GarlicTransfer Pairing**. The PS5 may say **Can't transfer data**; no save migration starts. If GarlicTransfer confirms pairing, return to the home screen. The captured identifier stays in the app's private user-data folder for this console and firmware. If pairing does not complete, use the account-ID or USB route. Linux uses those routes as well. On macOS, **Pair this PS5** on the Console page has completed with a PS5 on 14.23; see the [GTA VI report](reports/macos-ps5-14.23-gta6-report.md).
3. Click **Browse console saves** while the PS5 is at its home screen; you do not need to open Data Transfer on the PS5 first.
4. If asked, briefly press the console power button until it beeps and release.
5. Select one or more saves and click **Download selected**, or use the per-save Download button. To download only some saves of a game, click **Choose saves…**: tick them in the list of the last time, or start the download and skip or stop as they arrive. The PS5 gives the names of the saves only while it sends them, in its own order.
6. Keep the session open for more selections, or choose **Finish and reboot console**.

The account ID is used to construct the local Data Transfer approval request. It is not a password or PSN login. The app passes it to the Python backend over standard input, rather than placing it in the process command line. Enter it as a decimal string: JavaScript numbers cannot preserve every 64-bit account ID. If `PS4/SAVEDATA` contains several account folders, select the account folder for the same PSN user as the PS5 profile being browsed.

**Remember PS5 pairing** (Console page) keeps the pairing so you do not pair
again next time. The switch applies at once (after the running transfer, if
any). If the PS5 refuses a saved pairing, for example result `0x11` because it
belongs to another PSN user, the app sets it aside
(`pairing-prefix.refused-<time>.bin`) and starts pairing again. **Forget saved
pairings** removes all of them. To forget only one PS5, right-click **Paired**
in the Pairing column of Find PlayStations and choose **Forget**.

### Activity log

The log at the bottom shows each event with its time, a level and a plain
sentence: each transfer step (save list received, ready to download, saves
sent, the PS5 closing Data Transfer) and the common errors (refused or closed
connection, GarlicSaves queue or busy server, refused pairing, changed
console). Colours tell the kind of line: blue for a step, green when something
is done, amber for a warning, red for an error. Errors keep their original
wording in small text. When the PS5 disconnects right after receiving the
saves or after closing Data Transfer, the log says it is normal. Turn on
**Show technical details** to see the protocol lines. **Copy** copies every raw
line with its time, for a bug report.

### Connection lost during a transfer

When the Wi-Fi or the cable of this PC goes during a transfer, a banner says it with the time that is
left, the log keeps it, and a notification is sent. Put the connection back within 3 minutes: the
transfer goes on by itself. After that it stops, and the PS5 shows an error then restarts by itself,
which is normal. A PS5 that sends nothing for 45 seconds is mentioned too; nothing is stopped then.

### PS5 errors

When a transfer fails in a way the PS5 reports with an error code, the log
gets a red line "PS5 error <code>: <title>" and a window opens with the code,
the message the PS5 shows, what it means and what to do. **Copy** copies it
for a bug report. The window only appears for errors, once per code and
transfer, and is in English like the PS5's own codes. The app cannot read the
PS5's screen: it names the code that matches what it saw (for example an
upload the PS5 ends right after the power button step, before asking for a
save, is usually "Can't transfer data." NW-102264: check the firewall, the
network and that the save is re-signed for the Account ID of the PS5 user).

### When the PS5 restarts or turns off

After each transfer, and every 30 seconds while nothing runs, the app checks
that the chosen PS5 still answers. If it does not, the sidebar shows "Not
found: turned off or restarting" and the log says so; when the PS5 is back,
its pairing state is checked again and you can pair or start a transfer
right away. Once an upload has sent its saves, the app waits 45 seconds for
the PS5 (4 minutes if it asked to restart) and then ends the upload by
itself.

Downloaded save folders contain the encrypted containers. Separate manifests under Transfer-Metadata record paths, sizes, SHA-256 hashes, and GFP5 headers.

## Upload saves


1. Download metadata and the save containers first. Upload selections come from the selected console's existing metadata profile.
2. Click **Upload selected saves**.
3. Select one user and one or more downloaded saves.
4. Delete **all selected original saves** on the client console. The PS5 never
   replaces a save that is already there, so a save you want to replace must
   be deleted first. **Replace a save that is already on my PS5** on the Upload
   page guides you: keep a copy of the save on the PS5, delete it
   (**Settings → Saved Data and Game/App Settings → Saved Data (PS5) →
   Console Storage**), then upload.
5. Confirm in GarlicTransfer and authenticate the backend if prompted.
6. On the console, open **Settings → System → System Software → Data Transfer**, press **Continue**, select **GarlicTransfer**, then **Start transfer**.

When a Library save is re-signed for an Account ID that is not the chosen
PS5 user's, the app asks before sending it: the PS5 refuses such a save
("Can't transfer data."). Re-sign it for that user's Account ID first, or
choose **Send anyway**.

You can also drop a save file, a save folder or a save ZIP anywhere on the
Upload page, before or after **Prepare Upload**: it is added like **Add
external save…**, **Add save folder…** or **Add save ZIP…**. Every file name a
PS5 save uses is accepted (some games, such as Phasmophobia, name their saves
freely); only pictures, documents, archives, programs, backup copies and
system files in a save folder are left out.

The source power signal is sent automatically after one second. If the PS5 asks you to press the **source console** power button during upload, wait for GarlicTransfer to acknowledge it; do not press the destination PS5 power button. This differs from downloading, where you may need to press the physical PS5 power button. Upload generates a filtered metadata database containing one user and only the selected save entries.

### Compare a PS5 save before and after transfer (experimental)

Download the same save before and after a test, keeping both download folders. This offline command prints a JSON comparison; it does not upload or modify a save. Point it at the two download profile folders (the folders that contain `Saves/` and `Transfer-Metadata/`) and give each entry ID; the IDs may differ because the PS5 renumbers its entries:

```bash
python3 -m poc.dt_roundtrip_diff /path/to/before-profile /path/to/after-profile --before-id 148 --after-id 162 > roundtrip-diff.json
```

Older downloads with one numbered folder per entry can be compared directly: `python3 -m poc.dt_roundtrip_diff /path/to/before/77 /path/to/after/77`.

If you have separately decrypted ZIP exports for both images, add `--before-plaintext /path/to/before.zip --after-plaintext /path/to/after.zip`. The report checks manifest hashes, counts every changed image byte and range, compares the embedded sealed-key record, and shows changed GFP5 header fields. It does not compare the parent `metadata.db` files. PFS v2 region labels are based partly on [published PS4 structures](https://github.com/flatz/pkg_pfs_tool/blob/4e74afa98b0f57b2b50a2182c1ef89905dc040a7/src/pfs.h) and are diagnostic leads, not proof that the PS5 accepted the transferred save. A matching plaintext ZIP establishes matching mounted files; it does not validate the image wrapper or the console's final transfer step. Do not include downloaded saves or account metadata in a public issue.

## Local saves


Click **Browse local saves** to list files downloaded from the selected console profile. **Export** copies a file to a directory of your choice. **Import** replaces the selected local file after a backup confirmation and regenerates its size, SHA-256, GFP5 header, and local manifests for the next upload.

A [macOS / PS5 14.22 field report](reports/macos-ps5-14.22-report.md) records a tested
backend workflow and its validation limits. A [macOS / PS5 14.23 GTA VI report](reports/macos-ps5-14.23-gta6-report.md)
records an edited GTA VI story slot sent back to the console, and the save layout behind it.

## Cloud backups

For the GarlicSaves plans that have the cloud (monthly with automatic renewal, 65 days, 4 months
and 1 year), signed in to GarlicSaves in the app. The 30-day pass gives priority without
the cloud. The card shows what GarlicSaves answers for your account. The
files are kept on GarlicSaves, not on the servers of Sony, and need no PlayStation Plus.

- **Send**: in the **Cloud backups** card, under the **Library**, the games of this PC are listed by
  account with their size. Tick one or several, then send them. A right-click on a game in the
  Library (**Upload to cloud**) does the same. A save goes as it is, encrypted for your PS5
  account, and is named after its game (`Astro Bot - PPSA21567`).
- **Cloud backups** also shows the space used out of 25 GB and each backup.
  **Restore** checks the game and the account, keeps a copy of the files it replaces, then
  asks whether to send the game to the PS5. **Delete** cannot be undone.
- **Save as a file** keeps a backup on this PC. It is the only choice for a file you added on
  the website: the app does not know which save it holds.
- The card is always there. When it is empty, it says why: not signed in, not a member, a plan without
  the cloud, key refused, another server, no connection.
- **Android**: the same card is at the top of the **Library**. **iOS**: **Saves** →
  **Cloud backups**; a restored save comes back among the encrypted saves, ready for the
  upload to the PS5.

## Save Editor

The **Save Editor** page (Alt+8) edits the PS4 and PS5 saves of Grand Theft Auto
VI and V, Need for Speed Rivals and Hot Pursuit Remastered, God of War (2018), Ragnarök
with Valhalla and III Remastered, Bloodborne,
Sekiro, Demon's Souls (2020), Dark Souls: Remastered, Dark Souls II, Dark Souls III, Elden Ring, Elden
Ring Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero, Wuchang: Fallen
Feathers, Hogwarts Legacy, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 and 2, The Beast,
Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1, 2 and Miles Morales, Silent Hill 2 and f, Forza Horizon 5,
Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I and II, Palworld, Monster Hunter Rise, Onimusha 2,
Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 and 2, FighterZ, PixelJunk Monsters 2, fifteen Assassin's Creed games, 7 Days to Die, The Witcher 3,
Devil May Cry 1 to 3 (HD Collection), 4 Special Edition and 5, GTA: The Trilogy and twelve Resident Evil games.
Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D Remake, Star Wars: Galactic Racer, Aliens: Fireteam
Elite 1 and 2, Detroit: Become Human, DmC Definitive Edition, Dragon Ball: Sparking! ZERO and the three Assassin's Creed Chronicles
came with 0.7.4.

The games with a padlock on their card cannot be edited yet: open the card, it says why in plain words. Need for Speed Payback, Heat
and Unbound put a key of their own on the save. The Breakers, Gekishin Squadra and Sword Art Online: Fractured Daydream keep the
progress on their servers. Captain Tsubasa: Rise of New Champions only holds numbers without a name. WWE 2K26 opens, but each of its
files has a seal nobody knows how to make again. Where each editor comes from:
[save-editors](../src-tauri/core/data/save-editors/README.md).

1. Pick a game. There are twenty on a page: the buttons at the top show one saga, or only the
   games that can be edited. The search field also takes a short name (`GTA 5`) or a title ID.
2. **From your Library** lists the saves of that game. **Decrypt and edit**
   decrypts one, as the Decrypt button of the Library does, and opens it.
   **Already decrypted** opens a decrypted file (`userdata0001`, `memory.dat`,
   `ue4savegame.ps4.sav`, `savedata.bin`) or the folder that holds it. You can also choose several
   files, or the folder of all your saves: the app lists what each one holds, the most recent first,
   and says why the others are not a save of the game. The page of the game names the right file.
3. Change what you want, then **Save changes** (Ctrl+S):
   - the character: attributes, souls or money, New Game+, play time;
   - **Inventory** and **Storage**: quantity, upgrade, replace, repair, move,
     remove, one by one or several at once;
   - **Add items**: pick a category, search, set the quantity. Where the game keeps stacks apart,
     **Stacks** adds the same item several times;
   - the world: bonfires, bosses, relics, skills, bells...
   - **Quick changes**: god mode, full stacks, what a trophy asks for. They fill
     the form, and the list of changes shows each one with its **Undo**;
   - **Tips** (20 games): codes, puzzles, the file to open, what the trophies need.
4. **Encrypt it in the Library** takes you back to the Library to encrypt the
   save and send it to the PS5.

The games work out some numbers from the attributes, so HP, FP and stamina can
go back after a load. Dark Souls II does it for the max HP, stamina, equip
load, defenses, the uses of a spell after a rest and what the rings do: no save
can change those. To cast a spell more often there, add several copies of it
and attune them; a larger number of uses lasts until the next bonfire.

Before each change, the save files are copied to
`<app data>/save-editor/backups/`. The Save Editor keeps its own log, which
**Help → Report a problem** adds with the activity log.

**Keep a copy of a save before it is changed** is ticked by default, on the page of each game and in
**Settings**. Untick it to save space: the old file is then gone as soon as the new one is in place.
The copy made before the app deletes a save on the PS5 is always kept.

### The saves of the Library

Choose a game: its saves in the Library are listed there. Each account has its own part,
with the name you gave it in **Settings → Saved accounts**, or else the one of the PS5
user. The saves are in the order of their slots, with the date of the last save. What is
not a save (settings, profile) is folded below. In Privacy mode the names are hidden, and
the numbers of the accounts stay.

At the bottom of the list of games, **Support the people behind the editors** opens the
pages of their authors.

### Grand Theft Auto VI

- Open one slot (`SARC0000` to `SARC0014`), or the folder above all of them and
  choose the slot in the list. `memory.dat` is the Autosave.
- **Garage**: click a car to change its finish, its parts, its plate, or **Add a
  car**. The color you pick is only for the picture: where the save keeps it is not
  known yet.
- **Look**: gives Jason or Lucia the face, the hair, the body or the clothes of
  someone else. The ones marked **Seen working** were reported to work by players.
- **This save still has the lock of GTA VI**: nothing is broken. A GTA VI save has two
  locks, the one of the PS5 and the one of the game, and some tools (Garlic SaveMgr on a
  jailbroken PS5) open only the first one.
  - The easy way: put the *encrypted* save of the PS5 in the Library, then **Decrypt and
    edit**. GarlicSaves opens both locks.
  - If you already have a key file (`gta6_save_tool.py`, or a `.json` with the same
    keys), choose it on the page. The app neither ships nor downloads these keys.
- Play offline with an edited save.

### Grand Theft Auto V

- Open one save (`SGTA50000` to `SGTA50015`, the last one is the Autosave). Michael,
  Franklin, Trevor and the city each have their own part: choose it under the title.
- **Garage**: the two places of each safehouse, the hangars, the docks and the helipads.
  Empty a place, park any of the 809 vehicles, or change the paint, the rims, the neon,
  the windows, the plate and every part. **Every upgrade** takes the best engine, brakes,
  transmission, armour and suspension of that vehicle.
- A car made for GTA Online can disappear in the story, depending on the version of the
  game: try one first.
- **Clothes and shop**: what each character wears, the wardrobe and what Ammu-Nation sells.
- **Los Santos**: missions, Strangers and Freaks, collectibles, the rest of the 100% list,
  businesses, the crew of the heists, Director Mode. A mission marked as done does not
  give its money, and a story set out of order can leave the game without its next call.
- The save has no god mode and no infinite ammo: ammo goes to 9,999,999, and the game can
  bring it back to its own limit.
- A save that another tool opened (Apollo, Save Wizard) has to be encrypted again before
  the game reads it: **Encrypt it for the console**, on the page of Los Santos. A save
  decrypted from the Library keeps its encryption by itself.
- Play offline with an edited save.

### Need for Speed

- **Rivals** (`DATA`): the cars are only numbers in the save, so the garage is changed as a
  whole: every racer car, every police car, every upgrade, every pursuit tech.
- **Hot Pursuit Remastered** (`MUD64.8.NFS11Save`): bounty, records and paint. The file
  ends with 16 bytes that may be a signature: if the game refuses it, put the backup back.
- Neither keeps the nitro in the save: no editor can make it infinite.

### Assassin's Creed

- Open the folder of one save (`AC20.SAV`, `ACB0.SAV`, `sce_sdmemory`, `ManualSave01`…).
  A game with several heroes shows each of them under the title.
- **From a complete game** (**Missions and collections** in the older games) adds what a
  finished save holds and yours does not: skills, weapons, outfits, collectibles. What you
  have stays.
- From III to Syndicate the save only holds numbers for its items, and nobody has published
  their names: they are listed as "Weapon 1", "Collectible 2".
- The main story can be marked as finished up to Syndicate. The world itself is not changed:
  keep the backup.
- Shadows and Black Flag Resynced do not keep the health in the save.

### Wuchang: Fallen Feathers

- Open the save `gamedata` (`maingame0.sav`). **God mode** adds health, stamina and defence
  on top of the level, as the skill tree does.
- **Trophies** lists each trophy that a save can prepare. The counters stop one step before
  the end: do it once in the game, and the trophy comes.

### Hogwarts Legacy

- Open the save of a character (`HL-00-…`, `ue4savegame`), not `SaveGameList`.
- **God mode** is a defence of 9999 on every piece of gear you wear: change your gear and it
  is gone, so press it again. **One-hit spells** is the same for the offence.
- **Teleport** moves you to a Floo Flame when the save is loaded. It is not offered
  for a save made inside a dungeon.
- **Every talent** gives the 48 of them, when the game only gives points for 36.

### Kingdom Come: Deliverance I and II

- Open the folder `playline0`, or one `.whs` file: each save is listed (main saves, autosaves, save on exit).
- Groschen are counted in tenths: 10 is one groschen.
- What is worn or held apart can be repaired but not removed, because something else can point at it.
- The alchemy recipes are not offered: adding them from the save can crash the second game.

### Palworld

- Open the folder `SaveData`: the world, its players, its settings and the map go together.
- **God mode** sets the rules of the world to 0% of damage, stamina, hunger and wear. They need the
  file `WorldOption`: change one setting of the world in the game if it is missing.
- A new weapon or armor needs a free place in the bag.
- **Pals** shows the party, the Palbox, the Pals of the bases and the Dimensional Pal Storage. Click
  one to change it, or tick several and give them a model: one of the page, or one you keep from a Pal
  of yours. Copies go to the free places of the Palbox.
- The storage of each base can be filled and emptied, chest by chest.

### Crimson Desert and Rise of the Ronin

- Crimson Desert: each `slotN` is a save. **Start from here** moves the character when the save loads.
- Rise of the Ronin (`APP.BIN`): on the **Items** page, each weapon and piece of gear has six effects with a strength
  of up to 10,000. What has no name yet shows its number.

### Star Wars: Galactic Racer, Aliens: Fireteam Elite and Detroit

- Galactic Racer has three saves: `GriffinSave` is the career, `GriffinRun` the run you are in, `GriffinScenario` the scenarios.
- Aliens: `char` is your marine, `hardcore` the one of the hardcore mode. The health is not in the save.
- Detroit: the **checkpoint** says where you load in; the flowcharts at 100% give the points for the extras.

### Clair Obscur: Expedition 33

- Open the folder of `sdimg_EXPEDITION0` (slot 1). The `BackupEXPEDITION…` ones are the copies the game makes.
- The first page is the expedition (chroma, items, bonds, travel), the others are its members.
- "What nobody can get" adds things the game never gives: keep a copy of the save.

### Ghost of Tsushima and Ghost of Yōtei

- Open `suckerpunchUser0` (slot 1: `dis.dat`), or `sce_sdmemory`, the automatic save (`memory.dat`).
- The first versions of Tsushima on PS4 have no checksum: they open too.
- The god mode is a very long health bar: neither game has a switch for it in its save.

### Dying Light

- Dying Light and its Enhanced Edition: `save_coop_N.sav`. `save_btz_N.sav` is **Be the Zombie**.
- Dying Light 2: `save_main_N.sav`. The Beast: `save_ft_N.sav`.
- The Beast keeps no health in its save: its strength comes from the bonuses of the weapons and outfits.

### Marvel's Midnight Suns and Captain Tsubasa II

- Midnight Suns: `ManualSaveNDayN`. One page for the team, one for each hero you have met.
- Captain Tsubasa II: `GameSaveData`. The things of the shop, the moves and the teams are lists to tick.

### Satisfactory

- Worlds have a name made of letters and numbers. `CurrentSettingsSaveName` only holds the settings.
- God mode, flight and free buildings are on the page of each player, items and pockets too. Storage
  boxes have a page each.
- Use a copy of your world: the advanced settings of the game stay marked in it.

### Devil May Cry 5

- Open `data000.bin` as the PS4 or the PS5 made it, once decrypted by the Library. A PS5 file that another
  tool already opened with the key of the PS4 cannot be repaired.

### Marvel's Spider-Man

- The three games keep no health in the save: there is no god mode.
- The game numbers its tokens and gives no name: change one, look in the game, and you know which it is.
- **Marvel's Spider-Man 2**: "Start from" moves you to one of five places when the save is loaded.

### Silent Hill 2 and Silent Hill f

- Open the folder with the save and `PersistentData.sav` (2) or `SaveSlotSystem.sav` (f): they hold the
  endings seen and what a new game keeps.
- In Silent Hill 2, add the object of an ending before the place where the game looks for it.
- Silent Hill f gives numbers to its objects, not names.

### Forza Horizon 5

- Open the folder that holds `profiledata`. The game checks its players online: a profile with too
  much money or too many cars can be banned from the online parts. Keep small numbers, or play offline.
- "Free cars" are given for nothing in the Autoshow: collect them there.

### Solo Leveling: ARISE OVERDRIVE

- The PC save is locked with the SteamID of its player. Put `LocalSave_….db` in a folder that has this
  number as its name (17 digits), then open that folder.
- **Copy for the PS5** writes a `SaveData` file next to it. A save made by a PS5 cannot be opened yet.

### Dynasty Warriors 9 Empires

- The save does not say which number is the gold and which one the supplies: both are shown.
- The skills of a weapon change for all the weapons at once: at their best, or at 99 (to try).

### Dragon Ball Z: Kakarot

- The game adds its own lock to its saves. Its key is in the PC version: when the page asks for it,
  choose `AT-Win64-Shipping.exe` (folder `AT\Binaries\Win64`). The key stays on this computer, and
  the page does not ask again.

### 7 Days to Die

- **Console Edition (PS5)**: open the whole folder that holds `Saves`, because the numbers of
  the items are in `itemmappings.nim`, next to the player. An item that the world never had
  gets a new number there. **God mode** adds the state the game itself uses for it.
- PS4 version. The save of a world holds the player (`primary.ttp`), the clock (`main.ttw`)
  and the rules (`gameOptions.sdf`). The save of the profile (`achievements.bin`) holds what
  the trophies count: it is a separate save, edited the same way.
- Chests are part of the blocks of the world: they stay as they are. Put items in the
  backpack or the toolbelt.

### God of War

- **2018**: click a rune to choose its stats and their numbers. A new item takes the
  place of a line the game no longer uses (tutorials, tips); the page shows how many are
  left.
- **Ragnarök**: new items arrive in the blacksmith's chest. The stats of an enchantment
  are in the game, not in the save: they cannot be edited.

### Black Myth: Wukong: a save that crashes, or 0 damage

When a save holds values that the game cannot reach (a level above 342, too many
pills, the same piece of gear twice, a weapon left by the developers), the page says
which ones. **Repair the save** puts them back within the limits of the game. Keep the
original save until you have seen the repaired one work.

Too many pills also turn every stat into -2147483648, so you deal 0 damage. The "God
mode" of versions 0.6.1 and 0.6.2 did that: open the save again and use **Repair the
save**. "Highest stats" now stops where the game stops.

### Resident Evil Requiem: the Workshop

The **Workshop** page shows each weapon in 3D. A card and a line go to each place a part can have: choose the part, then its level
(I, II or ★). Turn the weapon with the mouse, zoom with the wheel. "Every part at ★" fits all the parts that were seen on this
weapon in a real save. A part marked "not tried yet" is made for the weapon, but nobody has checked it. The parts at the bottom of
the page are bought in the game first, then their level can change here.

### GTA III, Vice City and San Andreas: the Map

The **Map** page shows what the save says you have not picked up: hidden packages, and in San Andreas oysters, horseshoes and
snapshots. Choose one in the list to go to it on the plan; the coordinates are the ones of the game. **Found** takes it out of the
city. For the trophy, use "All but one" and pick up the last one in the game.

### Grand Theft Auto VI: the vest, the needs and the story

- **Armour of the vest**: with the last choice, no shot goes through. Wear the vest in the game. A new vest has 150 again.
- **Hunger, sleep and shape** can be stopped. A meal, a night or a workout starts its own count again.
- **Story fixes** (World and progress): a call that never comes, a list that does not close, a heist board, a mission that stops
  because you already own its item. Only what this save needs can be ticked.

### Resident Evil 0, HD Remaster, Code: Veronica X, 4 (2005), 5 and 6

These are PS4 games: open `DATA0.DAT` (Resident Evil 0), `SYSTEM.DAT` (HD Remaster),
`VMC0.card` (Code: Veronica X), `savegame00.sav` (4) or `savedata.bin` (5 and 6), or the folder that holds it. One file
keeps every slot, and the list at the top chooses the slot.

- **Resident Evil 4**: a new item needs free cells in the attaché case. Make the case
  larger first, or remove something.
- **Resident Evil 0**: Rebecca and Billy have six places each, and a large weapon takes
  two. In a finished game, only what "Once Again" keeps matters.
- **Code: Veronica X**: the PS2 game keeps its saves on a memory card, `VMC0.card`. Each
  character has a bag of eight places, ten with the Side Pack, and a large weapon takes
  two. Claire, Chris and Steve only know their own weapons: do not give a weapon to
  someone who never has it in the game. **Bonuses** unlocks the Battle Game.
- **Resident Evil 6**: infinite ammo is a skill. Buy it with "Infinite ammo skills",
  then choose it in **Skill sets**.

## Guided Save

The **Guided Save** page (Alt+9) replaces a save of the PS5 in four steps:

1. sign in to GarlicSaves (not needed with a local worker);
2. choose your PS5, and pair it if needed;
3. read its games, then choose a save of the community (Save DB) or your own;
4. **Back up & prepare replacement**: the original is downloaded to its own
   folder and checked, the replacement is signed for your PS5 user, then sent.

The PS5 can ask you to delete its copy of the save first. The backup of the original
stays in its folder: **Open original backup** shows it.

The page follows **Settings → Oracle → Use remote oracle**, and says at the top who
processes the save:

| | Use remote oracle on | Use remote oracle off (local worker) |
|---|---|---|
| Transfer keys | GarlicSaves | your jailbroken PS5 (port 9022) |
| Decrypt and sign the replacement | GarlicSaves | your jailbroken PS5 (port 9023) |
| GarlicSaves receives | the save to import, the PSN account ID | nothing |
| GarlicSaves account | needed | not needed |
| Community saves | looked for at once | only after **Look for community saves** |

Community saves only exist on GarlicSaves. Looking for them sends the game IDs of the
list and your GarlicSaves key, never your saves or your account IDs; the chosen one is
then signed by your own PS5.

The PS5 whose save is replaced restarts during the backup, and a restart ends a
jailbreak: use another PS5 as the local worker. The app and the local worker talk
without a password or encryption, so keep them on a network you trust.

## Android port


A native Kotlin/Android port lives in [`android/`](../android/README.md): a pure-Kotlin
protocol library (`:core`, JVM-tested against an emulated console on loopback) plus a
Jetpack Compose app (`:app`). Upload on Android needs root for the low port bindings
(TCP 1004/1005, UDP 1006) — the app says so and can lower the port floor via `sysctl`
through libsu. Build with `cd android && ./gradlew :app:assembleDebug`.

On **Browse**, the app may ask you to press the PS5 power button briefly (one
beep). Since 0.4.50 this works on firmware 14.40 and later too; if the PS5
does not answer within about five minutes, the app stops with a message
instead of waiting forever.

The transfer keys come from GarlicSaves like on PC and iPhone: the log shows
the job, its position in the queue and the worker's messages, retries when
GarlicSaves is busy, and stops after 10 minutes with a message. With **Use
remote oracle** off, the keys come from GarlicWorker on a jailbroken PS5; if
it cannot be reached, the message says so.

## iOS port (alpha)


A native SwiftUI client for iPhone and iPad is available in [ios/](../ios/README.md). Each GarlicTransfer Enhanced release includes it as an unsigned IPA (`GarlicTransferEnhanced-<version>-iPhone-iPad.ipa`): sign and install it with your own tool, such as AltStore or Sideloadly. [@jxzvyy](https://github.com/jxzvyy) started this app; GarlicTransfer Enhanced maintains it.

## Title data


PS4 and PS5 title data is bundled from [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) under the MIT license. Its license and source notice are in [data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt).
