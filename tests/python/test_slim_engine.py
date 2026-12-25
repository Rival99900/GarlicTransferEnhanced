"""The GTA VI engine of the packages (build/python/slim_engine.py): lighter, and the same code."""
import importlib.util
import lzma
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("slim_engine", ROOT / "build" / "python" / "slim_engine.py")
slim = importlib.util.module_from_spec(spec)
spec.loader.exec_module(slim)

SOURCE = '''# License line
# Second line
"""About this file."""
import json  # why


def one(value):
    """Doc of
    two lines."""
    # A comment
    text = "# not a comment"  # é
    long = """keep

    # this"""
    return text, long, value


class Two:
    """Only a doc."""
'''


class SlimEngineTests(unittest.TestCase):
    def test_comments_go_and_the_code_stays(self):
        small = slim.slim(SOURCE)
        self.assertEqual(slim.meaning(small), slim.meaning(SOURCE))
        self.assertTrue(small.startswith("# License line\n# Second line\n"))
        for gone in ("About this file", "A comment", "why", "two lines", "Only a doc"):
            self.assertNotIn(gone, small)
        names = {}
        exec(small, names)
        self.assertEqual(names["one"](1), ("# not a comment", "keep\n\n    # this", 1))

    def test_every_license_line_stays(self):
        for path in list((ROOT / "poc/gta6/engine").glob("*.py"))[:30]:
            source = path.read_text("utf-8")
            if source.startswith("# Save Garage"):
                self.assertEqual(slim.slim(source).splitlines()[0], source.splitlines()[0], path.name)

    def test_the_pack_of_the_portable_exe_opens(self):
        with tempfile.TemporaryDirectory() as folder:
            plain, pack = Path(folder) / "plain", Path(folder) / "pack"
            plain.write_bytes(b"files" * 5000)
            subprocess.run([sys.executable, str(ROOT / "build/python/pack_resources.py"), str(plain), str(pack)], check=True)
            self.assertEqual(lzma.decompress(pack.read_bytes()), plain.read_bytes())


if __name__ == "__main__":
    unittest.main()
