#!/usr/bin/env python3
"""The flat pictures of the Save Editor: the cars and the photo.

    python3 tools/item-pictures/drawings.py

Our own drawings (GPL-3.0 like the app). It needs rsvg-convert and Pillow.
"""
import pathlib
import subprocess
import tempfile

from PIL import Image

OUT = pathlib.Path(__file__).resolve().parents[2] / 'src' / 'enhanced' / 'items'
WORK = pathlib.Path(tempfile.mkdtemp())


def draw(name, svg):
    """One picture, at most 96 px wide, without the empty border."""
    (WORK / f'{name}.svg').write_text(svg, encoding='utf-8')
    subprocess.run(['rsvg-convert', '-w', '384', '-o', WORK / f'{name}.png', WORK / f'{name}.svg'], check=True)
    picture = Image.open(WORK / f'{name}.png').convert('RGBA')
    picture = picture.crop(picture.getbbox())
    picture.thumbnail((96, 96), Image.LANCZOS)
    picture.save(OUT / f'{name}.webp', 'WEBP', quality=80, method=6)


def car(name, a, b, c):
    """A sports car: the light, the colour and the shade of its paint."""
    draw(name, f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 110"><defs>
<linearGradient id="p" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{a}"/><stop offset=".5" stop-color="{b}"/><stop offset="1" stop-color="{c}"/></linearGradient>
<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#a9c6d8"/><stop offset=".45" stop-color="#33434f"/><stop offset="1" stop-color="#131a20"/></linearGradient>
<radialGradient id="w"><stop offset="0" stop-color="#e6e9ec"/><stop offset=".5" stop-color="#9aa2a9"/><stop offset=".62" stop-color="#565d63"/><stop offset=".66" stop-color="#17191b"/><stop offset="1" stop-color="#2a2d30"/></radialGradient></defs>
<ellipse cx="120" cy="99" rx="108" ry="6" fill="#000" opacity=".35"/>
<path d="M10 76c-3-14 4-22 24-26l34-6C86 26 104 17 130 17c24 0 40 10 56 26 22 1 36 6 42 14 4 6 5 14 3 22l-6 9H18z" fill="url(#p)"/>
<path d="M16 66c60-10 150-12 214-4l1 8C160 62 80 64 14 74z" fill="#fff" opacity=".18"/>
<path d="M80 44c14-13 28-19 44-19v20z" fill="url(#g)"/><path d="M130 25c18 0 32 7 44 18l-44 2z" fill="url(#g)"/>
<path d="M127 46v38" stroke="#000" stroke-opacity=".35" stroke-width="1.500" fill="none"/><path d="M134 54h12" stroke="#000" stroke-opacity=".45" stroke-width="3" stroke-linecap="round"/>
<path d="M14 62c7-5 16-6 24-5-4 6-13 9-24 9z" fill="#fff6d0"/><path d="M216 56c6 1 10 3 12 7l-13-1z" fill="#ff5a48"/><path d="M206 46l3 9M222 46l2 10" stroke="{c}" stroke-width="3"/><path d="M198 42h32l4 5h-33z" fill="{b}"/>
<path d="M16 86h206l-3 6H24z" fill="#14181b"/>
<circle cx="57" cy="82" r="20" fill="url(#w)"/><circle cx="186" cy="82" r="20" fill="url(#w)"/>
<g stroke="#2c3135" stroke-width="2.500">{''.join(f'<path d="M{x} 72v20M{x-9} 77l18 10M{x+9} 77l-18 10"/>' for x in (57, 186))}</g></svg>''')

for paint, light, colour, shade in [('red', '#ff7a63', '#d9302c', '#7c1216'), ('blue', '#79b6ff', '#2a68d8', '#122f74'), ('yellow', '#ffe27a', '#eda81e', '#8a5a08'),
                                     ('white', '#ffffff', '#ccd3da', '#7d868f'), ('green', '#8fe0a0', '#2f9a52', '#124a28')]:
    car(f'm_car_{paint}', light, colour, shade)

draw('m_photo', '''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 130"><defs><linearGradient id="a" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8f9489"/><stop offset=".6" stop-color="#4a4d46"/><stop offset="1" stop-color="#23241f"/></linearGradient></defs>
<g transform="rotate(-8 60 65)"><rect x="17" y="12" width="88" height="108" rx="3" fill="#000" opacity=".35"/><rect x="14" y="8" width="88" height="108" rx="3" fill="#ece5d3"/><rect x="21" y="15" width="74" height="74" fill="url(#a)"/>
<path d="M21 66l16-14 12 9 15-20 13 17 18-10v41H21z" fill="#1b1c19" opacity=".75"/><circle cx="76" cy="31" r="7" fill="#d9d6c4" opacity=".6"/><path d="M57 89V67c0-7 9-7 9 0v22z" fill="#0c0d0b"/><circle cx="61.500" cy="59" r="4.500" fill="#0c0d0b"/><path d="M30 101h42" stroke="#6d6552" stroke-width="3" stroke-linecap="round"/></g></svg>''')
