"""Dark Souls II: Scholar of the First Sin (PS4 save, also played on PS5).

Character offsets from alfizari's Dark Souls 2 Save Editor
(https://github.com/alfizari/Dark-Souls-2-Save-Editor-PS4-PC, MIT), rewritten
without its window. Item names, bonfires and the layout of the game tables
from the DS2S-META project (MIT, Nordgaren and pseudostripy).

A decrypted PS4 save holds userdata0001 to userdata0010 (one character each,
with its inventory), userdata0011 to userdata0020 (the world of the same
character), userdata0021 (the game data, see params.py) and a backupNNNN copy
of some of them.

  - The attributes: every value stays in the game's range (a 20000 is refused by
    the game), the level follows them, and the copies in the world file and in
    backupNNNN change too.
  - The maximum HP is not in the character: the game computes it from the
    attributes with a table of its game data, so it is changed there.
  - Bonfires: the world file keeps the sorted bonfire IDs, then one byte for
    each: 0 (never lit) or 2 x intensity - 1.
"""
import struct

from common import (SaveError, backup_twin, clamp, decimal, field, load_json, more, mirror_to_backup, panel,
                    panel_entry, read_bytes, u16, u32, userdata_files, utf16_name, write_bytes)
from params import GameData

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
QUANTITY_MAX = 9999
STACKABLE = {"Goods", "Arrows and bolts", "Spells", "Upgrade materials", "Key items", "Gestures"}
UPGRADABLE = {"Weapons", "Armor"}
INFUSIONS = ["None", "Fire", "Magic", "Lightning", "Dark", "Poison", "Bleed", "Raw", "Enchanted", "Mundane"]
RING_DURABILITY = 120.0

GAME_DATA = "userdata0021"
OFFLINE = "Kept in the game data of the save, for every character. Play offline with it: other players do not have it."
BONFIRE_IDS = struct.pack("<4H", 2650, 4650, 10655, 10660)
BONFIRE_LEVELS = 0x200  # after the start of the ID list (256 IDs of two bytes)
BONFIRE_MAX = 99


def _items():
    """{item ID: (name, category, highest upgrade, durability)}"""
    items = {}
    for category, rows in load_json(FOLDER, "items.json").items():
        for item_id, name, *rest in rows:
            items[item_id] = (name, category, rest[0] if rest else 0, rest[1] if rest else RING_DURABILITY)
    return items


def _slot_files(path):
    return [file for file in userdata_files(path)
            if file.stat().st_size == SLOT_SIZE and file.name[8:].isdigit() and 1 <= int(file.name[8:]) <= 10]


def _game_data(file):
    path = file.with_name(GAME_DATA)
    if not path.is_file():
        return None
    try:
        return GameData(read_bytes(path))
    except (SaveError, struct.error, KeyError):
        return None


def _world(file):
    return file.with_name(f"userdata{int(file.name[8:]) + 10:04d}")


def _bonfire_start(world):
    return world.find(BONFIRE_IDS)


def _bonfire_ids(world, start):
    ids = []
    for index in range(256):
        value = u16(world, start + index * 2)
        if not value:
            break
        ids.append(value)
    return ids


def _panels(file, game, names):
    panels = []
    world_file = _world(file)
    if world_file.is_file():
        world = read_bytes(world_file)
        start = _bonfire_start(world)
        if start >= 0:
            known = {row[0]: row[1:] for row in load_json(FOLDER, "bonfires.json")["bonfires"]}
            entries = []
            for index, bonfire in enumerate(_bonfire_ids(world, start)):
                area, name = known.get(bonfire, ("Other", f"Bonfire {bonfire}"))
                entries.append(panel_entry(bonfire, name, (world[start + BONFIRE_LEVELS + index] + 1) // 2,
                                           group=area, maximum=BONFIRE_MAX))
            panels.append(panel("bonfires", "Bonfires", entries,
                                "Intensity of each bonfire: 0 is not found yet, 1 is lit, each Bonfire Ascetic adds 1. "
                                "Any value from 1 lets you travel there."))
    if game:
        spells = [panel_entry(row, names[row][0], uses, minimum=1, maximum=999)
                  for row, uses in game.spell_uses().items() if row in names]
        panels.append(panel("spellUses", "Spell uses after a rest", sorted(spells, key=lambda entry: entry["label"]),
                            f"What a bonfire gives back, whatever the Attunement. {OFFLINE}"))
        effects = []
        for key, ring, label, value, form, _ in game.ring_effects():
            ratio = form == "<f"
            effects.append(panel_entry(key, label, value, group=names.get(ring, (f"Ring {ring}",))[0],
                                       minimum=0, maximum=1000 if ratio else 30000, step=0.01 if ratio else 1))
        panels.append(panel("rings", "Ring effects", sorted(effects, key=lambda entry: entry["group"]),
                            f"(x) multiplies, (+) adds: Max HP 1.05 is +5%, 2 doubles it. {OFFLINE}"))
        panels.append(panel("limits", "Carry limit", [panel_entry("held", "Most of one item a character can carry",
                                                                  game.carry_limit(), minimum=99, maximum=QUANTITY_MAX)],
                            f"The game brings larger quantities back to this number. {OFFLINE}"))
    return panels


def _character(file, data, names, game):
    name = utf16_name(data, NAME)
    if not name or not all(ch.isprintable() for ch in name):
        return None
    stats = {key: u16(data, offset) for key, offset in STATS.items()}
    fields = [
        field("Name", name, group="Character", minimum=1, maximum=16),
        field("Souls", u32(data, SOULS), group="Character", maximum=999999999),
        field("NG+", u16(data, NG), group="Character", maximum=8, label="New Game+"),
    ]
    fields += [field(key, value, group="Attributes", minimum=1, maximum=99) for key, value in stats.items()]
    fields.append(field("Level", u32(data, LEVEL), group="Attributes", minimum=1, maximum=838, editable=False,
                        note="Follows the attributes (sum - 53)."))
    warnings = []
    in_range = all(1 <= value <= 99 for value in stats.values())
    if not in_range:
        warnings.append("Some attributes are above 99: the game does not accept them, so it keeps its own copy. Set them between 1 and 99.")
    if game and in_range:
        fields += [
            field("MaxHP", game.max_hp(stats), group="Game data", minimum=1, maximum=60000, label="Max HP",
                  note="The game computes it from the attributes."),
            field("MaxStamina", round(game.stamina(stats)), group="Game data", minimum=1, maximum=6000, label="Max stamina"),
            field("EquipLoad", round(game.equip_load(stats)), group="Game data", minimum=1, maximum=9999, label="Equip load"),
        ]
        warnings.append(f"Game data, spell uses and ring effects: {OFFLINE[0].lower()}{OFFLINE[1:]}")
    inventory = []
    for start, end in (INVENTORY, KEYS):
        for offset in range(start, end, 16):
            item_id, _, quantity, _ = struct.unpack_from("<IIII", data, offset)
            if not item_id:
                continue
            label, category, highest, _ = names.get(item_id, (f"Unknown item 0x{item_id:08X}", "Other", 0, 0))
            # Weapons, armor and rings keep their durability (a float) where goods keep a count.
            stack = category in STACKABLE
            item = {"ref": str(offset), "id": item_id, "name": label, "category": category,
                    "quantity": quantity if stack else 1, "max": QUANTITY_MAX if stack else 1, "editable": stack,
                    "removable": True}
            if category in UPGRADABLE and highest:
                item["level"], item["levelMax"] = data[offset + 12], highest
            if category == "Weapons":
                item["infusion"] = data[offset + 13]
            inventory.append(item)
    return {"id": file.name, "file": file.name, "name": name, "fields": fields, "inventory": inventory,
            "warnings": warnings, "canAdd": list(load_json(FOLDER, "items.json")), "infusions": INFUSIONS,
            "separateCopies": ["Weapons", "Armor", "Rings", "Spells", "Gestures"], "panels": _panels(file, game, names)}


def inspect(path):
    names = _items()
    characters = []
    for file in _slot_files(path):
        character = _character(file, read_bytes(file), names, _game_data(file))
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


def _add(data, names, item, done):
    item_id = int(item["id"])
    if item_id not in names:
        raise SaveError(f"Unknown item {item_id}.")
    name, category, highest, durability = names[item_id]
    quantity = clamp(item.get("quantity", 1), 1, QUANTITY_MAX, "Quantity")
    copies = clamp(item.get("copies", 1), 1, 99, "Copies")
    start, end = KEYS if category == "Key items" else INVENTORY
    if category in STACKABLE and not (category == "Spells" and copies > 1):
        for offset in range(start, end, 16):
            if u32(data, offset) == item_id:
                quantity = more(u32(data, offset + 8), quantity, QUANTITY_MAX)
                struct.pack_into("<I", data, offset + 8, quantity)
                done.append(f"{name} x{quantity}")
                return
    if category in STACKABLE:
        slot = struct.pack("<IIII", item_id, 0, quantity, 0)
    else:
        level = clamp(item.get("level", 0), 0, highest, "Upgrade")
        infusion = clamp(item.get("infusion", 0), 0, len(INFUSIONS) - 1, "Infusion") if category == "Weapons" else 0
        slot = struct.pack("<IIfBBH", item_id, 0, durability, level, infusion, 0)
        copies = max(copies, 1)
    for _ in range(copies):
        empty = next((offset for offset in range(start, end, 16) if u32(data, offset) == 0), None)
        if empty is None:
            raise SaveError("The inventory is full.")
        data[empty:empty + 16] = slot
    done.append(f"{name} added" + (f" x{quantity}" if category in STACKABLE else "") + (f", {copies} copies" if copies > 1 else ""))


def _edit_item(data, ref, names):
    offset = int(ref)
    if not any(start <= offset < end and (offset - start) % 16 == 0 for start, end in (INVENTORY, KEYS)) or not u32(data, offset):
        raise SaveError("This item is no longer in the inventory.")
    item_id = u32(data, offset)
    return offset, names.get(item_id, (f"0x{item_id:08X}", "Other", 0, 0))


def _apply_items(data, changes, names, done):
    for ref, quantity in (changes.get("quantities") or {}).items():
        offset, item = _edit_item(data, ref, names)
        if item[1] not in STACKABLE:
            raise SaveError("This item has no quantity to change.")
        struct.pack_into("<I", data, offset + 8, clamp(quantity, 1, QUANTITY_MAX, "Quantity"))
        done.append(f"{item[0]} x{quantity}")
    for ref, level in (changes.get("levels") or {}).items():
        offset, item = _edit_item(data, ref, names)
        data[offset + 12] = clamp(level, 0, item[2], f"Upgrade of {item[0]}")
        done.append(f"{item[0]} +{data[offset + 12]}")
    for ref, infusion in (changes.get("infusions") or {}).items():
        offset, item = _edit_item(data, ref, names)
        if item[1] != "Weapons":
            raise SaveError("Only weapons can be infused.")
        data[offset + 13] = clamp(infusion, 0, len(INFUSIONS) - 1, "Infusion")
        done.append(f"{item[0]}: {INFUSIONS[data[offset + 13]]} infusion")
    for ref in changes.get("remove") or []:
        offset, item = _edit_item(data, ref, names)
        data[offset:offset + 16] = bytes(16)
        done.append(f"{item[0]} removed")
    for item in changes.get("add") or []:
        _add(data, names, item, done)


def _apply_bonfires(file, wanted, done, written):
    world_file = _world(file)
    original = read_bytes(world_file)
    world = bytearray(original)
    start = _bonfire_start(world)
    if start < 0:
        raise SaveError("The bonfires of this character were not found.")
    ids = _bonfire_ids(world, start)
    known = {row[0]: row[2] for row in load_json(FOLDER, "bonfires.json")["bonfires"]}
    for key, value in wanted.items():
        if int(key) not in ids:
            raise SaveError(f"Unknown bonfire {key}.")
        name = known.get(int(key), f"Bonfire {key}")
        level = clamp(value, 0, BONFIRE_MAX, name)
        world[start + BONFIRE_LEVELS + ids.index(int(key))] = level * 2 - 1 if level else 0
        done.append(f"{name}: intensity {level}")
    _write_with_twin(world_file, original, world, written)


def _apply_game_data(game, stats, fields, panels, names, done):
    if "MaxHP" in fields:
        game.set_max_hp(stats, clamp(fields["MaxHP"], 1, 60000, "Max HP"))
        done.append(f"Max HP = {game.max_hp(stats)}")
    if "MaxStamina" in fields:
        game.set_stamina(stats, clamp(fields["MaxStamina"], 1, 6000, "Max stamina"))
        done.append(f"Max stamina = {fields['MaxStamina']}")
    if "EquipLoad" in fields:
        game.set_equip_load(stats, clamp(fields["EquipLoad"], 1, 9999, "Equip load"))
        done.append(f"Equip load = {fields['EquipLoad']}")
    for key, uses in (panels.get("spellUses") or {}).items():
        game.set_spell_uses(int(key), clamp(uses, 1, 999, "Spell uses"))
        done.append(f"{names.get(int(key), (key,))[0]}: {uses} uses after a rest")
    effects = {key: (ring, label, form, offset) for key, ring, label, _, form, offset in game.ring_effects()}
    for key, value in (panels.get("rings") or {}).items():
        if key not in effects:
            raise SaveError(f"Unknown ring effect {key}.")
        ring, label, form, offset = effects[key]
        name = names.get(ring, (f"Ring {ring}",))[0]
        number = decimal(value, 0, 1000, name) if form == "<f" else clamp(value, 0, 30000, name)
        game.put(form, offset, struct.unpack("<f", struct.pack("<f", number))[0] if form == "<f" else number)
        done.append(f"{name}: {label} {value}")
    if "held" in (panels.get("limits") or {}):
        game.set_carry_limit(clamp(panels["limits"]["held"], 99, QUANTITY_MAX, "Carry limit"))
        done.append(f"Carry limit = {panels['limits']['held']}")


def apply(path, changes):
    file = next((item for item in _slot_files(path) if item.name == changes.get("character")), None)
    if file is None:
        raise SaveError(f"{changes.get('character')} is not in this save.")
    names = _items()
    original = read_bytes(file)
    data = bytearray(original)
    name = utf16_name(data, NAME)
    old_stats = [u16(data, STATS[key]) for key in STAT_ORDER]
    stats = dict(zip(STAT_ORDER, old_stats))
    done, written = [], []
    fields = changes.get("fields") or {}
    panels = changes.get("panels") or {}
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
        elif key == "Souls":
            struct.pack_into("<I", data, SOULS, clamp(value, 0, 999999999, key))
            done.append(f"Souls = {value}")
        elif key == "NG+":
            struct.pack_into("<H", data, NG, clamp(value, 0, 8, "New Game+"))
            done.append(f"New Game+ = {value}")
    stats_changed = any(key in STATS for key in fields)
    if stats_changed or any(value > 99 for value in old_stats):
        for key in STAT_ORDER:
            stats[key] = min(max(stats[key], 1), 99)
            struct.pack_into("<H", data, STATS[key], stats[key])
        level = max(1, sum(stats.values()) - LEVEL_BASE)
        struct.pack_into("<I", data, LEVEL, level)
        done.append(f"Level = {level}")
    _apply_items(data, changes, names, done)

    # Everything is checked before the first file is written.
    game = None
    if any(key in fields for key in ("MaxHP", "MaxStamina", "EquipLoad")) or any(panels.get(key) for key in ("spellUses", "rings", "limits")):
        game = _game_data(file)
        if game is None:
            raise SaveError("This save has no game data (userdata0021): max HP, spell uses and rings cannot be changed.")
        _apply_game_data(game, stats, fields, panels, names, done)
        struct.pack_into("<I", data, HP, game.max_hp(stats))
        packed = game.pack() if game.changed else None
    if panels.get("bonfires"):
        _apply_bonfires(file, panels["bonfires"], done, written)
    _write_with_twin(file, original, data, written)
    if game and packed is not None:
        target = file.with_name(GAME_DATA)
        write_bytes(target, packed)
        written.append(target.name)
    # The attribute copies in the world file of this character (userdata00NN+10).
    if stats_changed:
        world = _world(file)
        for target in (world, backup_twin(world)):
            if target and target.is_file():
                blob = read_bytes(target)
                copies = _stat_copies(blob, name)
                for index in copies:
                    struct.pack_into("<9H", blob, index, *[stats[key] for key in STAT_ORDER])
                if copies:
                    write_bytes(target, blob)
                    if target.name not in written:
                        written.append(target.name)
    return {"written": written, "changes": done}


def catalog():
    return {category: [{"id": row[0], "name": row[1], **({"levelMax": row[2]} if len(row) > 2 else {})} for row in rows]
            for category, rows in load_json(FOLDER, "items.json").items()}
