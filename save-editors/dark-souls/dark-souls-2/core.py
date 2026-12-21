"""Dark Souls II: Scholar of the First Sin (PS4 save, also played on PS5).

Offsets and item tables from alfizari's Dark Souls 2 Save Editor
(https://github.com/alfizari/Dark-Souls-2-Save-Editor-PS4-PC, MIT), rewritten
without its window.

A decrypted PS4 save holds userdata0001 to userdata0010 (one character each,
with its inventory), userdata0011 to userdata0020 (the world of the same
character) and a backupNNNN copy of each file.

Why edits "did not apply in the game" with the original editor:
  - it wrote values the game refuses (an attribute of 20000, a level that no
    longer matches the attributes), so the game keeps its own copy;
  - it changed only userdataNNNN: the game also keeps backupNNNN and copies of
    the attributes in userdata00(NN+10).
This editor keeps every value in the game's range, sets the level from the
attributes and writes the same change to backupNNNN and to those copies.
"""
import struct
from pathlib import Path

from common import (SaveError, backup_twin, clamp, field, hex_id, load_json, mirror_to_backup,
                    read_bytes, u16, u32, userdata_files, utf16_name, write_bytes)

FOLDER = None  # set by run.py
NAME = 960
SOULS = 60
HP = 72
NG = 1028
LEVEL = 0x38
# The nine attributes as the game stores them, in this order (0x20 to 0x30).
STATS = {
    "Vigor": 0x20, "Endurance": 0x22, "Vitality": 0x24, "Attunement": 0x26, "Strength": 0x28,
    "Dexterity": 0x2A, "Intelligence": 0x2C, "Faith": 0x2E, "Adaptability": 0x30,
}
STAT_ORDER = list(STATS)
LEVEL_BASE = 53  # level = sum of the attributes - 53 (the backup of a Warrior: 65 - 53 = 12)
INVENTORY = (0x1E2C, 0x10E1C)
KEYS = (0x10E30, 0x11DF0)
SLOT_SIZE = 111292
QUANTITY_MAX = 99
FILES = {"goods": "items.json", "weapons": "weapons.json", "armors": "armors.json", "rings": "rings.json",
         "keys": "key.json", "bolts": "bolts.json", "spells": "spells.json", "upgrade": "upgrade.json"}
LABEL = {"goods": "Goods", "weapons": "Weapons", "armors": "Armor", "rings": "Rings", "keys": "Key items",
         "bolts": "Arrows and bolts", "spells": "Spells", "upgrade": "Upgrade materials"}
STACKABLE = {"goods", "bolts", "spells", "upgrade"}


def _names():
    names = {}
    for category, file in FILES.items():
        for name, value in load_json(FOLDER, file).items():
            names.setdefault(hex_id(value), (name, category))
    return names


def _slot_files(path):
    return [file for file in userdata_files(path)
            if file.stat().st_size == SLOT_SIZE and file.name[8:].isdigit() and 1 <= int(file.name[8:]) <= 10]


def _character(file, data, names):
    name = utf16_name(data, NAME)
    if not name or not all(ch.isprintable() for ch in name):
        return None
    stats = {key: u16(data, offset) for key, offset in STATS.items()}
    fields = [field("Name", name, group="Character", minimum=1, maximum=16)]
    fields += [field(key, value, group="Attributes", minimum=1, maximum=99) for key, value in stats.items()]
    fields.append(field("Level", u32(data, LEVEL), group="Attributes", minimum=1, maximum=838, editable=False,
                        note="Follows the attributes (sum - 53)."))
    fields += [
        field("Souls", u32(data, SOULS), group="Character", maximum=999999999),
        field("HP", u32(data, HP), group="Character", maximum=9999),
        field("NG+", u16(data, NG), group="Character", maximum=8, label="New Game+"),
    ]
    inventory = []
    for start, end in (INVENTORY, KEYS):
        for offset in range(start, end, 16):
            item_id, _, quantity, _ = struct.unpack_from("<IIII", data, offset)
            if not item_id:
                continue
            known = names.get(item_id)
            category = known[1] if known else None
            stack = category in STACKABLE
            inventory.append({
                "ref": str(offset), "id": item_id,
                "name": known[0] if known else f"Unknown item 0x{item_id:08X}",
                "category": LABEL.get(category, "Other"),
                # Weapons and armor keep their durability (a float) where goods keep a count.
                "quantity": quantity if stack else 1, "max": QUANTITY_MAX if stack else 1, "editable": stack and quantity > 1,
            })
    warnings = []
    if any(value > 99 for value in stats.values()):
        warnings.append("Some attributes are above 99: the game does not accept them, so it keeps its own copy. Set them between 1 and 99.")
    return {"id": file.name, "file": file.name, "name": name, "fields": fields, "inventory": inventory,
            "warnings": warnings, "canAdd": [LABEL[key] for key in ("goods", "bolts", "spells", "upgrade", "rings")]}


def inspect(path):
    names = _names()
    characters = []
    for file in _slot_files(path):
        character = _character(file, read_bytes(file), names)
        if character:
            characters.append(character)
    if not characters:
        raise SaveError("No Dark Souls II character found: choose the decrypted save folder (userdata files).")
    return {"editor": "dark-souls-2", "characters": characters}


def _stat_copies(world, name):
    """Copies of the attributes in the world file of the same character: nine
    values of 1 to 99, two more values, then the character name."""
    pattern = name.encode("utf-16-le") + b"\0\0"
    found, start = [], 0
    while True:
        index = world.find(pattern, start)
        if index < 0:
            return found
        start = index + 1
        if index >= 22 and all(1 <= value <= 99 for value in struct.unpack_from("<9H", world, index - 22)):
            found.append(index - 22)


def _write_with_twin(file, original, data, written):
    write_bytes(file, data)
    written.append(file.name)
    twin = backup_twin(file)
    if twin and mirror_to_backup(original, data, twin):
        written.append(twin.name)


def _add(data, item_id, category, quantity):
    key = next((name for name, label in LABEL.items() if label == category), None)
    if key not in STACKABLE and key != "rings":
        raise SaveError(f"Adding {category} is not available yet in this editor.")
    start, end = INVENTORY
    empty, existing = None, None
    for offset in range(start, end, 16):
        current = u32(data, offset)
        if current == item_id and key in STACKABLE:
            existing = offset
            break
        if current == 0 and empty is None:
            empty = offset
    if existing is not None:
        struct.pack_into("<I", data, existing + 8, quantity)
        return "updated"
    if empty is None:
        raise SaveError("The inventory is full.")
    if key in STACKABLE:
        slot = struct.pack("<IIII", item_id, 0, quantity, 0)
    else:
        slot = struct.pack("<II", item_id, 0) + struct.pack("<f", 120.0) + b"\0" * 4
    data[empty:empty + 16] = slot
    return "added"


def apply(path, changes):
    file = next((item for item in _slot_files(path) if item.name == changes.get("character")), None)
    if file is None:
        raise SaveError(f"{changes.get('character')} is not in this save.")
    original = read_bytes(file)
    data = bytearray(original)
    name = utf16_name(data, NAME)
    old_stats = [u16(data, STATS[key]) for key in STAT_ORDER]
    stats = dict(zip(STAT_ORDER, old_stats))
    done = []
    fields = changes.get("fields") or {}
    for key, value in fields.items():
        if key in STATS:
            stats[key] = clamp(value, 1, 99, key)
            struct.pack_into("<H", data, STATS[key], stats[key])
            done.append(f"{key} = {stats[key]}")
        elif key == "Name":
            new = str(value).strip()
            if not 1 <= len(new) <= 16:
                raise SaveError("The name must have 1 to 16 characters.")
            data[NAME:NAME + 32] = new.encode("utf-16-le").ljust(32, b"\0")
            done.append(f"Name = {new}")
        elif key in ("Souls", "HP"):
            number = clamp(value, 0, 999999999 if key == "Souls" else 9999, key)
            struct.pack_into("<I", data, SOULS if key == "Souls" else HP, number)
            done.append(f"{key} = {number}")
        elif key == "NG+":
            number = clamp(value, 0, 8, "New Game+")
            struct.pack_into("<H", data, NG, number)
            done.append(f"New Game+ = {number}")
    stats_changed = any(key in STATS for key in fields)
    if stats_changed or any(value > 99 for value in old_stats):
        for key in STAT_ORDER:
            stats[key] = min(max(stats[key], 1), 99)
            struct.pack_into("<H", data, STATS[key], stats[key])
        level = max(1, sum(stats.values()) - LEVEL_BASE)
        struct.pack_into("<I", data, LEVEL, level)
        done.append(f"Level = {level}")
    for ref, quantity in (changes.get("quantities") or {}).items():
        offset = int(ref)
        if not INVENTORY[0] <= offset < INVENTORY[1]:
            raise SaveError("This item has no quantity to change.")
        struct.pack_into("<I", data, offset + 8, clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"Quantity of 0x{u32(data, offset):08X} = {quantity}")
    for item in changes.get("add") or []:
        result = _add(data, int(item["id"]), item["category"], clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity"))
        done.append(f"{result} 0x{int(item['id']):08X} x{item.get('quantity', 1)}")
    written = []
    _write_with_twin(file, original, data, written)
    # The attribute copies in the world file of this character (userdata00NN+10).
    new_stats = [stats[key] for key in STAT_ORDER]
    if stats_changed:
        world = file.with_name(f"userdata{int(file.name[8:]) + 10:04d}")
        for target in (world, backup_twin(world)):
            if target and target.is_file():
                blob = read_bytes(target)
                copies = _stat_copies(blob, name)
                for index in copies:
                    struct.pack_into("<9H", blob, index, *new_stats)
                if copies:
                    write_bytes(target, blob)
                    written.append(target.name)
    return {"written": written, "changes": done}


def catalog():
    out = {}
    for key in ("goods", "bolts", "spells", "upgrade", "rings"):
        out[LABEL[key]] = [{"name": name, "id": hex_id(value)} for name, value in load_json(FOLDER, FILES[key]).items()]
    return out
