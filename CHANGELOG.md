# Changelog

GarlicTransfer Enhanced versions. Each one names the upstream
[GarlicTransfer](https://github.com/earthonion/GarlicTransfer) release it is
based on; upstream changes themselves are listed in upstream's releases.
Enhanced versions follow GarlicTransfer's numbering and stay above its latest
release: Enhanced started at 0.4.30 when GarlicTransfer was at 0.4.22.

## 0.7.4 (based on GarlicTransfer 0.4.38)

### Additions
- Save Editor, thirteen more games, 100 in all, each one with a test on a save made from nothing:
  - Crimson Desert (`crimson_desert/`): ChaCha20, HMAC-SHA256 and LZ4, then objects that describe themselves;
  - Kingdom Hearts III + Re Mind (`kingdom_hearts_3.rs`);
  - Dragon Quest III HD-2D Remake (`dragon_quest_3.rs`);
  - Star Wars: Galactic Racer (`star_wars_galactic_racer.rs`): career, run and scenario saves;
  - Aliens: Fireteam Elite 1 and 2 (`aliens_fireteam.rs`): JSON with one byte of XOR, written back in the
    layout of the game;
  - Detroit: Become Human (`detroit.rs`): flowcharts, chapters, checkpoint and extras;
  - Rise of the Ronin (`rise_of_the_ronin.rs`): gear of 208 bytes, things of 200, two games in a file;
  - DmC Definitive Edition (`devil_may_cry_definitive.rs`), Assassin's Creed Chronicles: China, India and
    Russia (`ac_chronicles.rs`) and Dragon Ball: Sparking! ZERO (`sparking_zero.rs`), which were locked.
- WWE 2K26: listed as locked, with a new reason (`seal`): the files are read (Kraken, then `SBOS` tables), the list
  of the files has its CRC-32C, but the 64-bit hash of each file is not known.
- Resident Evil Requiem, Workshop (`resident_evil/workshop.rs`, `save_editor_workshop.ts`): the parts on each weapon,
  their sockets and levels. The weapons in 3D are our own shapes (`save_editor_guns.ts`), drawn with the painter of
  the vehicles.
- GTA trilogy, Map (`save_editor_map.ts`): the pickups still in the city, on a plan drawn from the districts and the
  parked cars of the save.
- GTA VI (`poc/gta6/extras.py`): maximum of the vest, the counts of hunger, sleep and shape, days later, the date of an
  old save. Story fixes, from the modules of Save Garage that were already here.
- Palworld: skins, bosses' skills, copies to another box and to another save, bases and their places, worlds of a save.
- Tips for 18 more games. 19 texts in 24 languages.

### Modifications
- Resident Evil Requiem: names of the challenges, counters just below the trophies, items straight to the pockets or
  the case in the stacks the game keeps.
- Clair Obscur: three attribute points a level, New Game+, 111 pictos and 4 weapons.
- Solo Leveling: the number of rounds of the password is kept (4,000 or 256,000), 1,126 more names.
- Locked games: why in plain words, and what the app can already do with their saves.
- Saves over 1 GB on the PS5: a longer wait for the PS5, and their size is shown.

### Fixes
- Windows: only the Python of the app is used (earthonion/GarlicTransfer#127), with a message when it is missing.
- 0/24 bytes: after an IPv6 channel the PS5 never opened, the next transfer offers IPv4 (earthonion/GarlicTransfer#128).
- Silent Hill 2: a New Game+ save has no list of things and no health, the editor adds them (#1).
- Files that no longer fit in the image of a save are refused before the upload, for a single save too.

## 0.7.3 (based on GarlicTransfer 0.4.38)

### Additions
- Save Editor, eleven more games, 87 in all, each one with a test on a save made from nothing:
  - Clair Obscur: Expedition 33 (`clair_obscur.rs`): Unreal Engine 5.4, a page for the expedition and one
    for each of its members;
  - Ghost of Tsushima and Ghost of Yōtei (`sucker_punch.rs`): one reader for both, with the checksum
    each version of the game uses;
  - Dying Light, its Enhanced Edition, Dying Light 2 and The Beast (`dying_light/`): PC and console
    files, bag and stash;
  - Marvel's Midnight Suns (`midnight_suns.rs`): its three layers, and the history of every object;
  - Satisfactory (`satisfactory.rs`): Update 8 to 1.2, world, players and storage;
  - Captain Tsubasa II: World Fighters (`captain_tsubasa.rs`);
  - Devil May Cry 5 (`devil_may_cry_5.rs`): the RE Engine reader, with the keys of the PS4 and the PS5.
- Captain Tsubasa: Rise of New Champions: listed as locked, with the reason (`numbers`).
- Grand Theft Auto V: the container of the PS5 saves.
- Several files or a whole folder at once (`choices` command, `choicesView`): what each one holds, the
  most recent first, and why the others are not a save of the game.
- Tips tab (`tips.json`, 20 games). Stacks: the same item several times, where a game keeps them apart.
- Connection lost during a transfer (`link.rs`, `connection_watch.ts`): the address the transfer talks
  from is checked every 2 seconds; banner, log and notification; 3 minutes to come back. The TCP
  connection survives a cut of up to 200 seconds on Windows too (`dt_psk_client.py`).
- `keepBackups` setting, on by default, in Settings and on the page of each game. The copy made before
  a save is deleted on the PS5 does not depend on it.
- 25 texts in 24 languages.

### Modifications
- Resident Evil Requiem: infinite ammunition through the bonus shop of the game, stacks of 99, one hit
  for the enemies the save has already placed.
- Monster Hunter Rise: rank caps and quests, weapons and armor by rarity (`monster-hunter-rise.json`).
- Palworld: level 255. Forza Horizon 5: level 3,000 and license plates. PixelJunk Monsters 2: stages of
  the map, towers and fruits.
- The page of a game follows the Library when a download ends (`garlic-library-changed`).

### Fixes
- Onimusha 2 and the other RE Engine games: the bytes between two values stay as they were read, and a
  save that did not change is written back byte for byte. Money and red souls stop at what the game shows.
- Resident Evil Requiem: stacks of 999, which the game lost at the next load, are no longer offered.
- GarlicTransfer 0.4.38: an archive sent to GarlicSaves keeps its `.zip` extension (`editor.rs`).

## 0.7.2 (based on GarlicTransfer 0.4.37)

### Additions
- Save Editor, eight more games, 76 in all, each one with a test on a save made from nothing:
  - Marvel's Spider-Man, Miles Morales and 2 (`spider_man/`): the 1TAD container and its trees of
    values (`dat1.rs`), read and written byte for byte;
  - Silent Hill 2 and Silent Hill f (`silent_hill/`). `gvas.rs` reads the tags of Unreal Engine 5.4,
    and keeps a value of an unknown kind as it is instead of refusing the save;
  - Forza Horizon 5 (`forza.rs`): the encrypted profile and its SQLite database;
  - Solo Leveling: ARISE OVERDRIVE (`solo_leveling/`): SQLCipher 4 and Rijndael-256, without a new
    dependency;
  - Dynasty Warriors 9 Empires (`dynasty_warriors.rs`): its cipher was found in real saves.
- Sword Art Online: Fractured Daydream: listed as locked, with the reason.
- Palworld: `palworld/pals.rs` (one Pal at a time: Palbox, bases, Dimensional Pal Storage, Global Palbox),
  `palworld/storage.rs` (chests of the bases), and the page of the Pals (`save_editor_pals.ts`).
- `linux.yml`: the Linux packages, for x64 and arm64 (`.deb` for ARM Chromebooks and Raspberry Pi).

### Modifications
- Names of the release files (`release-files.mjs`), with the system and the kind in words. The
  updates find both the old and the new names (`updates.rs`, `AppUpdateCheck.swift`).
- PixelJunk Monsters 2: stages by difficulty; a stage without a record gets one.
- Devil May Cry 4: Super costumes, preparation of the Bloody Palace.
- Monster Hunter Rise: 9,500 of each item instead of 9,999.
- `tools/item-pictures/drawings.py`: the pictures of the cars and of the photo.

### Fixes
- Assassin's Creed Shadows (`anvil/stream.rs`, `kraken.rs`): the blocks are packed again. Stored as
  they are, they made the save twice as big, more than its room on the PS5.
- Monster Hunter Rise: what the item box cannot hold is no longer offered, and can be taken out.
- Devil May Cry 4: the "not a number" vitality of 0.7.1 is read as a full bar.
- GarlicTransfer 0.4.36 and 0.4.37: discovery on Windows goes on after an ICMP error (`dt_source.py`).
- Priority Queue card: the cloud backups of an active plan come from GarlicSaves (`write` of
  `/api/v1/cloud/list`) and no longer from the name of the plan, since commercial subscriptions are
  "monthly" too. "Not verified" when GarlicSaves does not answer.
- Priority Queue card: PPR requests do not count in the jobs of a pass, and the 24-hour pass is no
  longer offered. Those who have one still see their jobs left.
- iOS: the same for the jobs of a pass. Android and iOS: the cloud card names the plans that have the
  cloud, instead of every member of the Priority Queue; the Android help speaks of the free keys.
- Data Transfer identity checks: the Python test of the list of editors knows the new games.

## 0.7.1 (based on GarlicTransfer 0.4.35)

### Additions
- Save Editor, eleven more games, 68 in all, each one with a test on a save made from nothing:
  - Kingdom Come: Deliverance I and II (`kingdom_come.rs`): the container of PS5 and PC saves
    (their checksum was found in real ones), a tree opened only on the way to what changes, and
    the bag of the first game, which nobody had described;
  - Palworld (`palworld.rs`): the world, the player, the rules and the map change together, and
    nothing is written before all of them open again. `gvas.rs` now reads Unreal Engine 5
    (places in double numbers, identifiers in maps, properties inside lists of bytes);
  - Monster Hunter Rise (`monster_hunter_rise.rs`) and Onimusha 2 (`onimusha_2.rs`), on the RE
    Engine reader;
  - Dragon Ball Z: Kakarot (`kakarot.rs`): AES-256 with the key of the player's own PC version;
  - Dragon Ball Xenoverse 1 and 2 (`xenoverse.rs`), FighterZ (`fighterz.rs`);
  - Immortals Fenyx Rising (`anvil/`, whose blocks can also be packed with Mermaid);
  - PixelJunk Monsters 2 (`pixeljunk.rs`): a .NET binary save.
- Dragon Ball: Sparking! ZERO, The Breakers and Gekishin Squadra: listed as locked, with the reason.
- Home of the Save Editor: twenty games a page, sagas, open or locked. Only the cards of the page
  are built.

### Modifications
- Cloud backups (`cloud_backups.ts`): the games of this PC in one list, by account, several at a
  time. `garlic.rs` says whether a plan has the cloud.
- Priority Queue card (`priority_queue_view.ts`): the plans of 28 December 2026.
- Devil May Cry 4: vitality up to 20,000, endless vitality (to try), shop orbs. Devil May Cry 3: shop.
- Packages: the English texts are kept once for the 25 languages (`scripts/build-ui.mjs`), the
  names of the games go with the other tables (`core/build.rs`), and the animated guides are
  encoded again (`tools/guide-pictures`).
- GarlicTransfer 0.4.33 to 0.4.35: usage limits of GarlicSaves, user registry, console settings.

### Fixes
- Upload: "Copy Console Settings" stops the transfer (`dt_source.py`, Android, iOS).
- Save Editor, Library: "Xenoverse 2" is not a save of "Xenoverse".
- `identity-check.yml`: `android-core` was skipped after a push, because its condition only
  accepted a manual run.

## 0.7.0 (based on GarlicTransfer 0.4.32)

### Additions
- Download, **Choose saves…** (`dt_save_choice.py`, `save_choice.ts`): one game can be
  downloaded in part. `transfer:select` takes `{entryIds, choices}` and `transfer:steer` skips a
  save or stops during the download. The names seen are kept in `save-names.json`, per PS5. An
  early stop closes the data channel, which is opened again for the next game; a small end is
  read instead.
- Animated guides (`ps5_guide.ts`, `enhanced/guides/*.webp`, drawn by `tools/guide-pictures`) for
  the power button, Data Transfer and pairing. The words of the PS5 menus are drawn over the
  film in the language of the app. A still picture when the system asks for less motion.
- Save Editor, nineteen more games, 57 in all:
  - Hogwarts Legacy, PS4 and PS5 (`hogwarts.rs`): the SQLite database of the save is opened in
    memory and packed again with our own Kraken encoder (`kraken.rs`), checked by unpacking it;
  - 7 Days to Die: Console Edition, PS5 (`seven_days_ps5.rs`): player files of version 62, with
    the backpack of the character of the world and `itemmappings.nim` kept in step;
  - Assassin's Creed (`anvil/`): II, Brotherhood, Revelations, III Remastered, Liberation,
    IV Black Flag, Rogue, Unity, Syndicate, Origins, Odyssey, Valhalla, Mirage, Shadows and
    Black Flag Resynced. One engine reads and writes them all: the container and its
    compression (`stream.rs`), the tree of values (`tree.rs`), what changes between two
    games (`titles.rs`), the bags (`bags.rs`, `items.rs`). A save is written back byte for
    byte when nothing changes;
  - Wuchang: Fallen Feathers (`wuchang.rs`), with the names of the items from
    give_item_cmd_db by @mattdavida (MIT);
  - 7 Days to Die, PS4 (`seven_days.rs`): player, clock and rules of the world, counters of
    the trophies in the save of the profile, sizes in `saveDataInfo.bin` kept in step.
- Assassin's Creed Chronicles China, India and Russia: listed as locked, with the reason.
- Trophies card (`save_editor_views.ts`): each trophy is ticked on its own, whole or piece by
  piece. 28 trophies of Demon's Souls, Dark Souls, Elden Ring and Nightreign are split by
  kind of item or school of magic.
- What each editor can change, in short labels under its name (`can` in `editors.json`).
- God mode for Demon's Souls, Dark Souls: Remastered, Dark Souls III, Elden Ring, Bloodborne
  and Devil May Cry 4 Special Edition.
- Cloud backups on Android (`core/cloud/`, `CloudCard.kt`, 25 languages) and iOS
  (`CloudBackups.swift`, `CloudBackupsView.swift`, 5 languages), with the same files as the PC.
- Resident Evil Requiem: names of the challenges, and the first ones added by updates.

### Modifications
- Status strip: ring, road of the steps, progress over the whole game. Android
  (`TransferStrip.kt`) and iOS (`TransferStrip.swift`, `TransferStage.swift`) have the same one.
- Resident Evil (all), Sekiro, Bloodborne, Black Myth: Wukong, Phantom Blade Zero: quantities
  that were locked can be changed, up to 999 or the limit of the save; 99, 999 and Max buttons.
- Pictures of the Assassin's Creed games: one per game.
- Cloud backups: named after the game, on the card and on GarlicSaves; **Save as a file** for
  any backup; **Upload to cloud** in the Actions of a game.
- Pictures of the items: rules of their own for the new games, one per kind when no word helps.
- Support part of the Save Editor: fifteen more people.

### Fixes
- Cloud backups on the PC: `garlic:cloud-list` and `garlic:cloud-delete` had their code, but
  `App::call` did not send the `garlic` group to it ("Unknown command"), so the card stayed
  hidden in 0.6.5. `core/tests/cloud.rs` goes through list, upload, download, restore and
  delete, and `bridge.test.cjs` checks that every group of commands leads somewhere.
- Cloud backups: the card always shows, with the reason when there is no list.
  `X-Installation-Id` is sent, and the redirect from one address of GarlicSaves to the other
  is followed once, never to anywhere else.
- Demon's Souls: a stack above the limit of the item was lost at its first use. The limit of
  each item comes from the table of the game, and a quick change repairs a save.
- Library: the space used in the cloud follows the number format of the language.

## 0.6.5 (based on GarlicTransfer 0.4.32)

### Additions
- Save Editor, four more games, 38 in all:
  - Grand Theft Auto V (`gta5/`, from the editor of @nikankad, Apache-2.0): money, seven
    skills, health, armour, special ability, wanted level, 69 weapons, attachments,
    tints and ammo, clothes, wardrobe, Ammu-Nation; 21 parking places with 809 vehicles,
    223 paints, rims, neon, smoke, windows, plate, livery and every part; 93 missions, 63
    Strangers and Freaks, collectibles, the 100% list, flight school, businesses, heist
    crew, Director Mode, clock, encryption of the file on or off;
  - Need for Speed Rivals: Speed Points, cars, upgrades, pursuit tech, career, map, plate,
    records. Hot Pursuit Remastered: bounty, records, paint;
  - Devil May Cry 4 Special Edition: orbs, items, bars, skills, ranks, costumes, unlocks.
- Need for Speed Payback, Heat and Unbound: listed as locked, with the reason.
- The Witcher 3: the cheats the game keeps in its save (god mode, stamina, horse, bombs,
  bolts, critical hits, adrenaline), on and off, with quick changes.
- Library: cloud backups on GarlicSaves for Priority Queue members (GarlicTransfer
  0.4.32), rewritten in Rust (`core/src/cloud.rs`). Added here: the card with the space
  used, every backup by game, a restore for a game that is no longer on this PC, and the
  delete button.
- Save Editor list: a search by name, short name, number (`GTA 5`) or title ID, and a
  filter for the games of the Library.

### Modifications
- Save Editor home, Support: @nikankad, @Atvaark, @tmentink and @ehguo, and what
  @bucanero made for the new editors.
- GTA V weapons, vehicles and paints use our own 3D pictures: nothing of Rockstar ships.

### Fixes
- Data channel: a PS5 that announces the IPv6 address `::` made the app call itself, with
  "Connection refused". Empty, loopback and multicast addresses are left out, and a
  command channel that fails over IPv6 is tried over IPv4 (PC and Android).
- The Witcher 3: a save with a fact name that is not text lost its list of facts. The name
  keeps its bytes.
- Save Editor: a text field other than the name (a plate) was sent as a number.

## 0.6.4 (based on GarlicTransfer 0.4.31)

### Additions
- Save Editor, seven more games, 34 in all:
  - The Witcher 3: Wild Hunt, every edition with or without its expansions: crowns,
    level, experience, skill points, 1,200 items to add, repairs, 99 uses for the
    potions, oils and bombs, the Gwent collection and its decks;
  - Devil May Cry 1, 2 and 3 (HD Collection), told apart by the size of
    `FILENAME.DAT`: orbs, bars, weapons, styles, moves, items, ranks, enemy files,
    secret missions, difficulties;
  - GTA III, Vice City and San Andreas - The Definitive Edition: money, health,
    armour, weapons, collectibles, side activities, safehouses, skills, garages,
    every statistic. The missions of the story are counted and never changed.
- Devil May Cry 5 and DmC Definitive Edition: listed as locked, with the reason. They
  encrypt their saves with a key that nobody has published.
- Save Editor, quick changes: every attribute at 99, 99 of each item, material and
  arrow (Souls games, Elden Ring, Lies of P), every bonfire of Dark Souls II and III,
  every Stargazer of Lies of P, and the time and number of saves of a perfect run for
  Resident Evil 0 and HD Remaster.
- Android: the root answers are in the upload log, which can be copied.
- iOS: `ios/MAINTAINER_GUIDE.md`, from the guide of @jxzvyy.
- Guided Save: a line at the top says who processes the save, GarlicSaves or the local
  worker, and what is sent.

### Modifications
- iOS: maintained in this repository. The app has the version of the other apps and a
  build number that follows it (0.6.4 is 6040), reads its updates in the releases
  here, and sends its reports here. `scripts/sync-ios.cjs`, `build/ios/patches` and
  `build/ios/overrides` are gone: `ios/` is changed directly.
- Save Editor home, Support: GitHub pictures in circles (shipped with the app), a card
  for each person with a donation page, the thanks sorted by game.
- Android: an upload and a pairing hold the CPU, the Wi-Fi and the broadcasts of the
  PS5 with the screen off. The Wi-Fi lock of the downloads only worked with the
  screen on before Android 14.
- Android: the Back button goes back to Discover. "Don't show again" remembers whether
  uploads use root.
- Guided Save with a local worker: community saves are looked for only after **Look for
  community saves**, which says what goes to GarlicSaves (the game IDs and the key).
  Importing a save needs no GarlicSaves account.
- Android: labels, checkboxes and the app name fit with large text and on 320 dp
  screens.

### Fixes
- Guided Save follows "Use remote oracle": with it off, the pairing, the transfer keys,
  the decryption, the signature and the upload go through the jailbroken PS5. They
  always went to GarlicSaves (earthonion/GarlicTransfer#124).
- Upload: with a local worker, a save of another user found by its old metadata is no
  longer signed again at GarlicSaves without asking. The upload stops and says so.
- iOS: the wait asked by GarlicSaves (HTTP 429) was kept without a limit, so the app
  could refuse to send saves for days, also after a restart. It is kept for an hour at
  most, and forgotten as soon as a job is accepted. The message gives the minutes.
- iOS: update check, legal pages and problem reports pointed to a repository that no
  longer exists.
- iOS: a public copy changed by hand blocks the deletion of its group instead of
  being lost; exports are written aside, then moved; downloads that share an
  identifier are kept and left out of the selection.
- Android: ports opened with root are written down first and put back as they were, also
  after Android ended the app. The service could be destroyed before closing them.
- Android: "Stop transfer" left the page busy; "Cancel pairing" left the listener
  open for up to 30 minutes; an upload and a pairing could open the same ports.
- Android: the GarlicSaves key and the pairings are out of the cloud backup and of the
  copy to a new phone.
- Android: the comma of number keyboards is accepted in the IP address; a phone
  without a browser no longer closes the app when connecting GarlicSaves.
- Save Editor, Lies of P: the play time is written in its own number format.
- Traditional Chinese: about a hundred texts still had simplified characters. A test
  checks it now.

## 0.6.3 (based on GarlicTransfer 0.4.31)

### Additions
- Save Editor, six more games (PS4 saves), 27 in all:
  - Resident Evil 0 HD Remaster: health of Rebecca and Billy, their two bags,
    every weapon, ammunition, herb and key item, infinite ammo and ribbons;
  - Resident Evil HD Remaster: health, inventory and item box, every weapon and
    item, daggers and flash grenades, difficulty, costume;
  - Resident Evil Code: Veronica X, straight from the PS2 memory card of the save
    (VMC0.card): health, bags of Claire, Chris and Steve, item box, every weapon and
    item, infinite ammo, Side Pack, files, rank, and the unlocks of the Battle Game;
  - Resident Evil 4 (2005) with Separate Ways: pesetas, health of Leon, Ada and
    Ashley, attaché case (a new item takes free cells), every weapon with its
    tune-ups and its exclusive one, treasures with their gems, difficulty, round;
  - Resident Evil 5: gold, exchange points, weapons and upgrades, treasures,
    infinite ammo, costumes, ranks, BSAA emblems;
  - Resident Evil 6: skill points, every skill and the skill sets, serpent
    emblems, The Mercenaries, and what each of the eight characters carries.
- The two games of the Origins Collection share an ID: the Save Editor tells their
  saves apart. The two Resident Evil 4 no longer list the saves of each other.
- Save Editor, for every game: the saves of the Library are listed by account, with
  the name of the PS5 user, and by slot ("Autosave", "Slot 3", "Valhalla, the
  run") with the date of the save, instead of the name of the game on every line.
  What is not a save (settings, profile) is folded at the end.
- Save Editor home: **Support the people behind the editors**, with the Ko-fi of
  Rival960, earthonion and Noxde, the Patreon and PayPal of bucanero, the
  support page of Save Garage, and the GitHub pages of the other authors.
- Library: an account without a saved name takes the name of its PS5 user.

### Modifications
- Smaller packages: pictures of the items (3.6 to 2 MB), GTA VI engine (3.4 to
  2.1 MB once compressed), tables of the editors (3 to 0.3 MB in the app), parts of
  the bundled Python that nothing uses, and a better compression of the portable
  exe.
- GTA VI: the message about a save the game still encrypts says, in plain words, that
  nothing is broken, why it happens and what to do.
- Save Editor home: the thanks are sorted by game, with the people behind the new
  editors.
- Save Editor: "Infinite" is only written where the ammo never runs out.
- Save Editor: the numbers on the games count the saves only, whatever account the
  Library page shows.

### Fixes
- Save Editor, Black Myth: Wukong: "God mode" took 999 pills of each kind, which made
  every stat -2147483648 in the game (0 damage). It is now "Highest stats", which
  stops at the limit of each pill, and "Repair the save" fixes a save that has too
  many.
- Save Editor: a quick change that removes items now does it. "Repair the save" of
  Black Myth: Wukong left the pieces of gear owned twice in the save.
- Save Editor, Sekiro: "God mode" gives 999,999 vitality and posture, not
  999,999,999, so the game can compute with them.
- Save Editor: "This save is still encrypted by the game" and the other messages of
  a save no longer stay on the page of the next game.
- Save Editor: a save that finishes opening after the player chose another game no
  longer opens in the wrong editor.
- Library: an account without a name showed its ID twice.
- Translations: the "Working" status and the windows that add an Account ID and
  resign the saves of a game were still in English.

## 0.6.2 (based on GarlicTransfer 0.4.31)

### Additions
- Save Editor, Grand Theft Auto VI (PS5), based on Save Garage by NotHGM
  (https://github.com/NotHGM/save-garage), a modified version: money, skills,
  weapons with their finishes, parts and camos, ammo, consumables, clothes,
  make-up, tattoos, hair, cheats, collectibles, places, challenges, side
  missions and compendium.
- GTA VI garage: the cars of the save in 3D (16 shapes of our own, turned with
  the mouse), their finish, parts, plate and protection; add one of 503 vehicles,
  police, military and aircraft included, or remove one.
- GTA VI look: Jason or Lucia with the face, the hair, the body or the clothes
  of 678 people of the game.
- Save Editor, God of War (2018): resources, runes with their stats and numbers,
  runic attacks, talismans, enchantments, armour, pommels, shields, skills,
  Atreus, bestiary.
- Save Editor, God of War Ragnarök and Valhalla: Hacksilver, XP, Yggdrasil's Dew,
  resources, upgrades of the weapons and of Kratos, armour, key items, the
  resources and the armour of Valhalla. New items arrive in the blacksmith's
  chest.
- Save Editor, God of War III Remastered: orbs, health, magic, bars, weapons,
  Godly Possessions, god mode.
- Save Editor, Bloodborne, from Bloodborne Save Editor Enhanced: attributes,
  items and storage, blood gems and runes with every effect, the Gem Forge,
  lamps, bosses, shortcuts, chalice altars, quests, appearance, infinite vials
  and bullets.
- Save Editor, Sekiro: attributes, items and storage, prosthetic tools, combat
  arts, ninjutsu, skills, Sculptor's Idols, bosses, endings.
- 75 more 3D pictures of items, and an icon for each category of these games.
- A numeric effect (a rune of God of War, a stat) is edited as a number.

### Modifications
- The Save Editor home starts with GTA VI, and its texts name the new games.
- A folder with several slots (one folder for each, as a PS5 export makes) opens
  as a whole, and a list chooses the slot.
- Tiles of items all have the same height.

### Fixes
- In a narrow window, the open tab stays whole in the row of tabs, and keeps the
  keyboard focus.
- The facts of a save stay readable over the image of its game.
- An item with nothing to change says so instead of showing an empty panel.

## 0.6.1 (based on GarlicTransfer 0.4.31)

### Additions
- Guided Save page (sidebar, Alt+9), from GarlicTransfer 0.4.31: sign in to
  GarlicSaves, choose the PS5, read its games, then replace a save with one of
  the community (Save DB) or with your own file. The original is downloaded and
  checked first; the replacement is signed for the PS5 user, then sent. The
  catalog, the checks and the preparation are in Rust (core/src/guided.rs).
- Status strip on every page (GarlicTransfer #117, by Moolynx): the running
  transfer or save job, with its progress, speed and time left. After an upload,
  it offers to close the decrypted files.
- Save Editor, Black Myth: Wukong (PS5): level and Sparks, Will, weapons, armor,
  curios, gourds and vessels, soaks and drinks, spirits, relics, pills, every
  item, New Game+, quick changes, what the trophies ask for. It names the values
  the game cannot reach, which can crash a save when a chapter loads, and
  repairs them. To be tested in the game.
- Save Editor, Phantom Blade Zero (PS5): every slot of the save, Dust, days left,
  weapons and Phantom Edges with their level and tempering, accessories,
  skills, bells, medicines, every item, difficulty, New Game+, quick changes,
  what the trophies ask for. To be tested in the game.
- Save Editor: a 3D picture for every item of every game, more than 300 models
  made for the app and drawn by our own renderer (tools/item-pictures). The
  Resident Evil games keep the ones of distrix11.
- Save Editor, six Resident Evil games, PS4 and PS5: Resident Evil 2, 3, 4 with
  Separate Ways, 7 with Not a Hero and End of Zoe, Village with The Mercenaries
  and Shadows of Rose, Requiem (PS5). Our own editor: health, difficulty, money,
  points, play time, saves, every weapon and item, upgrades, records, bonuses,
  characters and stages. To be tested in the games.
- Save Editor, quick changes: god mode, infinite ammo without reloading, fill
  every stack, upgrade everything, unlock the bonuses, and what the trophies
  ask for in Demon's Souls, Dark Souls I, II, III, Elden Ring, Lies of P and
  Resident Evil. They fill the form: each change can still be undone.
- Save Editor: the play time can be changed in Resident Evil, Lies of P and
  Demon's Souls.
- Save Editor: "Add pictures…" to use your own images in every game.
- Save Editor, Demon's Souls (2020, PS5): attributes, class, souls, HP, MP,
  stamina, every weapon with its path, armor, rings and goods, the storage box
  of Stockpile Thomas, spells and miracles, tendency of each world, demons
  defeated, people, items picked up on the maps. Built on the format published
  by sekhnat (MIT) and alfizari (Apache-2.0). To be tested in the game.
- Save Editor, storage box in every game that has one (Demon's Souls, Dark
  Souls I, II, III, Elden Ring, Lies of P): the inventory and the storage side
  by side, move items with the mouse or several at once, add items straight to
  the storage, remove them.
- Save Editor: replace an item with another one of the same kind, repair, add
  another copy, join the stacks of the same item, upgrade everything. A worn
  item can be replaced (not in Dark Souls II), and is no longer moved or
  removed by mistake.
- Save Editor: every change is listed before it is saved, with an undo for
  each, undo and redo (Ctrl+Z, Ctrl+Y) and Ctrl+S. The changes of several
  characters are saved together, and leaving with unsaved changes asks first.
- Large saves (Kingdom Come: Deliverance II, Final Fantasy VII Rebirth: 500 MB
  to 1 GB) decrypt and resign again. GarlicSaves refuses a file above 64 MB
  sent as it is, but takes the same save in a ZIP: the app makes that ZIP by
  itself, on PC and iOS. Encryption already sent one.
- Large saves: the upload to GarlicSaves shows how much is sent, and a save of
  hundreds of MB gets more than an hour (2 h for 500 MB, 5 h for 1 GB).

### Modifications
- Save Editor, new interface: one card with its image for each game, the character
  with its level and attributes drawn as a shape, items as slots with a drawing
  for each kind, filters, sorting, a list view, and the progress of the bonfires,
  graces and bosses.
- README: a sharp icon, and the translations up to date with the Save Editor.
- Releases take less time: the dmg is checked by the job that built it, the
  setup and the portable exe are compiled at the same time, lint and interface
  tests run once, Rust is fixed (rust-toolchain.toml), and a job for which
  GitHub found no Mac starts again by itself (retry.yml).
- A release only holds our downloads, no longer the files of the iOS helper
  (garlic-local-worker*).
- The installations of your GarlicSaves account show GarlicTransferEnhanced
  (and Android or iOS), no longer the name of the official app. Authorize the
  app again to rename an installation made before.

### Fixes
- Upload: the B0 and 93 messages the PS5 sends before the saves are no longer
  taken for a restart, and an upload the PS5 has acknowledged ends when it closes
  both connections (GarlicTransfer 0.4.31).
- PS4 saves sent to GarlicSaves: the account is given in the byte order of
  param.sfo (GarlicTransfer 0.4.31).
- Save Editor, Dark Souls II: two changes close to each other could reach only
  a part of the backup file (backupNNNN). They are now copied together.
- Save Editor, Dark Souls II: a huge quantity made the game cut the stack in
  hundreds of stacks of 99. The editor says so, and can join them again.
- A page opens at its own position, no longer at the one of the page before.
- The log no longer says that 0.0 MB of temporary files were removed.
- iOS: a decrypted save above 512 MB is accepted, up to 1 GB like the rest.
- A save that GarlicSaves still finds too large is explained: its size, the
  limit, and that your own jailbroken PS5 has no such limit. It was "HTTP 400" and "Unexpected answer from the PS5,
  or a bug in the app".
- Encrypt several saves: a batch that GarlicSaves finds too large is sent again
  in smaller ones, and one save alone is no longer limited to 1 GiB by the app.
- Errors of Encrypt / Decrypt are translated again, and so are the empty
  Library, the saved accounts and the questions before the storage changes.
- Spicy and the other tree skins: the whole window could scroll by itself and
  hide the top of the app.
- Windows setup: the skins of the app were listed twice ("skins" and "Skins"
  are the same folder there), and updating from 0.5.6 or older no longer
  removes your own skins.

## 0.6.0 (based on GarlicTransfer 0.4.30)

### Additions
- Save Editor page (sidebar, Alt+8): edit the saves of Dark Souls:
  Remastered, Dark Souls II, Dark Souls III, Elden Ring, Elden Ring
  Nightreign and Lies of P, PS4 and PS5. Built on the open-source editors of
  alfizari (Apache-2.0 and MIT), rewritten in Rust without their window
  (src-tauri/core/src/save_editors/).
- In every editor: attributes (the level follows), souls, runes or Ergo, New
  Game+; add any item of the game, one by one, every item found or a whole
  category, with the quantity, copies, upgrade and infusion of your choice;
  change or remove what the inventory holds, one by one or all at once.
  HP, stamina, souls and quantities go up to 999999999, or to the most the
  save can hold.
- Dark Souls II: intensity of each bonfire (Bonfire Ascetic). The game computes
  the maximum HP, stamina, equip load, defenses, spell uses after a rest and
  ring effects with its own tables and ignores the copy in the save (tested in
  game): the editor does not offer them.
  The page names each file, the files to put back together are listed, and a
  character and a world from two different exports are pointed out.
- Dark Souls III: bonfires by area, bosses, storage box. Dark Souls:
  Remastered: warp between bonfires. Elden Ring: Sites of Grace, map
  fragments, whetblades, cookbooks, bosses, affinities, ashes of war, storage
  box. Nightreign: add or remove relics and choose their effects among the
  ones the game allows.
- Lies of P: our own editor, written from the saves (Unreal Engine 4 GVAS):
  attributes, Ergo, weapons, blades and handles, parts, amulets, consumables,
  costumes, Stargazers, bosses to fight again.
- A save of the game in the Library is decrypted for the editor with a
  loading state, then encrypted again from the Library. A save already
  decrypted is opened by its file or by its folder.
- Every edit first copies the save files to a backup folder, and the Save
  Editor keeps its own log, added to the bug report with the activity log.
- The iOS app is built here, from the ios/ folder of GarlicTransfer. Default
  icon: Enhanced. The jxz4y repository is gone; its author is back as @jxzvyy
  and continues the standalone app in jxzvyy/GarlicTransfer-iOS.
- Automatic updates on macOS (the app replaces itself in Applications, after a
  check of its signature) and for the .deb (sudo without a password, else
  pkexec), like the Windows setup, the portable exe and the AppImage.

### Modifications
- The desktop app is made with Tauri v2, Rust and TypeScript instead of
  Electron: src-tauri/ (window), src-tauri/core/ (gte-core), src/ (interface).
  Windows portable exe: 113 to 26 MB. Same data folder; the preferences kept
  by Electron are read once. The PS5 protocol is still the Python backend
  (poc/).
- build/ sorted by system (python/, windows/, macos/, linux/, ios/), .gitignore
  and .gitattributes redone: saves, accounts, logs, keys and packages can no
  longer be committed by mistake. Examples and tests use made-up IDs only.
- Smaller packages: the bundled Python (Windows, macOS) leaves out what the
  backend never loads, one list of titles instead of four files, link-time
  optimization, better compression. Windows setup 126 to 15 MB, .deb 104 to
  7 MB, AppImage 103 to 79 MB (it carries WebKitGTK).
- Windows setup made with NSIS by Tauri: it removes the version made with
  Electron, and opens the app again after an automatic update.
- Linux packages built on Ubuntu 22.04 (Debian 12 and newer). Own skins on
  macOS and Linux: in the data folder of the app.
- GarlicSaves free queue: 500 waiting jobs (was 200), or the size GarlicSaves
  sends in its statistics when it does.
- README: header with total and latest downloads, icon and platforms.
- The sidebar has the same scrollbar as the pages.
- 36 texts in 24 languages.

### Fixes
- Pairing really waits the minutes set in Settings (Pairing waits up to). The
  PS5 hangs up about a minute after it asks, which ended the pairing whatever
  the setting; its request is now kept, the keys are waited for the whole
  time, and the key oracle is asked again when it closes without keys. Same
  on Android and iOS.
- Downloading a save already in the Library failed on exFAT and FAT32 ("The
  save folder changed during the download"): a renamed folder gets another
  file number there, which was taken for a change.
- The end of an upload said 0 KB, in the log and in History.
- A saves folder on an unplugged drive is said once, not every 30 seconds.
- Upstream #108: on a Windows with a Chinese (GBK) code page, a path with
  Chinese characters broke the backend (UTF-8 everywhere now).
- Upstream #112: a full or cooling-down free queue says so, with what
  GarlicSaves answered, instead of a generic error.
- Upstream #109: a save whose files no longer fit in its PS5 save image is
  refused before the upload, with both sizes.

## 0.5.6 (based on GarlicTransfer 0.4.30)

### Additions
- Activity log: "PS5 connected; asking the key oracle for the pairing keys."
  once the PS5 has sent its pairing request, and "Still waiting for
  GarlicSaves" every 30 s while a key job waits without news.

### Modifications
- Every pairing timeout names the side that stopped, with its next step and
  error code: the pairing keys did not arrive within N min (GTE-GS-03), the
  PS5 stopped sending its pairing request (GTE-PS5-02), the key oracle did not
  answer (GTE-PS5-02). 5 texts in 24 languages.
- A GarlicSaves relay (127.0.0.1) that does not answer gets its own message:
  start pairing again, then restart the app. 1 text in 24 languages.
- Merged GarlicTransfer 0.4.29 (PR #103, already in 0.5.5) and 0.4.30 (the
  same pairing fix as below); main keeps its own files.

### Fixes
- With Use remote oracle on, pairing asked the local oracle IP from Settings
  on port 9022 instead of the GarlicSaves relay (since 0.5.5: the relay
  address was set on a copy of the options) and stopped after a few seconds.
- Pairing ended with "Pairing stopped (TimeoutError): timed out" when
  GarlicSaves was slow to take or answer the key job, with nothing in the log
  to say why.
- A PS5 that stopped in the middle of its pairing request held pairing until
  the end of the window: a PS5 read now waits 60 s at most.

## 0.5.5 (based on GarlicTransfer 0.4.28)

### Additions
- Network check in five steps (Help → The PS5 is not found?): same network
  as the PS5, firewall, ports free, IPv6 link-local, VPN and virtual cards,
  each green, orange or red with its action (open the firewall for the app,
  turn off the VPN). New checks: TCP 1004/1005 and UDP 1006 held by another
  program, link-local IPv6 cards. Android gets the same check in Help, in
  four steps (no firewall on a phone).
- Upload queue: **Send one by one** on the Upload page sends each selected
  save as its own transfer; one that fails does not stop the next ones.
  History shows the queue as one item with its transfers.
- Download → **Compare with Library** after Browse: saves only on the PS5,
  only on this PC, or on both (with a different size marked), and
  **Download what is missing**.
- Library filters: platform (PS5 / PS4), size and sort (newest, oldest, game
  name, largest); the search also finds an Account ID.
- The star and note of a save show in the Library list and in History.
- Help → **Tester mode**: technical details of the log on, platform and kind
  of install in the bug report, and the tester sheet
  (tests/TESTING-COMMUNITY.md).
- Linux on a Chromebook is detected at start: the Console page says the PS5
  cannot reach the app there and links the Android app.
- Settings → **Pairing waits up to** 5, 10, 15, 20, 25 or 30 minutes (5 by
  default), on PC, Android and iOS: the pairing keys wait in the GarlicSaves
  queue too. The 30-second limit on each read is gone.

### Modifications
- The README is translated into the 24 other languages of the app, in
  `readme/`; each README links every language at the top. The Simplified
  Chinese README of GarlicTransfer is replaced by `readme/README.zh-CN.md`.
- The tester sheet is `tests/TESTING-COMMUNITY.md`.
- Our iOS changes are kept as patches in `build/ios-patches/`;
  `scripts/sync-ios.cjs` applies them after each sync and lists them in
  `ios/UPSTREAM.json`. The release checks that they are applied, and that
  every translated README links back to the English one.

### Fixes
- An external save uploaded to the PS5 showed 1/1/1970 00:00: the file
  records now carry their times (modified, created, accessed, changed), and
  a download keeps the PS5's date on the file. Same fix on iOS.
- External PS4 saves: **Add external save** takes the save and its `.bin`
  key together, and adds the `.bin` next to a chosen save (or the save next
  to a chosen `.bin`) by itself, also when dropped. A PS4 save added this
  way goes to `savedata/` instead of `savedata_prospero/`.
- Android: saving the settings no longer turned Technical details off.

## 0.5.3 (based on GarlicTransfer 0.4.28)

### Additions
- Merge of GarlicTransfer 0.4.28: Simplified Chinese reworded by
  @owendswang (consistent terms, product and skin names kept in English:
  *GarlicTransfer*, *Garlic Classic*, *Spicy Garlic*), and `npm run preview`,
  a browser preview of the interface with simulated consoles and saves
  (`scripts/preview.cjs`, adapted to the WebP mascots and `electron/enhanced`).
  Our own changes that GarlicTransfer took in through pull requests #97 and
  #102 were already here and stay in `electron/enhanced/`.
- Skin logos and mascots have a translated description (`{0} logo`,
  `{0} mascot`, 2 texts in 24 languages).
- The GitHub release is named `vX.Y.Z` only.

### Modifications
- Settings → GarlicSaves Priority Queue follows the GarlicSaves offer of
  16 December 2026: three cards like the GarlicSaves page (*Good* 24-hour
  pass, $3, up to 100 successful API jobs; *Better* unlimited for 30 days,
  $5, highlighted as the most popular; *Best* Supporter for 65 days, $10,
  with the Supporter Discord role). The 24-hour pass and the Supporter plan
  (`day_pass`, `supporter`) are their own plans and never renew. An active
  plan shows a big figure with a bar: API jobs left for a 24-hour pass or a
  single-use pack (`limits.single_use_*`, like the iOS port), else hours or
  days left; gold when it runs low, red when the jobs are used up, which
  ends priority before the end date. The renewal note has an icon and the
  benefits say that only successful API jobs count. 28 texts in 24
  languages.
- GarlicSaves statistics: the free queue takes up to **200** waiting jobs
  since 16 December 2026 (was 500): *Jobs waiting* shows `XX/200` and turns
  red only above it (`FREE_QUEUE_LIMIT`).
- Android: when root is refused or not answered, the message says where to
  allow it for the root manager installed (`RootManager`): KernelSU and
  APatch never show a popup (turn the app on in their Superuser tab); Magisk
  needs Superuser access for apps and Automatic response on Prompt. What `su`
  answered goes to the log. KernelSU and APatch hide `su` from apps they have
  not allowed, so an installed manager counts as root found. Two new Help
  bullets; 5 texts in 24 languages.

### Fixes
- Android: on kernels without `ip_unprivileged_port_start` (before Linux
  4.11), root opened nothing and upload stopped with "this kernel has no
  ip_unprivileged_port_start setting". Root now redirects TCP 1004/1005 and
  UDP 1006 to 41004-41006 with iptables (own `GTE_PRE` / `GTE_POST` chains,
  removed after the transfer); the server binds the high ports and still
  announces 1004, and search answers also leave from 41007, rewritten to UDP
  1006 (`UploadConfig.advertisedCommandPort`, `replyPort`; same for pairing).
- The same error no longer shows two or three times in the activity log (the
  backend line, the error event, then the GTE code line, as with "0/40
  bytes"): a repeated error and the plain lines under a code line go under
  **Show technical details** (`GarlicActivityLog.quietDuplicates`), and stay
  in **Copy**.

## 0.5.2 (based on GarlicTransfer 0.4.27)

### Additions
- Android: a **Help page** (`HelpScreen.kt`, the **?** in the top bar or
  **New here? Read how it works** on Discover) walks a beginner through each
  step with marked screenshots (`res/drawable-nodpi/help_*.webp`): what is
  needed, finding the PS5, downloading, the Library, uploading with root and
  common problems (busy GarlicSaves or daily limit, Android VM, port blocked
  with root, result 0x6, sending a log). 26 texts in 24 languages.
- Android, Upload: a card shows whether root is missing, found but not
  granted, or granted (`RootHelper.state()`), and **Grant root** opens the
  root prompt of Magisk, KernelSU or APatch (`RootHelper.requestRoot()`).

### Modifications
- The GarlicSaves free queue is "closed" or "open", no longer "suspended".
  The cards on Download, Upload and Help and the Help answer ("The GarlicSaves
  free queue: closed or open?") follow the statistics live, with a status line
  (closed, open or full, and when it was checked). When the free queue opens
  again, the cards turn green until hidden, and the activity log says so.
- GarlicSaves opened its free queue again on 15 December 2026, limited to 50
  jobs a day per user. An answer saying the daily jobs are used stops the
  transfer at once with `DAILY_LIMIT` (`enhanced/free_queue.cjs`,
  `remote_oracle.cjs`, code `GTE-GS-06`; Android `FREE_DAILY_LIMIT` in
  `Oracle.kt`), with no retries. The statistics' `free_queue_cooldown` and
  `free_queue_reopen_in` are read: a full queue says when it reopens.
  GarlicSaves texts, the FAQ and the Priority Queue card mention the 50 jobs
  a day (priority jobs skip that limit); 15 texts in 24 languages.
- Android, Discover: remembered PS5s (`KnownConsoles`) are asked directly,
  and when nothing answers the app sends a search to every address of its
  /24, plus common home ranges behind a VM NAT (`Ddp.discoverHosts`,
  `Ddp.sweepTargets`).

### Fixes
- Android: rooted phones never got the root prompt and Upload said the ports
  were blocked: `Shell.isAppGrantedRoot()` answered nothing before a root
  shell was opened. The ports are now set with `sysctl`, or through
  `/proc/sys/net/ipv4/ip_unprivileged_port_start`, and read back.
- Result 0x6 without a power prompt (PS5 firmware 14.00 to 14.21, upstream
  issues #41 and #95) comes from a PS5 user not signed in to PSN (signing in
  there asks for a system update). The message says so on PC and Android
  (`GTE-PS5-06`). The 0x284 product code from 14.00 and the 0x282 retry of
  the test builds are removed: tested on 14.10, they did not change the
  result.

## 0.5.1 (based on GarlicTransfer 0.4.27)

### Additions

- **GarlicSaves free queue suspended** (12 December 2026,
  `enhanced/free_queue.cjs`): before a transfer opens the PS5 session, the
  public statistics are read; a closed and empty free queue is a
  suspension, not a full queue. Without an active Priority Queue the
  transfer stops with "The GarlicSaves free queue is suspended"
  (`GTE-GS-05`) and what to do. A GarlicSaves answer that says
  "suspended" also stops the wait at once, with no quick retries
  (`remote_oracle.cjs`). Any reading problem lets the transfer go on as
  before. Android: the same in `HtosDeriver` (`/api/v1/stats` and
  `/api/v1/account`).
- Download, Upload and Help: a card with the options (Priority Queue,
  jailbroken PS5, later), shown while the suspension lasts and GarlicSaves
  is the oracle (`enhanced/free_queue_view.js`). Help: "The GarlicSaves free
  queue is suspended: what now?".
- **Settings → Oracle → Set up a jailbroken PS5…**
  (`enhanced/local_oracle_check.cjs`, IPC `enhanced:local-oracle-test`):
  sends the helper through the PS5 payload listener (9021) when it is not
  running, sends one key request to port 9022 (32 bytes in, 40 out) and
  starts the save helper on 9023, then sets the local oracle IP, turns off
  Use remote oracle and saves the settings.
- Bug report: Python version, the last network check of the session (titles
  only) and the free queue state.
- Update window: the size of the download.
- `scripts/i18n-merge.cjs`: merges new translations (one JSON file) into the
  24 locales; zh-TW is made from zh-CN (`scripts/i18n-s2t.cjs`).

### Modifications

- Merge of GarlicTransfer 0.4.27: hosted PS5 encryption in batches (20
  saves of one game and account at most per job), queued jobs polled every
  10 s, `Retry-After` on HTTP 429 for uploads. Our status polling (retries,
  queue estimate, minutes waited) is kept in `pollHostedJob`. Upstream's
  History, network check and Help pages (our PR #92) are already in
  `electron/enhanced/`; upstream's background updater is not used (ours
  installs the setup, the portable exe and the AppImage).
- Settings → GarlicSaves Priority Queue follows the GarlicSaves page of
  December 2026: a single-use pack of 20 jobs ($1, not refundable) or
  unlimited jobs for 30 days ($5, subscription or once), 15 jobs a minute
  at most, PPR counted as a job. A `subscription_type` of `single_use` (or
  `pack`) is shown as "Single use (20 jobs)" and never renews.
- iOS: `ios/` synced with jxz4y/GarlicTransfer-iOS 17415d9 (0.4.27).
- GitHub Actions on their Node 24 versions (checkout v5, setup-node v5,
  setup-python v6, setup-java v5, setup-gradle v5, upload-artifact v6,
  download-artifact v7).
- GarlicSaves statistics every 10 s while the window is minimized or hidden.
- History statistics: unknown errors cut at 110 characters with "…", the
  whole message as tooltip. Empty History: "Download saves".
- Tabular figures in tables and statistics; `prefers-reduced-motion` turns
  animations off.
- The "What do I need?" answer and the Getting started step no longer call
  the GarlicSaves account free.

### Fixes

- Android: `EINVAL` on an IPv6 link-local channel without a scope
  (`ChannelHost`): the interface that reaches the PS5 over IPv4 scopes it,
  else IPv4 is used; the command channel falls back to IPv4 and the data
  channel follows the host really used. A race in `UploadServer.stop()`.
- Android: `UploadReach` logs when the PS5 cannot reach the device (NAT
  10.0.2.x, another subnet). Without root the app also tries an upload on
  high ports (41004-41006, announced host-request-port); whether the PS5
  follows them still has to be confirmed on a real phone.
- Sidebar: "GarlicTransfer" went 13 px past its edge in a low window (logo
  50 px, title 15 px, less padding); the overflow check covers the brand row.

## 0.5.0 (based on GarlicTransfer 0.4.26)

### Additions

- **The PS5 is not found?** (Help): checks this PC's network cards (VPN,
  virtual cards, several networks, no IPv4, a Chromebook's Linux container),
  the PS5 at its address (same network, ping, answer to the search) and the
  firewall (Windows rules for the app's `python.exe`, blocking rules left by
  a Cancel, rules of old portable folders, Public network; macOS Local
  Network and firewall; Linux ufw or firewalld). On Windows, **Repair the
  network** asks for one administrator approval: Private network, one rule by
  port (TCP 1004-1005, UDP 1006, the configured ports), blocking and stale
  rules of the app's `python.exe` removed. The firewall stays on. The steps by
  hand are in the card and in `docs/network-setup.md`.
- PS5 search: when nothing answers the broadcast (some routers drop it), each
  address of the PC's subnet is asked once (`poc/dt_sweep.py`, 254 at most per
  card).
- **Errors in plain words** (`enhanced/error_catalog.js`): 24 families of
  backend and main-process errors get a short title and the steps to follow,
  in the interface language, under the error in the log. Their internal code
  (`GTE-NET-03`…) only groups them in the History statistics and stays in
  the technical details. Help → **How does the app tell me about an error?**
  explains the usual kinds of errors.
- **A code on the PS5 screen?** (Help): type a PS5 code to see what it means
  for a transfer. The PS5 error window has **Look up on GarlicSaves**, which
  opens `garlicsaves.com/tools/error-lookup?q=<code>` for the codes the PS5
  shows (CE-…, NW-…), and the copied text carries that link.
- **Activity log on disk**: one file per launch in the data folder (10 kept,
  5 MB each), **Open the logs folder** in Help. After a launch that did not
  close normally, the log says so and the bug report adds that launch's log.
  Uncaught errors and a stopped interface are written to it.
- One summary line at the end of each transfer: saves, size, time, speed.
- GarlicSaves: about how long a job still waits in the queue (from the pace
  of the queue position), and **Notify me when GarlicSaves can take jobs
  again** in the statistics while no worker is online or the free queue is
  closed.
- Settings: **Interface size** (90 to 125 %, the smallest window grows with
  it) and **Stop a silent upload after** 3, 6 or 10 minutes, or never.
- The window keeps its size, position and maximized state; a position on an
  unplugged screen is dropped.
- Linux: at start-up, a window names what python3 lacks (cryptography,
  psutil) and the command that installs it on this distribution.
- Android: **Back up everything** / **Restore from a ZIP** in the Library
  (downloaded saves and PS5 pairings; restoring never overwrites a file).
- Android: a download keeps going with the screen off (foreground
  notification, Wi-Fi lock and CPU wake lock while it runs).
- **Waiting out a busy GarlicSaves**: when the free queue is closed (HTTP
  429) or a submission times out, the app keeps the PS5 session open, says so
  in the log and sends the job again every 30 s (or after the server's
  `Retry-After`) instead of failing after two quick retries. The whole wait
  (queue, worker, pairing window) is a setting, Settings → Oracle → **Wait
  for GarlicSaves up to** 10, 30 or 60 minutes (30 by default; it was 10
  minutes for transfers and 5 for pairing, shorter than a full free queue).
  Every submission of one derivation carries the same `Idempotency-Key`.
- A transfer that fails because GarlicSaves gave up says so:
  **GarlicSaves is overloaded** and the reason, instead of
  "the console closed the connection" (upload) or a bare "key oracle closed
  the connection without keys".
- History: totals (transfers, size, success rate, saves) and the most frequent
  errors; a failed transfer shows the plain title of its error.
- Library: a ☆ star and a free note for each save, found by the search, and
  **Favourites only**.
- **Search everywhere** (Ctrl+K, or the link at the top of Help): saves in
  the Library, PS5, history, settings and help. Alt+1 to Alt+7 open the
  sidebar pages, and every control shows a visible keyboard focus.
- **Daily automatic backup** (Settings → When the app starts, off by
  default): when the selected, paired PS5 answers and the app is idle,
  "Back Up All Saves" runs by itself at most once a day. The Library copies
  it replaces are kept in "<saves folder>/Auto backups/<PS5>/<date>", the
  last 3.
- **Copy to another PS5 or user**: sending a save re-signed for another
  account offers **Re-sign for <user>**, which opens it in the Library with
  that user's Account ID already chosen. After **Move to account folder**,
  the app offers to send it right away: the Upload page opens with the
  re-signed save and that PS5 user selected. From the Library (Save
  storage), where a save can only go with its own account, the question
  offers the re-sign only.
- Upload: a user list saved by an older version has no Account IDs, so the
  account check cannot run. The upload says so under the user list, and
  sending asks first: **Refresh users** (reads the list again from the PS5)
  or **Send anyway**. Starting an upload for an account that such a list
  cannot match keeps the upload open instead of failing.
- Library: **Import Android backup…** adds the saves of the Android app's
  "Back up everything" ZIP as "Android <PS5 ID>" folders, without
  overwriting anything.
- The results of **The PS5 is not found?** are in the interface language.

### Modifications

- Based on GarlicTransfer 0.4.26 (upstream main c19b5a6): uploads to
  GarlicSaves over 10 MiB go in chunks.
- GarlicSaves statistics: the free queue now takes up to **500** waiting jobs
  (was 250), as in GarlicTransfer 0.4.25: *Jobs waiting* shows `XX/500` and
  turns red only above 500 or when GarlicSaves closes the free queue.
- Upload: no 310 s socket timeout any more on the command and data channels
  (upstream #85), on PC and Android.
- Priority Queue: the end date is shown in UTC.
- Electron 28.3.3 → 45.7.0 and electron-builder 24 → 26 (Electron 28 had no
  more security fixes; npm audit: 19 alerts → 12, none in the app itself).
  Dropped files get their path from `webUtils.getPathForFile`
  (`enhanced/file_path.js`), since Electron 32 removed `File.path`. When
  Node 22 cannot create a folder on some Windows drives (`mkdir '\\?'`),
  folders are created one level at a time (`enhanced/mkdir_fix.cjs`).
- Android: its own application ID, `com.rival960.garlictransferenhanced`, so
  it no longer clashes with upstream's app, and one release signing key for
  every version (repository secrets): Android stops refusing updates. A
  release build without the secrets fails instead of shipping another key.
  The APK is built in release mode with R8 (16 MB → 1.4 MB).
- Installers: the title lists ship gzipped (6.6 MB → 2 MB) and NSIS uses
  maximum compression. Electron 45 itself is larger than Electron 28, so the
  desktop downloads still grow (Windows portable: about 80 MB → 113 MB).
- The sidebar's GarlicSaves status wraps on two lines instead of cutting the
  worker count, with the full text as a tooltip.
- Android: targets Android 15 (API 35), drawn edge to edge; the app is named
  "GarlicTransfer Enhanced" next to upstream's; its screens are translated
  into the same 25 languages as the PC app; like the PC, it waits out a closed GarlicSaves free queue (30 min).
- On short windows the sidebar scrolls as a whole and gets tighter, so no
  page is hidden in a small scrolling menu.
- Tests: the window is built from cached files (about 10 % faster).
- Windows: the WebGPU-only DirectX shader compiler (`dxcompiler.dll`) is left
  out of the builds (the app draws no WebGPU content).
- Tests: `npm run test:node` runs one file per CPU core and warns about files
  over 15 s; `npm run test:changed` runs only the tests touching changed
  files; the account and editor flow tests run in 4 parts.

### Fixes

- A download stopped in the middle no longer leaves `.part` files in the save
  folder.
- Android tests: the test servers take free ports from the system (a fixed
  range collided with client sockets once sessions stopped timing out).

## 0.4.52 (based on GarlicTransfer 0.4.24)

### Additions

- GarlicSaves statistics: both queues of `GET /api/v1/stats`
  (`free_queued`, `free_running`, `free_queue_closed`, `priority_queued`,
  `priority_running`) and the requests per minute (`ppr_submissions_per_min`,
  `save_submissions_per_min`); totals sent as strings are read again. Without
  the Priority Queue, the panel shows the free queue (Jobs waiting XX/250, Jobs
  running), red when over 250 or closed by GarlicSaves. With an active Priority
  Queue (monthly or 31 days), it shows that queue instead (Priority jobs
  waiting / running, "Active until …"), and the free queue comes back when it
  ends. The Settings card and the panel share the status (`garlic-priority`
  event), so a purchase or an expiry switches the panel at once. New tiles:
  Jobs waiting in all queues, Transfer key requests per minute, Save requests
  per minute. 12 texts in 24 languages.
- Android, Console: **Technical details** box above the session log, like
  *Show technical details* on PC (English only, remembered in `config.ini` as
  `showLogDetails`). The extra lines are always recorded and only shown when
  ticked: settings used for the keys, DDP discovery and LAUNCH4 answers, each
  channel step with its time (connect, PS5 hello, keys, confirmation), the
  GarlicSaves job and its status changes, the power request result, and on an
  error the exception, its causes and the app's stack frames. **Copy log**
  copies what is shown, for Discord or an issue.

### Modifications

- Version 0.4.52 (Android versionCode 452), still based on GarlicTransfer
  0.4.24 and GarlicTransfer iOS 0.4.24.
- CI: the Android Gradle steps of `build.yml` and `identity-check.yml` run up
  to three times, 1 then 2 minutes apart, only after a dependency download
  error (Maven Central answered 429 during the v0.4.51 release).
- CI: `build.yml` can rebuild an existing release from a branch with the
  `release_tag` input of a manual run (the files of that release are
  replaced).

### Fixes

- Android: *"Error: Connection reset"* right after *Approving Data Transfer*
  said nothing about where it happened. `DtChannel` now names the step
  (`ChannelException`: refused, closed before the PS5's hello, closed when the
  keys were sent) with the address, and the local key oracle says when it
  stopped without keys.
- Android: the channels follow the PC app (`poc/dt_backend.py`): command
  channel on 1004 and data channel on 1005 whatever `host-request-port` says;
  a refusal or a reset before any key was asked for is tried again twice; the
  data port is waited for up to 2 minutes (it can be closed while the PS5 shows
  *Preparing*), with the IPv4 address after an IPv6 refusal.
- GarlicSaves status in the sidebar: *Busy: N waiting* counted the jobs of
  all queues (`queued`) while the statistics panel shows the free queue
  (`free_queued`), so the two numbers differed (329 against 397). The sidebar
  and the busy warning of the log now use the same queue as the panel: the
  free queue, or the Priority Queue while it is active (`queued` only when an
  older server sends no queue detail).

## 0.4.51 (based on GarlicTransfer 0.4.24)

### Additions

- `electron/enhanced/ps5_errors.js` (`window.GarlicPs5Errors`): a tracker per
  transfer (`start`, `line`, `error`) that maps what the app can see (Data
  Transfer results 0x11 / 0x17, the upload the PS5 ends after the power step,
  a PS5 screen code such as `CE-…`, `NW-…`, `WS-…` in a message) to a code,
  the PS5's on-screen text, a description and steps. `show()` opens a
  `dialog.ps5-error-dialog` with Copy and OK, once per code and transfer; the
  renderer also logs "PS5 error <code>: <title>" as an error line. English
  only, like the PS5's codes.
- `savesForAnotherAccount` / `confirmUploadForAnotherAccount` (renderer):
  before an upload, Library saves whose owner Account ID differs from the
  chosen PS5 user's ask through `GarlicDialog.confirm` ("Send anyway").
- GarlicSaves statistics: `FREE_QUEUE_LIMIT = 250`; the Jobs waiting tile
  shows `queued/250` and gets `gs-over` (red) only above the limit, with
  "Over the free queue limit" in its title.

### Modifications

- iOS: `ios/` synced with jxz4y/GarlicTransfer-iOS release 0.4.24 (9bb57bc:
  worker live log, bug report drafts, signed updates, Angel Garlic / Classic /
  Enhanced app icons). The override moves to
  `build/ios-overrides/Branding/AngelGarlic.webp` (the port's default icon), so
  Classic is the original again. `sync-ios.cjs` records the release tag in
  `ios/UPSTREAM.json` (`release`); `ios.yml` builds with it as
  `MARKETING_VERSION` and runs `Scripts/VerifyAppIcons.py` before signing and on
  the IPA, like the port's workflow.
- Credits (README and release notes): GitHub handles (`@earthonion`,
  `@jxz4y`, `@SkillerCMP`, `@Rival99900`…).
- Merged earthonion/GarlicTransfer v0.4.24; `upstreamVersion` 0.4.24,
  version 0.4.51, Android versionCode 451.
- Android `HtosDeriver`: `X-Job-Token` from the submit answer, step and queue
  logs through `onLog`, retries (submit on 429/502/503/504 or a request never
  sent, status and result on 429/500/502/503/504 or I/O errors), a 10-minute
  deadline; 401/403 is a refused key. `ConsoleSession` and `ConsoleScreen`
  pass the log callback.

### Fixes

- `electron/main.cjs`: an upload where the PS5 accepted the power-button step
  and then closed the command session after 0/24 bytes, without a data
  connection, ends with `UPLOAD_CLOSED_AFTER_POWER` (translated, in
  `backend_text.js` and `activity_log.js`) and the NW-102264 PS5 error.
- Android `OracleDeriver`: unreachable local oracle and short answers
  (N/40 bytes) name GarlicWorker and Use remote oracle.

## 0.4.50 (based on GarlicTransfer 0.4.23)

### Additions

- App icon redrawn from the GarlicSaves garlic of earthonion/garlic-save-companion
  (`build/branding/garlic-enhanced.svg`, gradients, no outline): `electron/icon.png`,
  `build/icon.png`, `build/icons/*`, the portable splash, Android
  `drawable-nodpi/ic_launcher.png`, and
  `build/ios-overrides/Branding/WindowsIcon.png` (iOS app icon).
- External upload: the game ID accepts `CUSA` (PS4) as well as `PPSA`
  (`EXTERNAL_TITLE`, `#externalTitleHint`), cleaned to capitals while typing.
  `upload:external-info` lists the files and size of the external save for
  the upload tree (`externalInfo` in `tree_bridge.js`); a resign reminder
  sits under the field.
- `dt_export_zip.extract_for_upload`: files in folders are flattened,
  `__MACOSX`, `._*`, `.DS_Store`, `Thumbs.db`, `desktop.ini` skipped, the
  game ID read from folder or ZIP names; `addExternalZip` shows the error.
- `ios/` synced with jxz4y/GarlicTransfer-iOS `4160144` (port 0.4.23);
  `ios.yml`: Xcode 26 required, legal documents checked, all Scripts tests,
  pinned XcodeGen and cover catalogue by SHA-256.
- `build.yml`: `check-version` job (tag = package.json version, release
  notes and "In short" ≤ 700, Android versionName) before every build.
- Help page: search (`wireHelpSearch`), topic groups, new answers; Report a
  problem form (`#reportArea`, `#reportText`, log/history checkboxes), short
  summary (`enhanced:bug-summary`, `summaryText`), new issue link (`issues`).
  `bug_report.cjs` writes the description, the last log errors and the
  GarlicSaves status, and leaves out the log or history when asked.
- GarlicSaves status watch in the main process (`createStatusWatch`, every 5 s,
  15 s after an error, `enhanced:garlic-status-watch` /
  `enhanced:garlic-status-update`): runs while the badge or the panel is shown,
  also in the background.
- Upload drop before Prepare Upload: the drop handlers on `#uploadPage` stop
  the event (the Library's document `dragover` set `dropEffect = 'none'`)
  and `canDrop` allows a drop whenever no transfer runs; a drop before
  Prepare calls `startUpload({ external: { folder, titleId } })`.
- Settings → GarlicSaves Priority Queue (`#priorityCard`):
  `enhanced/priority_queue.cjs` reads `GET /api/v1/account` (`X-Worker-Key`,
  `X-Installation-Id`; fields as the iOS `GarlicSavesAccount`) and computes
  the membership (active, expired, none; plan, days left, renewal);
  `createPriorityWindow` opens `/donate/priority` or `/account` in a
  `BrowserWindow` with the `persist:garlicsaves-priority` session (sandbox,
  no preload, permissions refused, only GarlicSaves and Stripe, other links
  in the browser, the settings proxy); `enhanced/priority_queue_view.js`
  draws the card (`enhanced:priority-status`, `enhanced:priority-open`).
- Console: `#consolePairingHint` (right-click Paired to forget a pairing).
- Settings → Oracle: `#localOracleHint` (shown by `updateOracleMode` when
  Use remote oracle is off).
- `poc.dt_ppr_client.read_oracle_keys`: a key oracle that closes early raises
  "key oracle closed the connection without keys (N/40 bytes)" (used by
  `derive_with_oracle` and `dt_pair.derive_receive_key`); `activity_log.js`
  and `backend_text.js` explain it.
- Encrypt into Save storage (`save-editor:encrypt-external`): `planImport`
  runs before the job; on `GARLIC_SAVE_EXISTS` the Library asks once and runs
  again with `replace: true` (`importEncrypted(..., { replace })`, backup kept).

### Modifications

- Support card: the GarlicSaves priority queue link is removed
  (`SUPPORT_LINKS`); the Priority Queue card replaces it.
- `runSaveJob`: hosted (GarlicSaves) batches go through `runBatchSaveJob`, one
  job per save; hosted ReRegion of a batch and hosted PS4 batches are refused
  before any job.
- Download page: `syncDownloadButtons` disables Browse and Back Up All without
  a selected PS5.
- Upload options under an account group no longer repeat the Account ID.
- `garlic_stats_view.js`: tiles without a value are left out (also "Users
  online now"); the panel and the badge are redrawn only when the figures
  change; "Checked at …" under the panel; Refresh is disabled while it runs.
- Merged upstream `a5dc57f` (README note: latest firmware, no Sony-blocking
  DNS); the note is in our README too.

### Fixes

- Any save file name: `publish_save` keeps every name that passes
  `safe_save_name` (length, no separator, reserved or control character, no
  trailing dot or space); `ready_file_name` / `saveFileName` only leave out
  `NOT_SAVE_EXTENSIONS` (pictures, documents, archives, programs) and
  `SYSTEM_FILES` (`desktop.ini`, `Thumbs.db`, `.DS_Store`, `manifest.json`,
  `metadata.db` and its SQLite side files). Phasmophobia downloads failed with
  "unsupported encrypted save filename".
- Android `Power.buildPowerRequestBody`: product code 0x284 for every firmware
  from 14.22 (`compareUnsigned`), not only 14.22 itself; the power wait ends on
  `SocketTimeoutException` with a message (`PowerTest`).
- `dt_source.power_data_address`: hardware 3 over IPv4 falls back to the IPv4
  data address and the legacy console info when IPv6 cannot be set up
  (earthonion/GarlicTransfer#72); over IPv6 the error stands.
- Merged earthonion/GarlicTransfer `588a4d3` (#78, corrupt console-name cache
  read as empty). `731d4b9` (#73) was already here without the Ollama
  assistant; the #75 merge and its revert cancel out.

- Save names ending in `.txt`: `ready_file_name` / `save_names.cjs`
  (`saveFileName`) accept them; `stray_note` / `strayNote` keep a `.txt` out of
  a save folder unless it is `sdimg_….txt` or has its `<name>.bin` sealed key.
  Used by the download publish, `dt_storage`, `local_pc.cjs`,
  `local_folder.cjs` and `download_layout.cjs` (which also gets the short
  game-chosen suffix rule it was missing).

## 0.4.45 (based on GarlicTransfer 0.4.23)

### Additions

- Back Up All Saves (Download page, `renderer.js` `continueBackupAll`): browse,
  then download every `kind === 'save'` entry once the list is ready.
- Drop on the Upload page (`enhanced/dropped_item.cjs`, IPC
  `upload:dropped-item`): a folder, a save image or a save ZIP (extracted like
  "Add save ZIP…") becomes the external upload once the upload is prepared.
- Activity log search, filters (`gte.log.filter`) and a section row per
  transfer (`GarlicActivityLog.section`, `applyView`).
- History: `consoleName`, `userName` and `redo: { entryIds, storage }` per
  entry (still no address or ID), filter by game/PS5/user and kind,
  `window.redoTransfer` (download: browse, then tick the same names; upload:
  `startUpload` with the same Library entries and user).
- Upload select grouped by PS5 user (`optgroup`, "User N" in Privacy mode).
- PS5 names and colors (`enhanced/console_labels.js`, `gte.consoleLabels`,
  keyed by Console ID): locator pencil, PS5 list, sidebar bar, History.
- GarlicSaves status (`enhanced/garlic_status.cjs`): `GET /api/v1/stats`
  through the proxy, cached one minute, iOS congestion rule (no worker, or
  `queued / workers >= 0.5`); sidebar badge and a log warning when a
  transfer starts while busy.
- Settings export/import (`enhanced/settings_backup.cjs`): settings, saved
  accounts and `gte.*` choices; never the worker key, installation
  authorization or pairings; every imported value is validated and a saves
  folder missing on this PC is kept as it was.
- Add any Account ID (`accounts_ui.js` `parseAccountId`): Settings and the
  Library account list; exactly 16 characters are hexadecimal, other digit
  strings decimal (BigInt, 1 to 2^64-1).
- Keyboard shortcuts (`ui.js` `wireShortcuts`): Ctrl/Cmd+F, F5, Esc.
- Monster Hunter Wilds inventory (`wilds_inventory.cjs`, `wilds_items.json`,
  `save_inspector.js`) from earthonion/GarlicTransfer#73, without Ollama.
- CI: `worker.yml` rebuilds `garlic-local-worker.elf` (SDK v0.50, Ubuntu
  clang-19: identical bytes) and compares it with `BUILD-METADATA.json`;
  `ios.yml` takes simulator screenshots for test builds; Android CI runs the
  app unit tests.
- Android: GarlicSaves device authorization (`DeviceAuth.kt`), Account IDs in
  hexadecimal or decimal kept per PS5 (`AccountIds.kt`).
- Upload: **Refresh users** (`refreshUploadUsersBtn`, `startUpload({ refreshUsers })`)
  reads the user list on the PS5 again; the users of an open Download session
  on the same PS5 are offered too (`mergeBrowseUsers`).
- Sidebar: the app logo (56 px) left of the Classic title, Enhanced centered
  under it (`.brand-row`, `.brand-text`).
- GarlicSaves statistics panel (`enhanced/garlic_stats_view.js`,
  `#garlicStatsDialog`): opened from the sidebar badge, every field of
  `/api/v1/stats` (`garlic_status.parseDetails`: users, weekly jobs, totals,
  jobs by operation; invalid values become null), refresh every 30 s while
  open, last values kept on failure, `Intl` numbers and percentages.
- Android: save list groups (`core/EntryGroups.kt`): saves per PS5 user, then
  apps, profiles, media and other entries under "Other content
  (experimental)"; Select all picks saves only.
- `poc/dt_port_probe.py`: advertises a high `host-request-port`, logs the PS5
  search source ports and the TCP ports it connects to; `--unsolicited`
  answers without listening on UDP 1006.

### Modifications

- `enhanced/size_text.js`: sizes and speeds through `Intl` units.
- GarlicSaves job status reads (`save_editor.cjs` `readJobStatus`): retries on
  network errors, timeouts, 429 and 5xx (2 to 30 s, six times); minutes spent
  queued or running in the status; a log line every ten minutes of work.
- `ready_file_name` / `local_pc.cjs`: any short game-chosen suffix is a save
  name, except known non-save extensions.
- iOS synced with GarlicTransfer-iOS 3f67731.
- Merged GarlicTransfer 0.4.23 (upstream `c5ba458`): Chinese labels for the
  game actions, and our refused-pairing fix (#74) now upstream.
- Upload groups: Library saves keyed by Account ID join the PS5 user with that
  account, otherwise a group named after the saved account (or its ID);
  "Account N" in Privacy mode.
- Prepare Upload no longer ends the open Download session; it ends when the
  upload starts or the user list is read on the PS5 (`endBrowseSessionForUpload`).
- PS5 presence: two missed discovery replies in a row before the PS5 counts as
  gone; repeats within ten minutes go to the technical details, and a "back"
  line is hidden only when its "not answering" line was.
- Library: Browse and Close files read the Library again (`refreshPublishedSaves`).
- Android: one lock per screen state, disk reads off the main thread, layout
  fixes (no overflow at 320 dp or 130 % font), atomic `config.ini`.

### Fixes

- Network status messages kept Electron's "Error invoking remote method"
  prefix.
- Library on a FAT32 or exFAT drive: `EISDIR` from `fs.link` (Windows
  `ERROR_INVALID_FUNCTION`) falls back to a copy (`local_pc.cjs`,
  `save_editor.cjs`); "Open save location" opens the save's folder even when
  the save is incomplete (`download_layout.consoleSaveFolder`).
- Upload list after a Privacy toggle: "Other owner" groups for Library saves.
- Android pairing without root: `Pairing.bindOrExplain` names the blocked port
  (EACCES below 1024) and the app checks `Ports.lowPortsBlocked()` first,
  opening the ports with root when available; other failures keep their cause.
- Android without a GarlicSaves key: `HtosDeriver` stops before the request
  (`MISSING_KEY`), and HTTP 401/403 becomes `REFUSED_KEY`.
- Android: lost state changes between threads, log auto-scroll stopping at
  600 lines, lost upload log lines, upload not ending when the data channel
  closes last, save files hidden in the import picker.

## 0.4.40 (based on GarlicTransfer 0.4.22)

### Additions

- History page (`electron/enhanced/transfer_watch.cjs`): finished downloads
  and uploads with date, saves, size, time and the reason of a failure, in
  `<userData>/transfer-history.json` (200 entries, no address, ID or path).
  Listing saves without downloading records nothing.
- Taskbar progress (`setProgressBar`) during a transfer, indeterminate while
  an upload waits for the PS5, red for eight seconds after a failure; desktop
  notification and taskbar flash when a transfer ends while the window is in
  the background.
- Help → Export a bug report (`electron/enhanced/bug_report.cjs`): ZIP with
  `report.txt` (versions, OS, adapter kinds without addresses, a few
  settings), `activity-log.txt` and `transfer-history.json`, all redacted.
- One temporary folder per run (`electron/enhanced/temp_session.cjs`):
  `<temp>/GarlicTransferEnhanced/session-<pid>-<start>/` with `owner.json`,
  removed at quit. At start the app removes folders of dead runs, folders
  without an owner older than six hours, anything older than three days, links
  (never followed) and old `garlic-*` folders. Python children get it through
  TMP/TEMP/TMPDIR (`electron/enhanced/child_env.cjs`). Settings → Temporary
  files shows the use and cleans leftovers.
- Release notes (`electron/enhanced/release_notes.js`): safe Markdown renderer
  (DOM only, https links opened by the main process), "### In short" summary
  with Show all release notes, What's new dialog once after an update.
  `build.yml` refuses a tag whose notes have no In short section.
- Portable launcher (`build/windows/portable.nsi`, copied over
  electron-builder's template by `scripts/portable-template.cjs` after a
  checksum check): unpacks once per build in
  `%LOCALAPPDATA%\GarlicTransferEnhanced\portable`, removes other builds,
  starts silently and quits without an installer window.
- iOS: `scripts/sync-ios.cjs` copies jxz4y/GarlicTransfer-iOS into `ios/` and
  records the commit in `ios/UPSTREAM.json` (now 0.4.149);
  `scripts/altstore-source.cjs` writes `altstore-source.json` for the release.
  `ios.yml` checks the IPA (one app, no links, size, Info.plist).
- Merged earthonion/GarlicTransfer#71 (Skiller): save editor temporary files
  out of AppData, Pair / Re-Pair / Forget on each discovered PS5, privacy
  switch in the sidebar footer. #70 (jxz4y) recorded as integrated.

- Upload saves-folder check (`electron/enhanced/saves_folder.cjs`): before the
  PS5 user list is read again (console restart), the app checks the saves
  folder and offers Documents/GarlicTransfer(Enhanced) or
  `X:\GarlicTransferEnhanced` folders that know the PS5. `GarlicDialog.choose`
  gives dialogs with several answers.
- Settings → When the app starts: PS5 search at start from the second start on
  (`gte.autoDiscover`, `gte.started` in localStorage).
- `importEncrypted(…, { replace })`: a resigned save replaces a different save
  with the same name after a backup; an identical save counts as done.
- Upload list: owner PSN name per save; Privacy mode numbers users like the
  user list ("User N").

### Modifications

- iOS synced with jxz4y 0.4.151; `build/ios-overrides/` (Enhanced icon) is
  applied by `scripts/sync-ios.cjs` and listed in `ios/UPSTREAM.json`;
  `ios.yml` runs the port's localization audit and IPA checks.
- The Library keeps its scroll position after an action.
- A commit to `main` no longer starts any workflow: `identity-check.yml` runs
  on `v*` tags, pull requests and by hand; `ios.yml` only when called or by
  hand.
- `npm run test:node` runs four test files at a time.
- README: downloads of the latest release beside the total.

### Fixes

- Upload: B3 status once; when the restart was confirmed before the data, the
  session ends with the data session instead of a four-minute wait.
- `LocalPcStore.replace` and its rollback compare size and SHA-256 instead of
  dev/ino, which change on FAT32/exFAT after a rename.
- Resign Move no longer loops on "An encrypted save with this name already
  exists"; IPC error prefixes are removed from the dialog.
- `publish_save` names the unsupported encrypted save file and its game.
- `postMultipart` stops the upload when GarlicSaves answers before the body
  is sent, instead of waiting for the socket.
- Privacy mode blurs a whole element only when its visible text, outside the
  spans already blurred, holds a private detail.

## 0.4.31 (based on GarlicTransfer 0.4.22)

### Additions

- Upload checks the last save list read from the receiving PS5 (browse,
  download or upload preparation). A save that PS5 already has, for the chosen
  user, opens a confirmation before anything is sent: Data Transfer skips it
  and copies nothing. "Replace a save" deletes it first; "Send anyway" goes on.
- Upload watchdog (`electron/enhanced/upload_watch.cjs`): once the PS5 has
  connected, a minute without any backend line (outside GarlicSaves key
  requests) shows a warning, and six minutes stop the upload with an error.
  Before, an upload the PS5 did not take waited without a word.
- After an upload that sent nothing, the log explains the usual reason (the
  save is already on the PS5) and how to replace it.
- After a failed transfer, the log tells whether the PS5 still answers, and
  the app checks it six times over two minutes.
- iOS: Settings → Support the project, with Ko-fi for Rival960 and earthonion,
  the GarlicSaves priority queue, the iOS port and the repository.

### Modifications

- Privacy mode blurs only personal details (`electron/enhanced/private_text.js`):
  file paths, IPv4/IPv6 addresses, account and console IDs, e-mail addresses
  and the account and console names the app has seen. The activity log, the
  status lines and the notices stay readable; a notice is blurred only while
  it shows one of those details. "Copy" in Privacy mode replaces them with
  `[hidden]` instead of copying nothing. System file windows open in the saves
  folder (`electron/enhanced/private_dialogs.cjs`).
- The backend's English wording under a translated error shows only with
  "Show technical details"; "Copy" always includes it.
- The sidebar console detail wraps on two lines.
- iOS IPA: ad-hoc signed in CI, which on-device signers (SideStore, AltStore
  without a computer) need; they rejected the unsigned binary as damaged.

### Fixes

- Empty rows in the activity log: Windows line ends, blank backend lines and
  the `[dt] ` prompt of `dt_source` (no longer printed when the app drives it).
- Log lines left in English: "using volunteer workers" is translated,
  "deriving keys via", "using host:port" and "cached console approval" are
  technical details, and the first-launch import and library copy lines are
  translated.

## 0.4.30 (based on GarlicTransfer 0.4.22)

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
- Native iOS port (upstream pull request #70 by jxz4y, alpha). Releases
  include it as an unsigned IPA.
- `poc/dt_roundtrip_diff.py` (upstream pull request #5 by Gregory Grande):
  read-only comparison of two downloads of the same save, extended to the
  current `Saves/` + `Transfer-Metadata/` layout (`--before-id`, `--after-id`).
- macOS 14.23 GTA VI field report (upstream pull request #31 by Aaron Pinto).
- Interface in 25 languages (Czech, Danish, German, Greek, Spanish, Finnish,
  French, Hungarian, Indonesian, Italian, Japanese, Korean, Norwegian Bokmål,
  Dutch, Polish, Portuguese for Brazil and Portugal, Romanian, Russian,
  Swedish, Turkish, Ukrainian, Simplified and Traditional Chinese, English).
  System languages map to the closest catalog (zh-HK to 繁體中文, no/nn to
  Norsk bokmål).
- "Getting started" checklist on the Console page: each step turns green when
  done and has a button to the right control.
- "How it works" steps on Download and Upload, explanations on Library and
  Settings, and a **Help** page.
- Upload: **Replace a save that is already on my PS5** assistant (keep a copy,
  delete it on the PS5, upload), because the PS5 never overwrites a save.
- Library: offer to copy the saves of `Documents/GarlicTransfer` into the new
  library folder; existing files are never replaced and originals are kept.
- Windows portable exe (`…-win-x64-portable.exe`) beside the installer; the
  portable build is offered the portable update.
- Updates install themselves: the Windows installer, the portable exe and the
  Linux AppImage download the new version, check its SHA-256 (GitHub) or
  SHA-512 (`latest.yml`), install it and restart. macOS and `.deb` still open
  the release page. Releases publish the setup, the portable exe and
  `latest.yml` / `latest-linux.yml`.
- The activity log tells each transfer step in plain words (save list
  received, ready to download, saves sent, the PS5 closing Data Transfer) with
  one colour per kind of line.
- The app looks for the chosen PS5 again after each transfer and every 30
  seconds while idle: the sidebar says when it is off or restarting, and
  pairing works again as soon as it is back.
- Release notes end with the credits of the original authors.
- The portable exe shows a splash screen while it unpacks.
- Skins accept WebP mascots as well as PNG.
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
- CI also runs on pushes to `main` and adds a lint step. Release builds check
  the portable exe; release tags also build and test the iOS port and attach
  its unsigned IPA.
- Garlic Classic is the default skin; the first-launch import no longer copies
  the official app's skin.
- Saves go to `Documents/GarlicTransferEnhanced` instead of sharing
  `Documents/GarlicTransfer`.
- Activity log: each entry has a time, a level and a plain sentence for common
  errors; protocol lines only appear with "Show technical details"; an error
  opens the log. The status bar uses the same plain sentences.
- Confirmations (close Data Transfer, forget pairings, close decrypted files,
  Windows network profile, replace a file) open in the app's own dialog, in
  the skin's colours, instead of a grey Windows message box.
- Thin scrollbars that follow the skin; dialogs scroll inside their rounded
  frame.
- Faster start: the window no longer waits about a second for an animation
  frame of the hidden window, the PS4/PS5 title list (70,000 names) loads on
  first use, and only the language in use builds its translation table.
- Smaller packages: Chromium keeps only the interface languages, and the
  bundled mascots are 512 px WebP (about 50 KiB each instead of 1 MiB PNG).
- Sharp application icon; the Linux and macOS icons were a plain dark square.
- Repository layout: fork code in `electron/enhanced/`, tests split into
  `tests/node/`, `tests/python/` and `tests/powershell/`, Windows build files
  in `build/windows/`, skin examples in `examples/`, guides in `docs/`.
  `.gitattributes` fixes line endings (CRLF for Windows scripts) and marks
  binary and generated files; `.gitignore` covers personal data and local
  tools. Unused icons removed.
- The PowerShell tests run with a real PowerShell (Windows PowerShell on
  Windows, pwsh elsewhere) in CI on all three systems, instead of being skipped
  off Windows.
- **Remember PS5 pairing** applies at once, keeps the pairing made during the
  session when turned on, and **Forget saved pairings** removes all of them.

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
- An upload whose saves are sent no longer waits forever for a PS5 that
  closed Data Transfer: it ends after 45 seconds without a reconnection, and a
  new transfer closes it instead of failing with "another transfer is already
  running". The PS5 disconnecting at that point is no longer shown as an
  error.
- "GarlicTransfer" (host ID 020000000001), the console the app itself
  emulates during a transfer, no longer appears in the PS5 list.
- Texts that stayed in English are translated: pairing status, confirmations
  of the Library, errors from the main process. "Error invoking remote method
  …" wrappers are removed from messages.
- The **More** menus open toward the left near the window edge, and pages no
  longer scroll sideways.
- The Windows build checks that its bundled Python loads `cryptography`.
- A saved pairing the PS5 refuses (another PSN user, an old pairing) is set
  aside and the app pairs again, instead of failing with "download backend
  exited with status 1" on every launch; the backend's own message is shown.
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
`electron/renderer.js`, `electron/my_saves.js`, `electron/cmp_skin.js`,
`electron/paths.cjs`, `electron/upstream_import.cjs`,
`electron/save_editor.cjs`, `electron/skin_appearance.js`,
`electron/workspace_io.cjs` (lint comment), `electron/locales/zh-CN.js`,
`poc/dt_resign.py` (unused imports), `tests/updates.test.cjs` and
`tests/remote_oracle.test.cjs`.
