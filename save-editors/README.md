# Save editors

The **Save Editor** page of GarlicTransfer Enhanced (0.6.0 and later) edits decrypted saves of a few games. Each editor here is a rewrite, without its own window, of an open-source editor by **alfizari**. The page draws the interface, and these modules read and write the save.

| Game | Folder | Based on | License | Platforms |
| --- | --- | --- | --- | --- |
| Dark Souls: Remastered | `dark-souls/dark-souls-1` | [alfizari/Dark-Souls-Remastered-Save-Editor](https://github.com/alfizari/Dark-Souls-Remastered-Save-Editor) (9cacabc) | Apache-2.0 | PS4, PS5 (PS4 game) |
| Dark Souls II: Scholar of the First Sin | `dark-souls/dark-souls-2` | [alfizari/Dark-Souls-2-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-2-Save-Editor-PS4-PC) (4a80490) | MIT | PS4, PS5 (PS4 game) |
| Dark Souls III | `dark-souls/dark-souls-3` | [alfizari/Dark-Souls-3-Save-Editor-PS4-PC](https://github.com/alfizari/Dark-Souls-3-Save-Editor-PS4-PC) (d818207) | MIT | PS4, PS5 (PS4 game) |
| Elden Ring | `elden-ring/elden-ring` | [alfizari/Elden-Ring-Save-Editor](https://github.com/alfizari/Elden-Ring-Save-Editor) (bbb03b8) | MIT | PS4, PS5 (PS4 game) |
| Elden Ring Nightreign | `elden-ring/nightreign` | [alfizari/Elden-Ring-Nightreign-Save-Editor](https://github.com/alfizari/Elden-Ring-Nightreign-Save-Editor) (0d2ad14) | MIT | PS4, PS5 (PS4 game) |

Each folder keeps the license of its editor (`LICENSE`), and its `core.py` says what changed. The item names in `data/` come from the same editors.

**Lies of P** is set aside: [its editor](https://github.com/xcier/Lies-of-P-Save-Editor) has no license, so its code cannot be reused.

## PS4 and PS5

Every editor reads the **PS4 version** of its game (title IDs `CUSA…` in `editors.json`), including when that version is played on a PS5. The PS5 versions of Elden Ring and Nightreign (`PPSA…`) keep their saves in another, compressed format: the page says so instead of opening them.

## What was fixed against the original editors

- **Dark Souls II**: stats, level, HP and item counts "did not apply in game". The original wrote values the game refuses (an attribute of 20000, a level that no longer matched the attributes), and it changed only `userdataNNNN`. This editor keeps every value in the game's range and sets the level from the attributes. It also writes the change to `backupNNNN` and to the copy of the attributes in the world file of the same character (`userdata00NN+10`).
- **Dark Souls: Remastered**: the slot header was assumed to be 0x14 bytes, which failed on saves where it is 0x10. Every offset is now relative to the slot marker.
- **Elden Ring**: on PS4 saves, the item list starts at 0x10, not 0x20. The editor now checks each character with `level = attributes - 79` before it changes anything.
- **Nightreign**: newer versions of the game use larger records (weapon 80, relic 72), and the editor picks the layout whose character name reads correctly.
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
