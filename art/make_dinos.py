"""Writes the dinosaurs into assets/: dinos.png, every frame of every species
and its shadow, and dinos.sprites, the sprites cut from it.

    python3 art/make_dinos.py

Drawing them takes a few minutes (art/dinos.py renders each frame from 3D
shapes), so it is a script of its own; art/make_assets.py writes the rest.
It needs numpy and Pillow. The same script writes the same files.
"""

import math
import os
import pickle
import sys
from multiprocessing import Pool

sys.path.insert(0, os.path.dirname(__file__))

from PIL import Image

import dinos
import palette as P
from pixel import Canvas, sprite_text

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
ORDER = ["duckbill", "raptor", "hornface", "clubtail", "longneck", "tyrant", "snapper"]


def rgba(key):
    h = P.HEX[key]
    return (int(h[1:3], 16), int(h[3:5], 16), int(h[5:7], 16), 255)


def strip(frames):
    h, w = len(frames[0]), len(frames[0][0])
    im = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
    px = im.load()
    for i, f in enumerate(frames):
        for y, row in enumerate(f):
            for x, k in enumerate(row):
                if k != ".":
                    px[i * w + x, y] = rgba(k)
    return im


def main():
    # `python3 art/make_dinos.py raptor` draws only the raptor again, and
    # takes the others from the last run's cache in /tmp.
    cache = "/tmp/clanker-dino-art"
    os.makedirs(cache, exist_ok=True)
    again = [s for s in ORDER if not sys.argv[1:] or s in sys.argv[1:]]
    with Pool(min(4, len(again))) as pool:
        fresh = dict(zip(again, pool.map(dinos.build, again)))
    built = []
    for s in ORDER:
        path = os.path.join(cache, s + ".pickle")
        if s in fresh:
            with open(path, "wb") as f:
                pickle.dump(fresh[s], f)
            built.append(fresh[s])
        else:
            with open(path, "rb") as f:
                built.append(pickle.load(f))
    strips = []
    for name, (body, shade, origin) in zip(ORDER, built):
        strips.append((f"dino_{name}", strip(body), len(body), origin))
        strips.append((f"shadow_{name}", strip(shade), len(shade), origin))
    width = max(s[1].width for s in strips)
    height = sum(s[1].height for s in strips)
    sheet = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    lines = [
        "# The dinosaurs (art/make_dinos.py draws them from 3D shapes in art/dinos.py).",
        f"# Each is {dinos.HEADINGS} headings, clockwise from east, of {len(dinos.POSES)} frames:",
        "# " + ", ".join(dinos.POSES) + ";",
        f"# its shadow the same headings of {len(dinos.SHADOWS)}: " + ", ".join(dinos.SHADOWS) + ",",
        "# drawn first with the Darker blend. The origin is the dinosaur's position.",
        "",
    ]
    y = 0
    for name, im, count, origin in strips:
        sheet.paste(im, (0, y))
        w = im.width // count
        lines.append(f"sprite {name}")
        lines.append(f"png dinos.png 0 {y} {w} {im.height} {count}")
        lines.append(f"origin {origin[0]} {origin[1]}")
        lines.append("")
        y += im.height
    frames = []
    for f in dinos.daze():
        c = Canvas(len(f[0]), len(f))
        c.px = f
        frames.append(c)
    lines.append(sprite_text("daze", frames, origin=(6, 3), outline=False,
                             comment="Stars that circle over a stunned dinosaur."))
    frames = []
    for f in dinos.stuck_spears():
        c = Canvas(len(f[0]), len(f))
        c.px = f
        frames.append(c)
    lines.append(sprite_text(
        "stuck_spear", frames, origin=dinos.SPEAR_ORIGIN,
        comment=f"A spear stuck in a dinosaur: {dinos.HEADINGS} headings, each leaning\n"
                "to the dinosaur's right, then its left. The origin is the wound."))
    frames = []
    for f in dinos.lying_spears():
        c = Canvas(len(f[0]), len(f))
        c.px = f
        frames.append(c)
    lines.append(sprite_text(
        "spear", frames, origin=dinos.LYING_ORIGIN,
        comment=f"A spear on the ground or in flight: {dinos.HEADINGS} headings, the head\n"
                "pointing clockwise from east. The origin is its middle."))
    sheet.save(os.path.join(ROOT, "dinos.png"), optimize=True)
    with open(os.path.join(ROOT, "dinos.sprites"), "w") as f:
        f.write("\n".join(lines))
    print("wrote dinos.png", sheet.size, "and dinos.sprites")


if __name__ == "__main__":
    main()
