import contextlib
import io
import tempfile
import unittest
import zipfile
from pathlib import Path

from ReportIPASize import report

class IPASizeReportTests(unittest.TestCase):
    def test_reports_compiled_assets_and_native_binary(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "test.ipa"
            with zipfile.ZipFile(path, "w") as archive:
                archive.writestr("Payload/App.app/Assets.car", b"a" * 100)
                archive.writestr("Payload/App.app/GarlicTransferIOS", b"b" * 200)
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                report(path)
            self.assertIn("Compiled artwork: 100", output.getvalue())
            self.assertIn("Native executable: 200", output.getvalue())
