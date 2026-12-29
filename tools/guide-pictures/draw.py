#!/usr/bin/env python3
"""Draws src/enhanced/guides/*.webp from scenes.cjs.

    python3 tools/guide-pictures/draw.py [scene…]

Needs Node.js, Google Chrome (or CHROME=<path>) and Pillow. Each scene also
gets a picture that does not move (<scene>-still.webp), for the people who asked
their system for less movement.
"""
import io
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
OUT = HERE.parent.parent / "src" / "enhanced" / "guides"
FPS = 20
COLUMNS = 6


def frames(name):
    """Every frame of a scene, from one picture where they are side by side."""
    script = f"const s=require({json.dumps(str(HERE / 'scenes.cjs'))});const n=Math.round(s.SCENES[{name!r}][0]*{FPS});process.stdout.write(JSON.stringify([s.W,s.H,Array.from({{length:n}},(_,i)=>s.frame({name!r},i/{FPS}))]))"
    width, height, drawings = json.loads(subprocess.run(["node", "-e", script], capture_output=True, text=True, check=True).stdout)
    found = []
    # Chrome refuses a window that is too tall: 24 frames at a time.
    for start in range(0, len(drawings), 24):
        some = drawings[start:start + 24]
        rows = -(-len(some) // COLUMNS)
        page = "<style>*{margin:0;padding:0}body{width:%dpx;font-size:0}svg{float:left}</style>%s" % (width * COLUMNS, "".join(
            drawing.replace('id="', f'id="f{at}').replace("url(#", f"url(#f{at}") for at, drawing in enumerate(some)))
        with tempfile.TemporaryDirectory() as folder:
            source, picture = Path(folder, "page.html"), Path(folder, "page.png")
            source.write_text(f"<!doctype html><meta charset=utf-8>{page}", encoding="utf-8")
            subprocess.run([os.environ.get("CHROME", "google-chrome"), "--headless=new", "--no-sandbox", "--hide-scrollbars", "--force-device-scale-factor=1",
                            f"--window-size={width * COLUMNS},{height * rows}", f"--screenshot={picture}", source.as_uri()], check=True, capture_output=True)
            sheet = Image.open(io.BytesIO(picture.read_bytes())).convert("RGB")
        found += [sheet.crop((at % COLUMNS * width, at // COLUMNS * height, (at % COLUMNS + 1) * width, (at // COLUMNS + 1) * height)) for at in range(len(some))]
    return found


def main():
    names = sys.argv[1:] or json.loads(subprocess.run(["node", "-p", f"JSON.stringify(Object.keys(require({json.dumps(str(HERE / 'scenes.cjs'))}).SCENES))"], capture_output=True, text=True, check=True).stdout)
    OUT.mkdir(parents=True, exist_ok=True)
    for name in names:
        first, *rest = frames(name)
        target = OUT / f"{name}.webp"
        first.save(target, save_all=True, append_images=rest, duration=1000 // FPS, loop=0, quality=70, method=6, minimize_size=True)
        still = ([first] + rest)[len(rest) * 6 // 10]
        still.save(OUT / f"{name}-still.webp", quality=82, method=6)
        print(name, len(rest) + 1, "frames", target.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
