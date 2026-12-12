"""Plants, rocks, wood and bones, seen from above and lit from the top left."""

import math
import random

from pixel import Canvas, Noise, pick, bayer

SQ2 = math.sqrt(2.0)


def lit(dx, dy, r):
    """How far a point (dx, dy) from a round thing's middle faces the light, -1..1."""
    return -(dx + dy) / (r * SQ2)


def canopy(w, h, seed, ramp="abcdef", clumps=7, lo=1, hi=5, berries=None, spread=1.0):
    """A crown of leaves: overlapping clumps, each lit from the top left."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    cx, cy = (w - 1) / 2, (h - 1) / 2
    rx, ry = w / 2 - 0.5, h / 2 - 0.5
    m = min(rx, ry)
    blobs = [(cx + rng.uniform(-1, 1), cy + rng.uniform(-1, 1), m * 0.62)]
    for k in range(clumps):
        a = 2 * math.pi * (k + rng.uniform(-0.3, 0.3)) / clumps
        d = rng.uniform(0.45, 0.62) * spread
        r = m * rng.uniform(0.36, 0.48)
        blobs.append((cx + math.cos(a) * rx * d, cy + math.sin(a) * ry * d, r))
    # Back to front: the clumps furthest from the light under the others is
    # wrong for a crown seen from above; the top-left ones are higher.
    blobs.sort(key=lambda b: (b[0] + b[1]), reverse=True)
    def under(x, y, top):
        for b in blobs:
            if b is top:
                return False
            if (x - b[0]) ** 2 + (y - b[1]) ** 2 <= b[2] * b[2]:
                return True
        return False

    fine = Noise(seed * 7 + 1, 1.6)
    broad = Noise(seed * 7 + 2, 5.0)
    for y in range(h):
        for x in range(w):
            owner = None
            for b in blobs:
                dx, dy = x - b[0], y - b[1]
                if dx * dx + dy * dy <= b[2] * b[2]:
                    owner = b
            if owner is None:
                continue
            dx, dy = x - owner[0], y - owner[1]
            d = math.sqrt(dx * dx + dy * dy) / owner[2]
            # The whole crown is lit too, not only each clump.
            u = 0.55 * lit(dx, dy, owner[2]) + 0.45 * lit(x - cx, y - cy, m)
            v = 0.5 + 0.46 * u - 0.12 * d * d + (fine(x, y) - 0.5) * 0.16 + (broad(x, y) - 0.5) * 0.1
            # A clump's lower-right rim, where it lies over another, is in its shade.
            if d > 0.78 and lit(dx, dy, owner[2]) < -0.1 and under(x, y, owner):
                v -= 0.28
            c.set(x, y, pick(ramp, v, x, y, lo, hi))
    if berries:
        for _ in range(int(w * h / 40)):
            x, y = rng.randrange(w), rng.randrange(h)
            if c.opaque(x, y) and c.opaque(x + 1, y + 1) and c.opaque(x - 1, y - 1):
                c.set(x, y, berries)
    return c


def frond_star(w, h, seed, fronds=8, ramp="abcdef", stem="jlm", stiff=False, crown=True):
    """A tree fern or cycad from above: fronds from a dark crown."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    cx, cy = (w - 1) / 2, (h - 1) / 2
    reach = min(w, h) / 2 - 0.8
    angles = []
    for k in range(fronds):
        angles.append(2 * math.pi * (k + rng.uniform(-0.25, 0.25)) / fronds + seed)
    # Fronds facing away from the light first, so the lit ones lie on top.
    angles.sort(key=lambda a: -(math.cos(a) + math.sin(a)))
    for a in angles:
        ca, sa = math.cos(a), math.sin(a)
        facing = -(ca + sa) / SQ2
        length = reach * rng.uniform(0.82, 1.0)
        bend = rng.uniform(-0.25, 0.25)
        steps = int(length * 2)
        for i in range(steps + 1):
            t = i / steps
            # A frond curves a little.
            ang = a + bend * t
            px = cx + math.cos(ang) * length * t
            py = cy + math.sin(ang) * length * t
            leaf = (1 - t) ** (0.6 if stiff else 0.9) * (length * (0.22 if stiff else 0.34)) + 0.6
            if t < 0.12:
                continue
            nx, ny = -math.sin(ang), math.cos(ang)
            # A leaflet every other pixel along the frond, each a thin line
            # swept toward the tip, so light falls between them.
            if i % 3 == 0:
                for side in (-1, 1):
                    for j in range(1, int(leaf * 2) + 1):
                        s = j / 2
                        lx = px + nx * s * side + math.cos(ang) * s * 0.7
                        ly = py + ny * s * side + math.sin(ang) * s * 0.7
                        v = 0.5 + 0.34 * facing + 0.12 * (1 - s / max(leaf, 1)) - 0.1 * t
                        v += 0.12 * side * -(nx + ny) / SQ2
                        x, y = int(round(lx)), int(round(ly))
                        c.set(x, y, pick(ramp, v, x, y, 1, 5))
            # The midrib, a shade lighter.
            x, y = int(round(px)), int(round(py))
            c.set(x, y, pick(ramp, 0.62 + 0.3 * facing, x, y, 1, 5))
    if crown:
        for y in range(h):
            for x in range(w):
                dx, dy = x - cx, y - cy
                if dx * dx + dy * dy <= 2.3:
                    c.set(x, y, pick(stem, 0.4 + 0.4 * lit(dx, dy, 1.6), x, y, 0, len(stem) - 1))
    return c


def blob_mask(w, h, seed, rough=0.18, cell=1.2):
    """A lumpy round shape: its radius wanders with the angle."""
    rng = random.Random(seed)
    cx, cy = (w - 1) / 2, (h - 1) / 2
    rx, ry = w / 2 - 0.5, h / 2 - 0.5
    bumps = [rng.uniform(-1, 1) for _ in range(9)]

    def radius(a):
        f = (a / (2 * math.pi)) * 9
        i = int(math.floor(f)) % 9
        t = f - math.floor(f)
        t = t * t * (3 - 2 * t)
        return 1 + rough * (bumps[i] * (1 - t) + bumps[(i + 1) % 9] * t)

    inside = {}
    for y in range(h):
        for x in range(w):
            dx, dy = (x - cx) / rx, (y - cy) / ry
            a = math.atan2(dy, dx) % (2 * math.pi)
            inside[(x, y)] = math.sqrt(dx * dx + dy * dy) <= radius(a)
    return inside


def boulder(w, h, seed, ramp="kpqrst", moss=None, strata=None, cracks=1):
    """A boulder from above: faceted, a flat lit top, a dark side to the bottom right."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    mask = blob_mask(w, h, seed, rough=0.16)
    cx, cy = (w - 1) / 2 - w * 0.06, (h - 1) / 2 - h * 0.08
    m = min(w, h) / 2
    facets = rng.randint(5, 7)
    turn = rng.uniform(0, 2 * math.pi)
    fine = Noise(seed + 11, 1.5)
    for (x, y), ok in mask.items():
        if not ok:
            continue
        dx, dy = x - cx, y - cy
        d = math.sqrt(dx * dx + dy * dy) / m
        a = math.atan2(dy, dx) - turn
        k = math.floor(a / (2 * math.pi) * facets)
        fa = (k + 0.5) / facets * 2 * math.pi + turn
        facing = -(math.cos(fa) + math.sin(fa)) / SQ2
        top = max(0.0, 1 - d * 1.6)
        v = 0.42 + 0.34 * facing * min(1.0, d * 1.4) + 0.3 * top + (fine(x, y) - 0.5) * 0.18
        c.set(x, y, pick(ramp, v, x, y, 1, len(ramp) - 1))
    for _ in range(cracks):
        x0 = cx + rng.uniform(-m * 0.5, m * 0.2)
        y0 = cy + rng.uniform(-m * 0.4, m * 0.3)
        a = rng.uniform(0, math.pi)
        ln = m * rng.uniform(0.5, 0.9)
        for i in range(int(ln * 2)):
            t = i / 2
            x, y = int(round(x0 + math.cos(a) * t)), int(round(y0 + math.sin(a) * t + math.sin(t) * 0.6))
            if mask.get((x, y)) and mask.get((x + 1, y + 1)):
                c.set(x, y, ramp[1])
    if strata:
        for y in range(h):
            if (y + seed) % 3 == 0:
                for x in range(w):
                    if mask.get((x, y)) and rng.random() < 0.7 and c.get(x, y) not in (ramp[-1],):
                        c.set(x, y, strata)
    if moss:
        mn = Noise(seed + 5, 2.2)
        for (x, y), ok in mask.items():
            if ok and mn(x, y) > 0.62 and (x - cx) + (y - cy) < m * 0.4:
                c.set(x, y, pick(moss, mn(x, y), x, y, 0, len(moss) - 1))
    # A glint where the light hits.
    gx, gy = int(round(cx - m * 0.35)), int(round(cy - m * 0.35))
    if mask.get((gx, gy)):
        c.set(gx, gy, ramp[-1])
    return c


def dead_tree(w, h, seed, ramp="ijlmno"):
    """A dead tree from above: bare branches forking from the trunk."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    cx, cy = (w - 1) / 2, (h - 1) / 2
    reach = min(w, h) / 2 - 1

    def branch(x, y, a, length, width, depth):
        steps = max(2, int(length * 2))
        px, py = x, y
        for i in range(steps + 1):
            t = i / steps
            ang = a + math.sin(t * 3 + seed) * 0.15
            px = x + math.cos(ang) * length * t
            py = y + math.sin(ang) * length * t
            facing = -(math.cos(ang) + math.sin(ang)) / SQ2
            wid = width * (1 - t * 0.6)
            for ox in range(-1, 2):
                for oy in range(-1, 2):
                    if ox * ox + oy * oy <= (wid / 2) ** 2 + 0.1:
                        xx, yy = int(round(px + ox)), int(round(py + oy))
                        v = 0.45 + 0.25 * facing - 0.25 * (ox + oy) / 2
                        c.set(xx, yy, pick(ramp, v, xx, yy, 1, 4))
        if depth > 0:
            for _ in range(rng.randint(1, 2)):
                branch(px, py, a + rng.choice((-1, 1)) * rng.uniform(0.4, 0.9), length * 0.55, max(1.0, width * 0.6), depth - 1)

    n = rng.randint(4, 6)
    for k in range(n):
        a = 2 * math.pi * (k + rng.uniform(-0.3, 0.3)) / n
        branch(cx, cy, a, reach * rng.uniform(0.6, 0.85), 2.4, 2)
    for y in range(h):
        for x in range(w):
            dx, dy = x - cx, y - cy
            if dx * dx + dy * dy <= 3.2:
                c.set(x, y, pick(ramp, 0.45 + 0.35 * lit(dx, dy, 1.8), x, y, 1, 4))
    return c


def log(w, h, seed, bark="ijlm", wood="lmno"):
    """A fallen log lying east to west."""
    rng = random.Random(seed)
    c = Canvas(w, h)
    r = (h - 1) / 2
    cy = r
    streak = Noise(seed, 2.0)
    for y in range(h):
        for x in range(1, w - 2):
            dy = y - cy
            if abs(dy) > r + 0.3:
                continue
            u = -dy / max(r, 1)
            v = 0.45 + 0.4 * u - 0.15 * (dy / r) ** 2 + (streak(x * 0.35, y * 2) - 0.5) * 0.4
            c.set(x, y, pick(bark, v, x, y, 0, len(bark) - 1))
    # The cut end, rings and all, on the right.
    ex = w - 3
    for y in range(h):
        for x in range(ex - 1, w):
            dx, dy = (x - ex) * 1.6, y - cy
            if dx * dx + dy * dy <= (r + 0.3) ** 2:
                ring = int(math.sqrt(dx * dx + dy * dy)) % 2
                c.set(x, y, wood[2 + (1 - ring)] if dx * dx + dy * dy < r * r * 0.5 else wood[1])
    # A stub of a branch.
    bx = int(w * rng.uniform(0.3, 0.6))
    for i in range(3):
        c.set(bx + i, 0 if seed % 2 else h - 1, bark[2])
    return c


def ribs(w, h, seed, bone="nOE"):
    """A ribcage half sunk in the ground."""
    c = Canvas(w, h)
    cy = h // 2
    for x in range(1, w - 1):
        c.set(x, cy, "o" if x % 2 else "E")
    for k in range(5):
        x = 3 + k * ((w - 5) // 5)
        for side in (-1, 1):
            for t in range(1, cy + 1):
                y = cy + side * t
                xx = x + (1 if t > cy - 2 else 0)
                c.set(xx, y, "E" if side < 0 else "n")
    return c


def skull(seed):
    """A horned skull from above."""
    rows = [
        "n.......n",
        ".o.....o.",
        "..oEEEo..",
        ".oEEEEEn.",
        ".EkEEEkn.",
        ".nEEEEnn.",
        "..nEEnn..",
        "...nnn...",
    ]
    c = Canvas(9, 8)
    for y, r in enumerate(rows):
        for x, k in enumerate(r):
            if k != ".":
                c.set(x, y, k)
    return c
