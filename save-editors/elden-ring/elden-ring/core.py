"""Elden Ring (PS4 save, memory.dat, also played on PS5 with the PS4 game).

Offsets and item tables from alfizari's Elden Ring Save Editor
(https://github.com/alfizari/Elden-Ring-Save-Editor, MIT), rewritten without
its window.

memory.dat: a 0x70-byte header, ten character slots of 0x280000 bytes, then
the profile and the regulation. On PS4 the item list of a slot starts at 0x10
(on PC, after the 16-byte slot checksum, at 0x20): reading a PS4 slot from 0x20
shifted the name, the attributes and the runes by 16 bytes. The attributes are
checked against the level (level = sum of the eight attributes - 79) before
anything is shown or written.

The PS5 game (PPSA) keeps its saves in another, compressed format: not
supported here.
"""
import struct

from common import (SaveError, clamp, field, hex_id, load_json, read_bytes, u16, u32, utf16_name,
                    write_bytes)
from pathlib import Path

FOLDER = None  # set by run.py
HEADER = 0x70
SLOT = 0x280000
SLOTS = 10
GA_START = 0x10
WEAPON, ARMOR, TALISMAN, GOOD, ASH = 0x80000000, 0x90000000, 0xA0000000, 0xB0000000, 0xC0000000
STATS = {"Vigor": -379, "Mind": -375, "Endurance": -371, "Strength": -367, "Dexterity": -363,
         "Intelligence": -359, "Faith": -355, "Arcane": -351}
LEVEL = -335
RUNES = -331
LEVEL_BASE = 79
NG_MARK = bytes.fromhex("FF FF FF FF 00 00 00 00 00 00 00 00 00 01")
NG_DISTANCE = -280
QUANTITY_MAX = 999
CATEGORY = {WEAPON: "Weapons", ARMOR: "Armor", TALISMAN: "Talismans", GOOD: "Goods", ASH: "Ashes of War"}


def _memory(path):
    path = Path(path)
    if path.is_dir():
        path = path / "memory.dat"
    if not path.is_file():
        raise SaveError("memory.dat was not found: choose the decrypted Elden Ring save (PS4).")
    data = read_bytes(path)
    if len(data) < HEADER + SLOT * SLOTS:
        raise SaveError("memory.dat is too small for an Elden Ring PS4 save.")
    return path, data


def _gaitems(slot):
    handles, offset = {}, GA_START
    for _ in range(5120):
        handle, item_id = struct.unpack_from("<II", slot, offset)
        offset += 8
        kind = handle & 0xF0000000
        if handle:
            handles[handle] = item_id
            if kind == WEAPON:
                offset += 13
            elif kind == ARMOR:
                offset += 8
    return offset, handles


def _layout(slot):
    end, handles = _gaitems(slot)
    magic = end + 0x1AF
    stats = [u32(slot, magic + offset) for offset in STATS.values()]
    if not all(1 <= value <= 99 for value in stats) or u32(slot, magic + LEVEL) != sum(stats) - LEVEL_BASE:
        return None
    return {"ga_end": end, "magic": magic, "name": end + 0x94, "handles": handles,
            "inventory": (magic + 505, magic + 37365)}


def _names():
    names = {}
    for file, category in (("goods.json", "Goods"), ("talisman.json", "Talismans"), ("weapons.json", "Weapons"),
                           ("armor.json", "Armor"), ("aow.json", "Ashes of War")):
        for name, value in load_json(FOLDER, file).items():
            names.setdefault(hex_id(value), name)
    return names


def _slot_view(data, index):
    start = HEADER + index * SLOT
    return start, data[start:start + SLOT]


def inspect(path):
    path, data = _memory(path)
    names = _names()
    characters = []
    for index in range(SLOTS):
        start, slot = _slot_view(data, index)
        layout = _layout(slot)
        if not layout:
            continue
        name = utf16_name(slot, layout["name"])
        if not name:
            continue
        magic = layout["magic"]
        stats = {key: u32(slot, magic + offset) for key, offset in STATS.items()}
        fields = [field("Name", name, group="Character", minimum=1, maximum=16)]
        fields += [field(key, value, group="Attributes", minimum=1, maximum=99) for key, value in stats.items()]
        fields.append(field("Level", u32(slot, magic + LEVEL), group="Attributes", minimum=1, maximum=713, editable=False,
                            note="Follows the attributes (sum - 79)."))
        fields.append(field("Runes", u32(slot, magic + RUNES), group="Character", maximum=999999999))
        ng = slot.find(NG_MARK)
        if ng > 0:
            fields.append(field("NG+", slot[ng + NG_DISTANCE], group="Character", maximum=7, label="New Game+"))
        inventory = []
        first, last = layout["inventory"]
        for offset in range(first, last, 12):
            handle, quantity, _ = struct.unpack_from("<III", slot, offset)
            kind = handle & 0xF0000000
            if not handle or kind not in CATEGORY:
                continue
            item_id = handle if kind in (GOOD, TALISMAN) else layout["handles"].get(handle, 0)
            if kind == WEAPON and item_id == 110000:  # "Unarmed", not an item
                continue
            goods = kind == GOOD
            inventory.append({
                "ref": str(offset), "id": item_id, "category": CATEGORY[kind],
                "name": names.get(item_id, f"Unknown item 0x{item_id:08X}"),
                "quantity": quantity if goods else 1, "max": QUANTITY_MAX if goods else 1,
                "editable": goods and quantity > 1,
            })
        characters.append({"id": str(index), "file": "memory.dat", "slot": index + 1, "name": name,
                           "fields": fields, "inventory": inventory, "canAdd": ["Goods"],
                           "warnings": ["The load screen keeps the old level until the game saves again."]})
    if not characters:
        raise SaveError("No Elden Ring character found in this memory.dat.")
    return {"editor": "elden-ring", "characters": characters}


def apply(path, changes):
    path, data = _memory(path)
    index = int(changes.get("character", -1))
    if not 0 <= index < SLOTS:
        raise SaveError("Choose a character.")
    start, slot = _slot_view(data, index)
    slot = bytearray(slot)
    layout = _layout(slot)
    if not layout:
        raise SaveError("This character slot does not look like an Elden Ring character.")
    magic = layout["magic"]
    stats = {key: u32(slot, magic + offset) for key, offset in STATS.items()}
    done = []
    fields = changes.get("fields") or {}
    for key, value in fields.items():
        if key in STATS:
            stats[key] = clamp(value, 1, 99, key)
            struct.pack_into("<I", slot, magic + STATS[key], stats[key])
            done.append(f"{key} = {stats[key]}")
        elif key == "Name":
            name = str(value).strip()
            if not 1 <= len(name) <= 16:
                raise SaveError("The name must have 1 to 16 characters.")
            slot[layout["name"]:layout["name"] + 32] = name.encode("utf-16-le").ljust(32, b"\0")
            done.append(f"Name = {name}")
        elif key == "Runes":
            number = clamp(value, 0, 999999999, "Runes")
            struct.pack_into("<I", slot, magic + RUNES, number)
            done.append(f"Runes = {number}")
        elif key == "NG+":
            ng = slot.find(NG_MARK)
            if ng > 0:
                slot[ng + NG_DISTANCE] = clamp(value, 0, 7, "New Game+")
                done.append(f"New Game+ = {value}")
    if any(key in STATS for key in fields):
        level = sum(stats.values()) - LEVEL_BASE
        struct.pack_into("<I", slot, magic + LEVEL, level)
        done.append(f"Level = {level}")
    first, last = layout["inventory"]
    for ref, quantity in (changes.get("quantities") or {}).items():
        offset = int(ref)
        if not first <= offset < last or u32(slot, offset) & 0xF0000000 != GOOD:
            raise SaveError("Only the quantity of goods can be changed.")
        struct.pack_into("<I", slot, offset + 4, clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"Quantity of 0x{u32(slot, offset):08X} = {quantity}")
    for item in changes.get("add") or []:
        if item.get("category") != "Goods":
            raise SaveError(f"Adding {item.get('category')} is not available yet in this editor.")
        item_id = int(item["id"])
        quantity = clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity")
        empty, highest, existing = None, 0, None
        for offset in range(first, last, 12):
            handle, _, order = struct.unpack_from("<III", slot, offset)
            if handle == item_id:
                existing = offset
            if handle == 0 and empty is None:
                empty = offset
            elif handle:
                highest = max(highest, order)
        if existing is not None:
            struct.pack_into("<I", slot, existing + 4, quantity)
            done.append(f"updated 0x{item_id:08X} x{quantity}")
            continue
        if empty is None:
            raise SaveError("The inventory is full.")
        struct.pack_into("<III", slot, empty, item_id, quantity, highest + 2)
        for counter in (magic + 501, magic + 37373, magic + 37377):
            struct.pack_into("<H", slot, counter, u16(slot, counter) + 1)
        done.append(f"added 0x{item_id:08X} x{quantity}")
    data[start:start + SLOT] = slot
    write_bytes(path, data)
    return {"written": [path.name], "changes": done}


def catalog():
    out = {"Goods": []}
    for name, value in load_json(FOLDER, "goods.json").items():
        out["Goods"].append({"name": name, "id": hex_id(value)})
    return out
