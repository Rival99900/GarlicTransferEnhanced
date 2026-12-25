"""The files of a GTA VI save: SARC0000 to SARC0014 (one story slot each) and memory.dat (the Autosave).

The save is a JSAV. GarlicSaves gives it as it is, next to a chives.dat that
holds the container the game wrote. A jailbroken PS5 and some tools give the
container itself (ASAV): it is encrypted by the game, and only opens with the
four values of a key file the player chooses. Nothing here ships them.
"""
import functools
from pathlib import Path
import re

from .setup import ready  # noqa: F401 (the folder of the engine)
import encsave
import savedit
import xboxsave

SLOT = re.compile(r"SARC(\d{4})", re.I)
LESS = "add less, or edit a manual save (SARC0000 to SARC0014)."
KEYS_WANTED = "This save is still encrypted by the game (ASAV)."


class Problem(Exception):
    """What to tell the player."""


def files(target):
    """The save files of a file, a folder, or a folder of folders (one for each slot)."""
    target = Path(target)
    if target.is_file():
        return [target]
    found = [path for path in target.glob("*") if path.is_file() and is_save(path.name)]
    found = found or [path for path in target.glob("*/*") if path.is_file() and is_save(path.name)]
    return sorted(found, key=lambda path: (path.name.lower() == "memory.dat", path.name.lower(), str(path)))


def is_save(name):
    return bool(SLOT.fullmatch(name)) or name.lower() == "memory.dat"


class Container:
    """One file, and how to write it back the way it was."""

    def __init__(self, path, keys, sealed=False):
        self.path, self.sealed = Path(path), sealed
        self.raw = self.path.read_bytes()
        self.autosave = self.path.name.lower() == "memory.dat"
        self.keys = keys
        # Between two versions of the game the container can be wrapped (chives.dat opened by hand).
        self.wrapped = self.raw.startswith(b"SLAYER1\0")
        self.asav = xboxsave.unwrap_slayer(self.raw) if self.wrapped else self.raw if self.raw[:4] == b"ASAV" else None
        self.chives = self.path.with_name("chives.dat")
        self.header = None
        if self.asav is not None:
            if keys is None:
                raise Problem(KEYS_WANTED)
            try:
                self.header = xboxsave.parse_header(self.asav)
                if not xboxsave.is_story(self.header):
                    raise Problem("This file holds the profile or the settings of the game, not a story save. Open a SARC0000 to SARC0014 file, or memory.dat.")
            except xboxsave.XboxSaveError as error:
                raise Problem(f"The container of this save could not be opened ({error.code}: {error.detail}).") from error
        elif self.raw[:4] != b"JSAV":
            raise Problem("This file is not a decrypted GTA VI save. Choose the folder, or the SARC0000 to SARC0014 or memory.dat file, of a decrypted save.")

    @functools.cached_property
    def jsav(self):
        """The save itself. Opening a container takes a second or two."""
        if self.asav is None:
            return self.raw
        try:
            # The seal of the whole file takes a second to check: the edit that writes the save checks it.
            return xboxsave.decode(self.asav, self.keys, check_tag=self.sealed)[0]
        except xboxsave.XboxSaveError as error:
            raise Problem(f"The container of this save could not be opened ({error.code}: {error.detail}).") from error

    def about(self):
        """The header of the container: when the game made the save, and its name in the menu."""
        header = self.header
        if header is None and self.chives.is_file():
            try:
                inside = xboxsave.unwrap_slayer(self.chives.read_bytes())
                header = xboxsave.parse_header(inside) if inside else None
            except (OSError, xboxsave.XboxSaveError):
                header = None
        return header

    def write(self, jsav):
        """The files to write: {path: bytes}."""
        if self.asav is None:
            size = savedit.autosave_size(jsav)
            if self.autosave and size > max(savedit.AUTOSAVE_MAX, savedit.autosave_size(self.jsav)):
                raise Problem(f"The Autosave would be {size:,} bytes, and it takes {savedit.AUTOSAVE_MAX:,} at most: {LESS}")
            written = {self.path: jsav}
            template = self._chives(jsav)
            if template:
                written[self.chives] = template
            return written
        # Dated now, so that the game loads this save first; the seal of the container covers the date.
        container = xboxsave.encode(jsav, encsave.newer_header(self.asav)[0], self.keys)
        if self.autosave:
            if len(container) > xboxsave.PS5_AUTOSAVE_SIZE:
                raise Problem(f"The Autosave would be {len(container):,} bytes, and its file holds {xboxsave.PS5_AUTOSAVE_SIZE:,}: {LESS}")
            container = xboxsave.to_ps5_autosave_file(container, self.asav)
        if self.wrapped:
            return {self.path: rewrap(self.raw, container)}
        written = {self.path: container}
        if self.chives.is_file():
            chives = self.chives.read_bytes()
            if xboxsave.unwrap_slayer(chives) is not None:
                written[self.chives] = rewrap(chives, container)
        return written

    def _chives(self, jsav):
        """The template GarlicSaves encrypts the save with: dated now, so that the game loads this save first."""
        if not self.chives.is_file():
            return None
        try:
            chives, _ = encsave.newer_chives(self.chives.read_bytes())
            return encsave.roomy_chives(chives, jsav, self.path.name)[0]
        except encsave.EncSaveError:
            return None


def rewrap(chives, container):
    """The same wrapper around another container."""
    where = encsave._slayer_asav(chives)
    if where is None:
        raise Problem("The chives.dat of this save holds no container.")
    start, size = where
    return chives[:start - 8] + len(container).to_bytes(8, "little") + container + chives[start + size:]


def read_keys(path):
    """The values of a kept key file, or None."""
    try:
        return xboxsave.parse_keys(Path(path).read_bytes())
    except (OSError, xboxsave.XboxSaveError):
        return None


def nearby_keys(target):
    """A key file next to the save, as players keep it."""
    folder = Path(target) if Path(target).is_dir() else Path(target).parent
    for place in (folder, folder.parent):
        for path in place.glob("gta6*"):
            if path.suffix.lower() in (".py", ".json") and path.is_file() and path.stat().st_size < 1 << 20:
                keys = read_keys(path)
                if keys:
                    return keys
    return None


def keep_keys(source, kept):
    """Keeps the four values of the file the player chose. The file is read as text: nothing in it runs."""
    try:
        keys = xboxsave.parse_keys(Path(source).read_bytes())
    except (OSError, xboxsave.XboxSaveError) as error:
        raise Problem("This file does not hold the keys of the GTA VI saves (SAVE_KEY, INITIAL_COUNTER, INNER_STATE and OUTER_STATE).") from error
    kept = Path(kept)
    kept.parent.mkdir(parents=True, exist_ok=True)
    kept.write_text(xboxsave.keys_json(keys), "utf-8")
    return True
