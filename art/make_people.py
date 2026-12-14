"""Writes the hunters into assets/: people.png, every frame of the player,
a squad member and a squad's leader, and people.sprites, the sprites cut from
it with the points where they hold a spear, and the spear they hold.

    python3 art/make_people.py

art/people.py builds the people from 3D shapes with the renderer of
art/dinos.py. It needs numpy and Pillow. The same script writes the same files.
"""

import os
import sys
from multiprocessing import Pool

sys.path.insert(0, os.path.dirname(__file__))

from PIL import Image

import dinos
import people
from make_dinos import strip
from pixel import Canvas, sprite_text

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
ORDER = ["player", "member", "leader"]


def main():
    with Pool(3) as pool:
        built = pool.map(people.build, ORDER)
    strips = [(f"person_{name}", strip(body), len(body), origin, points)
              for name, (body, origin, points) in zip(ORDER, built)]
    width = max(s[1].width for s in strips)
    height = sum(s[1].height for s in strips)
    sheet = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    lines = [
        "# The hunters (art/make_people.py draws them from 3D shapes in art/people.py).",
        f"# Each is {dinos.HEADINGS} headings, clockwise from east, of {len(people.POSES)} frames:",
        "# " + ", ".join(people.POSES) + ".",
        "# The origin is the person's position. `hand` is where the right hand holds",
        "# a spear and the way it points; `back` where a spare one is slung. The frame",
        "# of a person who is down has neither, so they hold nothing (A153).",
        "",
    ]
    y = 0
    for name, im, count, origin, points in strips:
        sheet.paste(im, (0, y))
        w = im.width // count
        lines.append(f"sprite {name}")
        lines.append(f"png people.png 0 {y} {w} {im.height} {count}")
        lines.append(f"origin {origin[0]} {origin[1]}")
        lines.extend(points)
        lines.append("")
        y += im.height
    rows, grip = people.held_spear()
    c = Canvas(len(rows[0]), len(rows))
    c.px = rows
    text = sprite_text(
        "held_spear", [c], origin=grip,
        comment="The spear in a hunter's hand, pointing east from where it is gripped.\n"
                "The engine turns it to the way the hand's point gives, by its steps.")
    text = text.replace("outline ramp k\n", "outline ramp k\nrotsprite 32\n", 1)
    lines.append(text)
    rows, grip = people.slung_spear()
    c = Canvas(len(rows[0]), len(rows))
    c.px = rows
    text = sprite_text(
        "slung_spear", [c], origin=grip,
        comment="A spare spear slung across a hunter's back, pointing east from its middle.\n"
                "The engine turns it to the way the back's point gives, by its steps.")
    text = text.replace("outline ramp k\n", "outline ramp k\nrotsprite 32\n", 1)
    lines.append(text)
    sheet.save(os.path.join(ROOT, "people.png"), optimize=True)
    with open(os.path.join(ROOT, "people.sprites"), "w") as f:
        f.write("\n".join(lines))
    print("wrote people.png", sheet.size, "and people.sprites")


if __name__ == "__main__":
    main()
