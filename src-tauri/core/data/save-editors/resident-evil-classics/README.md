# Resident Evil 0, HD Remaster, Code: Veronica X, 4 (2005), 5 and 6

The tables of these six editors. The code is in `src/save_editors/resident_evil_classics/`, one module for each game, under the license of the app (GPL-3.0).

| Game | File of the save | Module | Table | Title IDs checked |
| --- | --- | --- | --- | --- |
| Resident Evil 0 HD Remaster | `DATA0.DAT` (folder `BH0HD0000`), 20 slots | `zero.rs` | `re0.json` | CUSA01067 |
| Resident Evil HD Remaster | `SYSTEM.DAT` (folder `SAVEDATA0000`), 8 slots | `hd.rs` | `hd.json` | CUSA01067 |
| Resident Evil Code: Veronica X | `VMC0.card`, 15 saves and the bonuses | `veronica.rs`, `ps2_card.rs` | `veronica.json` | CUSA07104 |
| Resident Evil 4 (2005) and Separate Ways | `savegame00.sav`, 20 slots | `four.rs` | `re4.json` | CUSA04704 |
| Resident Evil 5 | `savedata.bin`, one profile | `five.rs` | `re5.json` | CUSA04437 |
| Resident Evil 6 | `savedata.bin`, one profile and 8 characters | `six.rs` | `re6.json` | CUSA03856 |

The two games of the Origins Collection share their title IDs: the name of the folder says which save is whose (`folder` in `editors.json`).

## Where the knowledge comes from

The published tools are for the PC. The PS4 files have other headers, and other places in Resident Evil 0, HD, 5 and 6: they were found again by comparing real PS4 saves. No code was copied; the names, the limits and the places come from:

| Source | License | Used for |
| --- | --- | --- |
| [RE0CabbyCodes](https://github.com/SirCabby/RE0CabbyCodes) by SirCabby (59ff742) | GPL-3.0 | Resident Evil 0: items, bags, infinite weapons |
| [RE4OGCabbyCodes](https://github.com/SirCabby/RE4OGCabbyCodes) by SirCabby (4033b4f) | GPL-3.0 | Resident Evil 4: slots, items, sizes, tune-ups, checksums |
| [RE5CabbyCodes](https://github.com/SirCabby/RE5CabbyCodes) by SirCabby (99a12d2) | GPL-3.0 | Resident Evil 5: items, upgrades, capacities |
| [RE6CabbyCodes](https://github.com/SirCabby/RE6CabbyCodes) by SirCabby (9dd2c01) | GPL-3.0 | Resident Evil 6: items, most of each |
| [UniversalSaveEditor](https://github.com/DanCarrillo11/UniversalSaveEditor) by DanCarrillo11 (dca6afb) | GPL-3.0 | Resident Evil HD, 4, 5 and 6: places in the PC saves |
| [rehdsm](https://github.com/wwlckr/rehdsm) by wwlckr (3987237) | GPL-3.0 | Resident Evil HD: items and places |
| [RE5-Save-Editor](https://github.com/shinneider/RE5-Save-Editor) by shinneider (8ba557d) | MIT, `LICENSE-shinneider` | Resident Evil 5: bonuses and treasures |
| [re5-new-game](https://github.com/uhTrance/re5-new-game) by uhTrance (8f3c5a7) | MIT, `LICENSE-uhTrance` | Resident Evil 5: ranks |
| [resident-evil-6-save-editor](https://github.com/lightningdotnet/resident-evil-6-save-editor) by lightningdotnet (d6b00ac) | MIT, `LICENSE-lightningdotnet` | Resident Evil 6: skills, emblems, characters |
| [recvx-decomp](https://github.com/AshfordFamily/recvx-decomp) by AshfordFamily (23bc6cb) | MIT, `LICENSE-AshfordFamily` | Code: Veronica X: the layout of a save, the rules and the types of the items |
| [BioRand](https://github.com/IntelOrca/biorand) by Ted John (1e6f5d7) | MIT, `LICENSE-IntelOrca` | Code: Veronica X: the names of the items |
| [save-decrypters](https://github.com/bucanero/save-decrypters) by bucanero, with the work of hzhreal (1d5f088) | GPL-3.0 | Resident Evil 5 and 6: the checksum of the PS4 |

## What the editors keep in mind

- **God mode** is 30,000 health: Resident Evil 4 keeps it on two bytes, and the herbs still add some.
- **Infinite ammo** uses what each game has: the number that never goes down in Resident Evil 0, the mark of the infinite weapons in Code: Veronica X, the bonus in Resident Evil 5, the skills in Resident Evil 6. The other games get 999 rounds in the magazine.
- **Resident Evil 4**: a new item needs free cells in the attaché case, turned if it only fits that way. The case can only become larger.
- **Resident Evil 0**: a large weapon takes two places of the same row. A slot of a finished game starts "Once Again": its health and its items do not matter.
- **Code: Veronica X**: the PS4 plays the PlayStation 2 game, whose memory card is one file of 8 MB (`ps2_card.rs`). Only the pages of the changed save are written, with their correction bytes. The bag is sorted as the game sorts it: large weapons first, no gap.
- **Resident Evil HD**: in Real Survival, each item box holds its own items.

Left out: the health of Resident Evil 5 (editing it is known to crash the game), and the records of the chapters of Resident Evil 6 (their place on the PS4 is not certain).

Every quick change was applied to copies of real PS4 saves and read again, and only the chosen slot changed. In the games themselves, the changes still have to be tested.
