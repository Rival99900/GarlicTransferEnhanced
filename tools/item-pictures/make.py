"""Draws the pictures of the items and saves them as WebP.

    python3 tools/item-pictures/make.py [name...]

Needs g++ and Pillow. The pictures go to src/enhanced/items/ and are kept with
the sources: the app never draws them itself.
"""
import pathlib
import struct
import subprocess
import sys
import tempfile

from PIL import Image

HERE = pathlib.Path(__file__).parent
ITEMS = HERE.parent.parent / "src" / "enhanced" / "items"
LONGEST = 96  # pixels, for a slot shown at 46 to 58: sharp on a screen at 200 %, and light

with tempfile.TemporaryDirectory() as folder:
    program = pathlib.Path(folder) / "render"
    subprocess.run(["g++", "-O3", "-march=native", "-ffast-math", "-std=c++17", "-pthread", HERE / "render.cpp", HERE / "models.cpp", "-o", program], check=True)
    subprocess.run([program, folder, "440", *sys.argv[1:]], check=True)
    for raw in sorted(pathlib.Path(folder).glob("*.rgba")):
        data = raw.read_bytes()
        size = struct.unpack("<i", data[:4])[0]
        # Premultiplied while it gets smaller, so the edges keep their colour.
        image = Image.frombytes("RGBA", (size, size), data[4:]).convert("RGBa")
        image = image.crop(image.getbbox())
        ratio = LONGEST / max(image.size)
        image = image.resize([max(1, round(side * ratio)) for side in image.size], Image.LANCZOS).convert("RGBA")
        image.save(ITEMS / f"{raw.stem}.webp", quality=74, alpha_quality=40, method=6)
