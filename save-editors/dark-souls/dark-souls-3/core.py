"""Dark Souls III (PS4 save, also played on PS5).

Save layout and item tables from alfizari's Dark Souls 3 Save Editor
(https://github.com/alfizari/Dark-Souls-3-Save-Editor-PS4-PC, MIT), rewritten
without its window and without the code that closed the editor on some saves.

A decrypted PS4 save holds one userdataNNNN file per character slot. The
editor reads it with a 4-byte prefix (00 00 0C 00) so its offsets match the
PC layout; the prefix is removed again on writing.

Weapons and armor have a record of 60 bytes in the item table at the start of
the file (8 bytes for an empty entry). A new one takes the place of an empty
entry; what follows moves by 52 bytes, taken from the unused end of the file.
"""
import os
import struct

from common import (SaveError, clamp, field, load_json, more, panel, panel_entry, read_bytes, u16, u32,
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

WEAPON, ARMOR, RING, GOOD = 0x80000000, 0x90000000, 0xA0000000, 0xB0000000
CATEGORY = {WEAPON: "Weapons", ARMOR: "Armor", RING: "Rings", GOOD: "Other goods"}
QUANTITY_MAX = 9999
FISTS = 110000
NOTHING = {0xFFFFFFFF, FISTS, 0x100DBBA0, 0x100DBF88, 0x100DC370, 0x100DC758}  # empty hand and "No Helm" to "No Leggings"
INFUSIONS = ["None", "Heavy", "Sharp", "Refined", "Simple", "Crystal", "Fire", "Chaos", "Lightning", "Deep", "Dark",
             "Poison", "Blood", "Raw", "Blessed", "Hollow"]
AMMO = "Arrows and bolts"

TABLE = 0x70
TABLE_ENTRIES = 6144
RECORD = 60
INVENTORY_SIZE = 0x7800        # then the number of key items and 256 of them
KEY_ITEMS = (0x7804, 0x8804)
STORAGE_SIZE = 0x7800
TAIL_KEPT = 0xD                # last bytes of the file, never moved
WEAPON_RECORD = bytes.fromhex("5D098080A0DB5B004B0000000000000001" + "00000000000080" + "0000000000000080" * 4 + "00000000")
ARMOR_RECORD = bytes.fromhex("76068190585E57116801000000000000" + "01" + "00000000000080" + "0000000000000080" * 4 + "00000000")


def _table(data):
    """[(offset, handle, item ID)] of the item table, and where it ends."""
    found, offset = [], TABLE
    for _ in range(TABLE_ENTRIES):
        handle, item_id = struct.unpack_from("<II", data, offset)
        found.append((offset, handle, item_id))
        offset += RECORD if handle and (handle & 0xF0000000) in (WEAPON, ARMOR) else 8
    return found, offset


def _layout(data):
    table, end = _table(data)
    fixed = end + 0x13F
    inventory_start = fixed + 0x1DD
    above_storage = inventory_start + 0x8808 + 0x11C
    table_1_end = above_storage + 4 + u32(data, above_storage) * 8
    storage_start = table_1_end + 0x18C + 0x4
    gesture_end = storage_start + 0x8800 + 0xC + 0xA4
    table_2_end = gesture_end + 4 + u32(data, gesture_end) * 4
    ng = table_2_end + 0x92
    return {"table": table, "fixed": fixed, "name": end + 120, "inventory": inventory_start,
            "storage": storage_start, "ng": ng, "flags": ng + 0xBCC}


def _critical_end(data, layout):
    """End of the last part of the file the game reads."""
    offset = layout["flags"] + 0x33E5E
    for gap in (0, 0, 0, 0xE + 0x6A, 4):
        offset += gap
        offset += 4 + u32(data, offset)
        if offset > len(data):
            raise SaveError("This character has an unknown layout: nothing was changed.")
    return offset


def _items():
    """{item ID: (name, category, highest upgrade, can be infused)}"""
    items = {}
    for category, rows in load_json(FOLDER, "items.json").items():
        for item_id, name, *rest in rows:
            items[item_id] = (name, category, *(rest or (0, 0)))
    return items


def _split(items, item_id):
    """(base ID, level, infusion) of a weapon ID: 2010805 is 2010000 (Long Sword), Lightning, +5."""
    base = item_id - item_id % 10000
    rest = item_id - base
    if item_id in items or base not in items or rest >= 1600 or rest % 100 > 10:
        return item_id, 0, 0
    return base, rest % 100, rest // 100


def _join(items, base, level, infusion):
    name, category, highest, infusable = items[base]
    if category != "Weapons":
        return base
    infusion = clamp(infusion, 0, len(INFUSIONS) - 1, "Infusion")
    if infusion and not infusable:
        raise SaveError(f"{name} cannot be infused.")
    return base + infusion * 100 + clamp(level, 0, highest, f"Upgrade of {name}")


def _read(path):
    raw = read_bytes(path)
    if len(raw) < 0x10000:
        raise SaveError(f"{path.name} is too small for a Dark Souls III character.")
    return bytearray(PREFIX + raw)


def _regions(layout):
    return (("", layout["inventory"], layout["inventory"] + INVENTORY_SIZE),
            ("Key items", layout["inventory"] + KEY_ITEMS[0], layout["inventory"] + KEY_ITEMS[1]),
            ("Storage box", layout["storage"], layout["storage"] + STORAGE_SIZE))


def _world(data, layout):
    world = load_json(FOLDER, "world.json")
    panels = []
    for key, title, note in (
            ("bonfires", "Bonfires by area", "Lights every bonfire of the area."),
            ("bosses", "Bosses defeated", "A boss you never reached can leave its doors or its soul out of step: keep the backup.")):
        entries = []
        for name, offset, value, size in world[key]:
            at = layout["flags"] - 0x12 + offset
            current = int.from_bytes(data[at:at + size], "little")
            entries.append(panel_entry(name, name, int(current & value == value), toggle=True))
        panels.append(panel(key, title, entries, note))
    return panels


def _character(path, data, items):
    layout = _layout(data)
    name = utf16_name(data, layout["name"])
    if not name:
        return None
    fixed = layout["fixed"]
    stats = {key: u16(data, fixed + offset) for key, offset in STATS.items()}
    fields = [field("Name", name, group="Character", minimum=1, maximum=16)]
    fields += [field(key, value, group="Attributes", minimum=1, maximum=99) for key, value in stats.items()]
    fields.append(field("Level", u16(data, fixed + LEVEL), group="Attributes", minimum=1, maximum=802, editable=False,
                        note="Follows the attributes (sum - 89)."))
    fields += [
        field("Souls", u32(data, fixed + SOULS), group="Character", maximum=999999999),
        field("HP", u32(data, fixed + HP), group="Character", maximum=999999999),
        field("FP", u32(data, fixed + FP), group="Character", maximum=999999999),
        field("Stamina", u32(data, fixed + STAMINA), group="Character", maximum=999999999),
        field("NG+", u16(data, layout["ng"]), group="Character", maximum=7, label="New Game+"),
    ]
    inventory = []
    for where, start, end in _regions(layout):
        for offset in range(start, end, 16):
            handle, item_id, quantity, _ = struct.unpack_from("<IIII", data, offset)
            kind = handle & 0xF0000000
            if not handle or kind not in CATEGORY or item_id in NOTHING:
                continue
            base, level, infusion = _split(items, item_id) if kind == WEAPON else (item_id, 0, 0)
            label, category, highest, infusable = items.get(base, (f"Unknown item 0x{item_id:08X}", CATEGORY[kind], 0, 0))
            stack = kind == GOOD or category == AMMO
            item = {"ref": str(offset), "id": item_id, "name": label, "category": category,
                    "quantity": quantity, "max": QUANTITY_MAX if stack else 1, "editable": stack,
                    "removable": where != "Key items"}
            if where:
                item["where"] = where
            if kind == WEAPON and highest:
                item["level"], item["levelMax"] = level, max(level, highest)
            if infusable:
                item["infusion"] = infusion
            inventory.append(item)
    return {"id": path.name, "file": path.name, "name": name, "fields": fields, "inventory": inventory,
            "canAdd": list(load_json(FOLDER, "items.json")), "infusions": INFUSIONS,
            "separateCopies": ["Weapons", "Armor", "Rings"], "panels": _world(data, layout),
            "warnings": []}


def inspect(path):
    items = _items()
    characters = []
    for file in userdata_files(path):
        try:
            character = _character(file, _read(file), items)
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


def _sort_index(data, layout):
    """The next sort index: 12 bits, one more than the highest one in the inventory."""
    highest = 0
    for offset in range(layout["inventory"], layout["inventory"] + INVENTORY_SIZE, 16):
        if u32(data, offset):
            highest = max(highest, u32(data, offset + 12) & 0xFFF)
    index = min(highest + 1, 0xFFF)
    return bytes([index & 0xFF, (os.urandom(1)[0] & 0xF0) | index >> 8])


def _count(data, layout, change, storage=False):
    """The inventory has two counters (before and after its list), the storage box one."""
    if storage:
        struct.pack_into("<I", data, layout["storage"] - 4, max(0, u32(data, layout["storage"] - 4) + change))
        return
    for offset in (layout["inventory"] - 4, layout["inventory"] + 0x89E5 - 0x1DD):
        struct.pack_into("<h", data, offset, struct.unpack_from("<h", data, offset)[0] + change)


def _new_record(data, kind, item_id):
    """Adds a weapon or an armor piece to the item table; returns its handle."""
    layout = _layout(data)
    empty = [offset for offset, handle, _ in layout["table"] if not handle]
    if len(empty) < 5:
        raise SaveError("The game has no room for another weapon or armor piece.")
    size = len(data)
    moved = RECORD - 8
    if _critical_end(data, layout) + moved > size - moved - TAIL_KEPT:
        raise SaveError("This character has no room for another weapon or armor piece.")
    number = max((handle & 0xFFFF for _, handle, _ in layout["table"] if handle), default=0) + 1
    if number > 0xFFFF:
        raise SaveError("The game has no room for another weapon or armor piece.")
    handle = kind | 0x800000 | number
    record = bytearray(WEAPON_RECORD if kind == WEAPON else ARMOR_RECORD)
    struct.pack_into("<II", record, 0, handle, item_id)
    data[empty[0]:empty[0] + 8] = record
    del data[size - TAIL_KEPT:size - TAIL_KEPT + moved]
    return handle


def _add(data, items, item, done):
    base = int(item["id"])
    if base not in items:
        raise SaveError(f"Unknown item {base}.")
    name, category = items[base][:2]
    kind = {"Weapons": WEAPON, AMMO: WEAPON, "Armor": ARMOR, "Rings": RING}.get(category, GOOD)
    stack = kind == GOOD or category == AMMO
    quantity = clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity") if stack else 1
    copies = 1 if stack else clamp(item.get("copies", 1), 1, 99, "Copies")
    item_id = _join(items, base, item.get("level", 0), item.get("infusion", 0))
    layout = _layout(data)
    if stack:
        for offset in range(layout["inventory"], layout["inventory"] + INVENTORY_SIZE, 16):
            if u32(data, offset) and u32(data, offset + 4) == item_id:
                quantity = more(u32(data, offset + 8), quantity, QUANTITY_MAX)
                struct.pack_into("<I", data, offset + 8, quantity)
                done.append(f"{name} x{quantity}")
                return
    for _ in range(copies):
        handle = _new_record(data, kind, item_id) if kind in (WEAPON, ARMOR) else kind | (item_id & 0x00FFFFFF)
        layout = _layout(data)
        storage = False
        empty = [offset for offset in range(layout["inventory"], layout["inventory"] + INVENTORY_SIZE, 16) if not u32(data, offset)]
        if len(empty) < 2:
            storage = True
            empty = [offset for offset in range(layout["storage"], layout["storage"] + STORAGE_SIZE, 16) if not u32(data, offset)]
            if len(empty) < 2:
                raise SaveError("The inventory and the storage box are full.")
        slot = struct.pack("<III", handle, item_id, quantity) + _sort_index(data, layout) + bytes.fromhex("CF1F")
        data[empty[0]:empty[0] + 16] = slot
        _count(data, layout, 1, storage)
    done.append(f"{name} added" + (f" x{quantity}" if stack else "") + (f", {copies} copies" if copies > 1 else ""))


def _apply_items(data, items, changes, done):
    layout = _layout(data)
    records = {handle: offset for offset, handle, _ in layout["table"] if handle}

    def at(ref):
        offset = int(ref)
        for where, start, end in _regions(layout):
            if start <= offset < end and (offset - start) % 16 == 0 and u32(data, offset):
                handle, item_id = struct.unpack_from("<II", data, offset)
                base, level, infusion = _split(items, item_id) if handle & 0xF0000000 == WEAPON else (item_id, 0, 0)
                return offset, handle, base, level, infusion, items.get(base, (f"0x{item_id:08X}", "", 0, 0)), where
        raise SaveError("This item is no longer in the inventory.")

    for ref, quantity in (changes.get("quantities") or {}).items():
        offset, handle, _, _, _, item, _ = at(ref)
        if handle & 0xF0000000 != GOOD and item[1] != AMMO:
            raise SaveError("Only the quantity of goods can be changed.")
        struct.pack_into("<I", data, offset + 8, clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"{item[0]} x{quantity}")
    levels, infusions = changes.get("levels") or {}, changes.get("infusions") or {}
    for ref in {**levels, **infusions}:
        offset, handle, base, level, infusion, item, _ = at(ref)
        if base not in items or handle not in records:
            raise SaveError(f"{item[0]} cannot be upgraded.")
        item_id = _join(items, base, levels.get(ref, level), infusions.get(ref, infusion))
        struct.pack_into("<I", data, offset + 4, item_id)
        struct.pack_into("<I", data, records[handle] + 4, item_id)
        _, level, infusion = _split(items, item_id)
        done.append(f"{item[0]}: {INFUSIONS[infusion]} +{level}" if infusion else f"{item[0]} +{level}")
    # The record of a removed weapon stays in the item table: the game cleans it.
    for ref in changes.get("remove") or []:
        offset, _, _, _, _, item, where = at(ref)
        if where == "Key items":
            raise SaveError("Key items cannot be removed.")
        data[offset:offset + 16] = bytes(16)
        _count(data, layout, -1, where == "Storage box")
        done.append(f"{item[0]} removed")
    for item in changes.get("add") or []:
        _add(data, items, item, done)


def _apply_world(data, panels, done):
    layout = _layout(data)
    world = load_json(FOLDER, "world.json")
    for key, words in (("bonfires", ("lit", "not lit")), ("bosses", ("defeated", "alive"))):
        rows = {row[0]: row[1:] for row in world[key]}
        for name, value in (panels.get(key) or {}).items():
            if name not in rows:
                raise SaveError(f"Unknown entry {name}.")
            offset, bits, size = rows[name]
            at = layout["flags"] - 0x12 + offset
            current = int.from_bytes(data[at:at + size], "little")
            current = current | bits if int(value) else current & ~bits
            data[at:at + size] = current.to_bytes(size, "little")
            done.append(f"{name}: {words[0] if int(value) else words[1]}")


def apply(path, changes):
    file = _find(path, changes.get("character"))
    data = _read(file)
    size = len(data)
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
            number = clamp(value, 0, 999999999, key)
            struct.pack_into("<I", data, fixed + offset, number)
            done.append(f"{key} = {number}")
        elif key == "NG+":
            number = clamp(value, 0, 7, "New Game+")
            struct.pack_into("<H", data, layout["ng"], number)
            done.append(f"New Game+ = {number}")
    if any(key in STATS for key in fields):
        level = max(1, sum(stats.values()) - LEVEL_BASE)
        struct.pack_into("<H", data, fixed + LEVEL, level)
        done.append(f"Level = {level}")
    _apply_world(data, changes.get("panels") or {}, done)
    if any(changes.get(key) for key in ("quantities", "levels", "infusions", "remove", "add")):
        _apply_items(data, _items(), changes, done)
    if len(data) != size:
        raise SaveError("The save would change size: nothing was changed.")
    write_bytes(file, data[len(PREFIX):])
    return {"written": [file.name], "changes": done}


def catalog():
    out = {}
    for category, rows in load_json(FOLDER, "items.json").items():
        out[category] = [{"id": row[0], "name": row[1],
                          **({"levelMax": row[2]} if len(row) > 2 and row[2] else {}),
                          **({"infusable": True} if len(row) > 3 and row[3] else {})} for row in rows]
    return out
