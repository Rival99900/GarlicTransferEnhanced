"""Dark Souls: Remastered (PS4 save, also played on PS5).

Character offsets from alfizari's Dark Souls Remastered Save Editor
(https://github.com/alfizari/Dark-Souls-Remastered-Save-Editor, Apache-2.0),
rewritten without its window. Item lists, upgrades and infusions from
DSR-Gadget (https://github.com/JKAnderson/DSR-Gadget, GPL-3.0).

Changes from the first editor, as the Apache License asks: everything is found
from the marker after the attributes instead of a fixed PS4 header of 0x14
bytes (some saves have 0x10: "Nothing shows up"), and the item list is read
from its real start to its real end. That list is 2048 slots of 28 bytes: 64
for the key items, then the others; an empty slot can sit between two items.
The game keeps the number of items before it and the last slot used after it.
"""
import os
import struct

from common import (SaveError, backup_twin, clamp, field, load_json, more, mirror_to_backup, panel, panel_entry,
                    read_bytes, u32, userdata_files, utf16_name, write_bytes)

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

ITEM_COUNT = 0x14D  # after the marker: items, key items, number of slots, then the list
LIST = 0x159
SLOTS, KEY_SLOTS, SLOT = 2048, 64, 28
EMPTY = 0xFFFFFFFF
WEAPON, ARMOR, RING, GOOD = 0x00000000, 0x10000000, 0x20000000, 0x40000000
KINDS = {"Weapons": WEAPON, "Shields": WEAPON, "Armor": ARMOR, "Rings": RING,
         "Consumables": GOOD, "Spells": GOOD, "Upgrade materials": GOOD, "Key items": GOOD}
QUANTITY_MAX = 9999

# DSR-Gadget: what an item can become.
UNIQUE, ARMOR_10, INFUSABLE, RESTRICTED, PYRO, PYRO_ASCENDED = 1, 2, 3, 4, 5, 6
INFUSIONS = ["Normal", "Crystal", "Lightning", "Raw", "Magic", "Enchanted", "Divine", "Occult", "Fire", "Chaos"]
INFUSION_LEVELS = [15, 5, 5, 5, 10, 5, 10, 5, 10, 5]
NOT_FOR_RESTRICTED = {3, 5, 7, 9}  # shields and crossbows

# Fast travel, after the marker: the Lordvessel, then the known bonfires.
WARP = 0x1F015
WARP_ALL = ((0x1EFD2, 0xF0), (0x1EFD3, 0xFF), (0x1EFD4, 0xFF))


def _marker(data):
    index = data.find(MARKER)
    if index < 0x200:
        raise SaveError("Not a Dark Souls: Remastered character.")
    return index


def _items():
    """{(kind, item ID): (name, category, upgrade type)}"""
    items = {}
    data = load_json(FOLDER, "items.json")
    for category, item_id, name in data["Names only"]:
        kind = KINDS[category]
        items[(kind, item_id)] = (name, category, 0)
    for category, kind in KINDS.items():
        for item_id, name, upgrade in data[category]:
            items[(kind, item_id)] = (name, category, upgrade)
    return items


def _highest(upgrade, infusion=0):
    if upgrade == UNIQUE:
        return 5
    if upgrade == ARMOR_10:
        return 10
    if upgrade in (INFUSABLE, RESTRICTED):
        return INFUSION_LEVELS[infusion]
    return {PYRO: 15, PYRO_ASCENDED: 5}.get(upgrade, 0)


def _split(items, kind, item_id):
    """(base ID, level, infusion) of a weapon or armor ID: 201305 is 201000 (Longsword), Raw, +5."""
    if (kind, item_id) in items or kind not in (WEAPON, ARMOR):
        return item_id, 0, 0
    base = item_id - item_id % 1000
    if (kind, base) not in items:
        return item_id, 0, 0
    rest = item_id - base
    if items[(kind, base)][2] in (PYRO, PYRO_ASCENDED):
        return base, rest // 100, 0
    return base, rest % 100, rest // 100


def _join(items, kind, base, level, infusion):
    name, _, upgrade = items[(kind, base)]
    infusion = clamp(infusion, 0, len(INFUSIONS) - 1, "Infusion")
    if infusion and upgrade not in (INFUSABLE, RESTRICTED):
        raise SaveError(f"{name} cannot be infused.")
    if upgrade == RESTRICTED and infusion in NOT_FOR_RESTRICTED:
        raise SaveError(f"{name} cannot get the {INFUSIONS[infusion]} infusion.")
    level = clamp(level, 0, _highest(upgrade, infusion), f"Upgrade of {name}")
    if upgrade in (PYRO, PYRO_ASCENDED):
        return base + level * 100
    return base + infusion * 100 + level


def _slots(data, marker, first=0, last=SLOTS):
    start = marker + LIST
    for index in range(first, last):
        yield index, start + index * SLOT


def _empty(data, offset):
    return u32(data, offset) == EMPTY or u32(data, offset + 4) == EMPTY


def _check_list(data, marker):
    if u32(data, marker + LIST - 4) != SLOTS or marker + LIST + SLOTS * SLOT > len(data):
        raise SaveError("The inventory of this character was not found.")


def _character(file, data, items):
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
        field("HP", u32(data, marker + HP + 4), group="Character", minimum=1, maximum=999999999, note="Maximum HP."),
        field("Stamina", u32(data, marker + STAMINA + 4), group="Character", minimum=1, maximum=999999999, note="Maximum stamina."),
        field("NG+", data[marker + NG], group="Character", maximum=7, label="New Game+"),
    ]
    inventory = []
    warnings = []
    try:
        _check_list(data, marker)
        for _, offset in _slots(data, marker):
            if _empty(data, offset):
                continue
            kind, item_id, quantity = u32(data, offset) & 0xF0000000, u32(data, offset + 4), u32(data, offset + 8)
            base, level, infusion = _split(items, kind, item_id)
            label, category, upgrade = items.get((kind, base), (f"Unknown item {item_id}", "Other", 0))
            goods = kind == GOOD
            item = {"ref": str(offset), "id": item_id, "category": category, "name": label,
                    "quantity": quantity if goods else 1, "max": QUANTITY_MAX if goods else 1, "editable": goods,
                    "removable": base != 900000}  # 900000 is "Fists": an empty hand, not an item
            if _highest(upgrade, infusion):
                item["level"], item["levelMax"] = level, _highest(upgrade, infusion)
            if upgrade in (INFUSABLE, RESTRICTED):
                item["infusion"] = infusion
            if item["removable"]:
                inventory.append(item)
    except SaveError as error:
        warnings.append(str(error))
    if any(value > 99 for value in stats.values()):
        warnings.append("Some attributes are above 99: the game does not accept them. Set them between 1 and 99.")
    world = panel("world", "Fast travel", [
        panel_entry("warp", "Warp between bonfires (Lordvessel)", int(data[marker + WARP] != 0), toggle=True),
        panel_entry("warpAll", "Every warp destination", int(all(data[marker + at] == value for at, value in WARP_ALL)), toggle=True),
    ])
    return {"id": file.name, "file": file.name, "name": name, "fields": fields, "inventory": inventory,
            "warnings": warnings, "canAdd": list(KINDS), "infusions": INFUSIONS, "infusionLevels": INFUSION_LEVELS,
            "separateCopies": ["Weapons", "Shields", "Armor", "Rings", "Spells"], "panels": [world]}


def inspect(path):
    items = _items()
    characters = []
    for file in userdata_files(path):
        data = read_bytes(file)
        try:
            character = _character(file, data, items)
        except (SaveError, struct.error, IndexError):
            continue
        if character:
            characters.append(character)
    if not characters:
        raise SaveError("No Dark Souls: Remastered character found: choose the decrypted save folder (userdata files).")
    return {"editor": "dark-souls-1", "characters": characters}


def _used(data, marker):
    return [index for index, offset in _slots(data, marker) if not _empty(data, offset)]


def _counters(data, marker, before):
    """The number of items (all, then key items) and the last slot used, as
    the game keeps them: moved by what changed, never counted again."""
    used = _used(data, marker)
    for offset, change in ((ITEM_COUNT, len(used) - len(before)),
                           (ITEM_COUNT + 4, sum(index < KEY_SLOTS for index in used) - sum(index < KEY_SLOTS for index in before))):
        struct.pack_into("<I", data, marker + offset, max(0, u32(data, marker + offset) + change))
    last = marker + LIST + SLOTS * SLOT
    struct.pack_into("<I", data, last, max(u32(data, last), max(used, default=0)))


def _add(data, marker, items, item, done):
    category = item.get("category")
    kind = KINDS.get(category)
    base = int(item["id"])
    if kind is None or (kind, base) not in items:
        raise SaveError(f"Unknown item {base}.")
    name = items[(kind, base)][0]
    quantity = clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity") if kind == GOOD else 1
    copies = clamp(item.get("copies", 1), 1, 99, "Copies")
    item_id = _join(items, kind, base, item.get("level", 0), item.get("infusion", 0)) if kind in (WEAPON, ARMOR) else base
    if kind == GOOD and not (category == "Spells" and copies > 1):
        for _, offset in _slots(data, marker):
            if not _empty(data, offset) and u32(data, offset) & 0xF0000000 == GOOD and u32(data, offset + 4) == item_id:
                quantity = more(u32(data, offset + 8), quantity, QUANTITY_MAX)
                struct.pack_into("<I", data, offset + 8, quantity)
                done.append(f"{name} x{quantity}")
                return
    first, last = (0, KEY_SLOTS) if category == "Key items" else (KEY_SLOTS, SLOTS)
    # Same durability as another copy, or a value every weapon and armor accepts.
    durability = 0 if kind in (GOOD, RING) else 100
    for _, offset in _slots(data, marker):
        if not _empty(data, offset) and kind in (WEAPON, ARMOR) and u32(data, offset) == kind and u32(data, offset + 4) // 1000 == base // 1000:
            durability = u32(data, offset + 20)
            break
    for _ in range(copies):
        free = next(((index, offset) for index, offset in _slots(data, marker, first, last) if _empty(data, offset)), None)
        if free is None:
            raise SaveError("The inventory is full.")
        index, offset = free
        sort = int.from_bytes(os.urandom(2), "little") << 12 | index
        struct.pack_into("<7I", data, offset, kind, item_id, quantity, sort, 1, durability, 0)
    done.append(f"{name} added" + (f" x{quantity}" if kind == GOOD else "") + (f", {copies} copies" if copies > 1 else ""))


def _apply_items(data, marker, items, changes, done):
    start = marker + LIST
    before = _used(data, marker)

    def at(ref):
        offset = int(ref)
        if not start <= offset < start + SLOTS * SLOT or (offset - start) % SLOT or _empty(data, offset):
            raise SaveError("This item is no longer in the inventory.")
        kind = u32(data, offset) & 0xF0000000
        base, level, infusion = _split(items, kind, u32(data, offset + 4))
        return offset, kind, base, level, infusion, items.get((kind, base), (f"Item {base}", "Other", 0))[0]

    for ref, quantity in (changes.get("quantities") or {}).items():
        offset, kind, _, _, _, name = at(ref)
        if kind != GOOD:
            raise SaveError("Only the quantity of goods can be changed.")
        struct.pack_into("<I", data, offset + 8, clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"{name} x{quantity}")
    levels, infusions = changes.get("levels") or {}, changes.get("infusions") or {}
    for ref in {**levels, **infusions}:
        offset, kind, base, level, infusion, name = at(ref)
        if (kind, base) not in items:
            raise SaveError(f"{name} cannot be upgraded.")
        infusion = clamp(infusions.get(ref, infusion), 0, len(INFUSIONS) - 1, "Infusion")
        level = levels.get(ref, min(level, _highest(items[(kind, base)][2], infusion)))
        struct.pack_into("<I", data, offset + 4, _join(items, kind, base, level, infusion))
        done.append(f"{name}: {INFUSIONS[infusion]} +{level}" if infusion else f"{name} +{level}")
    for ref in changes.get("remove") or []:
        offset, _, _, _, _, name = at(ref)
        index = (offset - start) // SLOT
        struct.pack_into("<7I", data, offset, EMPTY, EMPTY, 0, index, 0, EMPTY, 0)
        done.append(f"{name} removed")
    for item in changes.get("add") or []:
        _add(data, marker, items, item, done)
    _counters(data, marker, before)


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
            number = clamp(value, 1, 999999999, key)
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
    if any(changes.get(key) for key in ("quantities", "levels", "infusions", "remove", "add")):
        _check_list(data, marker)
        _apply_items(data, marker, _items(), changes, done)
    world = (changes.get("panels") or {}).get("world") or {}
    if "warpAll" in world:
        for at, value in WARP_ALL:
            data[marker + at] = value if int(world["warpAll"]) else 0
        done.append(f"Every warp destination: {'yes' if int(world['warpAll']) else 'no'}")
    if "warp" in world or int(world.get("warpAll", 0)):
        on = int(world.get("warp", 1))
        data[marker + WARP] = 0x22 if on else 0
        done.append(f"Warp between bonfires: {'yes' if on else 'no'}")
    write_bytes(file, data)
    written = [file.name]
    twin = backup_twin(file)
    if twin and mirror_to_backup(original, data, twin):
        written.append(twin.name)
    return {"written": written, "changes": done}


def catalog():
    data = load_json(FOLDER, "items.json")
    out = {}
    for category, kind in KINDS.items():
        out[category] = [{"id": item_id, "name": name, **({"levelMax": _highest(upgrade)} if _highest(upgrade) else {}),
                          **({"infusable": True} if upgrade in (INFUSABLE, RESTRICTED) else {})}
                         for item_id, name, upgrade in data[category]]
    return out
