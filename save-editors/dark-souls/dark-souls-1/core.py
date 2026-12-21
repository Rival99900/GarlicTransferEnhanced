"""Dark Souls: Remastered (PS4 save, also played on PS5).

Offsets and item tables from alfizari's Dark Souls Remastered Save Editor
(https://github.com/alfizari/Dark-Souls-Remastered-Save-Editor, Apache-2.0),
rewritten without its window. Changes from the original, as the Apache
License asks: everything is found from the marker after the stats instead of
a fixed PS4 header of 0x14 bytes. Some PS4 saves have a 0x10-byte header
(a 0x60010-byte userdata file): the original read the name and the
inventory counter at the wrong place there ("Nothing shows up").
"""
import os
import struct

from common import (SaveError, backup_twin, clamp, field, load_json, mirror_to_backup, read_bytes,
                    u16, u32, userdata_files, utf16_name, write_bytes)

FOLDER = None  # set by run.py
MARKER = bytes.fromhex("00 FF FF FF FF 00 00 00 00 00 00 00 00 00 00 00 00 FF FF FF FF")
NAME = -0x10F
NAME_COPY = -139
SOULS = -291
HP = -419           # current, maximum, base
STAMINA = -391      # current, maximum, base
LEVEL = -295
NG = 0x1E3A7        # after the marker
STATS = {
    "Vitality": -375, "Attunement": -367, "Endurance": -359, "Strength": -351,
    "Dexterity": -343, "Resistance": -303, "Intelligence": -335, "Faith": -327,
}
HUMANITY = -307
LEVEL_BASE = 81     # level = sum of the eight attributes - 81 (a Knight: 86 - 81 = 5)
GOODS_TYPE = 0x40000000
INVENTORY_HEAD = bytes.fromhex("00 00 00 00 00 00 00 00 A0 BB 0D 00")
INVENTORY_END = bytes.fromhex("00 00 00 00 FF FF FF FF FF FF FF FF")
TYPES = {0x00000000: "Weapons", 0x10000000: "Armor", 0x20000000: "Rings", GOODS_TYPE: "Goods"}
FILES = {"Weapons": "MeleeWeapons.json", "Armor": "Armor.json", "Rings": "Rings.json", "Goods": "Consumables.json"}
QUANTITY_MAX = 99


def _marker(data):
    index = data.find(MARKER)
    if index < 0x200:
        raise SaveError("Not a Dark Souls: Remastered character.")
    return index


def _names():
    names = {}
    for category, file in FILES.items():
        for name, value in load_json(FOLDER, file).items():
            names.setdefault((category, int(value)), name)
    return names


def _inventory(data):
    start = data.find(INVENTORY_HEAD, 0x900, 0xC00)
    if start < 0:
        return None, None
    end = data.find(INVENTORY_END, start)
    return start, end


def _character(file, data, names):
    marker = _marker(data)
    name = utf16_name(data, marker + NAME)
    if not name:
        return None
    stats = {key: u32(data, marker + offset) for key, offset in STATS.items()}
    fields = [field("Name", name, group="Character", minimum=1, maximum=13)]
    fields += [field(key, value, group="Attributes", minimum=1, maximum=99) for key, value in stats.items()]
    fields.append(field("Level", u32(data, marker + LEVEL), group="Attributes", minimum=1, maximum=713, editable=False,
                        note="Follows the attributes (sum - 81)."))
    fields += [
        field("Humanity", u32(data, marker + HUMANITY), group="Character", maximum=99),
        field("Souls", u32(data, marker + SOULS), group="Character", maximum=999999999),
        field("HP", u32(data, marker + HP + 4), group="Character", maximum=9999, note="Maximum HP."),
        field("Stamina", u32(data, marker + STAMINA + 4), group="Character", maximum=999, note="Maximum stamina."),
        field("NG+", data[marker + NG], group="Character", maximum=7, label="New Game+"),
    ]
    inventory = []
    start, end = _inventory(data)
    if start is not None:
        for offset in range(start, end, 28):
            _, kind, item_id, quantity, _, _, _ = struct.unpack_from("<7I", data, offset)
            category = TYPES.get(kind & 0xF0000000)
            if category is None or item_id in (0, 0xFFFFFFFF):
                continue
            goods = category == "Goods"
            inventory.append({
                "ref": str(offset), "id": item_id, "category": category,
                "name": names.get((category, item_id), f"Unknown item {item_id}"),
                "quantity": quantity if goods else 1, "max": QUANTITY_MAX if goods else 1, "editable": goods and quantity > 1,
            })
    warnings = []
    if any(value > 99 for value in stats.values()):
        warnings.append("Some attributes are above 99: the game does not accept them. Set them between 1 and 99.")
    return {"id": file.name, "file": file.name, "name": name, "fields": fields, "inventory": inventory,
            "warnings": warnings, "canAdd": ["Goods"]}


def inspect(path):
    names = _names()
    characters = []
    for file in userdata_files(path):
        data = read_bytes(file)
        try:
            character = _character(file, data, names)
        except (SaveError, struct.error, IndexError):
            continue
        if character:
            characters.append(character)
    if not characters:
        raise SaveError("No Dark Souls: Remastered character found: choose the decrypted save folder (userdata files).")
    return {"editor": "dark-souls-1", "characters": characters}


def _add_goods(data, marker, item_id, quantity):
    start, end = _inventory(data)
    if start is None or end < 0:
        raise SaveError("The inventory of this character was not found.")
    highest = 0
    for offset in range(start, end, 28):
        _, kind, existing, _, index, _, _ = struct.unpack_from("<7I", data, offset)
        if kind & 0xF0000000 == GOODS_TYPE and existing == item_id:
            struct.pack_into("<I", data, offset + 12, quantity)
            return "updated"
        highest = max(highest, index & 0xFFF)
    index = (highest + 1).to_bytes(2, "little")
    sort = bytes([index[0], (os.urandom(1)[0] & 0xF0) | (index[1] & 0x0F)]) + os.urandom(2)
    record = struct.pack("<III", GOODS_TYPE, item_id, quantity) + sort + struct.pack("<II", 1, 0xC8)
    if end + 4 + len(record) + len(INVENTORY_END) > len(data) or data[end + 4 + len(record):end + 4 + len(record) + 12].strip(b"\0\xff"):
        raise SaveError("The inventory is full.")
    data[end + 4:end + 4 + len(record) + len(INVENTORY_END)] = record + INVENTORY_END
    # The item counters of the game.
    counter = marker + 0x14D
    struct.pack_into("<H", data, counter, u16(data, counter) + 1)
    total = marker + 0xE159
    struct.pack_into("<I", data, total, u32(data, total) + 1)
    return "added"


def apply(path, changes):
    file = next((item for item in userdata_files(path) if item.name == changes.get("character")), None)
    if file is None:
        raise SaveError(f"{changes.get('character')} is not in this save.")
    original = read_bytes(file)
    data = bytearray(original)
    marker = _marker(data)
    stats = {key: u32(data, marker + offset) for key, offset in STATS.items()}
    done = []
    fields = changes.get("fields") or {}
    for key, value in fields.items():
        if key in STATS:
            stats[key] = clamp(value, 1, 99, key)
            done.append(f"{key} = {stats[key]}")
        elif key == "Name":
            name = str(value).strip()
            if not 1 <= len(name) <= 13:
                raise SaveError("The name must have 1 to 13 characters.")
            encoded = name.encode("utf-16-le").ljust(26, b"\0")
            for offset in (NAME, NAME_COPY):
                data[marker + offset:marker + offset + 26] = encoded
            done.append(f"Name = {name}")
        elif key in ("Souls", "Humanity"):
            number = clamp(value, 0, 999999999 if key == "Souls" else 99, key)
            struct.pack_into("<I", data, marker + (SOULS if key == "Souls" else HUMANITY), number)
            done.append(f"{key} = {number}")
        elif key in ("HP", "Stamina"):
            number = clamp(value, 1, 9999 if key == "HP" else 999, key)
            base = marker + (HP if key == "HP" else STAMINA)
            struct.pack_into("<III", data, base, number, number, number)
            done.append(f"{key} = {number}")
        elif key == "NG+":
            number = clamp(value, 0, 7, "New Game+")
            data[marker + NG] = number
            done.append(f"New Game+ = {number}")
    if any(key in STATS for key in fields) or any(value > 99 for value in stats.values()):
        for key, offset in STATS.items():
            stats[key] = min(max(stats[key], 1), 99)
            struct.pack_into("<I", data, marker + offset, stats[key])
        level = max(1, sum(stats.values()) - LEVEL_BASE)
        struct.pack_into("<I", data, marker + LEVEL, level)
        done.append(f"Level = {level}")
    start, end = _inventory(data)
    for ref, quantity in (changes.get("quantities") or {}).items():
        offset = int(ref)
        if start is None or not start <= offset < end or u32(data, offset + 4) & 0xF0000000 != GOODS_TYPE:
            raise SaveError("Only the quantity of goods can be changed.")
        struct.pack_into("<I", data, offset + 12, clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"Quantity of {u32(data, offset + 8)} = {quantity}")
    for item in changes.get("add") or []:
        if item.get("category") != "Goods":
            raise SaveError(f"Adding {item.get('category')} is not available yet in this editor.")
        result = _add_goods(data, marker, int(item["id"]), clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity"))
        done.append(f"{result} {item['id']} x{item.get('quantity', 1)}")
    write_bytes(file, data)
    written = [file.name]
    twin = backup_twin(file)
    if twin and mirror_to_backup(original, data, twin):
        written.append(twin.name)
    return {"written": written, "changes": done}


def catalog():
    return {"Goods": [{"name": name, "id": int(value)} for name, value in load_json(FOLDER, "Consumables.json").items()]}
