"""Save Editor (0.6.0): the editors in save-editors/, on synthetic saves only.

No real save is committed: the Dark Souls II save below is built from zeros
with only the bytes the editor reads.
"""
import json
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EDITORS = ROOT / "save-editors"
sys.path.insert(0, str(EDITORS))

import common  # noqa: E402  (save-editors/common.py)


def run(*args, changes=None):
    result = subprocess.run([sys.executable, str(EDITORS / "run.py"), *args], capture_output=True, timeout=60,
                            input=json.dumps(changes or {}).encode("utf-8"), cwd=EDITORS)
    return result.returncode, json.loads(result.stdout.decode("utf-8"))


def ds2_save(folder, name="Tester", stats=(10,) * 9):
    """userdata0001 (character), its backup and userdata0011 (world) with a copy of the attributes."""
    slot = bytearray(111292)
    struct.pack_into("<9H", slot, 0x20, *stats)
    struct.pack_into("<I", slot, 0x38, max(1, sum(stats) - 53))
    slot[960:960 + 32] = name.encode("utf-16-le").ljust(32, b"\0")
    struct.pack_into("<IIII", slot, 0x1E2C, 0x03B2F3B0, 0, 5, 0)  # a stack of goods
    (folder / "userdata0001").write_bytes(slot)
    (folder / "backup0001").write_bytes(slot)
    world = bytearray(4096)
    struct.pack_into("<9H", world, 1000, *stats)
    world[1022:1022 + len(name) * 2 + 2] = name.encode("utf-16-le") + b"\0\0"
    (folder / "userdata0011").write_bytes(world)


class CommonTests(unittest.TestCase):
    def test_clamp_refuses_values_the_game_does_not_accept(self):
        self.assertEqual(common.clamp("42", 1, 99, "Vigor"), 42)
        with self.assertRaises(common.SaveError):
            common.clamp(20000, 1, 99, "Vigor")
        with self.assertRaises(common.SaveError):
            common.clamp("lots", 1, 99, "Vigor")

    def test_the_backup_gets_a_change_only_where_it_matches_the_original(self):
        with tempfile.TemporaryDirectory() as temp:
            original = bytes(range(64))
            edited = bytearray(original)
            edited[30] = 0xFF
            twin = Path(temp) / "backup0001"
            twin.write_bytes(original)
            self.assertTrue(common.mirror_to_backup(original, bytes(edited), twin))
            self.assertEqual(twin.read_bytes(), bytes(edited))
            other = bytearray(original)
            other[28] = 0  # a backup of another moment of the game
            twin.write_bytes(other)
            self.assertFalse(common.mirror_to_backup(original, bytes(edited), twin))
            self.assertEqual(twin.read_bytes(), bytes(other))

    def test_write_bytes_replaces_the_whole_file(self):
        with tempfile.TemporaryDirectory() as temp:
            target = Path(temp) / "memory.dat"
            target.write_bytes(b"old")
            common.write_bytes(target, b"new data")
            self.assertEqual(target.read_bytes(), b"new data")
            self.assertEqual(sorted(path.name for path in Path(temp).iterdir()), ["memory.dat"])


class CatalogueTests(unittest.TestCase):
    def test_every_listed_editor_has_its_code_license_and_title_ids(self):
        code, answer = run("list")
        self.assertEqual(code, 0)
        editors = [editor for group in answer["result"]["groups"] for editor in group["editors"]]
        self.assertEqual({editor["id"] for editor in editors},
                         {"dark-souls-1", "dark-souls-2", "dark-souls-3", "elden-ring", "nightreign"})
        for editor in editors:
            folder = EDITORS / editor["folder"]
            self.assertTrue((folder / "core.py").is_file(), editor["id"])
            self.assertTrue((folder / "LICENSE").is_file(), editor["id"])
            self.assertTrue(editor["titleIds"], editor["id"])
            for title in editor["titleIds"]:
                self.assertRegex(title, r"^CUSA\d{5}$")
            for title in editor.get("unsupportedTitleIds", []):
                self.assertRegex(title, r"^PPSA\d{5}$")

    def test_every_catalog_loads(self):
        for editor in ("dark-souls-1", "dark-souls-2", "dark-souls-3", "elden-ring"):
            code, answer = run("catalog", editor)
            self.assertEqual(code, 0, answer)
            self.assertTrue(any(answer["result"].values()), editor)

    def test_an_unknown_editor_is_refused(self):
        code, answer = run("inspect", "lies-of-p", "/nowhere")
        self.assertNotEqual(code, 0)
        self.assertFalse(answer["ok"])


class DarkSouls2Tests(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
