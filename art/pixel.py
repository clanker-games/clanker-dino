"""Small tools for drawing palette-keyed pixel art in Python.

A Canvas holds one key per pixel ('.' transparent). The sprites are shaded
here, from the top left as the game's light falls, then written as text rows
the engine reads and outlines (`outline ramp k`).
"""

import math
import random

BAND = 0.35

BAYER = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
]


def bayer(x, y):
    return (BAYER[y % 4][x % 4] + 0.5) / 16.0


def pick(ramp, v, x, y, lo=0, hi=None):
    """The ramp's key for a value v in 0..1, dithered between neighbors."""
    hi = len(ramp) - 1 if hi is None else hi
    v = min(max(v, 0.0), 1.0)
    f = lo + v * (hi - lo)
    i = int(f)
    if i >= hi:
        return ramp[hi]
    # Dither only near the middle between two shades, so bands stay clean.
    t = (f - i - 0.5) / BAND + 0.5
    return ramp[i + 1] if t > bayer(x, y) else ramp[i]


class Noise:
    """Smooth 2D value noise, fixed by its seed."""

    def __init__(self, seed, cell=4.0):
        self.seed = seed
        self.cell = cell

    def corner(self, gx, gy):
        r = random.Random((gx * 73856093) ^ (gy * 19349663) ^ (self.seed * 83492791))
        return r.random()

    def __call__(self, x, y):
        fx, fy = x / self.cell, y / self.cell
        gx, gy = math.floor(fx), math.floor(fy)
        tx, ty = fx - gx, fy - gy
        tx = tx * tx * (3 - 2 * tx)
        ty = ty * ty * (3 - 2 * ty)
        a = self.corner(gx, gy)
        b = self.corner(gx + 1, gy)
        c = self.corner(gx, gy + 1)
        d = self.corner(gx + 1, gy + 1)
        return (a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + d * tx) * ty


class Canvas:
    def __init__(self, w, h):
        self.w = w
        self.h = h
        self.px = [["." for _ in range(w)] for _ in range(h)]

    def get(self, x, y):
        if 0 <= x < self.w and 0 <= y < self.h:
            return self.px[y][x]
        return "."

    def set(self, x, y, key):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y][x] = key

    def opaque(self, x, y):
        return self.get(x, y) != "."

    def line(self, x0, y0, x1, y1, key_of):
        """A line from (x0, y0) to (x1, y1); key_of(t, x, y) gives each pixel's key."""
        n = int(max(abs(x1 - x0), abs(y1 - y0)) * 1.5) + 1
        for i in range(n + 1):
            t = i / n
            x = x0 + (x1 - x0) * t
            y = y0 + (y1 - y0) * t
            k = key_of(t, int(round(x)), int(round(y)))
            if k:
                self.set(x, y, k)

    def rows(self):
        return ["".join(r) for r in self.px]

    def trim_check(self):
        assert any(k != "." for r in self.px for k in r), "empty frame"


def sprite_text(name, frames, origin=None, outline=True, comment=None):
    """A sprite's lines: its name, origin, outline and frames."""
    out = []
    if comment:
        for c in comment.split("\n"):
            out.append("# " + c if c else "#")
    out.append(f"sprite {name}")
    if origin is not None:
        out.append(f"origin {origin[0]} {origin[1]}")
    if outline:
        out.append("outline ramp k")
    for i, f in enumerate(frames):
        f.trim_check()
        if i:
            out.append("")
        out.extend(f.rows())
    out.append("")
    return "\n".join(out)
