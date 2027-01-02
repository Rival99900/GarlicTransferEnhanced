# Save editors

The **Save Editor** page of GarlicTransfer Enhanced (0.6.0 and later) edits decrypted saves of a few games. Each editor here is a rewrite, without its own window, of an open-source editor: by **sekhnat** for Demon's Souls, by **alfizari** for Sekiro, Dark Souls, Elden Ring and Nightreign. Bloodborne comes from our Bloodborne Save Editor Enhanced, and Grand Theft Auto VI keeps the Python engine of Save Garage. Lies of P, Black Myth: Wukong, Phantom Blade Zero, the God of War games and the twelve Resident Evil games are our own. The page draws the interface, and the modules of `src-tauri/core/src/save_editors/` read and write the save.

| Game | Module | Based on | License | Platforms |
| --- | --- | --- | --- | --- |
| Grand Theft Auto VI | `gta6.rs`, `poc/gta6/` | [NotHGM/save-garage](https://github.com/NotHGM/save-garage), modified | GPL-3.0 with a NOTICE | PS5 |
| Grand Theft Auto V | `gta5/` | [nikankad/GtaVEditor](https://github.com/nikankad/GtaVEditor), rewritten in Rust | Apache-2.0 with a NOTICE | PS4, PS5 (not tried) |
| Need for Speed Rivals, Hot Pursuit Remastered | `need_for_speed/` | ours; the container of Rivals from [bucanero/save-decrypters](https://github.com/bucanero/save-decrypters) | GPL-3.0 | PS4, PS5 (PS4 game) |
| Demon's Souls (2020) | `des.rs` | [sekhnat/des-save-editor](https://github.com/sekhnat/des-save-editor) (eed4a52) | MIT | PS5 |
| Dark Souls: Remastered | `ds1.rs` | [alfizari/Dark-Souls-Remastered-Save-Editor](https://github.com/alfizari/Dark-Souls-Remastered-Save-Editor) (9cacabc) | Apache-2.0 | PS4, PS5 (PS4 game) |
| Dark Souls II: Scholar of the First Sin | `ds2.rs` | [alfizari/Dark-Souls-2-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-2-Save-Editor-PS4-PC) (4a80490) | MIT | PS4, PS5 (PS4 game) |
| Dark Souls III | `ds3.rs` | [alfizari/Dark-Souls-3-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-3-Save-Editor-PS4-PC) (d818207) | MIT | PS4, PS5 (PS4 game) |
| Bloodborne | `bloodborne/` | [Bloodborne Save Editor Enhanced](https://github.com/Rival99900/Bloodborne-save-editor-enhanced), built on [Noxde/Bloodborne-save-editor](https://github.com/Noxde/Bloodborne-save-editor) | GPL-3.0 | PS4, PS5 (PS4 game) |
| Sekiro: Shadows Die Twice | `sekiro.rs` | [alfizari/Sekiro-Save-Editor](https://github.com/alfizari/Sekiro-Save-Editor) | Apache-2.0 | PS4, PS5 (PS4 game) |
| Elden Ring | `er.rs` | [alfizari/Elden-Ring-Save-Editor](https://github.com/alfizari/Elden-Ring-Save-Editor) (bbb03b8) | MIT | PS4, PS5 |
| Elden Ring Nightreign | `nr.rs` | [alfizari/Elden-Ring-Nightreign-Save-Editor](https://github.com/alfizari/Elden-Ring-Nightreign-Save-Editor) (0d2ad14) | MIT | PS4, PS5 |
| Lies of P | `lop.rs`, `gvas.rs` | ours | GPL-3.0 | PS4, PS5 |
| Black Myth: Wukong | `wukong.rs`, `proto.rs` | ours, from the format of [ltkien0105](https://github.com/ltkien0105/black-myth-wukong-save-editor) (a24bb6a) | GPL-3.0 (format and names: MIT) | PS5 |
| Phantom Blade Zero | `phantom_blade.rs`, `pbzs.rs` | ours, from the format of [SaveSmith](https://github.com/gundamff/SaveSmith) (25bcc23) and [PBZ-Editor](https://github.com/qry6868/PBZ-Editor) (a65a91d) | GPL-3.0 (format and names: MIT) | PS5 |
| God of War (2018), God of War III Remastered | `god_of_war/` | ours | GPL-3.0 | PS4, PS5 (PS4 game) |
| God of War Ragnarök and Valhalla | `god_of_war/ragnarok.rs` | ours | GPL-3.0 | PS4, PS5 |
| Resident Evil 0 and HD Remaster, Code: Veronica X, Resident Evil 4 (2005, Separate Ways), 5 and 6 | `resident_evil_classics/` | ours | GPL-3.0 | PS4 (also played on a PS5) |
| Resident Evil 2, 3, 4 (Separate Ways), 7 (Not a Hero, End of Zoe), Village (The Mercenaries, Shadows of Rose) | `resident_evil/` | ours | GPL-3.0 | PS4, PS5 |
| Resident Evil Requiem | `resident_evil/requiem.rs` | ours | GPL-3.0 | PS5 |

Each folder here keeps the license of its editor (`LICENSE`), and the top of its module says what changed. The item names come from the same editors, with these additions:

- Dark Souls II: items and bonfires of [DS2S-META](https://github.com/pseudostripy/DS2S-META) by Nordgaren and pseudostripy (MIT, `LICENSE-DS2S-META`);
- Demon's Souls: the learned spells and the quantity of the storage box come from [alfizari's editor](https://github.com/alfizari/Demons-Souls-Remake-Save-Editor-PS5) (e986d15, Apache-2.0, `LICENSE-alfizari`);
- Dark Souls: Remastered: items and upgrade types of [DSR-Gadget](https://github.com/JKAnderson/DSR-Gadget) by JKAnderson (GPL-3.0).

**Lies of P** was written from the saves themselves (`gvas.rs` reads any Unreal Engine 4 save with tagged properties). No code or data of [the other editor](https://github.com/xcier/Lies-of-P-Save-Editor) was used, since it has no license. The game only stores code names; `items.json` lists the ones found in real saves, so an item nobody met yet is missing.

## Grand Theft Auto VI

Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage)

This is a modified version of Save Garage, not the official one: NotHGM does not make, check or support it. The original has more, and [its page](https://savegarage.dev/support) says how to support it. Its license (GPL-3.0) and its NOTICE are in `poc/gta6/`.

`poc/gta6/engine/` holds the Python modules of the engine that read and write a save. What changed (December 2026):

- no window, server, network access, artwork or 3D model of Save Garage: only the modules an edit needs;
- `charlookscachex.py` keeps the looks our list offers, `npcwearcache.py` is empty, and `charlookscache.py` is compressed another way, to make the app lighter;
- the packages carry these files without their comments (`build/python/slim_engine.py`), with the license line of each one;
- `container.py`, `editor.py`, `completion.py`, `shared.py` and `__main__.py`, next to the engine, are ours: they open the files, and turn what the engine reads into the page of this app;
- the garage draws the cars with shapes of our own (`src/enhanced/save_editor_cars.ts`), one for each kind of vehicle. They are not the cars of the game.

A save decrypted by GarlicSaves (`JSAV`) opens directly. A save that still has the encryption of the game (`ASAV`) needs the key file the player already has; the app neither holds nor downloads these keys.

Where a save keeps the color of a car is not known. The finish, the parts, the plate, the drive and the protection are. Among the looks, only four were reported to work by players. The others come from the data of the game.

## God of War

- **2018**: one `memory.dat` holds every slot. A rune keeps its stats in the save, as numbers, so each one can be edited. Items are lines of a fixed list: a new one takes the place of a line the game no longer uses (tutorials, tips).
- **Ragnarök and Valhalla**: one file for each slot. The bags of Kratos have no free line, so new items arrive in the blacksmith's chest. The stats of an enchantment are not in the save.
- **III Remastered**: orbs, bars, weapons, Godly Possessions.

Where the knowledge comes from: [god-of-war/README.md](god-of-war/README.md).

## Sekiro and Bloodborne

See [sekiro/README.md](sekiro/README.md) and [bloodborne/README.md](bloodborne/README.md).

## Black Myth: Wukong

The save (`ue4savegame.dpx.sav`) is a Protocol Buffers message: a header with a checksum, and the archive, mixed with a fixed key of eight bytes. `proto.rs` reads it without losing anything: a field nobody knows is written back as it was.

Where the knowledge comes from:

- the format, the limits of the game, the levels, the relics, the spirits and most names: [black-myth-wukong-save-editor](https://github.com/ltkien0105/black-myth-wukong-save-editor) by ltkien0105 (MIT, `wukong/LICENSE`);
- the kind of some items: [wukong-save-editor](https://github.com/CH4M0D/wukong-save-editor) by CH4M0D (GPL-3.0);
- the carry limit and the place of each piece of gear were compared with tables of the game published in heishenhua_jiebao by STDquantum, which has no license: none of its code is used.

**A save that crashes the game.** The editor compares the values with what the game itself can reach, and names the ones that are out of it: a level above 342, a negative total of experience, thousands of pills where the game counts a few, stacks above what can be carried, the same piece of gear twice, a weapon left by the developers (19998). *Repair the save* brings them back to the limits of the game and removes that weapon. It was written for a real save that crashes when chapter 6 begins. These values are the likely cause: the repaired save still has to be tried in the game. Each kind of pill has its limit in `world.json` (from 1 to 36): with hundreds of them, the game computes stats of -2147483648, and Wukong deals no damage. The first versions of the editor did it with "God mode", now replaced by "Highest stats".

A few items and spirits (8095 to 8099) are in no table. They are left alone.

## Phantom Blade Zero

One file holds every slot of the player, each one a JSON text sealed with AES-256-GCM, plain or packed with Oodle. The key is the one of the game, published by SaveSmith. The slots are unpacked with [oozextract](https://crates.io/crates/oozextract) (MIT); the slots that change are written back without compression, in blocks the same format allows, and the others are copied as they were.

Where the knowledge comes from:

- the container and what each value is for: [SaveSmith](https://github.com/gundamff/SaveSmith) by gundamff (MIT, `phantom-blade-zero/LICENSE`) and [PBZ-Editor](https://github.com/qry6868/PBZ-Editor) by qry6868 (MIT, `phantom-blade-zero/LICENSE-PBZ-Editor`);
- the English names the game gives to the goods and to the bells were compared with pbz-companion by dysasm, which has no license: none of its code is used;
- eleven objects have no English name in any table: we translated the Chinese one.

## Resident Evil

The games of the RE Engine share one format (`resident_evil/engine.rs`): a `DSSS` header, then trees of classes and fields, each known by the murmur3 hash of its name. Resident Evil 2, 3, 4, 7 and Village encrypt it with Blowfish, Requiem with AES blocks whose keys are kept under ElGamal. The encryption is the one of the game itself, inside the save: the save must first be decrypted from the console, as for every editor here. A save is read again after each edit and compared before it is written.

A slot is one file (`data001Slot.bin`), and a PS5 export often has one folder for each slot: open the folder above them. `data00-1.bin` holds the records, the bonuses and the points.

Where the knowledge comes from:

- the container and its encryption: [ree-save-editor](https://github.com/kvasszn/ree-save-editor) by kvasszn (GPL-3.0) and the Apollo patches by [bucanero](https://github.com/bucanero) (GPL-3.0);
- Resident Evil 4: upgrades, sizes and items of [RE4-Remake-Save-Editor](https://github.com/distrix11/RE4-Remake-Save-Editor) by distrix11 with the list of kTeo (MIT), and the tactical rounds of [RE4R-SaveForge](https://github.com/pptt0778-boop/RE4R-SaveForge) (MIT);
- Resident Evil 7: item names of [BioRand](https://github.com/biorand) by Ted John (MIT), lists of [save-editor-resident-evil-7](https://github.com/unknownv2/save-editor-resident-evil-7) by unknownv2 (GPL-3.0);
- Village: item names of [MultiPresence](https://github.com/Dekirai/MultiPresence) by Dekirai (MIT);
- Resident Evil 2, 3 and Requiem: item codes compared with [RE-Editor](https://github.com/Synthlight/RE-Editor) by Synthlight. No code of it is used.

Some names are not in the save: the challenges, the bonuses and a few items are shown with their number.

**Infinite ammo** puts 999,999,999 rounds in the magazine, so the weapon is never loaded again. **God mode** puts the health at the highest value the save can hold; the game may bring it back to its maximum when you heal. In Village, a weapon or a stack only fits when the case has room, and the case has a known size once one Extra Baggage is bought. In Requiem, new items go in Grace's item box, since Leon has none.

These editors were checked on real PS4 and PS5 saves, by editing copies and reading them again. In the games themselves, the changes still have to be tested.

### Resident Evil 0, HD Remaster, Code: Veronica X, 4 (2005), 5 and 6

These games are older than the RE Engine (`resident_evil_classics/`): one PS4 file, not encrypted by the game, whose numbers never move. The sources, the places and what is left out are in [resident-evil-classics](resident-evil-classics/README.md).

## Quick changes and trophies

`presets.rs` (and each Resident Evil module) prepares buttons that fill many values at once: every ring for *Master of Rings*, the legendary armaments, a run of two hours... They only fill the form, and nothing is written before Save. An editor cannot give a trophy: the game gives it when it checks its condition, and trophies earned too fast can be seen on a PSN profile.

## Pictures of the items

Three sets, all in `src/enhanced/items/`:

- Resident Evil: the 3D pictures of distrix11 (MIT), original models made for Resident Evil 4;
- Bloodborne: the pictures of Bloodborne Save Editor Enhanced (`bloodborne/`);
- every other game, and what distrix11 did not draw: our own 3D pictures (`m_*.webp`, GPL-3.0 like the app). Each one is a small model described in `tools/item-pictures/models.cpp` and drawn by our own renderer (`python3 tools/item-pictures/make.py`). They show what an object is: a katana, a gourd, a ring with a red stone. They are not the pictures of the games, which belong to their publishers, and one picture can stand for several objects. The cars and the photo are drawn by `tools/item-pictures/drawings.py`. `src/enhanced/save_editor_models.ts` picks the picture from the name.

Anyone can add their own ("Add pictures…" on the page of a game): images named after the items are made smaller, converted to WebP and kept in `<app data>/save-editor/pictures/<editor>/`.

## Storage

Every game with a storage (Demon's Souls, Dark Souls I, II and III, Bloodborne, Sekiro, Elden Ring, Lies of P) can move items from the inventory to it and back, add items straight to it, and replace an item with another one of the same kind. Nightreign has no storage; its relics can be replaced.

| Game | Where the storage is | Most in one stack |
| --- | --- | --- |
| Demon's Souls | `EQUIPMENT_STORAGEBOX##_*`, 2048 slots | 1023 (999 in the inventory) |
| Dark Souls: Remastered | the Bottomless Box, 0xE28D after the slot marker, 2048 slots of 32 bytes | 99 |
| Dark Souls II | the same list as the inventory: byte 5 of the slot is 1 | 99 |
| Dark Souls III | a second list after the inventory, 1920 slots | 600 |
| Elden Ring | a second list after the inventory, 1920 slots | 600 |
| Lies of P | `LockerItems`, next to `PlayerItems` | no limit in the save |

What does not fit in a stack stays where it was, and the answer says so. A worn item, or one in the quick slots, is not moved or removed: the game would keep pointing at it. It can be replaced, and the new item is then worn (not in Dark Souls II, which names its worn items another way).

These positions were found by comparing real saves. Moving everything to the storage and back gives the same items again in each game. In the games themselves, the storage still has to be tested.

## PS4 and PS5

The PS4 and PS5 versions of Elden Ring use the same `memory.dat`; only the start of the item table changed with a game update (0x10, then 0x20). Lies of P uses the same format under two file names. Dark Souls has PS4 versions only, also played on PS5. Demon's Souls (2020) exists on PS5 only: its save is one `USR-DATA` file, in the folder `SAVEDATA0PlayerProfile0`. Nightreign was tested with a PS4 save; its PS5 version should be the same and still has to be checked.

## Files that go together

Only Dark Souls II writes several files: the character (`userdata0001`) and its world with the bonfires (`userdata0011`). They have to go back to the console together, so the page lists them after each change. It also warns when the character and its world were not saved in the same area: one of them comes from another export, the bonfires shown are old, and putting that file back would undo progress.

## What a save cannot change

Dark Souls II keeps a copy of its game tables in the save (`userdata0021`: a zlib stream with a BND4 archive, not encrypted, no checksum). They hold the HP, stamina, equip load and defenses of each attribute level, the uses of the spells, the ring effects and the carry limit. The game does not use that copy: with changed tables, their version left at `02000200` or raised to `02000300`, the character came back from the console with its usual 2505 HP and the usual spell uses after a rest. So the editor leaves the file alone.

Dark Souls III, Elden Ring and Nightreign encrypt theirs: not edited. In every game, HP, FP and stamina follow the attributes and can be computed again.

Dark Souls II cuts a stack that is too big in stacks of 99 the next time it saves: one stack of 999,999,999 shards came back as hundreds of them, and the inventory was full. "Join the stacks", on the Items tab, puts them together again. Keep the quantity at 99 to avoid it.

## What was fixed against the original editors

- **Dark Souls II**: stats, level, HP and item counts "did not apply in game". The original wrote values the game refuses (an attribute of 20000, a level that no longer matched the attributes), and it changed only `userdataNNNN`. This editor keeps every value in the game's range and sets the level from the attributes. It also writes the change to `backupNNNN` and to the copy of the attributes in the world file of the same character (`userdata00NN+10`).
- **Dark Souls: Remastered**: the slot header was assumed to be 0x14 bytes, which failed on saves where it is 0x10. Every offset is now relative to the slot marker.
- **Elden Ring**: the item list starts at 0x10 in older saves, not 0x20. The editor picks the right start and checks each character with `level = attributes - 79` before it changes anything.
- **Dark Souls: Remastered**: the item list was read up to its first empty slot, so a part of the inventory was missing.
- **Nightreign**: the size of a record depends on the game version (weapon 80 or 88, relic 72 or 80), and the editor picks the layout whose number of items is right.
- **All**: numbers and quantities go up to 999999999. A value the save keeps on two bytes stops at the highest one it can hold, and the answer says so. Attributes stay between 1 and 99, because the game refuses more. Each file is written in one step (temporary file, then rename). Before each change, the page copies the save files to `<app data>/save-editor/backups/<editor>/<time>/`.

## The Witcher 3, Devil May Cry and GTA: The Trilogy (0.6.4)

- **The Witcher 3** (`Manual.….sav`, `AutoSave.0.sav`): every edition, on PS4, PS5 and PC, writes the same save, with or without the expansions. `witcher/engine` reads it (from another-life-w3, MIT or Apache-2.0). `items.json` holds item names met in real saves only: a name the game does not know would be an empty line in the bag. The level stops at the last line of the level table of the save itself.
- **Devil May Cry HD Collection** (`FILENAME.DAT`): the three games use the same name, and the size of the file says which one it is (24,420, 10,504 and 18,992 bytes). The first game keeps the sum of its bytes, the second has no checksum, the third has one for each summary, each slot and the header, in an order that matters.
- **GTA: The Trilogy** (`ue4savegame.ps4.sav`, `GTA3sf1.sav`, `GTAVCsf1.sav`, `GTASAsf1.sav`): an MD5 of the file, inverted in GTA III. The script variables are found by their names, which the game keeps in the save. The missions of the story are counted and never changed: a mission skipped that way can leave the story without its next call.
- **DmC Definitive Edition** opens since 0.7.4, Devil May Cry 5 since 0.7.3.

## GTA V, Need for Speed, Devil May Cry 4 and the cheats of The Witcher 3 (0.6.5)

- **Grand Theft Auto V** (`SGTA50000` to `SGTA50015`): a header (0x114 bytes on PS4, 0x108 elsewhere), then a PSO document, encrypted with AES-256-ECB or not. `gta5/pso.rs` reads any PSO document from its own structures (`PSCH`), so a field is found by its name and never by a fixed place. The two checksums (title and body) are written again. On PS4 the list of the statistics is not sorted: it is found by one known name, then read as a whole. The weapons do not have the same places on PS4 and PC: the editor takes the layout that agrees with the weapons of the three characters. A vehicle part is checked against the list of its model before it is written. The vehicles, parts, clothes, missions and names come from GtaVEditor; the chameleon paints were added. No picture and no map of Rockstar is used.
- **Need for Speed Rivals** (`DATA`): Blowfish and a CRC-32 around a JSON text, changed in place so that everything else keeps its bytes. **Hot Pursuit Remastered** (`MUD64.8.NFS11Save`): a small database in the clear. Its last 16 bytes may be a signature, and the page says so. **Payback**, **Heat** and **Unbound** encrypt their saves a second time with a key that nobody has published: status `locked`.
- **Devil May Cry 4 Special Edition** (`DevilMayCry4.DAT`): the places of the values from [DDMK](https://github.com/serpentiem/ddmk) by serpentiem (zlib), checked on real saves.
- **The Witcher 3, cheats**: the game keeps its own cheats in the save. God mode is one bit of the immortality of Geralt; stamina, horse, bombs, bolts, critical hits and adrenaline are facts of the quest system (`debug_fact_...`). Unticking one removes it.

## Assassin's Creed, Wuchang and 7 Days to Die (0.7.0)

- **Assassin's Creed** (`anvil/`): every game keeps blocks packed with LZO2A (PS4) or Kraken
  (PS5), or stored as they are, a checksum for each block, then a tree of objects where a value is
  found by the hash of its name. The files `<game>.br` hold the numbers of a complete game
  (no name, no account), `<game>.json` the names of the items when they are known.
- **Wuchang: Fallen Feathers** (`maingameN.sav`): ten bytes of date, zlib chunks of Unreal
  Engine, the date again. Inside is one JSON text, changed in place.
- **Hogwarts Legacy** (`ue4savegame.ps4.sav`, `ue4savegame.ps5.sav`): an Unreal Engine save whose
  `RawDatabaseImage` is a SQLite database packed with Kraken. `world.json` holds the Floo Flames
  and their places, the spells, talents, traits, pages and items.
- **7 Days to Die: Console Edition** (PS5): `Player/*.ttp` (version 62), `itemmappings.nim`,
  `main.ttw`, `gameOptions.sdf`. `items.json` holds the name of each item in the game, its stack,
  quality, places for mods and rounds; `world.json` the attributes, perks, books and effects.
- **7 Days to Die** (PS4): `primary.ttp` (version 35), `main.ttw`, `gameOptions.sdf`,
  `saveDataInfo.bin` (the size of every file, written again) and `achievements.bin`.
- **Assassin's Creed Chronicles**: encrypted in blocks of 16 bytes with a key that nobody has
  published. Status `locked`.

## Kingdom Come, Palworld, Dragon Ball and the others (0.7.1)

- **Kingdom Come: Deliverance I and II** (`*.whs`): an optional description, blocks of 32 KB packed
  with zlib, and an end that has an MD5 on PC and none on PS5. Inside is a tree of numbered nodes.
  The format of the second game comes from [Savesmith](https://github.com/Juanen47/savesmith)
  (GPL-3.0) and the MD5 from [Mizkii](https://github.com/Mizkii/KCD_2_SaveGAme_Editor) (MIT); the bag
  of the first game was found here. `kingdom-come-2.json` and `kingdom-come-1.json` hold the names
  listed by [kcd2-cheat](https://github.com/pryans/kcd2-cheat): the first game has no list of its own,
  so only the items the two games share have a name.
- **Palworld** (`<world>.Level`, `<world>-<player>`, `.WorldOption`, `.LocalData`): Unreal Engine 5
  saves packed with Oodle or zlib. The app writes zlib, as the game does for its settings. The names
  come from the tables of [PalStudio](https://github.com/oMaN-Rod/palworld-save-pal), what the lists
  of bytes hold from [palworld-save-tools](https://github.com/cheahjs/palworld-save-tools) (MIT).
- **Monster Hunter Rise** and **Onimusha 2** (`data001Slot.bin`): RE Engine saves.
- **Dragon Ball Xenoverse 1 and 2** (`SDATA000.DAT`): places of [XV2-Tools](https://github.com/LazyBone152/XV2-Tools)
  (MIT), eight bytes earlier on a console. **FighterZ** (`SYSTEM.DAT`): the parties of the story.
- **Dragon Ball Z: Kakarot**: an Unreal Engine save encrypted by the game. The key is read in the PC
  program of the player and kept in `save-editor/kakarot.key`; it is not in this repository.
- **Immortals Fenyx Rising** (`ManualSaveNN.sav`): the engine of Assassin's Creed.
- **PixelJunk Monsters 2** (`memory.dat`): .NET binary format, gzip, base64.
- **Sparking! ZERO**, **The Breakers**, **Gekishin Squadra**: status `locked`. The first one is encrypted
  with an unknown key, the two others keep the progress on their servers.

## Marvel's Spider-Man, Silent Hill and the others (0.7.2)

- **Marvel's Spider-Man** (`i20-s.save`, `i31-s.save`, `game.save`): the 1TAD container described by
  [Overstrike](https://github.com/Tkachov/Overstrike) (GPL-3.0), with trees of named values. The saves
  only hold the hashes of the names: `spider-man.json` has the ones we found again (suits, skills, colors).
- **Silent Hill 2** (`SaveGameData_N.sav`, `PersistentData.sav`): Unreal Engine 5 parts between native
  ones, packed with zlib. **Silent Hill f** (`SaveSlot1.sav`, `SaveSlotSystem.sav`): Unreal Engine 5.4,
  whose tags `gvas.rs` now reads. A value of an unknown kind stays as it is, byte for byte.
- **Forza Horizon 5** (`profiledata`): a SQLite database in an encrypted container, from
  [Forza-Crypto-Tool](https://github.com/DVS-code/Forza-Crypto-Tool) (GPL-3.0). The names of the cars are
  the list of [bluemanos](https://github.com/bluemanos/forza-motorsport-car-track-ordinal) (MIT).
- **Solo Leveling: ARISE OVERDRIVE** (`LocalSave_….db`): a SQLCipher 4 database, whose password is made
  from the SteamID with Rijndael-256. Tables and names of
  [Solark](https://github.com/GlitchedAdi/Solo-Leveling-Arise-Editor) (GPL-3.0). What is sold is not offered.
- **Dynasty Warriors 9 Empires** (`SLOT0000.dat`): a stream made by a linear generator and a sum, both found
  here in real saves.
- **Sword Art Online: Fractured Daydream**: status `locked`. The file is encrypted, and the items are kept
  by the servers.
- **Palworld**: `palworld/pals.rs` and `palworld/storage.rs` read and write one Pal or one chest at a time.
  `palworld-pals.json` holds the species, skills and passives of
  [PalStudio](https://github.com/oMaN-Rod/palworld-save-pal) (GPL-3.0).

## Clair Obscur, Ghost of, Dying Light and the others (0.7.3)

- **Clair Obscur: Expedition 33** (`ue4savegame.dpx.sav`, `EXPEDITION_0.sav`): an Unreal Engine 5.4 save.
  What it holds comes from [universal-save-editor](https://github.com/Lucasifium/universal-save-editor) and
  [CO-E33_Save_editor](https://github.com/Infarctus/CO-E33_Save_editor) (GPL-3.0), the skills from
  [E33-Randomizer](https://github.com/IhorChornyi314/E33-Randomizer) (MIT).
- **Ghost of Tsushima** (`dis.dat`, `memory.dat`) and **Ghost of Yōtei** (`memory.dat`): a header, then lists of
  names and values. The checksum of Tsushima comes from
  [ghostoftsushima-save-converter](https://github.com/KOVRlN/ghostoftsushima-save-converter) (MIT); Yōtei was read here.
- **Dying Light** (`save_coop_N.sav`), **Dying Light 2** (`save_main_N.sav`), **The Beast** (`save_ft_N.sav`): compressed
  on PC, not on the consoles. Names of [DyingLight-Save-Editors](https://github.com/Skeltx/DyingLight-Save-Editors)
  and [DL2_Save_Editor](https://github.com/Marcel-TO/DL2_Save_Editor) (MIT).
- **Marvel's Midnight Suns** (`ue4savegame.dpx.sav`): Unreal Engine 4 parts packed with Oodle, and the history of
  every object packed with zlib. How heroes and resources are kept comes from
  [save-game-editor-for-marvel-midnight-suns](https://github.com/k0pernikus/save-game-editor-for-marvel-midnight-suns) (MIT).
- **Satisfactory** (`ue4savegame.dpx.sav`): the format of
  [satisfactory-file-parser](https://github.com/etothepii4/satisfactory-file-parser) (MIT) and
  [sat_sav_parse](https://github.com/GreyHak/sat_sav_parse) (GPL-3.0). The developers ask editors to leave the checksum
  of the header as it is, so that the game knows the world was changed: this one does.
- **Captain Tsubasa II** (`ue4savegame.dpx.sav`): each thing of the shop is a name with 0 or 1, read in a real save.
  **Rise of New Champions** (`savedata`): numbers without a name. Status `locked`, reason `numbers`.
- **Devil May Cry 5** (`data000.bin`): the RE Engine reader, with one key for the PS4 and one for the PS5, both found by
  Rival99900 in his own copy. Names of [RE_RSZ](https://github.com/alphazolam/RE_RSZ) (MIT).
- `tips.json`: the Tips tab, written for this app.

## Crimson Desert, Kingdom Hearts III, Rise of the Ronin and the others (0.7.4)

- **Crimson Desert** (`save.save`): ChaCha20, HMAC-SHA256 and LZ4, then objects that describe their own fields
  ([geonuz](https://github.com/geonuz/crimson-desert-save-editor) and [AgentKush](https://github.com/AgentKush/cd-save-editor), MIT).
- **Kingdom Hearts III** (`slot0.bin`): in clear, with a CRC-32 ([kh3-save-editor](https://github.com/thirteenth-order/kh3-save-editor), GPL-3.0).
- **Dragon Quest III** (`ue4savegame.dpx.sav`): a list of bytes with a SHA-1, swapped with a table.
- **Star Wars: Galactic Racer**: `DataHash` is the MD5 of the lists of bytes of the save.
- **Aliens: Fireteam Elite 1 and 2**: JSON mixed with 0x42, except its last byte ([AFE2SaveEditor](https://github.com/gurudennis/AFE2SaveEditor), MIT).
- **Detroit** (`.qdsav`): a size and a zlib stream. Nothing moves, a value is written over the old one.
- **Rise of the Ronin** (`APP.BIN`): two games of 0x827018 bytes after a header of 0x18. Gear: 2,320 records of 208 bytes from
  0x96700 (number, grade, quantity, order, own number, seven effects every 20 bytes as strength + number, their count, their list,
  the place it is worn at). Things: 5,500 records of 200 bytes after them. Gold at 0x962D8.
- **DmC Definitive Edition**, **Assassin's Creed Chronicles**, **Dragon Ball: Sparking! ZERO**: found by Rival99900 in his own copies.
- **Resident Evil Requiem, parts of the weapons**: a part is an item of the inventory with `_IsDynamicInternalPanel`, and a line of
  `_PanelAttachments`: the item, the weapon, the socket (A sight, B grip, C bolt, E muzzle, G magazine, H jacket, I stock, K magazine
  catch, N charm) and the level, 1 to 3.
- **GTA trilogy, what is left to find**: the pickups of the save. GTA III: 28 bytes, type 5. Vice City: 52 bytes, type 6.
  San Andreas: 32 bytes, models 953, 954 and 1253, type not 0.
- **WWE 2K26** (locked, `seal`): a file is a header of 16 bytes and a Kraken block that holds `SBOS`, a table of (hash, type, value).
  `contents_file_a.bin` and `_b` list the files, with a CRC-32C of everything after its eighth byte; each line has the letter
  of the file in use, its size, a 64-bit hash of its content and the kind of its table. That hash is the missing piece.

## Running an editor by hand

```
cargo run -p gte-core -- editors
cargo run -p gte-core -- inspect dark-souls-2 <decrypted save folder>
echo '{"character":"userdata0001","fields":{"Vigor":30}}' | cargo run -p gte-core -- apply dark-souls-2 <decrypted save folder>
cargo run -p gte-core -- catalog dark-souls-2
```

Each command prints `{"ok": true, "result": …}`, or `{"ok": false, "error": …}` with exit code 2.

The tests (`tests/python/test_save_editors.py`) build their saves from zeros: never commit a real save.
