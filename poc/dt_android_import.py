"""Import an Android "Back up everything" ZIP into the PC Library.

Added by GarlicTransfer Enhanced 0.5.0 (N5). The Android app keeps each
PS5's downloads in profiles/<PS5 ID>/ with the original GarlicTransfer
layout (manifest.json, one folder per entry, metadata.db), which the PC
Library still reads. This copies those folders to
<library>/Android <PS5 ID>/, never overwriting a file, and skips the
pairings (they belong to the phone).
"""
import argparse
import json
import re
import sys
import zipfile
from pathlib import Path, PurePosixPath

MARKER = "garlictransfer-enhanced-android-backup.txt"
HOST = re.compile(r"^[0-9A-Fa-f]{12}$")
LIMIT = 8 * 1024 * 1024 * 1024


def safe_parts(name):
    """Path parts of a ZIP member, or None when it could leave its folder."""
    path = PurePosixPath(name.replace("\\", "/"))
    if path.is_absolute() or any(part in ("", ".", "..") for part in path.parts):
        return None
    if any(":" in part for part in path.parts):
        return None
    return path.parts


def import_backup(archive, library):
    """Copy the profiles of an Android backup into `library`."""
    library = Path(library).expanduser()
    if not library.is_dir():
        raise ValueError(f"the Library folder does not exist: {library}")
    copied = skipped = total = 0
    profiles = set()
    with zipfile.ZipFile(archive) as zf:
        names = zf.namelist()
        if MARKER not in names:
            raise ValueError("this ZIP is not a GarlicTransfer Enhanced Android backup")
        for info in zf.infolist():
            parts = safe_parts(info.filename)
            if parts is None:
                raise ValueError(f"unsafe path in the backup: {info.filename}")
            if info.is_dir() or len(parts) < 3 or parts[0] != "profiles" or not HOST.match(parts[1]):
                continue
            total += info.file_size
            if total > LIMIT:
                raise ValueError("the backup is larger than 8 GB")
            host = parts[1].upper()
            target = library.joinpath(f"Android {host}", *parts[2:])
            profiles.add(host)
            if target.exists():
                skipped += 1
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            with zf.open(info) as source, open(target, "xb") as out:
                while True:
                    chunk = source.read(1024 * 1024)
                    if not chunk:
                        break
                    out.write(chunk)
            copied += 1
    if not profiles:
        raise ValueError("the backup has no downloaded saves")
    return {"profiles": [f"Android {host}" for host in sorted(profiles)], "copied": copied, "skipped": skipped}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive")
    parser.add_argument("library")
    args = parser.parse_args(argv)
    try:
        result = import_backup(args.archive, args.library)
    except (OSError, ValueError, zipfile.BadZipFile) as error:
        print(json.dumps({"error": str(error)}))
        return 1
    print(json.dumps(result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
