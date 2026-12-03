import io
import json
import shutil
import sqlite3
import struct
import tempfile
import unittest
import zipfile
from contextlib import closing
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

from poc.dt_resign import (
    ResignError, _download_job_result, _multipart_resign_request,
    account_id_hex, auto_resign_entry_if_needed,
)


SOURCE_USER = "11223344"
DEST_USER = "55667788"
TITLE_ID = "PPSA01547"
ENTRY_ID = 137


class ResignTests(unittest.TestCase):
    def test_worker_account_order_is_converted_only_at_the_ps5_submission(self):
        account = "0123456789ABCDEF"
        response = SimpleNamespace(stdout=b'{"job_id":"test-job"}')
        for platform, expected in (("ps5", "efcdab8967452301"), ("ps4", "0123456789abcdef")):
            with self.subTest(platform=platform), patch("poc.dt_resign._run_curl", return_value=response) as curl:
                result = _multipart_resign_request("https://example.test", "key", account, platform, "save")
                self.assertEqual(result, {"job_id": "test-job"})
                fields = curl.call_args.args[0]
                self.assertIn(f"account_id={expected}", fields)
                self.assertIn(f"platform={platform}", fields)
        self.assertEqual(account, "0123456789ABCDEF")

    def test_invalid_account_ids_stop_before_the_worker_request(self):
        for account in (None, 1234, "", "0123456789abcde", "0123456789abcdef00", "0123456789abcdeg", "0123456789abcd f"):
            with self.subTest(account=account), patch("poc.dt_resign._run_curl") as curl:
                with self.assertRaisesRegex(ResignError, "16-digit"):
                    _multipart_resign_request("https://example.test", "key", account, "ps5", "save")
                curl.assert_not_called()

    def test_sqlite_accounts_stay_in_canonical_order_including_signed_values(self):
        for stored, expected in ((0x0123456789ABCDEF, "0123456789abcdef"),
                                 (int("f123456789abcdef", 16) - (1 << 64), "f123456789abcdef"),
                                 ("17375808098319191535", "f123456789abcdef")):
            with self.subTest(stored=stored), patch("poc.dt_resign._robust_query", return_value=[(stored,)]):
                self.assertEqual(account_id_hex("metadata.db", SOURCE_USER), expected)

    def make_library(self, root):
        metadata_dir = root / "Transfer-Metadata"
        metadata_dir.mkdir(parents=True)
        template = Path(__file__).resolve().parent.parent / "poc" / "templates" / "single-save.db"
        metadata = metadata_dir / "metadata.db"
        shutil.copyfile(template, metadata)
        with closing(sqlite3.connect(metadata)) as db, db:
            source_account = int("0102030405060708", 16)
            db.execute("UPDATE user_info_tbl SET user_id = ?, account_id = ?", (int(SOURCE_USER, 16), source_account))
            row = db.execute("SELECT * FROM user_info_tbl").fetchone()
            dest = list(row)
            dest[0] = int(DEST_USER, 16)
            dest[1] = int("1122334455667788", 16)
            db.execute("INSERT INTO user_info_tbl VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)", dest)
            db.execute("DELETE FROM dir_entry_info_tbl")
            db.execute(
                "INSERT INTO dir_entry_info_tbl VALUES (?, ?, 1, 3, 0, '', '', ?, ?, ?, 0)",
                (ENTRY_ID, f"/user/home/{SOURCE_USER}/savedata_prospero/{TITLE_ID}/", 8, 8, 8),
            )
        source_path = f"/user/home/{SOURCE_USER}/savedata_prospero/{TITLE_ID}/sdimg_TEST"
        payload = root / "Saves" / SOURCE_USER / TITLE_ID / "sdimg_TEST"
        payload.parent.mkdir(parents=True)
        payload.write_bytes(b"original-save")
        header = bytearray(1304)
        struct.pack_into("<I", header, 0, 0x35504647)
        struct.pack_into("<I", header, 4, ENTRY_ID)
        struct.pack_into("<Q", header, 240, payload.stat().st_size)
        header[276:276 + len(source_path)] = source_path.encode()
        final = bytearray(1304)
        struct.pack_into("<I", final, 0, 0x35504647)
        struct.pack_into("<I", final, 4, ENTRY_ID)
        final[274] = 1
        item = {"path": source_path, "file": payload.name, "size": payload.stat().st_size, "header": header.hex()}
        entry = {"files": [item], "final_header": final.hex()}
        manifest = {"entry_id": ENTRY_ID, "files": [item], str(ENTRY_ID): entry}
        entry_dir = metadata_dir / str(ENTRY_ID)
        entry_dir.mkdir()
        (entry_dir / "manifest.json").write_text(json.dumps(manifest))
        (metadata_dir / "manifest.json").write_text(json.dumps({str(ENTRY_ID): entry}))
        return metadata

    def test_result_zip_is_unpacked_to_encrypted_image(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            image = b"X" * 0x1000
            archive_bytes = io.BytesIO()
            with zipfile.ZipFile(archive_bytes, "w") as archive:
                archive.writestr("sdimg_TEST", image)

            def fake_curl(args, check=True):
                output = args[args.index("-o") + 1]
                Path(output).write_bytes(archive_bytes.getvalue())
                return None

            with patch("poc.dt_resign._run_curl", side_effect=fake_curl):
                self.assertEqual(_download_job_result("https://example.test", "key", "job"), image)

    def test_invalid_result_archive_is_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            archive_bytes = io.BytesIO()
            with zipfile.ZipFile(archive_bytes, "w") as archive:
                archive.writestr("one", b"one")
                archive.writestr("two", b"two")

            def fake_curl(args, check=True):
                Path(args[args.index("-o") + 1]).write_bytes(archive_bytes.getvalue())
                return None

            with patch("poc.dt_resign._run_curl", side_effect=fake_curl):
                with self.assertRaisesRegex(ResignError, "exactly one"):
                    _download_job_result("https://example.test", "key", "job")

    def test_repeated_resign_reuses_same_slot_entry(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            metadata = self.make_library(root)
            resigned_image = b"R" * 0x1000
            with patch("poc.dt_resign.resign_file", return_value=resigned_image) as resign:
                first = auto_resign_entry_if_needed(root, metadata, ENTRY_ID, DEST_USER, "https://example.test", "key")
                second = auto_resign_entry_if_needed(root, metadata, ENTRY_ID, DEST_USER, "https://example.test", "key")
            self.assertEqual(first, second)
            self.assertEqual(resign.call_count, 1)
            with closing(sqlite3.connect(metadata)) as db:
                rows = db.execute("SELECT id, path FROM dir_entry_info_tbl WHERE id >= 100000").fetchall()
            self.assertEqual(len(rows), 1)
            output = root / "Saves" / DEST_USER / TITLE_ID / "sdimg_TEST"
            self.assertEqual(output.read_bytes(), resigned_image)

    def test_same_owner_is_a_noop(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            metadata = self.make_library(root)
            with patch("poc.dt_resign.resign_file") as resign:
                result = auto_resign_entry_if_needed(root, metadata, ENTRY_ID, SOURCE_USER, "https://example.test", "key")
            self.assertEqual(result, ENTRY_ID)
            resign.assert_not_called()


if __name__ == "__main__":
    unittest.main()
