"""Small things scattered over the ground, and the cliff faces of each region."""

import math
import random

from pixel import Canvas, Noise, pick, bayer


def from_rows(rows):
    c = Canvas(len(rows[0]), len(rows))
    for y, r in enumerate(rows):
        assert len(r) == c.w, rows
        for x, k in enumerate(r):
            if k != ".":
                c.set(x, y, k)
    return c


def tuft(seed, ramp, w=7, h=6):
    """A tuft of grass blades, lit on the left."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    base = h - 1
    blades = rng.randint(3, 5)
    for b in range(blades):
        x0 = 1 + (w - 3) * (b + rng.uniform(-0.2, 0.2)) / max(1, blades - 1)
        lean = rng.uniform(-1.6, 1.6)
        tall = rng.randint(h - 3, h - 1)
        for t in range(tall + 1):
            y = base - t
            x = x0 + lean * t / tall
            v = 0.35 + 0.55 * (t / tall) - (0.15 if lean > 0.5 else 0)
            c.set(x, y, pick(ramp, v, int(x), y, 1, len(ramp) - 1))
    return c


def flower(seed, petal):
    """Two or three blooms on a bit of leaf."""
    rng = random.Random(seed)
    c = Canvas(6, 5)
    for _ in range(4):
        c.set(rng.randint(0, 5), rng.randint(1, 4), rng.choice("cd"))
    for _ in range(rng.randint(2, 3)):
        x, y = rng.randint(1, 4), rng.randint(0, 3)
        c.set(x, y, petal)
        if rng.random() < 0.5:
            c.set(x + 1, y, petal)
    return c


def pebbles(seed, ramp):
    rng = random.Random(seed)
    c = Canvas(6, 4)
    for _ in range(rng.randint(1, 3)):
        x, y = rng.randint(0, 4), rng.randint(0, 2)
        c.set(x, y, ramp[3])
        if rng.random() < 0.6:
            c.set(x + 1, y, ramp[2])
        c.set(x, y + 1, ramp[2])
        if rng.random() < 0.5:
            c.set(x + 1, y + 1, ramp[1])
    return c


def rubble(seed, ramp, w=10, h=6):
    """A spill of broken stones."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    for _ in range(rng.randint(3, 5)):
        sw, sh = rng.randint(2, 3), rng.randint(1, 2)
        x, y = rng.randint(0, w - sw), rng.randint(0, h - sh - 1)
        for yy in range(sh + 1):
            for xx in range(sw):
                v = 0.75 - 0.25 * xx / sw - 0.35 * yy / max(sh, 1)
                c.set(x + xx, y + yy, pick(ramp, v, x + xx, y + yy, 1, len(ramp) - 1))
    return c


def fernlet(seed, ramp="abcdef"):
    """A small fern: three to five fronds."""
    rng = random.Random(seed)
    c = Canvas(9, 8)
    cx, cy = 4, 6
    for k in range(rng.randint(3, 5)):
        a = math.pi * (1.1 + 0.8 * k / 4 + rng.uniform(-0.1, 0.1))
        ln = rng.uniform(4, 6)
        for i in range(int(ln * 2) + 1):
            t = i / 2
            x, y = cx + math.cos(a) * t, cy + math.sin(a) * t
            facing = -(math.cos(a) + math.sin(a)) / 1.414
            c.set(x, y, pick(ramp, 0.55 + 0.3 * facing, int(x), int(y), 1, 5))
            if i % 2 == 0 and 1 < t < ln - 1:
                nx, ny = -math.sin(a), math.cos(a)
                for s in (-1, 1):
                    c.set(x + nx * s, y + ny * s, pick(ramp, 0.4 + 0.3 * facing, int(x), int(y), 1, 5))
    return c


def reeds(seed):
    rng = random.Random(seed)
    c = Canvas(7, 9)
    for _ in range(rng.randint(3, 5)):
        x = rng.randint(1, 5)
        top = rng.randint(0, 3)
        for y in range(top, 9):
            c.set(x + (1 if y < top + 2 and rng.random() < 0.3 else 0), y, "d" if y < top + 3 else "c")
        if rng.random() < 0.5:
            c.set(x, top, "m")
            c.set(x, top + 1, "l")
    return c


def lily(seed):
    rng = random.Random(seed)
    rows = [
        ".dde.",
        "dcdde",
        "cc.dd",
        ".ccd.",
    ]
    c = from_rows(rows)
    if rng.random() < 0.5:
        c.set(2, 1, "E")
    return c


def cinder(seed):
    rng = random.Random(seed)
    c = Canvas(5, 4)
    for _ in range(rng.randint(2, 3)):
        x, y = rng.randint(0, 3), rng.randint(0, 2)
        c.set(x, y, "p")
        c.set(x + 1, y, "q")
        c.set(x, y + 1, "k")
    x, y = rng.randint(0, 4), rng.randint(0, 3)
    c.set(x, y, "C" if rng.random() < 0.6 else "u")
    return c


def twig(seed):
    rng = random.Random(seed)
    c = Canvas(8, 4)
    y = rng.randint(1, 2)
    for x in range(1, 7):
        c.set(x, y + (1 if x > 4 and seed % 2 else 0), "l" if x % 3 else "m")
    c.set(rng.randint(2, 5), y - 1, "l")
    return c


def crack(seed, ramp):
    """A thin crack in dry ground, branching once."""
    rng = random.Random(seed)
    c = Canvas(11, 7)
    x, y = 0.0, rng.uniform(1, 5)
    a = rng.uniform(-0.4, 0.4)
    while x < 10.5:
        c.set(x, y, ramp[0])
        if rng.random() < 0.3:
            c.set(x, y + 1, ramp[1])
        x += 0.8
        a += rng.uniform(-0.5, 0.5)
        a = max(-0.9, min(0.9, a))
        y = max(0, min(6, y + math.sin(a) * 0.8))
    return c


def face(w, h, seed, ramp, style):
    """A cliff face, seen from above and the south: what shows of the rock's
    southern side. Row 0 is the lip; the last row meets the ground below."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    col = Noise(seed, 3.0)
    fine = Noise(seed + 1, 1.3)
    seams = sorted(rng.sample(range(2, w - 2), w // 9))
    for y in range(h):
        t = y / (h - 1)
        for x in range(w):
            # Columns of the rock: fluted, each lit on its left.
            phase = (x - max([s for s in seams if s <= x] or [0])) / 6.0
            v = 0.62 - 0.45 * t + (col(x, 0) - 0.5) * 0.35 + (0.12 - 0.2 * min(phase, 1.0)) + (fine(x, y) - 0.5) * 0.12
            if y == 0:
                v = 0.92
            elif y == 1:
                v += 0.18
            if style == "basin" and (y + (x // 13)) % 4 == 2:
                v -= 0.18
            if style == "ridge" and y > 2 and fine(x * 2, y) > 0.86:
                c.set(x, y, "C" if y > h * 0.4 else "u")
                continue
            c.set(x, y, pick(ramp, v, x, y, 0, len(ramp) - 1))
    for s in seams:
        for y in range(2, h):
            if rng.random() < 0.85:
                c.set(s, y, ramp[0])
    if style == "flats":
        mn = Noise(seed + 3, 2.5)
        for y in range(h):
            for x in range(w):
                if mn(x, y) > 0.66 and y < h * 0.6:
                    c.set(x, y, pick("bcd", mn(x, y), x, y, 0, 2))
    if style == "ravine":
        mn = Noise(seed + 4, 3.0)
        for x in range(w):
            if mn(x, 0) > 0.6:
                c.set(x, 0, "d")
                c.set(x, 1, "c")
    return c
