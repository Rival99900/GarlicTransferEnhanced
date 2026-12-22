"""Save Editor (0.6.0): the editors of src-tauri/core, on synthetic saves only.

No real save is committed: the Dark Souls II save below is built from zeros
with only the bytes the editor reads.
"""
import json
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "src-tauri" / "core" / "data" / "save-editors"
# Built by `cargo test` (npm test runs it first).
CLI = ROOT / "src-tauri" / "target" / "debug" / ("gte-cli.exe" if sys.platform == "win32" else "gte-cli")


def run(*args, changes=None):
    result = subprocess.run([str(CLI), *args], capture_output=True, timeout=60,
                            input=json.dumps(changes or {}).encode("utf-8"))
    return result.returncode, json.loads(result.stdout.decode("utf-8"))


def ds2_save(folder, name="Tester", stats=(10,) * 9):
    """userdata0001 (character), its backup and userdata0011 (world) with a copy of the attributes."""
    slot = bytearray(111292)
    struct.pack_into("<9H", slot, 0x20, *stats)
    struct.pack_into("<I", slot, 0x38, max(1, sum(stats) - 53))
    slot[960:960 + 32] = name.encode("utf-16-le").ljust(32, b"\0")
    struct.pack_into("<IIII", slot, 0x1E2C, 60355000, 0, 5, 0)  # Aged Feather
    (folder / "userdata0001").write_bytes(slot)
    (folder / "backup0001").write_bytes(slot)
    world = bytearray(4096)
    struct.pack_into("<9H", world, 1000, *stats)
    world[1022:1022 + len(name) * 2 + 2] = name.encode("utf-16-le") + b"\0\0"
    (folder / "userdata0011").write_bytes(world)


class CatalogueTests(unittest.TestCase):
    def test_every_listed_editor_has_its_code_license_and_title_ids(self):
        code, answer = run("editors")
        self.assertEqual(code, 0)
        editors = [editor for group in answer["result"]["groups"] for editor in group["editors"]]
        self.assertEqual({editor["id"] for editor in editors},
                         {"dark-souls-1", "dark-souls-2", "dark-souls-3", "elden-ring", "nightreign", "lies-of-p"})
        for editor in editors:
            folder = DATA / editor["id"]
            if editor["author"] != "Rival99900":  # ours is under the license of the app
                self.assertTrue((folder / "LICENSE").is_file(), editor["id"])
            self.assertTrue(editor["titleIds"], editor["id"])
            for title in editor["titleIds"]:
                self.assertRegex(title, r"^(?:CUSA|PPSA)\d{5}$")

    def test_every_catalog_loads(self):
        for editor in ("dark-souls-1", "dark-souls-2", "dark-souls-3", "elden-ring", "nightreign", "lies-of-p"):
            code, answer = run("catalog", editor)
            self.assertEqual(code, 0, answer)
            for category, items in answer["result"].items():
                self.assertTrue(items, f"{editor}: {category} is empty")
                self.assertEqual(len({item["id"] for item in items}), len(items), f"{editor}: {category} has doubles")
                self.assertFalse([item for item in items if not item["name"].strip()], f"{editor}: {category}")

    def test_every_dark_souls_game_can_add_whole_armor_sets(self):
        for editor in ("dark-souls-1", "dark-souls-2", "dark-souls-3", "elden-ring"):
            self.assertGreater(len(run("catalog", editor)[1]["result"]["Armor"]), 200, editor)

    def test_an_unknown_editor_is_refused(self):
        code, answer = run("inspect", "another-game", "/nowhere")
        self.assertNotEqual(code, 0)
        self.assertFalse(answer["ok"])


def ds2_game_data():
    """userdata0021 with the four tables the editor reads, filled with small numbers."""
    def param(rows, size):
        table = bytearray(0x40 + 24 * len(rows))
        struct.pack_into("<H", table, 0x0A, len(rows))
        for index, (row, data) in enumerate(rows):
            struct.pack_into("<QQ", table, 0x40 + 24 * index, row, len(table))
            table += data.ljust(size, b"\0")
        return bytes(table)

    level = bytearray(0x94)
    struct.pack_into("<HHf", level, 4, 800, 1000, 50.0)
    struct.pack_into("<H", level, 0x8A, 7)
    ring = bytearray(0x80 + 48 + 32 + 16)
    struct.pack_into("<QQ", ring, 0x10, 1, 0x80)
    struct.pack_into("<Q", ring, 0x28, 0x80 + 48)
    struct.pack_into("<Q", ring, 0x78, 0x80 + 48 + 32)
    struct.pack_into("<QQQ", ring, 0x80, 40010000, 1, 0)
    struct.pack_into("<IIQQ", ring, 0x80 + 48, 100090, 4, 0, 0)
    held = bytearray(0x60)
    struct.pack_into("<H", held, 0x4A, 99)
    files = {
        "PhysicalStatsPerLevelStatValuesParam.param": param([(number, bytes(level)) for number in range(1, 100)], len(level)),
        "SpellParam.param": param([(2000, b"\1" * 0x100)], 0x100),
        "ItemParam.param": param([(60355000, bytes(held))], len(held)),
        "SpEffectRing.emevd": bytes(ring),
    }
    archive = bytearray(0x40 + 0x18 * len(files))
    archive[:4] = b"BND4"
    struct.pack_into("<I", archive, 0x0C, len(files))
    archive[0x18:0x20] = b"02000200"
    for index, (name, data) in enumerate(files.items()):
        struct.pack_into("<II", archive, 0x40 + index * 0x18 + 16, len(archive), len(archive) + len(data))
        archive += data + name.encode() + b"\0"
    packed = zlib.compress(bytes(archive), 1)
    return struct.pack("<II", len(packed), len(archive)) + packed + bytes(4096)


class DarkSouls2Tests(unittest.TestCase):
    def test_game_data_takes_any_number_and_becomes_newer_than_the_one_of_the_console(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder)
            (folder / "userdata0021").write_bytes(ds2_game_data())
            most = 999999999
            wanted = {"MaxHP": most, "MaxStamina": most, "EquipLoad": 5000, "Defense": 5000, "Poise": 5000}
            code, answer = run("apply", "dark-souls-2", str(folder), changes={
                "character": "userdata0001", "fields": wanted, "quantities": {str(0x1E2C): most},
                "panels": {"rings": {"40010000:0": most}, "limits": {"held": most}}})
            self.assertEqual(code, 0, answer)
            self.assertIn("Max HP = 65535 (the most this save can hold)", answer["result"]["changes"])
            shown = character(folder, "dark-souls-2")
            fields = {entry["key"]: entry["value"] for entry in shown["fields"]}
            self.assertEqual({key: fields[key] for key in wanted}, {**wanted, "MaxHP": 65535, "MaxStamina": 6553})
            self.assertEqual([item["quantity"] for item in shown["inventory"]][0], most)
            panels = {panel["id"]: panel["entries"][0]["value"] for panel in shown["panels"] if panel["entries"]}
            self.assertEqual((panels["rings"], panels["limits"]), (32767, 65535))
            blob = (folder / "userdata0021").read_bytes()
            size = struct.unpack_from("<I", blob)[0]
            self.assertEqual(zlib.decompress(blob[8:8 + size])[0x18:0x20], b"02000300")

    def test_attributes_level_backup_and_world_copy_change_together(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder)
            code, answer = run("inspect", "dark-souls-2", str(folder))
            self.assertEqual(code, 0, answer)
            character = answer["result"]["characters"][0]
            self.assertEqual(character["name"], "Tester")
            self.assertEqual({entry["key"]: entry["value"] for entry in character["fields"]}["Level"], 37)
            code, answer = run("apply", "dark-souls-2", str(folder),
                               changes={"character": "userdata0001", "fields": {"Vigor": 30}})
            self.assertEqual(code, 0, answer)
            self.assertEqual(sorted(answer["result"]["written"]), ["backup0001", "userdata0001", "userdata0011"])
            slot = (folder / "userdata0001").read_bytes()
            self.assertEqual(struct.unpack_from("<H", slot, 0x20)[0], 30)
            self.assertEqual(struct.unpack_from("<I", slot, 0x38)[0], 30 + 80 - 53)
            self.assertEqual((folder / "backup0001").read_bytes(), slot)
            self.assertEqual(struct.unpack_from("<H", (folder / "userdata0011").read_bytes(), 1000)[0], 30)

    def test_an_attribute_out_of_range_is_refused_and_nothing_is_written(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder)
            before = (folder / "userdata0001").read_bytes()
            code, answer = run("apply", "dark-souls-2", str(folder),
                               changes={"character": "userdata0001", "fields": {"Vigor": 20000}})
            self.assertNotEqual(code, 0)
            self.assertIn("Vigor", answer["error"])
            self.assertEqual((folder / "userdata0001").read_bytes(), before)

    def test_attributes_above_99_from_another_editor_are_brought_back(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder, stats=(20000,) + (10,) * 8)
            code, answer = run("inspect", "dark-souls-2", str(folder))
            self.assertTrue(answer["result"]["characters"][0]["warnings"])
            code, answer = run("apply", "dark-souls-2", str(folder),
                               changes={"character": "userdata0001", "fields": {"Souls": 1000}})
            self.assertEqual(code, 0, answer)
            slot = (folder / "userdata0001").read_bytes()
            self.assertEqual(struct.unpack_from("<H", slot, 0x20)[0], 99)
            self.assertEqual(struct.unpack_from("<I", slot, 60)[0], 1000)

    def test_a_goods_quantity_changes(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder)
            code, answer = run("apply", "dark-souls-2", str(folder),
                               changes={"character": "userdata0001", "quantities": {str(0x1E2C): 42}})
            self.assertEqual(code, 0, answer)
            self.assertEqual(struct.unpack_from("<I", (folder / "userdata0001").read_bytes(), 0x1E2C + 8)[0], 42)

    def test_adding_goods_adds_to_the_stack_and_armor_gets_its_own_slots(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder)
            armor = next(item for item in run("catalog", "dark-souls-2")[1]["result"]["Armor"] if item.get("levelMax") == 10)
            code, answer = run("apply", "dark-souls-2", str(folder), changes={"character": "userdata0001", "add": [
                {"id": 60355000, "category": "Goods", "quantity": 999},
                {"id": armor["id"], "category": "Armor", "level": 10, "copies": 2}]})
            self.assertEqual(code, 0, answer)
            items = character(folder, "dark-souls-2")["inventory"]
            self.assertEqual([item["quantity"] for item in items if item["id"] == 60355000], [1004])
            self.assertEqual([item["level"] for item in items if item["id"] == armor["id"]], [10, 10])

    def test_a_world_from_another_export_is_named_and_left_alone(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder)
            for name, offset, area in (("userdata0001", 0x3BE, 19), ("userdata0011", 0x22, 2)):
                data = bytearray((folder / name).read_bytes())
                data[offset:offset + 2] = bytes([area, 10])
                (folder / name).write_bytes(data)
            world = (folder / "userdata0011").read_bytes()
            character = run("inspect", "dark-souls-2", str(folder))[1]["result"]["characters"][0]
            self.assertEqual(character["otherExport"], {"character": "userdata0001", "characterArea": "Iron Keep / Belfry Sol",
                                                        "world": "userdata0011", "worldArea": "Things Betwixt"})
            code, answer = run("apply", "dark-souls-2", str(folder), changes={"character": "userdata0001", "fields": {"Vigor": 30}})
            self.assertEqual(code, 0, answer)
            self.assertEqual(answer["result"]["putBack"], ["userdata0001"])
            self.assertEqual((folder / "userdata0011").read_bytes(), world)
            # The same area: nothing to say, and both files go back together.
            data = bytearray(world)
            data[0x22] = 19
            (folder / "userdata0011").write_bytes(data)
            self.assertIsNone(run("inspect", "dark-souls-2", str(folder))[1]["result"]["characters"][0]["otherExport"])
            answer = run("apply", "dark-souls-2", str(folder), changes={"character": "userdata0001", "fields": {"Vigor": 31}})[1]
            self.assertEqual(answer["result"]["putBack"], ["userdata0001", "userdata0011"])

    def test_a_bonfire_intensity_is_written_in_the_world_file(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            ds2_save(folder)
            world = bytearray((folder / "userdata0011").read_bytes())
            struct.pack_into("<4H", world, 2000, 2650, 4650, 10655, 10660)
            world[2000 + 0x200] = 1
            (folder / "userdata0011").write_bytes(world)
            values = {entry["key"]: entry["value"] for entry in panel(character(folder, "dark-souls-2"), "bonfires")}
            self.assertEqual((values["2650"], values["4650"]), (1, 0))
            code, answer = run("apply", "dark-souls-2", str(folder),
                               changes={"character": "userdata0001", "panels": {"bonfires": {"4650": 10}}})
            self.assertEqual(code, 0, answer)
            self.assertEqual((folder / "userdata0011").read_bytes()[2000 + 0x201], 19)  # 2 x 10 - 1
            # Two areas, but a bonfire is lit where the character is: the world is not an old one.
            for name, offset, area in (("userdata0001", 0x3BE, 4), ("userdata0011", 0x22, 2)):
                data = bytearray((folder / name).read_bytes())
                data[offset:offset + 2] = bytes([area, 10])
                (folder / name).write_bytes(data)
            self.assertIsNone(character(folder, "dark-souls-2")["otherExport"])


def character(path, editor, index=0):
    code, answer = run("inspect", editor, str(path))
    assert code == 0, answer
    return answer["result"]["characters"][index]


def panel(found, name):
    return next(entry for entry in found["panels"] if entry["id"] == name)["entries"]


class DarkSouls3Tests(unittest.TestCase):
    def save(self, folder):
        """An empty character: 6144 free entries, the attributes and the name."""
        data = bytearray(786432 + 4)
        for index in range(6144):
            struct.pack_into("<II", data, 0x70 + index * 8, 0, 0xFFFFFFFF)
        end = 0x70 + 6144 * 8
        fixed = end + 0x13F
        data[end + 120:end + 152] = "Tester".encode("utf-16-le").ljust(32, b"\0")
        for offset in (-267, -263, -259, -227, -255, -251, -247, -243, -239):
            struct.pack_into("<H", data, fixed + offset, 10)
        struct.pack_into("<H", data, fixed - 223, 1)
        (folder / "userdata0000").write_bytes(data[4:])

    def test_a_weapon_is_added_with_its_infusion_and_the_file_keeps_its_size(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            self.save(folder)
            sword = next(item for item in run("catalog", "dark-souls-3")[1]["result"]["Weapons"] if item["name"] == "Long Sword")
            code, answer = run("apply", "dark-souls-3", str(folder), changes={"character": "userdata0000", "add": [
                {"id": sword["id"], "category": "Weapons", "level": 10, "infusion": 8, "copies": 3}]})
            self.assertEqual(code, 0, answer)
            self.assertEqual((folder / "userdata0000").stat().st_size, 786432)
            found = character(folder, "dark-souls-3")
            self.assertEqual(found["name"], "Tester")  # what follows the item table moved with it
            self.assertEqual([(item["name"], item["level"], item["infusion"]) for item in found["inventory"]],
                             [("Long Sword", 10, 8)] * 3)
            code, answer = run("apply", "dark-souls-3", str(folder), changes={
                "character": "userdata0000", "remove": [found["inventory"][0]["ref"]],
                "levels": {found["inventory"][1]["ref"]: 3}})
            self.assertEqual(code, 0, answer)
            self.assertEqual([item["level"] for item in character(folder, "dark-souls-3")["inventory"]], [3, 10])


class EldenRingTests(unittest.TestCase):
    def save(self, folder, start):
        slot = bytearray(0x280000)
        for index in range(5120):
            struct.pack_into("<II", slot, start + index * 8, 0, 0xFFFFFFFF)
        # One weapon (21 bytes): what follows moves by 13 bytes.
        at = start + 200 * 8
        slot[at:at + 8] = struct.pack("<II", 0x80800001, 2000000).ljust(21, b"\0")
        del slot[-13:]
        body = start + 5120 * 8 + 13
        magic = body + 0x1AF
        slot[body + 0x94:body + 0xB4] = "Tester".encode("utf-16-le").ljust(32, b"\0")
        for index in range(8):
            struct.pack_into("<I", slot, magic - 379 + index * 4, 10)
        struct.pack_into("<I", slot, magic - 335, 1)
        struct.pack_into("<III", slot, magic + 505, 0x80800001, 1, 2)
        data = bytearray(0x70 + 0x280000 * 10)
        data[0x70:0x70 + len(slot)] = slot
        (folder / "memory.dat").write_bytes(data)

    def test_ps4_and_ps5_layouts_are_read_and_edited(self):
        for start in (0x10, 0x20):
            with self.subTest(start=start), tempfile.TemporaryDirectory() as temp:
                folder = Path(temp)
                self.save(folder, start)
                size = (folder / "memory.dat").stat().st_size
                found = character(folder / "memory.dat", "elden-ring")
                self.assertEqual([item["name"] for item in found["inventory"]], ["Longsword"])
                armor = run("catalog", "elden-ring")[1]["result"]["Armor"][:30]
                code, answer = run("apply", "elden-ring", str(folder), changes={
                    "character": "0", "fields": {"Vigor": 60}, "levels": {found["inventory"][0]["ref"]: 25},
                    "infusions": {found["inventory"][0]["ref"]: 9}, "add": [{"id": item["id"], "category": "Armor"} for item in armor],
                    "panels": {"graces": {"76101": 1}}})
                self.assertEqual(code, 0, answer)
                self.assertEqual((folder / "memory.dat").stat().st_size, size)
                found = character(folder, "elden-ring")
                self.assertEqual((found["inventory"][0]["level"], found["inventory"][0]["infusion"]), (25, 9))
                self.assertEqual(len(found["inventory"]), 31)
                self.assertEqual({entry["key"]: entry["value"] for entry in found["fields"]}["Level"], 51)
                self.assertEqual([entry["key"] for entry in panel(found, "graces") if entry["value"]], ["76101"])


class NightreignTests(unittest.TestCase):
    def save(self, folder, effects):
        """One relic (72 bytes) in the first character slot."""
        relic = struct.pack("<III", 0xC0800054, 0x80000000 | 202, 0x80000000 | 202) + b"\xff" * 4
        relic += struct.pack("<III", *effects) + b"\xff" * 8 + bytes(12) + b"\xff" * 20 + bytes(4)
        slot = bytearray(0x10) + b"".join(relic if index == 84 else b"\0\0\0\0\xff\xff\xff\xff" for index in range(5120))
        body = bytearray(0x100000 - len(slot))
        body[0x94:0xB4] = "Tester".encode("utf-16-le").ljust(32, b"\0")
        struct.pack_into("<I", body, 0x94 + 0x594, 1)
        struct.pack_into("<IIIBB", body, 0x94 + 0x598, 0xC0800054, 1, 5, 0, 0)
        data = bytearray(0x80 + 0x100000 * 10)
        data[:4] = bytes.fromhex("4B01341B")
        data[0x80:0x80 + 0x100000] = slot + body
        (folder / "memory.dat").write_bytes(data)

    def test_relic_effects_follow_the_rules_of_the_game(self):
        relics = json.loads((DATA / "nightreign" / "relics.json").read_text(encoding="utf-8"))
        families = {row[0]: row[2] for row in relics["effects"]}
        pool = relics["pools"]["110"]
        alone = list({families[effect]: effect for effect in pool}.values())  # one effect per family
        same = next([a, b] for a in pool for b in pool if a != b and families[a] == families[b] != -1)
        order = {row[0]: row[3] for row in relics["effects"]}
        alone[:3] = sorted(alone[:3], key=lambda effect: (order[effect], effect))
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            self.save(folder, alone[:3])
            relic = character(folder, "nightreign")["inventory"][0]
            self.assertEqual([entry["value"] for entry in relic["effects"]], alone[:3])
            code, answer = run("apply", "nightreign", str(folder), changes={
                "character": "0", "effects": {relic["ref"]: {"effect1": same[0], "effect2": same[1]}}})
            self.assertNotEqual(code, 0)
            self.assertIn("exclude each other", answer["error"])
            code, answer = run("apply", "nightreign", str(folder), changes={
                "character": "0", "effects": {relic["ref"]: {"effect1": alone[5]}}, "add": [{"id": 202, "copies": 2}]})
            self.assertEqual(code, 0, answer)
            found = character(folder, "nightreign")["inventory"]
            self.assertEqual(len(found), 3)
            self.assertEqual({entry["value"] for entry in found[0]["effects"]}, {alone[5], alone[1], alone[2]})
            code, answer = run("apply", "nightreign", str(folder), changes={"character": "0", "remove": [found[1]["ref"]]})
            self.assertEqual(code, 0, answer)
            self.assertEqual(len(character(folder, "nightreign")["inventory"]), 2)


class LiesOfPTests(unittest.TestCase):
    def save(self, path, account=False):
        sys.path.insert(0, str(ROOT / "tests" / "python" / "support"))
        import gvas
        text, prop, props = gvas.Text, gvas.Prop, gvas.Props

        def structure(name, kind, value):
            return prop(text(name), text("StructProperty"), value, [text(kind), bytes(16)])

        def structures(name, kind, items):
            head = [text(name), text("StructProperty"), 0, text(kind), bytes(16), b"\0"]
            return prop(text(name), text("ArrayProperty"), gvas.StructList(head, items), text("StructProperty"))

        def number(name, value):
            return prop(text(name), text("IntProperty"), value)

        def enum(name, kind, value):
            return prop(text(name), text("EnumProperty"), text(f"{kind}::{value}"), text(kind))

        def item(unique, first, second, weapon, count):
            return props([prop(text("UniqueId"), text("Int64Property"), unique),
                          prop(text("FirstCodeName"), text("NameProperty"), text(first)),
                          prop(text("SecondCodeName"), text("NameProperty"), text(second)),
                          prop(text("bIsWeapon"), text("BoolProperty"), weapon),
                          enum("EquipItemSlotType", "ELEquipSlotType", "E_NONE"), number("Count", count),
                          number("ReinforceLevel", 0), number("SecondReinforceLevel", 0)])

        stats = structures("FirstStatSimpleList", "LFirstStatSimpleData", [
            props([enum("StatType", "ELFirstStat", name), number("StatData", 0)])
            for name in ("E_VITALITY", "E_VIGOR", "E_CAPACITY", "E_MOTIVITY", "E_TECHNIQUE", "E_ADVANCE")])
        items = structures("PlayerItems", "LItemSaveData", [
            item(0, "Consume_Throw_Granade_Fire", "None", False, 2),
            item(1, "WP_PC_HND_Rapier", "WP_PC_BLD_Rapier", True, 1)])
        boss = props([prop(text("BossIsDead"), text("BoolProperty"), True),
                      prop(text("DefaultActorSpawnableList"), text("ArrayProperty"), [text("Npc-1")], text("StrProperty")),
                      prop(text("SpotUniqueID"), text("StrProperty"), text("BossRoom-LD_Outer_Station_DSN-1"))])
        fighter = props([prop(text("IsDeadState"), text("BoolProperty"), True),
                         prop(text("SpotUniqueID"), text("StrProperty"), text("Npc-1")),
                         prop(text("ActorSpawnable"), text("BoolProperty"), False)])
        root = props([
            structure("CharacterSaveData", "LCharacterSaveData", props([
                prop(text("CharacterName"), text("StrProperty"), text("SaveData-1")), number("PlayerLevel", 10), stats,
                structure("CharacterItem", "LCharacterItemSaveData", props([items]))])),
            structure("SpotSaveData", "LSpotSaveData", props([
                structures("NpcSpotList", "LNpcSpotData", [fighter]), structures("BossRoomSpotList", "LBossRoomSpotData", [boss])]))])
        head = b"GVAS" + bytes(18) + struct.pack("<i", 4) + b"Dev\0" + struct.pack("<ii", 3, 0)
        name = "/Script/ProjectP.LAccountSaveGame" if account else "/Script/ProjectP.LCharacterSaveGame"
        data = gvas.write(head, text(name), root, bytes(4))
        self.assertEqual(gvas.write(*gvas.read(data)), data)
        path.write_bytes(data)

    def test_items_levels_and_a_defeated_boss(self):
        with tempfile.TemporaryDirectory() as temp:
            file = Path(temp) / "ue4savegame.dpx.sav"
            self.save(file)
            found = character(temp, "lies-of-p")
            grenade, rapier = found["inventory"]
            self.assertEqual((grenade["name"], rapier["category"]), ("Throw Grenade Fire", "Weapons"))
            code, answer = run("apply", "lies-of-p", str(file), changes={
                "character": "0", "fields": {"Vitality": 40, "Ergo": 5000}, "quantities": {grenade["ref"]: 999},
                "levels": {rapier["ref"]: 10}, "add": [{"id": "WP_PC_HND_Saber", "category": "Weapons", "level": 5}],
                "panels": {"bosses": {"BossRoom-LD_Outer_Station_DSN-1": 0}}})
            self.assertEqual(code, 0, answer)
            found = character(file, "lies-of-p")
            fields = {entry["key"]: entry["value"] for entry in found["fields"]}
            self.assertEqual((fields["Vitality"], fields["Level"], fields["Ergo"]), (40, 50, 5000))
            self.assertEqual([(item["name"], item["quantity"], item.get("level")) for item in found["inventory"]],
                             [("Throw Grenade Fire", 999, None), ("Rapier", 1, 10), ("Saber", 1, 5)])
            self.assertEqual([entry["value"] for entry in panel(found, "bosses")], [0])
            data = file.read_bytes()
            import gvas
            fighter = gvas.read(data)[2].get("SpotSaveData").get("NpcSpotList")[0]
            self.assertEqual((fighter.get("IsDeadState"), fighter.get("ActorSpawnable")), (False, True))

    def test_the_account_save_is_named(self):
        with tempfile.TemporaryDirectory() as temp:
            file = Path(temp) / "ue4savegame.ps4.sav"
            self.save(file, account=True)
            code, answer = run("inspect", "lies-of-p", str(file))
            self.assertNotEqual(code, 0)
            self.assertIn("account save", answer["error"])


if __name__ == "__main__":
    unittest.main()
