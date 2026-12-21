"""Shared helpers of the GarlicTransfer Enhanced save editors.

Every editor module (save-editors/<game>/<editor>/core.py) exposes:
    INFO                  dict: id, name, platforms, title IDs, files
    inspect(path)         dict: the characters found and their fields
    apply(path, changes)  dict: what was written
    catalog()             dict: category -> list of {"name", "id"} to add

`changes` (all optional but "character"):
    fields      {key: value}
    quantities  {ref: number}          levels, infusions  {ref: number}
    remove      [ref]                  items taken out of the inventory
    add         [{id, category, quantity, copies, level, infusion}]
    panels      {panel: {key: value}}  see panel()
    effects     {ref: {key: effect}}   relics of Nightreign

A character of `inspect` gives the page what it needs: `fields`, `inventory`
({ref, id, name, category, quantity, max, editable, removable} and, when they
apply, level, levelMax, infusion, where, note, effects), `canAdd` (categories),
`separateCopies` (categories added as copies, the others by quantity),
`infusions` (names), `panels` and `warnings`.

The editors read decrypted PS4/PS5 saves only (the files GarlicSaves or a
local worker writes in a decrypted workspace). They never touch the network.
"""
import json
import os
import struct
from pathlib import Path


class SaveError(Exception):
    """A save the editor cannot read or write safely."""


def read_bytes(path):
    with open(path, "rb") as handle:
        return bytearray(handle.read())


def write_bytes(path, data):
    """Writes through a temporary file so a crash never leaves half a save."""
    path = Path(path)
    temporary = path.with_name(path.name + ".gte-tmp")
    with open(temporary, "wb") as handle:
        handle.write(bytes(data))
        handle.flush()
        os.fsync(handle.fileno())
    os.replace(temporary, path)


def load_json(folder, name):
    with open(Path(folder) / "data" / name, encoding="utf-8") as handle:
        return json.load(handle)


def hex_id(value):
    """'B4 96 40 01' (little-endian bytes as the upstream JSON files write them) -> int."""
    return int.from_bytes(bytes.fromhex(value), "little")


def utf16_name(data, offset, chars=16):
    raw = bytes(data[offset:offset + chars * 2])
    end = 0
    while end + 1 < len(raw) and (raw[end] or raw[end + 1]):
        end += 2
    try:
        return raw[:end].decode("utf-16-le")
    except UnicodeDecodeError:
        return ""


def u8(data, offset):
    return data[offset]


def u16(data, offset):
    return struct.unpack_from("<H", data, offset)[0]


def u32(data, offset):
    return struct.unpack_from("<I", data, offset)[0]


def put(data, offset, value, size):
    fmt = {1: "<B", 2: "<H", 4: "<I"}[size]
    struct.pack_into(fmt, data, offset, value)


def field(key, value, *, group, minimum=0, maximum=0xFFFFFFFF, label=None, editable=True, note=None):
    entry = {"key": key, "label": label or key, "value": value, "group": group,
             "min": minimum, "max": maximum, "editable": editable}
    if note:
        entry["note"] = note
    return entry


def clamp(value, minimum, maximum, name):
    try:
        number = int(value)
    except (TypeError, ValueError):
        raise SaveError(f"{name} must be a whole number.") from None
    if number < minimum or number > maximum:
        raise SaveError(f"{name} must be between {minimum} and {maximum} (got {number}).")
    return number


def decimal(value, minimum, maximum, name):
    try:
        number = float(value)
    except (TypeError, ValueError):
        raise SaveError(f"{name} must be a number.") from None
    if not minimum <= number <= maximum:
        raise SaveError(f"{name} must be between {minimum} and {maximum} (got {value}).")
    return number


def more(held, added, maximum):
    """Quantity of a stack after adding to it (never less than what it holds)."""
    return max(held, min(held + added, maximum))


def panel(key, title, entries, note=None):
    """A group of extra values (bonfires, rings, bosses...) shown under the inventory."""
    out = {"id": key, "title": title, "entries": entries}
    if note:
        out["note"] = note
    return out


def panel_entry(key, label, value, *, group=None, minimum=0, maximum=1, step=1, toggle=False, note=None):
    entry = {"key": str(key), "label": label, "value": value, "min": minimum, "max": maximum, "step": step}
    if toggle:
        entry["toggle"] = True
    if group:
        entry["group"] = group
    if note:
        entry["note"] = note
    return entry


def userdata_files(path):
    """The userdataNNNN files of a decrypted PS4 save folder (or the file itself)."""
    path = Path(path)
    if path.is_file():
        # Any file of the save opens the whole folder; a renamed file opens alone.
        if not (path.name.lower().startswith("userdata") and path.name[8:].isdigit()):
            return [path]
        path = path.parent
    if not path.is_dir():
        raise SaveError(f"{path} does not exist.")
    found = sorted(item for item in path.iterdir()
                   if item.is_file() and item.name.lower().startswith("userdata") and item.name[8:].isdigit())
    if not found:
        raise SaveError("No userdata file in this folder: choose the decrypted save folder of the game.")
    return found


def mirror_to_backup(original, edited, target, context=8):
    """Applies the bytes that changed between two versions of a file to its
    backupNNNN twin (same size), so the game finds the edit whichever copy it
    loads. A change is copied only where the twin held exactly the same bytes
    as the original (with some bytes around): where the two copies differ, the
    same offset can hold something else, and it is left alone."""
    target = Path(target)
    if not target.is_file() or target.stat().st_size != len(original):
        return False
    twin = read_bytes(target)
    changed = False
    index = 0
    size = len(original)
    while index < size:
        if original[index] != edited[index]:
            start = index
            while index < size and original[index] != edited[index]:
                index += 1
            low, high = max(0, start - context), min(size, index + context)
            if twin[low:high] == original[low:high]:
                twin[start:index] = edited[start:index]
                changed = True
        else:
            index += 1
    if changed:
        write_bytes(target, twin)
    return changed


def backup_twin(path):
    path = Path(path)
    name = path.name
    if name.lower().startswith("userdata"):
        return path.with_name("backup" + name[8:])
    return None
