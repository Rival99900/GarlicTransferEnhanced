#!/usr/bin/env python3
"""Read-only package size breakdown. No extraction or application mutation."""
import sys
import zipfile
from collections import defaultdict

def report(path):
    with zipfile.ZipFile(path) as archive:
        entries = [entry for entry in archive.infolist() if not entry.is_dir()]
        groups = defaultdict(int)
        for entry in entries:
            name = entry.filename.rsplit("/", 1)[-1]
            if name == "Assets.car":
                group = "Compiled artwork"
            elif name.endswith(".png"):
                group = "PNG resources"
            elif name == "GarlicTransferIOS":
                group = "Native executable"
            elif name.endswith((".ttf", ".otf")):
                group = "Fonts"
            elif name.endswith((".elf", ".bin")):
                group = "Helper/binary resources"
            else:
                group = "Other resources"
            groups[group] += entry.compress_size
        print("IPA compressed member sizes (bytes):")
        for group, size in sorted(groups.items(), key=lambda item: -item[1]):
            print(f"{group}: {size:,}")
        print("Largest 15 members (compressed / unpacked bytes):")
        for entry in sorted(entries, key=lambda item: -item.compress_size)[:15]:
            print(f"{entry.compress_size:,} / {entry.file_size:,} {entry.filename}")

if __name__ == "__main__":
    report(sys.argv[1])
