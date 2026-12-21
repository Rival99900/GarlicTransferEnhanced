"""Elden Ring (PS4 and PS5 saves, memory.dat).

Offsets and item tables from alfizari's Elden Ring Save Editor
(https://github.com/alfizari/Elden-Ring-Save-Editor, MIT), rewritten without
its window.

memory.dat: a 0x70-byte header, ten character slots of 0x280000 bytes, then
the profile and the regulation. The PS4 and PS5 games use the same file. The
item table of a slot starts at 0x10 in older saves and at 0x20 in newer ones:
the start is the one where the attributes match the level (level = sum of the
eight attributes - 79), so nothing is shown or written from a wrong offset.

A slot is read in two parts: the 5120 entries of the item table (21 bytes for
a weapon, 16 for an armor piece, 8 for the rest) and what follows, the body.
A new weapon takes an empty entry, the body moves by a few bytes, taken from
the unused end of the slot. Every offset below is in the body.
"""
import struct

from common import (SaveError, clamp, field, load_json, more, panel, panel_entry, read_bytes, u32, utf16_name,
                    write_bytes)
from pathlib import Path

FOLDER = None  # set by run.py
HEADER = 0x70
SLOT = 0x280000
SLOTS = 10
TABLE_STARTS = (0x20, 0x10)
TABLE_ENTRIES = 5120
WEAPON, ARMOR, TALISMAN, GOOD, ASH = 0x80000000, 0x90000000, 0xA0000000, 0xB0000000, 0xC0000000
RECORD = {WEAPON: 21, ARMOR: 16}
FREE_ENTRY = bytes.fromhex("00000000FFFFFFFF")

NAME = 0x94
MAGIC = 0x1AF
STATS = {"Vigor": -379, "Mind": -375, "Endurance": -371, "Strength": -367, "Dexterity": -363,
         "Intelligence": -359, "Faith": -355, "Arcane": -351}
GAUGES = {"HP": -423, "FP": -411, "Stamina": -395}  # current, maximum and base maximum
LEVEL = -335
RUNES = -331
LEVEL_BASE = 79
NG_MARK = bytes.fromhex("FF FF FF FF 00 00 00 00 00 00 00 00 00 01")
NG_DISTANCE = -280

INVENTORY = (MAGIC + 505, MAGIC + 505 + 2688 * 12)
KEY_ITEMS = (MAGIC + 32765, MAGIC + 32765 + 384 * 12)
COUNTERS = (MAGIC + 501, MAGIC + 37373, MAGIC + 37377)  # items, next equipment index, next sort index
STORAGE_ITEMS = 1920

QUANTITY_MAX = 9999
UNARMED = 110000
NOTHING = {UNARMED, 0x10000000 + 10000, 0x10000000 + 10100, 0x10000000 + 10200, 0x10000000 + 10300}
AFFINITIES = ["Standard", "Heavy", "Keen", "Quality", "Fire", "Flame Art", "Lightning", "Sacred", "Magic", "Cold",
              "Poison", "Blood", "Occult"]
AMMO = "Arrows and bolts"
NAMES_ONLY = "Names only"  # flasks, notes... shown in the inventory, not offered to add
KINDS = {"Weapons": WEAPON, AMMO: WEAPON, "Armor": ARMOR, "Talismans": TALISMAN, "Ashes of War": ASH}
CATEGORY = {WEAPON: "Weapons", ARMOR: "Armor", TALISMAN: "Talismans", GOOD: "Other goods", ASH: "Ashes of War"}


def _memory(path):
    path = Path(path)
    if path.is_dir():
        path = path / "memory.dat"
    if not path.is_file():
        raise SaveError("memory.dat was not found: choose the decrypted Elden Ring save.")
    data = read_bytes(path)
    if len(data) < HEADER + SLOT * SLOTS:
        raise SaveError("memory.dat is too small for an Elden Ring save.")
    return path, data


class Slot:
    """One character slot: its item table (a list of entries) and its body."""

    def __init__(self, data):
        for start in TABLE_STARTS:
            self.head = data[:start]
            self.entries = []
            offset = start
            for _ in range(TABLE_ENTRIES):
                handle = u32(data, offset)
                size = RECORD.get(handle & 0xF0000000, 8) if handle else 8
                self.entries.append(bytes(data[offset:offset + size]))
                offset += size
            self.body = data[offset:]
            stats = [u32(self.body, MAGIC + at) for at in STATS.values()]
            if all(1 <= value <= 99 for value in stats) and u32(self.body, MAGIC + LEVEL) == sum(stats) - LEVEL_BASE:
                break
        else:
            raise SaveError("This character slot does not look like an Elden Ring character.")
        self.handles = {}
        for index, entry in enumerate(self.entries):
            if u32(entry, 0):
                self.handles[u32(entry, 0)] = index
        self._walk()

    def _walk(self):
        """Follows the parts of the body that change size, up to the last one the game reads."""
        body = self.body
        at = 0x1B0 + 0xD0 + 0x58 + 0x1C + 0x58 + 0x58 + 0x9010 + 0x74 + 0x8C + 0x18
        at += u32(body, at) * 8 + 4                            # equipped projectiles
        at += 0x9C + 0xC + 0x12F
        self.storage = at
        at += 0x6010 + 0x100
        at += u32(body, at) * 4 + 4                            # visited regions
        at += 0x29 + 0x4C + 0x1008 + 0x34 + 0x1B588 + 0x408 + 0x1D
        self.flags = at
        at += 0x1BF99F + 1
        for _ in range(5):
            at += 4 + u32(body, at)
            if at > len(body):
                raise SaveError("This character has an unknown layout: nothing was changed.")
        self.end = at + 0x3F + 8 + 5 + 0x20004 + 0xC + 0xC + 0x10 + 8 + 0x20 + 0x32 + 0x80

    def item_id(self, handle):
        if handle & 0xF0000000 in (GOOD, TALISMAN):
            return handle
        return u32(self.entries[self.handles[handle]], 4) if handle in self.handles else 0

    def set_item_id(self, handle, item_id):
        entry = bytearray(self.entries[self.handles[handle]])
        struct.pack_into("<I", entry, 4, item_id)
        self.entries[self.handles[handle]] = bytes(entry)

    def new_entry(self, kind, item_id):
        """Adds a weapon, an armor piece or an ash of war to the item table; returns its handle."""
        first_weapon = next((index for index, entry in enumerate(self.entries) if len(entry) == RECORD[WEAPON]), 0)
        places = range(first_weapon) if kind == ASH else range(first_weapon + 1, len(self.entries))
        place = next((index for index in places if self.entries[index] == FREE_ENTRY), None)
        number = max((handle & 0xFFFF for handle in self.handles), default=0) + 1
        if place is None or number > 0xFFFF:
            raise SaveError("The game has no room for another weapon, armor piece or ash of war.")
        handle = kind | 0x800000 | number
        self.entries[place] = struct.pack("<II", handle, item_id).ljust(RECORD.get(kind, 8), b"\0")
        self.handles[handle] = place
        return handle

    def to_bytes(self):
        out = self.head + b"".join(self.entries)
        room = SLOT - len(out)
        if self.end > room:
            raise SaveError("This character has no room for that many weapons and armor pieces.")
        return out + self.body[:room].ljust(room, b"\0")

    def regions(self):
        return (("", *INVENTORY), ("Key items", *KEY_ITEMS),
                ("Storage box", self.storage + 4, self.storage + 4 + STORAGE_ITEMS * 12))


def _items():
    """{item ID: (name, category, highest upgrade, can change affinity)}. A good or a
    talisman uses its inventory handle as an ID (the plain numbers overlap)."""
    items = {}
    for category, rows in load_json(FOLDER, "items.json").items():
        kind = KINDS.get(category, GOOD)
        for item_id, name, *rest in rows:
            category = CATEGORY[GOOD] if category == NAMES_ONLY else category
            items[item_id | kind if kind in (GOOD, TALISMAN) else item_id] = (name, category, *(rest or (0, 0)))
    return items


def _split(items, item_id):
    """(base ID, level, affinity) of a weapon ID: 2000825 is 2000000 (Longsword), Magic, +25."""
    rest = item_id % 10000
    if item_id in items or item_id - rest not in items or rest >= len(AFFINITIES) * 100 or rest % 100 > 25:
        return item_id, 0, 0
    return item_id - rest, rest % 100, rest // 100


def _join(items, base, level, affinity):
    name, category, highest, affinities = items[base]
    if category != "Weapons":
        return base
    affinity = clamp(affinity, 0, len(AFFINITIES) - 1, "Affinity")
    if affinity and not affinities:
        raise SaveError(f"The affinity of {name} cannot change.")
    return base + affinity * 100 + clamp(level, 0, highest, f"Upgrade of {name}")


def _world(slot):
    world = load_json(FOLDER, "world.json")
    panels = []
    for key, title, note in (
            ("graces", "Sites of Grace", "A lit grace can be used for fast travel."),
            ("maps", "Map fragments", None),
            ("whetblades", "Whetblades", None),
            ("cookbooks", "Cookbooks", None),
            ("bosses", "Bosses defeated", "Only the boss is marked: its reward is not added. Keep the backup.")):
        entries = [panel_entry(flag, name, slot.body[slot.flags + offset] >> bit & 1, toggle=True)
                   for flag, name, offset, bit in world[key]]
        panels.append(panel(key, title, entries, note))
    return panels


def _inventory(slot, items):
    inventory = []
    for where, start, end in slot.regions():
        for offset in range(start, end, 12):
            handle, quantity, _ = struct.unpack_from("<III", slot.body, offset)
            kind = handle & 0xF0000000
            item_id = slot.item_id(handle) if handle and kind in CATEGORY else 0
            if not item_id or item_id in NOTHING:
                continue
            base, level, affinity = _split(items, item_id) if kind == WEAPON else (item_id, 0, 0)
            name, category, highest, affinities = items.get(
                base, (f"Unknown item 0x{item_id:08X}", CATEGORY[kind], 0, 0))
            stack = kind == GOOD or category == AMMO
            item = {"ref": str(offset), "id": item_id, "name": name, "category": category,
                    "quantity": quantity, "max": max(QUANTITY_MAX, quantity) if stack else 1, "editable": stack,
                    "removable": where != "Key items"}
            if where:
                item["where"] = where
            if highest:
                item["level"], item["levelMax"] = level, max(level, highest)
            if affinities:
                item["infusion"] = affinity
            inventory.append(item)
    return inventory


def inspect(path):
    path, data = _memory(path)
    items = _items()
    characters = []
    for index in range(SLOTS):
        try:
            slot = Slot(data[HEADER + index * SLOT:HEADER + (index + 1) * SLOT])
        except (SaveError, struct.error, IndexError):
            continue
        body = slot.body
        name = utf16_name(body, NAME)
        if not name:
            continue
        fields = [field("Name", name, group="Character", minimum=1, maximum=16)]
        fields += [field(key, u32(body, MAGIC + at), group="Attributes", minimum=1, maximum=99) for key, at in STATS.items()]
        fields.append(field("Level", u32(body, MAGIC + LEVEL), group="Attributes", minimum=1, maximum=713, editable=False,
                            note="Follows the attributes (sum - 79)."))
        fields.append(field("Runes", u32(body, MAGIC + RUNES), group="Character", maximum=999999999))
        fields += [field(key, u32(body, MAGIC + at), group="Character", maximum=1000000000,
                         note="The game can compute it again from the attributes.") for key, at in GAUGES.items()]
        ng = body.find(NG_MARK)
        if ng > 0:
            fields.append(field("NG+", body[ng + NG_DISTANCE], group="Character", maximum=7, label="New Game+"))
        characters.append({"id": str(index), "file": "memory.dat", "slot": index + 1, "name": name,
                           "fields": fields, "inventory": _inventory(slot, items),
                           "canAdd": list(catalog()), "infusions": AFFINITIES,
                           "infusionLabel": "Affinity", "separateCopies": ["Weapons", "Armor", "Talismans", "Ashes of War"],
                           "panels": _world(slot),
                           "warnings": ["The load screen keeps the old level until the game saves again."]})
    if not characters:
        raise SaveError("No Elden Ring character found in this memory.dat.")
    return {"editor": "elden-ring", "characters": characters}


def _apply_fields(slot, fields, done):
    body = slot.body
    stats = {key: u32(body, MAGIC + at) for key, at in STATS.items()}
    for key, value in fields.items():
        if key in STATS:
            stats[key] = clamp(value, 1, 99, key)
            struct.pack_into("<I", body, MAGIC + STATS[key], stats[key])
            done.append(f"{key} = {stats[key]}")
        elif key == "Name":
            name = str(value).strip()
            if not 1 <= len(name) <= 16:
                raise SaveError("The name must have 1 to 16 characters.")
            body[NAME:NAME + 32] = name.encode("utf-16-le").ljust(32, b"\0")
            done.append(f"Name = {name}")
        elif key == "Runes":
            number = clamp(value, 0, 999999999, "Runes")
            struct.pack_into("<I", body, MAGIC + RUNES, number)
            done.append(f"Runes = {number}")
        elif key in GAUGES:
            number = clamp(value, 1, 1000000000, key)
            struct.pack_into("<III", body, MAGIC + GAUGES[key], number, number, number)
            done.append(f"{key} = {number}")
        elif key == "NG+":
            ng = body.find(NG_MARK)
            if ng > 0:
                body[ng + NG_DISTANCE] = clamp(value, 0, 7, "New Game+")
                done.append(f"New Game+ = {value}")
    if any(key in STATS for key in fields):
        level = sum(stats.values()) - LEVEL_BASE
        struct.pack_into("<I", body, MAGIC + LEVEL, level)
        done.append(f"Level = {level}")


def _apply_world(slot, panels, done):
    world = load_json(FOLDER, "world.json")
    for key, words in (("graces", ("lit", "not lit")), ("maps", ("found", "not found")),
                       ("whetblades", ("found", "not found")), ("cookbooks", ("found", "not found")),
                       ("bosses", ("defeated", "alive"))):
        rows = {str(row[0]): row[1:] for row in world[key]}
        for flag, value in (panels.get(key) or {}).items():
            if str(flag) not in rows:
                raise SaveError(f"Unknown entry {flag}.")
            name, offset, bit = rows[str(flag)]
            if int(value):
                slot.body[slot.flags + offset] |= 1 << bit
            else:
                slot.body[slot.flags + offset] &= ~(1 << bit) & 0xFF
            done.append(f"{name}: {words[0] if int(value) else words[1]}")


def _count(slot, change):
    """One more or one less item in the inventory; the two indexes only grow."""
    for offset in COUNTERS if change > 0 else COUNTERS[:1]:
        struct.pack_into("<I", slot.body, offset, max(0, u32(slot.body, offset) + change))


def _count_storage(slot, change):
    struct.pack_into("<I", slot.body, slot.storage, max(0, u32(slot.body, slot.storage) + change))
    if change > 0:
        second, third = slot.storage + 0x6008, slot.storage + 0x600C
        struct.pack_into("<I", slot.body, second, u32(slot.body, second) + 1 if u32(slot.body, second) else 0x80)
        struct.pack_into("<I", slot.body, third, u32(slot.body, third) + 1)


def _place(slot, handle, quantity):
    """Puts an item in the inventory, or in the storage box once it is full."""
    storage = slot.regions()[2][1:]
    for (start, end), count in ((INVENTORY, _count), (storage, _count_storage)):
        free, highest = [], 0
        for offset in range(start, end, 12):
            if u32(slot.body, offset):
                highest = max(highest, u32(slot.body, offset + 8))
            elif len(free) < 2:
                free.append(offset)
        if len(free) == 2:
            if start == INVENTORY[0]:
                highest = max([highest] + [u32(slot.body, offset + 8) for offset in range(*KEY_ITEMS, 12)
                                           if u32(slot.body, offset)])
            struct.pack_into("<III", slot.body, free[0], handle, quantity, highest + 2)
            count(slot, 1)
            return
    raise SaveError("The inventory and the storage box are full.")


def _add(slot, items, item, done):
    base = int(item["id"])
    if base not in items:
        raise SaveError(f"Unknown item {base}.")
    name, category = items[base][:2]
    kind = KINDS.get(category, GOOD)
    stack = kind == GOOD or category == AMMO
    quantity = clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity") if stack else 1
    copies = 1 if stack else clamp(item.get("copies", 1), 1, 99, "Copies")
    item_id = _join(items, base, item.get("level", 0), item.get("infusion", 0))
    if stack:
        for start, end in (INVENTORY, KEY_ITEMS):
            for offset in range(start, end, 12):
                handle = u32(slot.body, offset)
                if handle and handle & 0xF0000000 == kind and slot.item_id(handle) == item_id:
                    quantity = more(u32(slot.body, offset + 4), quantity, QUANTITY_MAX)
                    struct.pack_into("<I", slot.body, offset + 4, quantity)
                    done.append(f"{name} x{quantity}")
                    return
    for _ in range(copies):
        _place(slot, item_id if kind in (GOOD, TALISMAN) else slot.new_entry(kind, item_id), quantity)
    done.append(f"{name} added" + (f" x{quantity}" if stack else "") + (f", {copies} copies" if copies > 1 else ""))


def _apply_items(slot, items, changes, done):
    body = slot.body

    def at(ref):
        offset = int(ref)
        for where, start, end in slot.regions():
            if start <= offset < end and (offset - start) % 12 == 0 and u32(body, offset):
                handle = u32(body, offset)
                item_id = slot.item_id(handle)
                base, level, affinity = _split(items, item_id) if handle & 0xF0000000 == WEAPON else (item_id, 0, 0)
                return offset, handle, base, level, affinity, items.get(base, (f"0x{item_id:08X}", "", 0, 0)), where
        raise SaveError("This item is no longer in the inventory.")

    for ref, quantity in (changes.get("quantities") or {}).items():
        offset, handle, _, _, _, item, _ = at(ref)
        if handle & 0xF0000000 != GOOD and item[1] != AMMO:
            raise SaveError("Only the quantity of goods can be changed.")
        struct.pack_into("<I", body, offset + 4, clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"{item[0]} x{quantity}")
    levels, affinities = changes.get("levels") or {}, changes.get("infusions") or {}
    for ref in {**levels, **affinities}:
        _, handle, base, level, affinity, item, _ = at(ref)
        if base not in items or handle not in slot.handles:
            raise SaveError(f"{item[0]} cannot be upgraded.")
        item_id = _join(items, base, levels.get(ref, level), affinities.get(ref, affinity))
        slot.set_item_id(handle, item_id)
        _, level, affinity = _split(items, item_id)
        done.append(f"{item[0]}: {AFFINITIES[affinity]} +{level}" if affinity else f"{item[0]} +{level}")
    # The entry of a removed weapon stays in the item table: the game cleans it.
    for ref in changes.get("remove") or []:
        offset, _, _, _, _, item, where = at(ref)
        if where == "Key items":
            raise SaveError("Key items cannot be removed.")
        body[offset:offset + 12] = bytes(12)
        (_count_storage if where else _count)(slot, -1)
        done.append(f"{item[0]} removed")
    for item in changes.get("add") or []:
        _add(slot, items, item, done)


def apply(path, changes):
    path, data = _memory(path)
    index = clamp(changes.get("character", -1), 0, SLOTS - 1, "Character")
    start = HEADER + index * SLOT
    slot = Slot(data[start:start + SLOT])
    done = []
    _apply_fields(slot, changes.get("fields") or {}, done)
    _apply_world(slot, changes.get("panels") or {}, done)
    if any(changes.get(key) for key in ("quantities", "levels", "infusions", "remove", "add")):
        _apply_items(slot, _items(), changes, done)
    written = slot.to_bytes()
    Slot(written)  # the edited slot must still read
    data[start:start + SLOT] = written
    write_bytes(path, data)
    return {"written": [path.name], "changes": done}


def catalog():
    out = {}
    for category, rows in load_json(FOLDER, "items.json").items():
        if category == NAMES_ONLY:
            continue
        kind = KINDS.get(category, GOOD)
        out[category] = [{"id": row[0] | kind if kind in (GOOD, TALISMAN) else row[0], "name": row[1],
                          **({"levelMax": row[2]} if len(row) > 2 and row[2] else {}),
                          **({"infusable": True} if len(row) > 3 and row[3] else {})} for row in rows]
    return out
