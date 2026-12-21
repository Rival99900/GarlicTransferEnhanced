"""Elden Ring Nightreign (PS4 and PS5 saves, memory.dat).

Layout, relic and effect tables from alfizari's Nightreign Relic Editor
(https://github.com/alfizari/Elden-Ring-Nightreign-Save-Editor, MIT),
rewritten without its window.

memory.dat: a 0x80-byte header starting with 4B 01 34 1B, ten character
slots of 0x100000 bytes, then the regulation. A slot starts with 5120 item
states (weapon, armor and relic states are longer than the empty ones), then
the body: player name, Murks, Sigs and the 3065 inventory entries. Sizes and
places changed with a game update; the ones that give the right number of
inventory entries are used.

A relic keeps its effects in its state. The game checks them: every effect
must belong to the lists of this relic, two effects of the same family
exclude each other, and they are written in a fixed order. The editor follows
the same rules, so an edited relic stays one the game can give.
"""
import struct
from itertools import permutations
from pathlib import Path

from common import SaveError, clamp, field, load_json, read_bytes, u32, utf16_name, write_bytes

FOLDER = None  # set by run.py
MAGIC = bytes.fromhex("4B 01 34 1B")
HEADER = 0x80
SLOT = 0x100000
SLOTS = 10
STATES = 5120
KEPT_STATES = 84     # the first states always stay empty
ENTRIES = 3065
ENTRY = 14           # handle, quantity, order, favorite, new
WEAPON, ARMOR, GOODS, RELIC = 0x80000000, 0x90000000, 0xB0000000, 0xC0000000
# (start of the states, their sizes, place of the entry count after the name)
LAYOUTS = (
    (0x10, {WEAPON: 80, ARMOR: 16, RELIC: 72}, 0x594),
    (0x14, {WEAPON: 88, ARMOR: 16, RELIC: 80}, 0x5B8),
    (0x10, {WEAPON: 88, ARMOR: 16, RELIC: 80}, 0x5B8),
)
FREE_STATE = bytes.fromhex("00000000FFFFFFFF")
NAME = 0x94
MURKS = NAME + 52
SIGS = NAME - 64
EFFECTS, CURSES = 16, 56  # in a relic state, three numbers each
NONE = 0xFFFFFFFF
TAIL_KEPT = 0x1C          # last bytes of a slot, never moved


def _memory(path):
    path = Path(path)
    if path.is_dir():
        path = path / "memory.dat"
    if not path.is_file():
        raise SaveError("memory.dat was not found: choose the decrypted Nightreign save.")
    data = read_bytes(path)
    if data[:4] != MAGIC or len(data) < HEADER + SLOT * SLOTS:
        raise SaveError("This memory.dat is not a Nightreign save.")
    return path, data


class Slot:
    """One character slot: its item states and its body."""

    def __init__(self, data):
        for start, sizes, count in LAYOUTS:
            if self._read(data, start, sizes, count):
                return
        raise SaveError("This slot does not look like a Nightreign character.")

    def _read(self, data, start, sizes, count):
        self.head, self.states, self.deep = data[:start], [], sizes[RELIC] == 80
        offset = start
        for _ in range(STATES):
            if offset + 8 > len(data):
                return False
            handle = u32(data, offset)
            size = sizes.get(handle & 0xF0000000, 8) if handle else 8
            self.states.append(bytearray(data[offset:offset + size]))
            offset += size
        self.body = data[offset:]
        self.count = NAME + count
        self.first = self.count + 4
        if len(self.body) < self.first + ENTRIES * ENTRY:
            return False
        name = utf16_name(self.body, NAME)
        used = sum(1 for at in self.entries() if u32(self.body, at))
        if not name or not name.isprintable() or not used or u32(self.body, self.count) != used:
            return False
        self.name = name
        self.index = {u32(state, 0): number for number, state in enumerate(self.states) if u32(state, 0)}
        return True

    def entries(self):
        return range(self.first, self.first + ENTRIES * ENTRY, ENTRY)

    def to_bytes(self):
        out = self.head + b"".join(bytes(state) for state in self.states) + self.body
        extra = len(out) - SLOT
        if extra > 0:     # taken from the unused end of the slot
            del out[SLOT - TAIL_KEPT:SLOT - TAIL_KEPT + extra]
        elif extra < 0:
            out[len(out) - TAIL_KEPT:len(out) - TAIL_KEPT] = bytes(-extra)
        return out


class Relics:
    """The game's relics, effects and the lists each slot of a relic draws from."""

    def __init__(self):
        data = load_json(FOLDER, "relics.json")
        self.relics = {row[0]: row[1:] for row in data["relics"]}
        self.effects = {row[0]: row[1:] for row in data["effects"]}
        self.pools = data["pools"]
        self.sets = {key: set(value) for key, value in self.pools.items()}
        self.need_curse = set(data["needCurse"])
        self.offered = data["offered"]

    def label(self, relic_id):
        name, color, _, pools = self.relics[relic_id]
        lists = [pool for pool in pools[:3] if pool]
        if all(len(self.pools[pool]) == 1 for pool in lists):
            about = " / ".join(self.effects[self.pools[pool][0]][0] for pool in lists)
        else:
            about = f"{len(lists)} effect{'s' if len(lists) > 1 else ''} to choose"
            curses = len([pool for pool in pools[3:] if pool])
            if curses:
                about += f", {curses} curse{'s' if curses > 1 else ''}"
        return f"{name} ({color}) - {about}"

    def match(self, pools, effects):
        """Puts the lists in the order of the effects (the save sorts the effects), or None."""
        for order in permutations(range(3)):
            if all((effect in self.sets[pools[at]]) if pools[at] else effect == NONE
                   for effect, at in zip(effects, order)):
                return [(pools[at], pools[at + 3]) for at in order]
        return None

    def check(self, relic_id, effects, curses):
        """The effects and curses in the order the game writes them."""
        name, _, _, pools = self.relics[relic_id]
        lists = self.match(pools, effects)
        if lists is None:
            raise SaveError(f"{name}: these effects cannot be together on this relic.")
        families = [self.effects[effect][1] for effect in effects if effect != NONE]
        families = [family for family in families if family != -1]
        if len(set(families)) != len(families):
            raise SaveError(f"{name}: two effects of the same family exclude each other.")
        # Curses go with the effects that need one, in the order they were chosen.
        chosen = [curse for curse in curses if curse != NONE]
        rows = []
        for effect in effects:
            curse = NONE
            if effect in self.need_curse:
                if not chosen:
                    raise SaveError(f"{name}: \"{self.effects[effect][0]}\" needs a curse.")
                curse = chosen.pop(0)
                if not any(pool and curse in self.sets[pool] for pool in pools[3:]):
                    raise SaveError(f"{name}: this curse is not one of this relic.")
            rows.append((self.effects[effect][2] if effect != NONE else 1 << 40, effect, curse))
        rows.sort()
        return [row[1] for row in rows], [row[2] for row in rows]

    def default(self, relic_id):
        """First effects that fit together, for a relic just added."""
        _, _, _, pools = self.relics[relic_id]
        effects, families = [], set()
        for pool in pools[:3]:
            effect = NONE
            if pool:
                effect = next(number for number in self.pools[pool]
                              if self.effects[number][1] == -1 or self.effects[number][1] not in families)
                families.add(self.effects[effect][1])
            effects.append(effect)
        curse = next((self.pools[pool][0] for pool in pools[3:] if pool), NONE)
        return self.check(relic_id, effects, [curse] * 3)


def _values(state, offset):
    return list(struct.unpack_from("<III", state, offset))


def _inventory(slot, relics):
    names = {row[0]: row[1] for row in load_json(FOLDER, "items.json")["Names only"]}
    inventory = []
    for at in slot.entries():
        handle, quantity = struct.unpack_from("<II", slot.body, at)
        kind = handle & 0xF0000000
        if kind == GOODS:
            inventory.append({"ref": str(at), "id": handle, "category": "Items", "quantity": quantity, "max": quantity,
                              "name": names.get(handle & 0xFFFFFF, f"Unknown item {handle & 0xFFFFFF}"),
                              "editable": False, "removable": False})
        elif kind == RELIC and handle in slot.index:
            state = slot.states[slot.index[handle]]
            relic_id = u32(state, 4) & 0xFFFFFF
            name, color, _, pools = relics.relics.get(relic_id, (f"Unknown relic {relic_id}", "", 0, [""] * 6))
            item = {"ref": str(at), "id": relic_id, "category": "Relics", "name": f"{name} ({color})" if color else name,
                    "quantity": 1, "max": 1, "editable": False, "removable": True}
            effects = _values(state, EFFECTS)
            curses = _values(state, CURSES) if slot.deep else [NONE] * 3
            lists = relics.match(pools, effects)
            if lists:
                item["effects"] = [
                    *({"key": f"effect{number + 1}", "label": f"Effect {number + 1}", "value": effects[number], "pool": pool}
                      for number, (pool, _) in enumerate(lists) if pool),
                    *({"key": f"curse{number + 1}", "label": f"Curse {number + 1}", "value": curses[number], "pool": curse,
                       "optional": True}
                      for number, (_, curse) in enumerate(lists) if curse and slot.deep)]
            else:
                item["note"] = "Its effects are not ones the game gives on this relic: they are left as they are."
            inventory.append(item)
    return inventory


def inspect(path):
    path, data = _memory(path)
    relics = Relics()
    characters = []
    for index in range(SLOTS):
        try:
            slot = Slot(data[HEADER + index * SLOT:HEADER + (index + 1) * SLOT])
        except (SaveError, struct.error, IndexError):
            continue
        fields = [
            field("Name", slot.name, group="Character", minimum=1, maximum=16),
            field("Murks", u32(slot.body, MURKS), group="Character", maximum=999999999),
            field("Sigs", u32(slot.body, SIGS), group="Character", maximum=999999999),
        ]
        inventory = _inventory(slot, relics)
        characters.append({"id": str(index), "file": "memory.dat", "slot": index + 1, "name": slot.name,
                           "fields": fields, "inventory": inventory, "separateCopies": ["Relics"],
                           "canAdd": ["Relics"] + (["Deep relics"] if slot.deep else [])
                           if any("effects" in item for item in inventory) else [],
                           "warnings": []})
    if not characters:
        raise SaveError("No Nightreign character found in this memory.dat.")
    return {"editor": "nightreign", "characters": characters,
            "effectNames": {str(number): row[0] for number, row in relics.effects.items()},
            "effectPools": relics.pools}


def _entry(slot, ref):
    at = int(ref)
    if at not in slot.entries() or u32(slot.body, at) & 0xF0000000 != RELIC or u32(slot.body, at) not in slot.index:
        raise SaveError("This relic is no longer in the inventory.")
    return at, u32(slot.body, at)


def _write_effects(slot, state, effects, curses):
    struct.pack_into("<III", state, EFFECTS, *effects)
    if slot.deep:
        struct.pack_into("<III", state, CURSES, *curses)


def _add(slot, relics, item, done):
    relic_id = int(item["id"])
    if relic_id not in relics.relics:
        raise SaveError(f"Unknown relic {relic_id}.")
    if relics.relics[relic_id][2] and not slot.deep:
        raise SaveError("This save comes from a game version without deep relics.")
    model = next((state for state in slot.states if u32(state, 0) & 0xF0000000 == RELIC), None)
    if model is None:
        raise SaveError("Get one relic in the game first: the editor copies its format.")
    copies = clamp(item.get("copies", 1), 1, 99, "Copies")
    for _ in range(copies):
        free = [number for number, state in enumerate(slot.states) if number >= KEPT_STATES and not u32(state, 0)]
        entry = next((at for at in slot.entries() if not u32(slot.body, at)), None)
        if not free or entry is None:
            raise SaveError("The inventory is full.")
        used = [number for number, state in enumerate(slot.states) if u32(state, 0) & 0xF0000000 == RELIC]
        place = min(free, key=lambda number: (not used[0] <= number <= used[-1], number > used[-1],
                                              min(abs(number - used[0]), abs(number - used[-1]))))
        number = max((handle & 0xFFFF for handle in slot.index), default=0) + 1
        if number > 0xFFFF:
            raise SaveError("The inventory is full.")
        handle = RELIC | 0x800000 | number
        state = bytearray(model)
        struct.pack_into("<III", state, 0, handle, 0x80000000 | relic_id, 0x80000000 | relic_id)
        _write_effects(slot, state, *relics.default(relic_id))
        slot.states[place] = state
        slot.index[handle] = place
        order = max(u32(slot.body, at + 8) for at in slot.entries()) + 1
        struct.pack_into("<IIIBB", slot.body, entry, handle, 1, order, 0, 1)
        struct.pack_into("<I", slot.body, slot.count, u32(slot.body, slot.count) + 1)
    done.append(f"{relics.relics[relic_id][0]} added" + (f", {copies} copies" if copies > 1 else ""))


def _apply_relics(slot, relics, changes, done):
    for ref, chosen in (changes.get("effects") or {}).items():
        _, handle = _entry(slot, ref)
        state = slot.states[slot.index[handle]]
        relic_id = u32(state, 4) & 0xFFFFFF
        if relic_id not in relics.relics:
            raise SaveError(f"Unknown relic {relic_id}.")
        effects = _values(state, EFFECTS)
        curses = _values(state, CURSES) if slot.deep else [NONE] * 3
        for key, value in chosen.items():
            number = int(key[-1]) - 1
            if key[:-1] not in ("effect", "curse") or not 0 <= number <= 2:
                raise SaveError(f"Unknown entry {key}.")
            (effects if key.startswith("effect") else curses)[number] = NONE if value in (None, "") else int(value)
        _write_effects(slot, state, *relics.check(relic_id, effects, curses))
        done.append(f"{relics.relics[relic_id][0]}: " + ", ".join(
            relics.effects[effect][0] for effect in effects if effect != NONE))
    for ref in changes.get("remove") or []:
        at, handle = _entry(slot, ref)
        # A handle found anywhere else means that a character wears the relic.
        if bytes(slot.body).count(struct.pack("<I", handle)) > 1:
            raise SaveError("A character wears this relic: take it off in the game first.")
        state = slot.states[slot.index[handle]]
        name = relics.relics.get(u32(state, 4) & 0xFFFFFF, ["Relic"])[0]
        slot.states[slot.index.pop(handle)] = bytearray(FREE_STATE)
        slot.body[at:at + ENTRY] = bytes(ENTRY)
        struct.pack_into("<I", slot.body, slot.count, u32(slot.body, slot.count) - 1)
        done.append(f"{name} removed")
    for item in changes.get("add") or []:
        _add(slot, relics, item, done)


def apply(path, changes):
    path, data = _memory(path)
    index = clamp(changes.get("character", -1), 0, SLOTS - 1, "Character")
    start = HEADER + index * SLOT
    slot = Slot(data[start:start + SLOT])
    done = []
    for key, value in (changes.get("fields") or {}).items():
        if key in ("Murks", "Sigs"):
            number = clamp(value, 0, 999999999, key)
            struct.pack_into("<I", slot.body, MURKS if key == "Murks" else SIGS, number)
            done.append(f"{key} = {number}")
        elif key == "Name":
            name = str(value).strip()
            if not 1 <= len(name) <= 16:
                raise SaveError("The name must have 1 to 16 characters.")
            slot.body[NAME:NAME + 32] = name.encode("utf-16-le").ljust(32, b"\0")
            done.append(f"Name = {name}")
    if any(changes.get(key) for key in ("effects", "remove", "add")):
        _apply_relics(slot, Relics(), changes, done)
    written = slot.to_bytes()
    Slot(written)  # the edited slot must still read
    data[start:start + SLOT] = written
    write_bytes(path, data)
    return {"written": [path.name], "changes": done}


def catalog():
    relics = Relics()
    out = {"Relics": [], "Deep relics": []}
    for relic_id in relics.offered:
        out["Deep relics" if relics.relics[relic_id][2] else "Relics"].append({"id": relic_id, "name": relics.label(relic_id)})
    return out
