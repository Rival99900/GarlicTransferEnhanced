"""Choosing the saves inside a game: what is kept, and when the download stops."""
import io
import json
import os
import shutil
import sqlite3
import struct
import tempfile
import unittest
from contextlib import closing, redirect_stdout
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

from poc import dt_backend, dt_download
from poc.dt_layout import metadata_file, read_manifest_entry
from poc.dt_save_choice import SMALL_REST, Choice, Lines, read_names

USER = "/user/home/11223344"


def header(entry_id, path, size, modified=1700000000):
    record = bytearray(1304)
    struct.pack_into("<II", record, 0, 0x35504647, entry_id)
    struct.pack_into("<Q", record, 0x20, size)
    struct.pack_into("<Q", record, 0xD0, modified)
    struct.pack_into("<Q", record, 0xF0, size)
    record[276:276 + len(path)] = path.encode()
    return bytes(record)


def sending(entry_id, folder, names, size=8):
    for name in names:
        yield header(entry_id, f"{folder}/{name}", size)
        yield name.encode().ljust(size, b".")[:size]
    yield dt_download.end_record(entry_id)


class Channel:
    """A data channel that sends one folder after the other."""

    def __init__(self, folders):
        self.folders, self.records, self.closed = folders, iter(()), False
        self.sock = SimpleNamespace(settimeout=lambda value: None)
        self.recv_key = self.recv_nonce = None
        self.recv_sequence = 0

    def request(self, command, body):
        if command == 0xB2:
            _, entry_id = struct.unpack("<II", body)
            self.records = sending(entry_id, *self.folders[entry_id])
        return 7

    def response(self, command, sub):
        return 0, b""

    def close(self):
        self.closed = True


class ChoiceTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.names = [f"sdimg_SLOT{number}" for number in range(6)]

    def download(self, rule=None, *, total=SMALL_REST * 4, poll=None, names=None, paired=False):
        channel = Channel({41: (f"{USER}/savedata_prospero/PPSA12345", names or self.names)})
        events = []
        with patch.object(dt_download, "recv_record", side_effect=lambda *_: next(channel.records)), redirect_stdout(io.StringIO()):
            finished = dt_download.download_entry(channel, 41, self.root, choice=Choice(41, rule, paired=paired, poll=poll),
                                                  on_file=events.append, total=total)
        entry = read_manifest_entry(self.root, 41)[1]
        self.assertEqual(bytes.fromhex(entry["final_header"])[274], 1)
        return finished, [item["file"] for item in entry["files"]], events

    def test_everything_is_kept_without_a_rule(self):
        finished, files, events = self.download()
        self.assertTrue(finished)
        self.assertEqual(files, self.names)
        self.assertEqual([event["state"] for event in events], ["receiving", "kept"] * 6)
        self.assertEqual(events[-1]["entryReceived"], 48)

    def test_the_download_stops_once_the_chosen_saves_are_there(self):
        finished, files, events = self.download({"only": ["sdimg_SLOT1", "sdimg_SLOT3"]})
        self.assertFalse(finished)
        self.assertEqual(files, ["sdimg_SLOT1", "sdimg_SLOT3"])
        self.assertEqual(events[-1]["name"], "sdimg_SLOT3")
        self.assertFalse(list(self.root.rglob("*.part")))

    def test_a_small_end_is_read_to_keep_the_channel_open(self):
        finished, files, _ = self.download({"only": ["sdimg_SLOT1"]}, total=48)
        self.assertTrue(finished)
        self.assertEqual(files, ["sdimg_SLOT1"])

    def test_words_and_copies(self):
        names = ["sdimg_sce_bu_SLOT0", "sdimg_AUTO1", "sdimg_SLOT2"]
        self.assertEqual(self.download({"contains": ["auto"]}, names=names)[:2], (True, ["sdimg_AUTO1"]))
        self.assertEqual(self.download({"copies": False}, names=names)[:2], (True, names[1:]))

    def test_new_saves_are_kept_with_the_chosen_ones(self):
        finished, files, _ = self.download({"only": ["sdimg_SLOT1"], "known": self.names[:4]})
        self.assertEqual((finished, files), (True, ["sdimg_SLOT1", "sdimg_SLOT4", "sdimg_SLOT5"]))

    def test_a_ps4_save_waits_for_its_bin_file(self):
        names = ["sdimg_A", "sdimg_B", "A.bin", "B.bin", "sdimg_C", "C.bin"]
        self.assertEqual(self.download({"only": ["sdimg_A"]}, names=names, paired=True)[:2], (False, ["sdimg_A", "A.bin"]))
        # Stopped between a save and its .bin file: it is not kept.
        asked = iter([[], [], [], [], [], [{"action": "stop", "when": "now"}]])
        self.assertEqual(self.download(names=names, paired=True, poll=lambda: next(asked, []))[:2], (False, ["sdimg_A", "sdimg_B", "A.bin", "B.bin"]))

    def test_requests_during_the_download(self):
        asked = iter([[], [{"action": "skip", "entryId": 41, "name": "sdimg_SLOT1"}, {"action": "skip", "entryId": 9, "name": "sdimg_SLOT2"}], [],
                      [{"action": "stop", "when": "file"}]])
        finished, files, _ = self.download(poll=lambda: next(asked, []))
        self.assertFalse(finished)
        # Asked between two saves: the one that just arrived was the last.
        self.assertEqual(files, ["sdimg_SLOT0", "sdimg_SLOT2"])


class LinesTests(unittest.TestCase):
    def test_a_pipe_is_read_during_a_download_and_after(self):
        reading, writing = os.pipe()
        with os.fdopen(reading) as stream, os.fdopen(writing, "w") as app:
            lines = Lines(stream)
            app.write('{"entryIds": [1]}\n')
            app.flush()
            self.assertEqual(json.loads(next(iter(lines))), {"entryIds": [1]})
            self.assertEqual(lines.poll(), [])
            app.write('{"action": "skip"}\n{"action": "stop"}\n')
            app.flush()
            found = []
            while len(found) < 2:
                found += lines.poll()
            self.assertEqual([item["action"] for item in found], ["skip", "stop"])
            app.write('{"action": "finish"}\n')
            app.close()
            self.assertEqual([json.loads(line) for line in lines], [{"action": "finish"}])


class SessionTests(unittest.TestCase):
    """The whole session: an early stop, then another game on a new channel."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.handle = self.root / "library/Transfer-Metadata/001122334455"
        self.database = self.root / "source.db"
        shutil.copyfile(Path(__file__).resolve().parents[2] / "poc/templates/single-save.db", self.database)
        with closing(sqlite3.connect(self.database)) as db, db:
            db.execute("UPDATE user_info_tbl SET user_id=?, account_id=?, uuid=?, user_name='Player'",
                       (0x11223344, int("0102030405060708", 16), "0102030405060708"))
            db.execute("DELETE FROM dir_entry_info_tbl")
            for entry_id, title in ((41, "PPSA12345"), (42, "PPSA54321")):
                db.execute("INSERT INTO dir_entry_info_tbl VALUES (?, ?, 1, 3, 0, '', '', ?, ?, ?, 0)",
                           (entry_id, f"{USER}/savedata_prospero/{title}/", *[SMALL_REST * 3] * 3))

    def run_session(self, *requests, refuse=False):
        folders = {41: (f"{USER}/savedata_prospero/PPSA12345", ["sdimg_A", "sdimg_B", "sdimg_C"]),
                   42: (f"{USER}/savedata_prospero/PPSA54321", ["sdimg_X", "sdimg_Y"])}
        channels, events = [], []

        def opened(*_, **__):
            if refuse and channels:
                raise ConnectionRefusedError("data port 1005 refused")
            channels.append(Channel(folders))
            return channels[-1]

        def metadata(_, output):
            destination = metadata_file(output, for_write=True)
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(self.database, destination)

        command = SimpleNamespace(close=lambda: None, request=lambda code, body: 7, response=lambda code, sub: (0, b""))
        with patch.object(dt_backend, "launch_console", return_value=b"host-id:001122334455\nsystem-version:13600000\n"), \
                patch.object(dt_backend, "open_data_channel", side_effect=opened), patch.object(dt_backend, "DtChannel", return_value=command), \
                patch.object(dt_backend, "download_metadata", side_effect=metadata), patch.object(dt_backend, "read_user_registry", return_value=b"JP\0"), \
                patch.object(dt_backend, "emit", side_effect=lambda kind, **values: events.append(json.loads(json.dumps({"type": kind, **values})))), \
                patch.object(dt_backend.sys, "stdin", iter(json.dumps(request) + "\n" for request in requests)), \
                patch.object(dt_download, "recv_record", side_effect=lambda *_: next(channels[-1].records)), redirect_stdout(io.StringIO()):
            dt_backend.download({"consoleManifest": True, "libraryRoot": str(self.root / "library"), "hostId": "001122334455",
                                 "output": str(self.handle), "oracleHost": "127.0.0.1", "clientHost": "127.0.0.1", "interface": 1,
                                 "entryIds": [], "waitForSelection": True, "accountId": str(int("0102030405060708", 16))})
        return channels, events

    def local(self, title):
        return sorted(path.name for path in (self.root / "library/Saves/0102030405060708" / title).iterdir())

    def test_an_early_stop_keeps_the_choice_and_opens_a_new_channel_for_the_next_game(self):
        channels, events = self.run_session({"entryIds": [41], "choices": {"41": {"only": ["sdimg_B"]}}}, {"action": "stop"}, {"entryIds": [42]}, {"action": "finish"})
        self.assertEqual(self.local("PPSA12345"), ["sdimg_B"])
        self.assertEqual(self.local("PPSA54321"), ["sdimg_X", "sdimg_Y"])
        self.assertEqual([channel.closed for channel in channels], [True, True])
        lists = [event["entries"] for event in events if event["type"] == "entries"]
        self.assertNotIn("inside", lists[0][0])
        self.assertEqual([(item["name"], item["local"]) for item in lists[1][0]["inside"]], [("sdimg_A", False), ("sdimg_B", True)])
        self.assertFalse(lists[1][0]["insideComplete"])
        self.assertTrue(lists[2][1]["insideComplete"])
        self.assertEqual(events[-1]["type"], "done")
        self.assertEqual(set(read_names(self.handle)), {"user/home/11223344/savedata_prospero/PPSA12345", "user/home/11223344/savedata_prospero/PPSA54321"})

    def test_the_games_that_may_stop_early_come_last(self):
        channels, events = self.run_session({"entryIds": [41, 42], "choices": {"41": {"only": ["sdimg_A"]}}}, {"action": "finish"})
        self.assertEqual(len(channels), 1)
        self.assertEqual([event["progress"]["entryId"] for event in events if event.get("progress")], [42, 41])

    def test_a_choice_that_is_not_on_the_ps5_changes_nothing(self):
        _, events = self.run_session({"entryIds": [41], "choices": {"41": {"only": ["sdimg_Z"]}}}, {"action": "finish"})
        self.assertFalse((self.root / "library/Saves").exists())
        self.assertEqual(next(event for event in events if event["type"] == "downloaded")["entryIds"], [])

    def test_a_refused_new_channel_says_that_the_saves_are_safe(self):
        with self.assertRaisesRegex(RuntimeError, "What was downloaded is safe"):
            self.run_session({"entryIds": [41], "choices": {"41": {"only": ["sdimg_A"]}}}, {"entryIds": [42]}, refuse=True)
        self.assertEqual(self.local("PPSA12345"), ["sdimg_A"])


if __name__ == "__main__":
    unittest.main()
