import json
import tempfile
import unittest
import zipfile
from pathlib import Path

from poc.dt_android_import import MARKER, import_backup


# GarlicTransfer Enhanced 0.5.0 (N5): Android backup ZIP into the PC Library.
class AndroidImportTest(unittest.TestCase):
    def make(self, folder, members):
        archive = Path(folder) / "backup.zip"
        with zipfile.ZipFile(archive, "w") as zf:
            for name, data in members.items():
                zf.writestr(name, data)
        return archive

    def test_profiles_are_copied_without_overwriting(self):
        with tempfile.TemporaryDirectory() as folder:
            library = Path(folder) / "lib"
            library.mkdir()
            archive = self.make(folder, {
                MARKER: "x",
                "profiles/aabbccddeeff/manifest.json": json.dumps({"1": {}}),
                "profiles/aabbccddeeff/1/manifest.json": "{}",
                "profiles/aabbccddeeff/metadata.db": "db",
                "pairings/AABBCCDDEEFF-14400005/pairing-prefix.bin": "secret",
            })
            (library / "Android AABBCCDDEEFF").mkdir()
            (library / "Android AABBCCDDEEFF" / "metadata.db").write_text("mine")
            result = import_backup(archive, library)
            self.assertEqual(result, {"profiles": ["Android AABBCCDDEEFF"], "copied": 2, "skipped": 1})
            self.assertEqual((library / "Android AABBCCDDEEFF" / "metadata.db").read_text(), "mine")
            self.assertTrue((library / "Android AABBCCDDEEFF" / "1" / "manifest.json").is_file())
            self.assertFalse(any(library.rglob("pairing-prefix.bin")))

    def test_refuses_other_zips_and_unsafe_paths(self):
        with tempfile.TemporaryDirectory() as folder:
            library = Path(folder)
            with self.assertRaisesRegex(ValueError, "not a GarlicTransfer Enhanced Android backup"):
                import_backup(self.make(folder, {"profiles/aabbccddeeff/x": "y"}), library)
            with self.assertRaisesRegex(ValueError, "unsafe path"):
                import_backup(self.make(folder, {MARKER: "x", "profiles/aabbccddeeff/../../evil": "y"}), library)
            with self.assertRaisesRegex(ValueError, "no downloaded saves"):
                import_backup(self.make(folder, {MARKER: "x"}), library)


if __name__ == "__main__":
    unittest.main()
