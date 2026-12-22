# Save editors

The **Save Editor** page of GarlicTransfer Enhanced (0.6.0 and later) edits decrypted saves of a few games. Each editor here is a rewrite, without its own window, of an open-source editor by **alfizari**, except Lies of P, which is our own. The page draws the interface, and the modules of `src-tauri/core/src/save_editors/` read and write the save.

| Game | Module | Based on | License | Platforms |
| --- | --- | --- | --- | --- |
| Dark Souls: Remastered | `ds1.rs` | [alfizari/Dark-Souls-Remastered-Save-Editor](https://github.com/alfizari/Dark-Souls-Remastered-Save-Editor) (9cacabc) | Apache-2.0 | PS4, PS5 (PS4 game) |
| Dark Souls II: Scholar of the First Sin | `ds2.rs` | [alfizari/Dark-Souls-2-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-2-Save-Editor-PS4-PC) (4a80490) | MIT | PS4, PS5 (PS4 game) |
| Dark Souls III | `ds3.rs` | [alfizari/Dark-Souls-3-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-3-Save-Editor-PS4-PC) (d818207) | MIT | PS4, PS5 (PS4 game) |
| Elden Ring | `er.rs` | [alfizari/Elden-Ring-Save-Editor](https://github.com/alfizari/Elden-Ring-Save-Editor) (bbb03b8) | MIT | PS4, PS5 |
| Elden Ring Nightreign | `nr.rs` | [alfizari/Elden-Ring-Nightreign-Save-Editor](https://github.com/alfizari/Elden-Ring-Nightreign-Save-Editor) (0d2ad14) | MIT | PS4, PS5 |
| Lies of P | `lop.rs`, `gvas.rs` | ours | GPL-3.0 | PS4, PS5 |

Each folder here keeps the license of its editor (`LICENSE`), and the top of its module says what changed. The item names come from the same editors, with these additions:

- Dark Souls II: items and bonfires of [DS2S-META](https://github.com/pseudostripy/DS2S-META) by Nordgaren and pseudostripy (MIT, `LICENSE-DS2S-META`);
- Dark Souls: Remastered: items and upgrade types of [DSR-Gadget](https://github.com/JKAnderson/DSR-Gadget) by JKAnderson (GPL-3.0).

**Lies of P** was written from the saves themselves (`gvas.rs` reads any Unreal Engine 4 save with tagged properties). No code or data of [the other editor](https://github.com/xcier/Lies-of-P-Save-Editor) was used, since it has no license. The game only stores code names; `items.json` lists the ones found in real saves, so an item nobody met yet is missing.

## PS4 and PS5

The PS4 and PS5 versions of Elden Ring use the same `memory.dat`; only the start of the item table changed with a game update (0x10, then 0x20). Lies of P uses the same format under two file names. Dark Souls has PS4 versions only, also played on PS5. Nightreign was tested with a PS4 save; its PS5 version should be the same and still has to be checked.

## Files that go together

Only Dark Souls II writes several files: the character (`userdata0001`) and its world with the bonfires (`userdata0011`). They have to go back to the console together, so the page lists them after each change. It also warns when the character and its world were not saved in the same area: one of them comes from another export, the bonfires shown are old, and putting that file back would undo progress.

## What a save cannot change

Dark Souls II keeps a copy of its game tables in the save (`userdata0021`: a zlib stream with a BND4 archive, not encrypted, no checksum). They hold the HP, stamina, equip load and defenses of each attribute level, the uses of the spells, the ring effects and the carry limit. The game does not use that copy: with changed tables, their version left at `02000200` or raised to `02000300`, the character came back from the console with its usual 2505 HP and the usual spell uses after a rest. So the editor leaves the file alone.

Dark Souls III, Elden Ring and Nightreign encrypt theirs: not edited. In every game, HP, FP and stamina follow the attributes and can be computed again.

## What was fixed against the original editors

- **Dark Souls II**: stats, level, HP and item counts "did not apply in game". The original wrote values the game refuses (an attribute of 20000, a level that no longer matched the attributes), and it changed only `userdataNNNN`. This editor keeps every value in the game's range and sets the level from the attributes. It also writes the change to `backupNNNN` and to the copy of the attributes in the world file of the same character (`userdata00NN+10`).
- **Dark Souls: Remastered**: the slot header was assumed to be 0x14 bytes, which failed on saves where it is 0x10. Every offset is now relative to the slot marker.
- **Elden Ring**: the item list starts at 0x10 in older saves, not 0x20. The editor picks the right start and checks each character with `level = attributes - 79` before it changes anything.
- **Dark Souls: Remastered**: the item list was read up to its first empty slot, so a part of the inventory was missing.
- **Nightreign**: the size of a record depends on the game version (weapon 80 or 88, relic 72 or 80), and the editor picks the layout whose number of items is right.
- **All**: numbers and quantities go up to 999999999. A value the save keeps on two bytes stops at the highest one it can hold, and the answer says so. Attributes stay between 1 and 99, because the game refuses more. Each file is written in one step (temporary file, then rename). Before each change, the page copies the save files to `<app data>/save-editor/backups/<editor>/<time>/`.

## Running an editor by hand

```
cargo run -p gte-core -- editors
cargo run -p gte-core -- inspect dark-souls-2 <decrypted save folder>
echo '{"character":"userdata0001","fields":{"Vigor":30}}' | cargo run -p gte-core -- apply dark-souls-2 <decrypted save folder>
cargo run -p gte-core -- catalog dark-souls-2
```

Each command prints `{"ok": true, "result": …}`, or `{"ok": false, "error": …}` with exit code 2.

The tests (`tests/python/test_save_editors.py`) build their saves from zeros: never commit a real save.
