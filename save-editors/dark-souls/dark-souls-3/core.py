"""Dark Souls III (PS4 save, also played on PS5).

Save layout and item tables from alfizari's Dark Souls 3 Save Editor
(https://github.com/alfizari/Dark-Souls-3-Save-Editor-PS4-PC, MIT), rewritten
without its window and without the code that closed the editor on some saves.

A decrypted PS4 save holds one userdataNNNN file per character slot. The
editor reads it with a 4-byte prefix (00 00 0C 00) so its offsets match the
PC layout; the prefix is removed again on writing.
"""
import os
import struct

from common import (SaveError, clamp, field, hex_id, load_json, read_bytes, u16, u32,
                    userdata_files, utf16_name, write_bytes)

FOLDER = None  # set by run.py
PREFIX = bytes.fromhex("00 00 0C 00")

SOULS = -219
HP = -303
FP = -291
STAMINA = -275
STATS = {
    "Vigor": -267, "Attunement": -263, "Endurance": -259, "Vitality": -227,
    "Strength": -255, "Dexterity": -251, "Intelligence": -247, "Faith": -243, "Luck": -239,
}
LEVEL = -223
LEVEL_BASE = 89  # level = sum of the nine attributes - 89 (a Deprived: 9 x 10 = 90, level 1)

WEAPON, ARMOR, RING, GOOD, EMPTY = 0x80000000, 0x90000000, 0xA0000000, 0xB0000000, 0
CATEGORY = {WEAPON: "Weapons", ARMOR: "Armor", RING: "Rings", GOOD: "Goods"}
GOODS_MAX = 99
INVENTORY_SIZE = 0x7800


def _gaitems_end(data):
    offset = 0x70
    for _ in range(6144):
        handle = u32(data, offset)
        offset += 8
        if handle and (handle & 0xF0000000) in (WEAPON, ARMOR):
            offset += 52
    return offset


def _layout(data):
    end = _gaitems_end(data)
    fixed = end + 0x13F
    magic_start = fixed
    inventory_start = magic_start + 0x1DD
    inventory_end = inventory_start + 0x8808
    above_storage = inventory_end + 0x11C
    table_1_end = above_storage + 4 + u32(data, above_storage) * 8
    storage_start = table_1_end + 0x18C + 0x4
    gesture_end = storage_start + 0x8800 + 0xC + 0xA4
    table_2_end = gesture_end + 4 + u32(data, gesture_end) * 4
    return {"ga_end": end, "fixed": fixed, "name": end + 120, "inventory": inventory_start,
            "storage": storage_start, "ng": table_2_end + 0x92}


def _names():
    names = {}
    for file, category in (("goods_magic.json", "Goods"), ("ring.json", "Rings"),
                           ("armor.json", "Armor"), ("weapons.json", "Weapons")):
        for name, value in load_json(FOLDER, file).items():
            names.setdefault(hex_id(value), (name, category))
    return names


def _read(path):
    raw = read_bytes(path)
    if len(raw) < 0x10000:
        raise SaveError(f"{path.name} is too small for a Dark Souls III character.")
    return bytearray(PREFIX + raw)


def _character(path, data):
    layout = _layout(data)
    name = utf16_name(data, layout["name"])
    if not name:
        return None
    fixed = layout["fixed"]
    stats = {key: u16(data, fixed + offset) for key, offset in STATS.items()}
    level = u16(data, fixed + LEVEL)
    fields = [field("Name", name, group="Character", minimum=1, maximum=16)]
    fields += [field(key, value, group="Attributes", minimum=1, maximum=99) for key, value in stats.items()]
    fields.append(field("Level", level, group="Attributes", minimum=1, maximum=802, editable=False,
                        note="Follows the attributes (sum - 89)."))
    fields += [
        field("Souls", u32(data, fixed + SOULS), group="Character", maximum=999999999),
        field("HP", u32(data, fixed + HP), group="Character", maximum=99999),
        field("FP", u32(data, fixed + FP), group="Character", maximum=99999),
        field("Stamina", u32(data, fixed + STAMINA), group="Character", maximum=99999),
        field("NG+", u16(data, layout["ng"]), group="Character", maximum=7, label="New Game+"),
    ]
    names = _names()
    inventory = []
    for offset in range(layout["inventory"], layout["inventory"] + INVENTORY_SIZE, 16):
        handle, item_id, quantity, _ = struct.unpack_from("<IIII", data, offset)
        kind = handle & 0xF0000000
        # 110000 is "no weapon" (bare fists), not an item.
        if not handle or kind not in CATEGORY or item_id in (0xFFFFFFFF, 110000):
            continue
        known = names.get(item_id)
        inventory.append({
            "ref": str(offset), "id": item_id, "name": known[0] if known else f"Unknown item 0x{item_id:08X}",
            "category": CATEGORY[kind], "quantity": quantity,
            "max": GOODS_MAX if kind == GOOD else quantity, "editable": kind == GOOD and quantity > 1,
        })
    return {"id": path.name, "file": path.name, "name": name, "fields": fields, "inventory": inventory,
            "canAdd": ["Goods", "Rings"]}


def inspect(path):
    characters = []
    for file in userdata_files(path):
        try:
            data = _read(file)
            character = _character(file, data)
        except (SaveError, struct.error, IndexError):
            continue
        if character:
            characters.append(character)
    if not characters:
        raise SaveError("No Dark Souls III character found: choose the decrypted save folder (userdata files).")
    return {"editor": "dark-souls-3", "characters": characters}


def _find(path, character_id):
    for file in userdata_files(path):
        if file.name == character_id:
            return file
    raise SaveError(f"{character_id} is not in this save.")


def _inventory_slots(data, layout):
    used, empty, highest = [], [], 0
    for offset in range(layout["inventory"], layout["inventory"] + INVENTORY_SIZE, 16):
        handle, item_id, quantity, index = struct.unpack_from("<IIII", data, offset)
        if handle == 0:
            empty.append(offset)
        else:
            used.append((offset, handle, item_id, quantity))
            if index & 0xFFF:
                highest = max(highest, index & 0xFFF)
    return used, empty, highest


def _add(data, layout, item_id, category, quantity):
    used, empty, highest = _inventory_slots(data, layout)
    kind = {"Goods": GOOD, "Rings": RING}.get(category)
    if kind is None:
        raise SaveError(f"Adding {category} is not available yet in this editor.")
    if kind == GOOD:
        for offset, handle, existing, _ in used:
            if handle & 0xF0000000 == GOOD and existing == item_id:
                struct.pack_into("<I", data, offset + 8, quantity)
                return "updated"
    if len(empty) < 2:
        raise SaveError("The inventory is full.")
    slot = bytearray(16)
    id_bytes = item_id.to_bytes(4, "little")
    slot[0:3] = id_bytes[:3]
    slot[3] = kind >> 24
    slot[4:8] = id_bytes
    struct.pack_into("<I", slot, 8, quantity if kind == GOOD else 1)
    index = (highest + 1).to_bytes(2, "little")
    slot[12] = index[0]
    slot[13] = (os.urandom(1)[0] & 0xF0) | (index[1] & 0x0F)
    slot[14:16] = bytes.fromhex("CF 1F")
    data[empty[0]:empty[0] + 16] = slot
    # The two inventory counters of the game (first before the list, second after it).
    for offset in (layout["inventory"] - 4, layout["inventory"] + 0x89E5 - 0x1DD):
        struct.pack_into("<h", data, offset, struct.unpack_from("<h", data, offset)[0] + 1)
    return "added"


def apply(path, changes):
    file = _find(path, changes.get("character"))
    data = _read(file)
    layout = _layout(data)
    fixed = layout["fixed"]
    done = []
    fields = changes.get("fields") or {}
    stats = {key: u16(data, fixed + offset) for key, offset in STATS.items()}
    for key, value in fields.items():
        if key in STATS:
            stats[key] = clamp(value, 1, 99, key)
            struct.pack_into("<H", data, fixed + STATS[key], stats[key])
            done.append(f"{key} = {stats[key]}")
        elif key == "Name":
            name = str(value).strip()
            if not 1 <= len(name) <= 16:
                raise SaveError("The name must have 1 to 16 characters.")
            data[layout["name"]:layout["name"] + 32] = name.encode("utf-16-le").ljust(32, b"\0")
            done.append(f"Name = {name}")
        elif key in ("Souls", "HP", "FP", "Stamina"):
            offset = {"Souls": SOULS, "HP": HP, "FP": FP, "Stamina": STAMINA}[key]
            number = clamp(value, 0, 999999999 if key == "Souls" else 99999, key)
            struct.pack_into("<I", data, fixed + offset, number)
            done.append(f"{key} = {number}")
        elif key == "NG+":
            number = clamp(value, 0, 7, "New Game+")
            struct.pack_into("<H", data, layout["ng"], number)
            done.append(f"New Game+ = {number}")
    if any(key in STATS for key in fields):
        level = sum(stats.values()) - LEVEL_BASE
        struct.pack_into("<H", data, fixed + LEVEL, max(1, level))
        done.append(f"Level = {max(1, level)}")
    for ref, quantity in (changes.get("quantities") or {}).items():
        offset = int(ref)
        handle = u32(data, offset)
        if handle & 0xF0000000 != GOOD or not layout["inventory"] <= offset < layout["inventory"] + INVENTORY_SIZE:
            raise SaveError("Only the quantity of goods can be changed.")
        struct.pack_into("<I", data, offset + 8, clamp(quantity, 1, GOODS_MAX, "Quantity"))
        done.append(f"Quantity of 0x{u32(data, offset + 4):08X} = {quantity}")
    for item in changes.get("add") or []:
        result = _add(data, layout, int(item["id"]), item["category"],
                      clamp(item.get("quantity", 1), 1, GOODS_MAX, "Quantity"))
        done.append(f"{result} 0x{int(item['id']):08X} x{item.get('quantity', 1)}")
    write_bytes(file, data[len(PREFIX):])
    return {"written": [file.name], "changes": done}


def catalog():
    out = {"Goods": [], "Rings": []}
    for file, category in (("goods_magic.json", "Goods"), ("ring.json", "Rings")):
        for name, value in load_json(FOLDER, file).items():
            out[category].append({"name": name, "id": hex_id(value)})
    return out
