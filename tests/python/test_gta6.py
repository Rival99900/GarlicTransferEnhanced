"""The GTA VI editor (poc/gta6, based on Save Garage). No save here: the ones of the players stay private."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from poc.gta6 import container, editor, extras  # noqa: E402


def ask(*arguments, changes=None):
    done = subprocess.run([sys.executable, "-m", "poc.gta6", *map(str, arguments)], cwd=ROOT, input=json.dumps(changes or {}), capture_output=True, text=True, encoding="utf-8", timeout=60)
    return json.loads(done.stdout)


class CatalogueTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.items = editor.catalog()

    def test_every_kind_of_item_is_there(self):
        for category, least in ((editor.WEAPONS, 90), (editor.FINISHES, 120), (editor.PARTS, 1500), (editor.CAMOS, 5000), (editor.AMMO, 15), (editor.CONSUMABLES, 10), ("Tops", 1500), ("Shoes", 800)):
            self.assertGreater(len(self.items[category]), least, category)

    def test_two_entries_never_look_the_same(self):
        for category, entries in self.items.items():
            looks = [(entry["name"], entry.get("for"), entry.get("note")) for entry in entries]
            self.assertEqual(len(set(looks)), len(looks), category)

    def test_clothes_say_who_can_wear_them(self):
        self.assertEqual({entry.get("for") for entry in self.items["Tops"]} - {None}, {"jason", "lucia"})


class NeedsTests(unittest.TestCase):
    """The counts of hunger (9), sleep (8), strength (1) and cardio (0), and the wait after a workout (3)."""
    NOW = 1_568_000_000

    def test_they_stop_and_start_again(self):
        rows = [[self.NOW - 50, 9], [self.NOW - 90, 8], [self.NOW + 500, 0], [self.NOW + 20, 2], [self.NOW + 30, 3]]
        stopped = extras.counts(rows, self.NOW, True)
        self.assertEqual(sorted(kind for _, kind in stopped), [0, 1, 2, 8, 9])
        self.assertTrue(all(when - self.NOW > extras.FAR for when, kind in stopped if kind in extras.NEED))
        self.assertLess(max(when for when, _ in stopped), 2 ** 31)
        again = dict((kind, when) for when, kind in extras.counts(stopped, self.NOW, False))
        self.assertEqual(again, {9: self.NOW, 8: self.NOW, 1: self.NOW + 3 * extras.DAY, 0: self.NOW + 3 * extras.DAY, 2: self.NOW + 20})

    def test_no_shot_can_change_the_strongest_vest(self):
        import struct
        strongest = extras.VESTS[-1][1]
        self.assertEqual(struct.unpack("f", struct.pack("f", strongest - 5000))[0], strongest)


class FileTests(unittest.TestCase):
    def test_another_file_is_refused_in_plain_words(self):
        with tempfile.TemporaryDirectory() as temp:
            save = Path(temp) / "SARC0000"
            save.write_bytes(b"something else" * 100)
            answer = ask("inspect", save, Path(temp) / "none.json")
            self.assertFalse(answer["ok"])
            self.assertIn("not a decrypted GTA VI save", answer["error"])

    def test_a_save_still_encrypted_asks_for_the_key_file(self):
        with tempfile.TemporaryDirectory() as temp:
            save = Path(temp) / "SARC0000"
            save.write_bytes(b"ASAV" + bytes(4096))
            answer = ask("inspect", save, Path(temp) / "none.json")
            self.assertEqual(answer, {"ok": True, "result": {"needsKeys": True, "characters": []}})

    def test_a_damaged_save_answers_instead_of_crashing(self):
        with tempfile.TemporaryDirectory() as temp:
            save = Path(temp) / "SARC0000"
            save.write_bytes(b"JSAV" + bytes(range(256)) * 40)
            answer = ask("inspect", save, Path(temp) / "none.json")
            self.assertFalse(answer["ok"])
            self.assertTrue(answer["error"])
            self.assertEqual(save.read_bytes()[:4], b"JSAV")

    def test_only_a_file_with_the_right_keys_is_kept(self):
        with tempfile.TemporaryDirectory() as temp:
            source, kept = Path(temp) / "gta6_save_tool.py", Path(temp) / "kept" / "gta6-keys.json"
            source.write_text('SAVE_KEY = bytes.fromhex("' + "11" * 32 + '")\nraise SystemExit("this file never runs")\n', "utf-8")
            answer = ask("keys", source, kept)
            self.assertFalse(answer["ok"])
            self.assertIn("does not hold the keys", answer["error"])
            self.assertFalse(kept.exists())

    def test_slots_are_found_in_folders_of_folders(self):
        with tempfile.TemporaryDirectory() as temp:
            for name in ("dec_2/SARC0002", "dec_0/SARC0000", "dec_m/memory.dat", "dec_s/settings.dat"):
                (Path(temp) / name).parent.mkdir()
                (Path(temp) / name).write_bytes(b"")
            self.assertEqual([path.name for path in container.files(temp)], ["SARC0000", "SARC0002", "memory.dat"])


class NoticeTests(unittest.TestCase):
    LINE = "Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage)"

    def test_the_credit_its_license_asks_for_is_kept(self):
        self.assertTrue((ROOT / "poc/gta6/LICENSE").is_file())
        self.assertIn("NotHGM", (ROOT / "poc/gta6/NOTICE").read_text("utf-8"))
        for path in ("README.md", "src-tauri/core/data/save-editors/editors.json"):
            self.assertIn(self.LINE, (ROOT / path).read_text("utf-8"), path)

    def test_the_keys_of_the_game_are_not_in_the_sources(self):
        for path in (ROOT / "poc/gta6").rglob("*.py"):
            self.assertIsNone(container.read_keys(path), path.name)


if __name__ == "__main__":
    unittest.main()
