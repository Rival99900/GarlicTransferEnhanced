"""The game data kept inside a Dark Souls II save (userdata0021).

The game stores a copy of its parameter tables next to the characters: 8 bytes
(compressed size, size), then a zlib stream with a BND4 archive. It is not
encrypted and has no checksum. Three things a player sees come from there and
not from the character:
  - the maximum HP and stamina (a table by attribute level),
  - the uses of a spell after a rest at a bonfire,
  - what each ring does.

Table layouts from the DS2S-META project (MIT). Only numbers are changed in
place: the archive keeps its size, its files and their order.
"""
import struct
import zlib

from common import SaveError

STATS_TABLE = "PhysicalStatsPerLevelStatValuesParam.param"
SPELL_TABLE = "SpellParam.param"
ITEM_TABLE = "ItemParam.param"
RING_EVENTS = "SpEffectRing.emevd"

# PhysicalStatsPerLevelStatValuesParam: one row for each attribute level (1 to 99).
BASE_HP, BASE_STAMINA, EQUIP_LOAD = 4, 6, 8       # u16, u16 (x10), f32
OTHER_HP = 0x8A                                   # u16: HP each other attribute adds
# SpellParam: slots, then the uses for each Attunement tier (nine u8, one u16).
SPELL_USES = 0xF1
SPELL_TIERS = 10
MAX_HELD = 0x4A                                   # ItemParam, u16

# Ring events: (bank, command) -> how to read it. Attribute numbers seen on the
# rings whose effect the game describes.
MULTIPLY = {7: "Max HP", 8: "Max stamina", 9: "Equip load", 11: "Counter damage", 22: "Weapon durability loss",
            23: "Armor durability loss", 24: "Ring durability loss", 26: "Healing received", 27: "Damage dealt",
            28: "Damage taken", 29: "HP lost when hollow", 30: "Souls gained", 50: "Spell uses",
            51: "Casting time", 53: "Lightning spell damage", 55: "Hex damage", 56: "Hex damage (faith)",
            57: "Critical damage taken", 59: "Physical damage taken", 61: "Damage taken from behind"}
ADD = {0: "Poise", 2: "Poise damage", 3: "Safe fall height", 4: "HP threshold (%)", 5: "HP threshold (%)", 10: "Strength",
       11: "Dexterity", 12: "Intelligence", 13: "Faith", 14: "All attributes", 18: "HP for each kill",
       20: "Attunement slots", 21: "Stamina bonus", 22: "Poise damage bonus"}
ELEMENTS = {0: "physical", 1: "magic", 2: "lightning", 3: "fire", 4: "dark", 5: "poison", 6: "bleed",
            8: "curse", 9: "petrify"}


class GameData:
    """Reads and edits userdata0021."""

    def __init__(self, blob):
        self.blob = bytearray(blob)
        packed, size = struct.unpack_from("<II", self.blob)
        try:
            self.raw = bytearray(zlib.decompress(bytes(self.blob[8:8 + packed])))
        except zlib.error:
            raise SaveError("The game data of this save (userdata0021) could not be read.") from None
        if len(self.raw) != size or self.raw[:4] != b"BND4":
            raise SaveError("The game data of this save (userdata0021) has an unknown format.")
        self.files = {}
        for index in range(struct.unpack_from("<I", self.raw, 0x0C)[0]):
            _, _, length, offset, name = struct.unpack_from("<IiQII", self.raw, 0x40 + index * 0x18)
            end = self.raw.find(b"\0", name)
            self.files[self.raw[name:end].decode("shift-jis", "replace")] = (offset, length)
        self.changed = False

    def rows(self, table):
        """{row ID: offset in the archive} of a parameter table."""
        start, _ = self.files[table]
        count = struct.unpack_from("<H", self.raw, start + 0x0A)[0]
        found = {}
        for index in range(count):
            row, offset, _ = struct.unpack_from("<QQQ", self.raw, start + 0x40 + index * 24)
            found[row] = start + offset
        return found

    def get(self, form, offset):
        return struct.unpack_from(form, self.raw, offset)[0]

    def put(self, form, offset, value):
        if self.get(form, offset) != value:
            struct.pack_into(form, self.raw, offset, value)
            self.changed = True

    def pack(self):
        packed = zlib.compress(bytes(self.raw), 9)
        if len(packed) + 8 > len(self.blob):
            raise SaveError("The edited game data no longer fits in the save.")
        struct.pack_into("<II", self.blob, 0, len(packed), len(self.raw))
        self.blob[8:8 + len(packed)] = packed
        return self.blob

    # Attributes -> HP, stamina and equip load

    def max_hp(self, stats):
        """What the game shows: the HP of the Vigor level, plus a little for
        each other attribute (all at 99: 1945 + 8 x 70 = 2505)."""
        rows = self.rows(STATS_TABLE)
        total = self.get("<H", rows[stats["Vigor"]] + BASE_HP)
        return total + sum(self.get("<H", rows[value] + OTHER_HP) for key, value in stats.items() if key != "Vigor")

    def set_max_hp(self, stats, wanted):
        rows = self.rows(STATS_TABLE)
        row = rows[stats["Vigor"]] + BASE_HP
        others = self.max_hp(stats) - self.get("<H", row)
        base = wanted - others
        if not 1 <= base <= 0xFFFF:
            raise SaveError(f"With these attributes, the maximum HP must be between {others + 1} and {others + 0xFFFF}.")
        self.put("<H", row, base)

    def stamina(self, stats):
        return self.get("<H", self.rows(STATS_TABLE)[stats["Endurance"]] + BASE_STAMINA) / 10

    def set_stamina(self, stats, wanted):
        self.put("<H", self.rows(STATS_TABLE)[stats["Endurance"]] + BASE_STAMINA, min(0xFFFF, round(wanted * 10)))

    def equip_load(self, stats):
        return round(self.get("<f", self.rows(STATS_TABLE)[stats["Vitality"]] + EQUIP_LOAD), 1)

    def set_equip_load(self, stats, wanted):
        self.put("<f", self.rows(STATS_TABLE)[stats["Vitality"]] + EQUIP_LOAD, struct.unpack("<f", struct.pack("<f", wanted))[0])

    # Spells

    def spell_uses(self):
        """{spell ID: uses at the highest Attunement}."""
        return {row: self.get("<H", offset + SPELL_USES + SPELL_TIERS - 1)
                for row, offset in self.rows(SPELL_TABLE).items() if row > 1000}

    def set_spell_uses(self, spell, uses):
        """The same uses whatever the Attunement (up to 255 below the last tier)."""
        offset = self.rows(SPELL_TABLE)[spell] + SPELL_USES
        for tier in range(SPELL_TIERS - 1):
            self.put("<B", offset + tier, min(uses, 0xFF))
        self.put("<H", offset + SPELL_TIERS - 1, uses)

    # How many of an item a character can carry

    def carry_limit(self):
        held = [self.get("<H", offset + MAX_HELD) for offset in self.rows(ITEM_TABLE).values()]
        return min(value for value in held if value > 1)

    def set_carry_limit(self, limit):
        for offset in self.rows(ITEM_TABLE).values():
            if self.get("<H", offset + MAX_HELD) > 1:
                self.put("<H", offset + MAX_HELD, limit)

    # Rings

    def ring_effects(self):
        """[(key, ring ID, label, value, form, offset)] of every number a ring adds or multiplies."""
        start, _ = self.files[RING_EVENTS]
        events, event_offset, _, instructions = struct.unpack_from("<4Q", self.raw, start + 0x10)
        arguments = struct.unpack_from("<Q", self.raw, start + 0x78)[0]
        found = []
        for index in range(events):
            ring, count, first = struct.unpack_from("<3Q", self.raw, start + event_offset + 48 * index)
            for number in range(count):
                bank, command, length, args, _ = struct.unpack_from("<IIQqq", self.raw, start + instructions + first + 32 * number)
                if args < 0:
                    continue
                at = start + arguments + args
                key = f"{ring}:{number}"
                if (bank, command) == (1000, 1):
                    attribute = self.get("<i", at)
                    label = MULTIPLY.get(attribute, f"Effect {attribute}")
                    found.append((key, ring, f"{label} (x)", round(self.get("<f", at + 8), 3), "<f", at + 8))
                elif (bank, command) == (1000, 0):
                    attribute = self.get("<i", at)
                    label = ADD.get(attribute, f"Bonus {attribute}")
                    found.append((key, ring, f"{label} (+)", self.get("<i", at + 8), "<i", at + 8))
                elif (bank, command) in ((100090, 2), (100090, 4)):
                    element = ELEMENTS.get(self.get("<h", at + 4), "other status")
                    label = f"Attack, {element} (+)" if command == 2 else f"Defense, {element} (+)"
                    found.append((key, ring, label, self.get("<h", at + 6), "<h", at + 6))
                elif (bank, command) == (100090, 1):
                    found.append((key, ring, "Stamina recovery (x)", round(self.get("<f", at + 4), 3), "<f", at + 4))
                elif (bank, command) == (100040, 7):
                    found.append((key, ring, "Spell duration (x)", round(self.get("<f", at), 3), "<f", at))
        return found
