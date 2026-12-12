"""The village's sprites: huts, the longhouse, the fire and the drying racks.

Huts are drawn at the sizes the village's tuning gives them (in pixels, four
to a yard); src/village.rs picks the nearest size for each hut.
"""

import math

from pixel import Canvas, Noise, pick, sprite_text
from small import from_rows

SQ2 = math.sqrt(2.0)
THATCH = "ijlmnoE"

# (width, height) in pixels of each round hut drawn, and of the longhouse.
HUTS = [(64, 48), (72, 48), (80, 48)]
LONGHOUSE = (104, 40)


def hut(w, h, seed):
    """A round hut from above: a cone of thatch laid in three tiers, lit from
    the top left, the smoke hole at its peak."""
    c = Canvas(w, h)
    rx, ry = w / 2 - 1.0, h / 2 - 1.0
    cx, cy = (w - 1) / 2, (h - 1) / 2
    n = Noise(seed, 2.0)
    strands = 46 + seed % 7
    for y in range(h):
        for x in range(w):
            dx, dy = (x - cx) / rx, (y - cy) / ry
            r = math.hypot(dx, dy)
            # A ragged eave: the thatch's ends stick out a little.
            a = math.atan2(dy, dx)
            edge = 1.0 - 0.06 * abs(math.sin(a * strands / 2.0 + seed))
            if r > edge:
                continue
            # The cone's slope faces out from the peak: lit on the top left.
            lit = -(dx + dy) / (SQ2 * max(r, 0.15))
            v = 0.5 + 0.4 * lit * min(r * 2.2, 1.0)
            # Straws: radial stripes.
            s = (a / (2 * math.pi) * strands) % 1.0
            v -= 0.13 if s < 0.25 else 0.0
            # Each tier's lower edge is in shadow, its top catches light.
            for t in (0.36, 0.68):
                if t - 0.04 < r < t + 0.01:
                    v -= 0.15
                elif t + 0.01 <= r < t + 0.06:
                    v += 0.05
            v += (n(x, y) - 0.5) * 0.12
            if r > edge - 0.07:
                v -= 0.25
            if r < 0.11:
                k = "i" if r < 0.07 else "j"
            else:
                k = pick(THATCH, v, x, y, 1, 5)
            c.set(x, y, k)
    return c


def longhouse(w, h, seed):
    """The longhouse: a long roof with a ridge down its length and hipped
    ends, its north slope lit, two smoke holes on the ridge."""
    c = Canvas(w, h)
    n = Noise(seed, 2.0)
    mid = (h - 1) / 2
    end = h * 0.55
    for y in range(h):
        for x in range(w):
            inx = min(x + 0.5, w - 0.5 - x)
            dy = (y - mid) / (h / 2 - 1)
            ex = 1.0 - inx / end if inx < end else 0.0
            if ex * ex + dy * dy > 1.0:
                continue
            hip = inx < end * 0.9 and abs(dy) < ex * 1.1
            if hip:
                # The hip faces out along the house: lit on the west end.
                v = 0.62 if x < w / 2 else 0.3
                stripe = y % 3 == 0
            else:
                v = 0.66 if y < mid else 0.36
                stripe = x % 3 == 0
            v -= 0.12 if stripe else 0.0
            v += (n(x, y) - 0.5) * 0.14
            if ex * ex + dy * dy > 0.78:
                v -= 0.25
            k = pick(THATCH, v, x, y, 1, 5)
            if abs(y - mid) < 1.0 and not hip:
                k = "j" if x % 4 else "l"
            c.set(x, y, k)
    for hx in (int(w * 0.33), int(w * 0.67)):
        for yy in range(int(mid) - 1, int(mid) + 2):
            for xx in range(hx - 2, hx + 2):
                c.set(xx, yy, "i")
    return c


def door():
    """The door, seen from above: an opening under a short porch."""
    return from_rows([
        "..jllj..",
        ".jmnnmj.",
        ".jiiiij.",
        ".jiiiij.",
        "..j..j..",
    ])


def campfire(frame):
    """The fire: a ring of stones round ash and crossed logs, its flames in
    one of three frames."""
    w, h = 26, 22
    c = Canvas(w, h)
    cx, cy = 12.5, 11.0
    for y in range(h):
        for x in range(w):
            d = math.hypot((x - cx) / 9.0, (y - cy) / 7.5)
            if d < 1.0:
                c.set(x, y, "x" if d > 0.55 or (x + y) % 3 else "y")
    # The ring of stones, lit on the top left.
    for i in range(10):
        a = i / 10 * 2 * math.pi + 0.2
        sx, sy = cx + math.cos(a) * 10.5, cy + math.sin(a) * 8.6
        for y in range(-2, 3):
            for x in range(-2, 3):
                if x * x + y * y * 1.3 <= 4.2:
                    v = 0.55 - (x + y) * 0.12
                    c.set(sx + x, sy + y, pick("pqrst", v, x + 30, y + 30))
    # Two crossed logs.
    for (x0, y0, x1, y1) in ((6, 8, 19, 15), (7, 15, 18, 7)):
        c.line(x0, y0 + 1, x1, y1 + 1, lambda t, x, y: "j")
        c.line(x0, y0, x1, y1, lambda t, x, y: "l" if (x + y) % 4 else "m")
    # Flames: tongues that lick up and lean, brightest at the root.
    tongues = [(12, 11, 6), (10, 12, 4), (15, 12, 5), (13, 13, 3)]
    for i, (fx, fy, tall) in enumerate(tongues):
        lean = [(0, 1, -1), (1, -1, 0), (-1, 0, 1), (0, 1, 0)][i][frame]
        tall = tall + ((frame + i) % 3) - 1
        for k in range(tall + 1):
            t = k / max(tall, 1)
            x = fx + lean * t * 1.5
            y = fy - k
            wide = 2 if t < 0.4 else 1 if t < 0.8 else 0
            for dx in range(-wide, wide + 1):
                key = "E" if t < 0.25 and dx == 0 else "D" if t < 0.6 else "C"
                c.set(x + dx, y, key)
    for i, (x, y) in enumerate(((10, 2), (15, 1), (13, 3), (16, 4))):
        if (i + frame) % 2 == 0:
            c.set(x, y, "D")
    return c


HIDES = {"n": "lmno", "w": "uvwn", "m": "jlmn"}


def rack(seed):
    """A drying rack: two posts and a pole hung with hides and fish."""
    w, h = 24, 12
    c = Canvas(w, h)
    for x in range(1, w - 1):
        c.set(x, 3, "j" if x % 5 else "l")
    for px in (1, w - 2):
        for y in range(1, 6):
            c.set(px, y, "i")
        c.set(px, 1, "l")
    for i, (hx, hw) in enumerate(((4, 5), (10, 4), (15, 4))):
        ramp = HIDES[["n", "w", "m"][(i + seed) % 3]]
        for y in range(4, 9 + (i % 2)):
            for x in range(hx, hx + hw):
                if y == 4:
                    key = "j"
                else:
                    key = pick(ramp, 0.75 - (x - hx) * 0.12 - (y - 4) * 0.03, x, y)
                c.set(x, y, key)
    for y in range(4, 8):
        c.set(20, y, "s" if y % 2 else "r")
    return c


def sprites():
    out = ["# The village's sprites (art/make_assets.py draws them).", ""]
    for i, (w, h) in enumerate(HUTS):
        out.append(sprite_text(f"hut_{w}x{h}", [hut(w, h, 5 + i)], (w // 2, h // 2)))
    w, h = LONGHOUSE
    out.append(sprite_text(f"longhouse_{w}x{h}", [longhouse(w, h, 9)], (w // 2, h // 2)))
    out.append(sprite_text("hut_door", [door()], (4, 2)))
    out.append(sprite_text("campfire", [campfire(f) for f in range(3)], (13, 11),
                           comment="Three frames of flame, shown in turn."))
    out.append(sprite_text("rack", [rack(0), rack(1)], (12, 6)))
    return "\n".join(out)
