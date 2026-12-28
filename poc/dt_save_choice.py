"""Which saves of a game are kept during a download, and when it can stop.

The PS5 sends the folder of a game file by file, in its own order, and gives
the name of a file only when it sends it. So a choice can be made before (with
the names seen last time) or while the files arrive: a file that is not wanted
is read and thrown away, and the download stops as soon as everything that was
asked for is there.
"""
import json
import os
import queue
import threading
from pathlib import Path

NAMES_FILE = "save-names.json"
# Less than this to go: reading the end is faster than a new connection.
SMALL_REST = 24 << 20


def pair_key(name):
    """The same key for a PS4 save image and its .bin file."""
    key = str(name).casefold()
    if key.endswith(".bin"):
        key = key[:-4]
    return key[6:] if key.startswith("sdimg_") else key


def is_ps5_copy(name):
    """The copies that the PS5 itself keeps of a save."""
    return pair_key(name).startswith("sce_bu_")


class Lines:
    """The requests of the app, one JSON line each, also readable during a download."""

    def __init__(self, stream):
        self.stream = stream
        self.lines = queue.Queue()
        self.reader = None
        self.ended = False
        self.rest = b""
        try:
            self.descriptor = stream.fileno()
        except (AttributeError, OSError, ValueError):
            self.descriptor = None
            self.items = iter(stream)

    def _read(self):
        # Not through the buffered stream: a thread that waits in it would
        # stop Python from closing cleanly.
        if self.descriptor is None:
            return next(self.items, None)
        while b"\n" not in self.rest:
            piece = os.read(self.descriptor, 65536)
            if not piece:
                return None
            self.rest += piece
        line, _, self.rest = self.rest.partition(b"\n")
        return line.decode("utf-8", errors="replace")

    def _listen(self):
        if self.reader is None and not self.ended:
            self.reader = threading.Thread(target=lambda: self.lines.put(self._read()), daemon=True)
            self.reader.start()

    def _taken(self, line):
        self.reader = None
        self.ended = line is None
        return line

    def __iter__(self):
        while not self.ended:
            line = self._taken(self.lines.get()) if self.reader is not None else self._taken(self._read())
            if line is not None:
                yield line

    def poll(self):
        """The requests that arrived since the last time, without waiting."""
        found = []
        self._listen()
        while self.reader is not None:
            try:
                line = self._taken(self.lines.get_nowait())
            except queue.Empty:
                break
            if line is not None and line.strip():
                found.append(json.loads(line))
            self._listen()
        return found


def _names(value):
    return {pair_key(name) for name in value if isinstance(name, str) and name} if isinstance(value, list) else set()


class Choice:
    """What is wanted of one game. Without a rule everything is."""

    def __init__(self, entry_id, rule=None, *, paired=False, poll=None):
        rule = rule if isinstance(rule, dict) else {}
        self.entry_id = entry_id
        self.only = _names(rule["only"]) if isinstance(rule.get("only"), list) else None
        self.words = [word.casefold() for word in rule.get("contains") or [] if isinstance(word, str) and word.strip()]
        self.skipped = _names(rule.get("skip"))
        self.copies = rule.get("copies") is not False
        # With the list the choice was made from: a save that is not in it is new, and wanted.
        self.known = _names(rule["known"]) if isinstance(rule.get("known"), list) else None
        self.paired = paired
        self.poll = poll
        self.kept = {}
        self.stop = None

    @property
    def limited(self):
        return self.only is not None or bool(self.words)

    def listen(self):
        for request in self.poll() if self.poll is not None else ():
            if not isinstance(request, dict) or request.get("entryId") not in (None, self.entry_id):
                continue
            if request.get("action") == "stop":
                self.stop = "file" if request.get("when") == "file" else "now"
            elif request.get("action") == "skip" and isinstance(request.get("name"), str):
                (self.skipped.add if request.get("skip") is not False else self.skipped.discard)(pair_key(request["name"]))

    def wants(self, name):
        key = pair_key(name)
        if key in self.skipped or not self.copies and is_ps5_copy(name):
            return False
        if not self.limited:
            return True
        if self.known is not None and key not in self.known:
            return True
        return self.only is not None and key in self.only or any(word in key for word in self.words)

    def arrived(self, name):
        self.kept.setdefault(pair_key(name), set()).add(str(name).casefold().endswith(".bin"))

    def whole(self, key):
        return key in self.kept and (not self.paired or len(self.kept[key]) == 2)

    def leaving(self):
        """Asked to stop, and nothing that is wanted is on its way."""
        return self.stop == "now" or self.stop == "file" and self.complete()

    def complete(self):
        """Everything that was asked for by name is there."""
        if self.stop == "file":
            # The .bin file of a PS4 save comes with it.
            return all(self.whole(key) for key in self.kept)
        return self.only is not None and self.known is None and not self.words and all(self.whole(key) for key in self.only - self.skipped)


# ---- The names seen in each game ----

def read_names(handle):
    try:
        found = json.loads((Path(handle) / NAMES_FILE).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    return found if isinstance(found, dict) else {}


def remember_names(handle, path, files, complete):
    """Keeps the names of a game for the next choice. Never stops a download."""
    known = read_names(handle)
    key = path.strip("/")
    before = known.get(key, {}).get("files", []) if isinstance(known.get(key), dict) else []
    names = {item["name"] for item in files}
    # The files that were not reached this time may still be there.
    rest = [] if complete else [item for item in before if isinstance(item, dict) and item.get("name") not in names]
    known[key] = {"complete": complete or bool(known.get(key, {}).get("complete")) and bool(rest or before),
                  "files": [{"name": item["name"], "size": item["size"], "modified": item["modified"]} for item in files] + rest}
    target = Path(handle) / NAMES_FILE
    try:
        partial = target.with_suffix(".tmp")
        partial.write_text(json.dumps(known, ensure_ascii=False), encoding="utf-8")
        os.replace(partial, target)
    except OSError as error:
        print(f"[names] not kept: {error}")
