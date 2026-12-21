# Save editors

The **Save Editor** page of GarlicTransfer Enhanced (0.6.0 and later) edits decrypted saves of a few games. Each editor here is a rewrite, without its own window, of an open-source editor by **alfizari**, except Lies of P, which is our own. The page draws the interface, and these modules read and write the save.

| Game | Folder | Based on | License | Platforms |
| --- | --- | --- | --- | --- |
| Dark Souls: Remastered | `dark-souls/dark-souls-1` | [alfizari/Dark-Souls-Remastered-Save-Editor](https://github.com/alfizari/Dark-Souls-Remastered-Save-Editor) (9cacabc) | Apache-2.0 | PS4, PS5 (PS4 game) |
| Dark Souls II: Scholar of the First Sin | `dark-souls/dark-souls-2` | [alfizari/Dark-Souls-2-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-2-Save-Editor-PS4-PC) (4a80490) | MIT | PS4, PS5 (PS4 game) |
| Dark Souls III | `dark-souls/dark-souls-3` | [alfizari/Dark-Souls-3-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-3-Save-Editor-PS4-PC) (d818207) | MIT | PS4, PS5 (PS4 game) |
| Elden Ring | `elden-ring/elden-ring` | [alfizari/Elden-Ring-Save-Editor](https://github.com/alfizari/Elden-Ring-Save-Editor) (bbb03b8) | MIT | PS4, PS5 |
| Elden Ring Nightreign | `elden-ring/nightreign` | [alfizari/Elden-Ring-Nightreign-Save-Editor](https://github.com/alfizari/Elden-Ring-Nightreign-Save-Editor) (0d2ad14) | MIT | PS4, PS5 |
| Lies of P | `lies-of-p` | ours | GPL-3.0 | PS4, PS5 |

Each folder keeps the license of its editor (`LICENSE`), and its `core.py` says what changed. The item names in `data/` come from the same editors, with these additions:

- Dark Souls II: item, bonfire and table layouts of [DS2S-META](https://github.com/pseudostripy/DS2S-META) by Nordgaren and pseudostripy (MIT, `LICENSE-DS2S-META`);
- Dark Souls: Remastered: items and upgrade types of [DSR-Gadget](https://github.com/JKAnderson/DSR-Gadget) by JKAnderson (GPL-3.0).

**Lies of P** was written from the saves themselves (`gvas.py` reads any Unreal Engine 4 save with tagged properties). No code or data of [the other editor](https://github.com/xcier/Lies-of-P-Save-Editor) was used, since it has no license. The game only stores code names; `data/items.json` lists the ones found in real saves, so an item nobody met yet is missing.

## PS4 and PS5

The PS4 and PS5 versions of Elden Ring use the same `memory.dat`; only the start of the item table changed with a game update (0x10, then 0x20). Lies of P uses the same format under two file names. Dark Souls has PS4 versions only, also played on PS5. Nightreign was tested with a PS4 save; its PS5 version should be the same and still has to be checked.

## What the game data of a save allows

Dark Souls II keeps a copy of its game tables in the save (`userdata0021`: zlib, not encrypted). `params.py` edits the HP, stamina and equip load of each attribute level, the spell uses, the ring effects and the carry limit there. They apply to every character of the save, and only offline makes sense. Dark Souls III, Elden Ring and Nightreign encrypt theirs: not edited.

## What was fixed against the original editors

- **Dark Souls II**: stats, level, HP and item counts "did not apply in game". The original wrote values the game refuses (an attribute of 20000, a level that no longer matched the attributes), and it changed only `userdataNNNN`. This editor keeps every value in the game's range and sets the level from the attributes. It also writes the change to `backupNNNN` and to the copy of the attributes in the world file of the same character (`userdata00NN+10`).
- **Dark Souls: Remastered**: the slot header was assumed to be 0x14 bytes, which failed on saves where it is 0x10. Every offset is now relative to the slot marker.
- **Elden Ring**: the item list starts at 0x10 in older saves, not 0x20. The editor picks the right start and checks each character with `level = attributes - 79` before it changes anything.
- **Dark Souls: Remastered**: the item list was read up to its first empty slot, so a part of the inventory was missing.
- **Nightreign**: the size of a record depends on the game version (weapon 80 or 88, relic 72 or 80), and the editor picks the layout whose number of items is right.
- **All**: values outside the game's range are refused, not written. Each file is written in one step (temporary file, then rename). Before each change, the page copies the save files to `<app data>/save-editor/backups/<editor>/<time>/`.

## Running an editor by hand

```
python run.py list
python run.py inspect dark-souls-2 <decrypted save folder>
echo '{"character":"userdata0001","fields":{"Vigor":30}}' | python run.py apply dark-souls-2 <decrypted save folder>
python run.py catalog dark-souls-2
```

Each command prints `{"ok": true, "result": …}`, or `{"ok": false, "error": …}` with exit code 2 (a save the editor refuses) or 3 (an unexpected error).

The tests (`tests/python/test_save_editors.py`) build their saves from zeros: never commit a real save.
