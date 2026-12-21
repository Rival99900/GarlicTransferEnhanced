"""Elden Ring Nightreign (PS4 save, memory.dat, also played on PS5 with the PS4 game).

Layout from alfizari's Nightreign Relic Editor
(https://github.com/alfizari/Elden-Ring-Nightreign-Save-Editor, MIT),
rewritten without its window. This first version edits Murks and Sigs and
lists the relics; relic editing stays in the original editor for now.

memory.dat: a 0x80-byte header starting with 4B 01 34 1B, ten character
slots of 0x100000 bytes, then the regulation. In a slot, the item states start
at 0x10; the player name follows them (0x94 bytes later), Murks are 52 bytes
after the name and Sigs 64 bytes before it.
"""
import struct
from pathlib import Path

from common import SaveError, clamp, field, read_bytes, u32, utf16_name, write_bytes

FOLDER = None  # set by run.py
MAGIC = bytes.fromhex("4B 01 34 1B")
HEADER = 0x80
SLOT = 0x100000
SLOTS = 10
STATES = 0x10
WEAPON, ARMOR, GOODS, RELIC = 0x80000000, 0x90000000, 0xB0000000, 0xC0000000
# Item state sizes: the editor's (weapon 88, relic 80) and the ones of later
# game updates (weapon 80, relic 72, seen in a 2026 save). The one that lands
# on a readable player name is used.
SIZE_SETS = ({WEAPON: 80, ARMOR: 16, RELIC: 72}, {WEAPON: 88, ARMOR: 16, RELIC: 80})


def _memory(path):
    path = Path(path)
    if path.is_dir():
        path = path / "memory.dat"
    if not path.is_file():
        raise SaveError("memory.dat was not found: choose the decrypted Nightreign save (PS4).")
    data = read_bytes(path)
    if data[:4] != MAGIC or len(data) < HEADER + SLOT * SLOTS:
        raise SaveError("This memory.dat is not a Nightreign PS4 save.")
    return path, data


def _walk(slot, sizes):
    offset, relics = STATES, 0
    for _ in range(5120):
        if offset + 8 > len(slot):
            return None
        handle = u32(slot, offset)
        kind = handle & 0xF0000000
        if handle and kind == RELIC:
            relics += 1
        offset += sizes.get(kind, 8) if handle else 8
    name = offset + 0x94
    return {"name": name, "murks": name + 52, "sigs": name - 64, "relics": relics}


def _layout(slot):
    for sizes in SIZE_SETS:
        layout = _walk(slot, sizes)
        if layout:
            name = utf16_name(slot, layout["name"])
            if name and name.isprintable():
                return layout
    return None


def inspect(path):
    path, data = _memory(path)
    characters = []
    for index in range(SLOTS):
        start = HEADER + index * SLOT
        slot = data[start:start + SLOT]
        layout = _layout(slot)
        if not layout:
            continue
        name = utf16_name(slot, layout["name"])
        if not name or not name.isprintable():
            continue
        fields = [
            field("Murks", u32(slot, layout["murks"]), group="Character", maximum=999999999),
            field("Sigs", u32(slot, layout["sigs"]), group="Character", maximum=999999999),
            field("Relics", layout["relics"], group="Character", editable=False,
                  note="Relic editing stays in the original Nightreign editor for now."),
        ]
        characters.append({"id": str(index), "file": "memory.dat", "slot": index + 1, "name": name,
                           "fields": fields, "inventory": [], "canAdd": []})
    if not characters:
        raise SaveError("No Nightreign character found in this memory.dat.")
    return {"editor": "nightreign", "characters": characters}


def apply(path, changes):
    path, data = _memory(path)
    index = int(changes.get("character", -1))
    if not 0 <= index < SLOTS:
        raise SaveError("Choose a character.")
    start = HEADER + index * SLOT
    slot = bytearray(data[start:start + SLOT])
    layout = _layout(slot)
    if not layout:
        raise SaveError("This slot does not look like a Nightreign character.")
    done = []
    for key, value in (changes.get("fields") or {}).items():
        if key in ("Murks", "Sigs"):
            number = clamp(value, 0, 999999999, key)
            struct.pack_into("<I", slot, layout["murks" if key == "Murks" else "sigs"], number)
            done.append(f"{key} = {number}")
    data[start:start + SLOT] = slot
    write_bytes(path, data)
    return {"written": [path.name], "changes": done}


def catalog():
    return {}
