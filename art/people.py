"""The hunters: the player and the squads' people, built from rounded 3D
shapes and drawn as pixel art at 16 headings by the renderer of art/dinos.py,
in the same palette, light and view as the dinosaurs.

A person stands about 14 pixels tall (larger than life at 4 a yard, so a
figure reads at this scale), seen more from the side than the ground is in a tunic, with bare arms and legs and dark
hair. The player's tunic is red, a squad member's blue, and a squad's leader
wears a yellow feather. Each heading has POSES frames: standing, four steps of
a walk, the thrust, the arm back to throw, and down on the ground.

The spear is not drawn here. Each frame marks where the right hand is, with a
`point hand` line, and the way a spear held there points; the engine draws the
`held_spear` sprite at that point (A153). The hand is `behind` where it lies
on the far side of the body from the viewer, so the body covers the spear's
base. A `point back` line marks where a spare spear is slung across the back.
The frame of a person who is down, fallen on their back, has neither: they
hold nothing.
"""

import math

import numpy as np

import dinos
from dinos import Cap, Ell

POSES = ["stand", "walk0", "walk1", "walk2", "walk3", "thrust", "throw", "down"]
# Life size is about 7.2 pixels tall; drawn larger, so a figure reads.
SIZE = 1.9
# People are seen more from the side than the ground is, as figures in such
# games are, so they stand up on the screen. The renderer reads dinos.LEAN when
# it draws, so it is set here for this script's run alone.
LEAN = 0.9
dinos.LEAN = LEAN
# The render box round the person's position, before cropping.
BOX = (-24, -28, 48, 48)

VARIANTS = {
    "player": "tunic_clay",
    "member": "tunic_blue",
    "leader": "tunic_blue",
}

dinos.MATS.update({
    "skin": ("mno", None),
    "hair": ("ij", None),
    "tunic_clay": ("uFC", None),
    "tunic_blue": ("zAB", None),
    "wrap": ("jlm", None),
    "feather": ("uCD", None),
})


def hand_of(pose):
    """Where the right hand is in the person's own frame (u forward, v right,
    w up, life size), and how far up from level a spear held there tips, in
    radians."""
    if pose == "thrust":
        return (2.5, 0.7, 4.7), 0.0
    if pose == "throw":
        return (-1.0, 1.2, 6.9), 0.25
    swing = 0.0
    if pose.startswith("walk"):
        swing = 0.35 * math.sin(int(pose[-1]) * math.pi / 2)
    return (1.0 + swing, 1.35, 4.2), 0.0


# The spare spear slung across the back: its middle between the shoulder
# blades, pointing up past the right shoulder and a little back, so it shows
# over the shoulder and does not cross the body.
BACK = ((-1.0, 0.3, 5.2), (-0.5, 0.45, 1.0))


def person(variant):
    tunic = VARIANTS[variant]

    def build(pose):
        if pose == "down":
            # Fallen on their back, head behind where they stood: seen this
            # upright, a body on its side would look like one standing. Arms
            # flung past the head and legs apart, so the shape reads as a
            # body down and not as a log.
            shapes, blend = build("sprawl")
            for sh in shapes:
                flat = lambda p: np.array([-p[2] * 0.95, p[1], p[0] + 1.3 * SIZE])
                if isinstance(sh, Cap):
                    sh.a, sh.b = flat(sh.a), flat(sh.b)
                else:
                    sh.c = flat(sh.c)
                    sh.r = sh.r[[2, 1, 0]]
            return shapes, blend
        bob = dinos.bob(pose, 4) * 0.6
        sh = []
        for side, ph in ((-1, 0.0), (1, math.pi)):
            stride, lift = dinos.step(pose, ph, 2.6)
            hip = (0.0, side * 0.55, 3.2 + bob)
            foot = (stride, side * (1.35 if pose == "sprawl" else 0.62), 0.45 + lift)
            sh.append(Cap(hip, foot, 0.55, 0.42, "skin"))
            sh.append(Ell((foot[0] + 0.25, foot[1], foot[2] - 0.1), (0.55, 0.32, 0.3), "wrap", True))
        lean = {"thrust": 0.5, "throw": -0.35}.get(pose, 0.0)
        top = (lean, 0.0, 5.3 + bob)
        sh.append(Cap((0.0, 0.0, 3.0 + bob), top, 1.15, 1.2, tunic))
        # A large head, as small figures are drawn, so it reads at this size.
        head = (lean + 0.15, 0.0, 6.6 + bob)
        sh.append(Ell(head, (1.05, 1.0, 1.05), "skin"))
        # Hair over the crown and the back of the head, so the face shows
        # which way they look.
        sh.append(Ell((head[0] - 0.4, 0.0, head[2] + 0.35), (0.9, 1.08, 0.8), "hair", True))
        shoulder_r = (lean, 1.3, 5.0 + bob)
        hand, _ = hand_of(pose)
        hand = (hand[0], hand[1], hand[2] + bob)
        if pose == "sprawl":
            hand = (0.4, 2.5, 7.4)
        sh.append(Cap(shoulder_r, hand, 0.42, 0.36, "skin"))
        shoulder_l = (lean, -1.3, 5.0 + bob)
        if pose == "sprawl":
            left = (-0.2, -2.6, 6.2)
        elif pose == "throw":
            left = (1.3, -1.1, 5.4)
        elif pose == "thrust":
            left = (1.8, -0.4, 4.7)
        else:
            swing = -0.35 * math.sin(int(pose[-1]) * math.pi / 2) if pose.startswith("walk") else 0.0
            left = (0.25 + swing, -1.45, 3.5 + bob)
        sh.append(Cap(shoulder_l, left, 0.42, 0.36, "skin"))
        if variant == "leader":
            sh.append(Cap((head[0] - 0.45, 0.35, head[2] + 0.6), (head[0] - 0.95, 0.55, head[2] + 2.2), 0.3, 0.14, "feather", True))
        return dinos.scale(sh, SIZE), 0.45 * SIZE

    return build


for _v in VARIANTS:
    dinos.SPECIES["person_" + _v] = person(_v)


def screen(local, angle):
    """Where a point of the person's frame (life size) shows on the screen,
    from their position, at heading `angle`."""
    u, v, w = (c * SIZE for c in local)
    c, s = math.cos(angle), math.sin(angle)
    x, y = u * c - v * s, u * s + v * c
    return x, y - LEAN * w, y


def way(local_dir, angle):
    """The screen angle, in whole degrees clockwise from east, of a direction
    in the person's frame."""
    u, v, w = local_dir
    c, s = math.cos(angle), math.sin(angle)
    x, y = u * c - v * s, u * s + v * c
    return int(round(math.degrees(math.atan2(y - LEAN * w, x))))


def build(variant):
    """Every frame of a variant, cropped to one size, its origin, and its
    `point` lines."""
    species = "person_" + variant
    frames = {}
    marks = {}
    for hd in range(dinos.HEADINGS):
        angle = hd * 2 * math.pi / dinos.HEADINGS
        for pose in POSES:
            frames[(hd, pose)] = dinos.outline(dinos.render(species, pose, angle, BOX))
            if pose == "down":
                continue
            hand, tip = hand_of(pose)
            bob = dinos.bob(pose, 4) * 0.6
            hx, hy, depth = screen((hand[0], hand[1], hand[2] + bob), angle)
            degrees = way((math.cos(tip), 0.0, math.sin(tip)), angle)
            bx, by, bdepth = screen((BACK[0][0], BACK[0][1], BACK[0][2] + bob), angle)
            marks[(hd, pose)] = (
                (hx, hy, degrees, depth < -0.5),
                (bx, by, way(BACK[1], angle), bdepth < 0.6),
            )
    x_lo, y_lo, x_hi, y_hi = 10 ** 6, 10 ** 6, -1, -1
    for f in frames.values():
        for y, row in enumerate(f):
            for x, k in enumerate(row):
                if k != ".":
                    x_lo, y_lo = min(x_lo, x), min(y_lo, y)
                    x_hi, y_hi = max(x_hi, x), max(y_hi, y)
    w, h = BOX[2], BOX[3]
    assert x_lo > 0 and y_lo > 0 and x_hi < w - 1 and y_hi < h - 1, (variant, x_lo, y_lo, x_hi, y_hi)
    body = [[row[x_lo:x_hi + 1] for row in frames[(hd, p)][y_lo:y_hi + 1]]
            for hd in range(dinos.HEADINGS) for p in POSES]
    ox, oy = -BOX[0] - x_lo, -BOX[1] - y_lo
    points = []
    for hd in range(dinos.HEADINGS):
        for i, pose in enumerate(POSES):
            if (hd, pose) not in marks:
                continue
            frame = hd * len(POSES) + i
            for name, (x, y, deg, behind) in zip(("hand", "back"), marks[(hd, pose)]):
                px, py = ox + math.floor(x), oy + math.floor(y)
                points.append(f"point {name} {frame} {px} {py} {deg}" + (" behind" if behind else ""))
    return body, (ox, oy), points


SPEAR_LENGTH = 14
SPEAR_GRIP = 5


def held_spear():
    """The spear in hand, pointing east from where it is gripped: the wooden
    shaft lit on its upper edge, a bone binding and the flint head, as the
    spears on the ground. One frame; the engine turns it."""
    rows = [["." for _ in range(SPEAR_LENGTH)] for _ in range(1)]
    for x in range(SPEAR_LENGTH):
        t = x / (SPEAR_LENGTH - 1)
        if t > 0.86:
            k = "t"
        elif t > 0.78:
            k = "r"
        elif t > 0.7:
            k = "E"
        else:
            k = "n" if t > 0.2 else "m"
        rows[0][x] = k
    return rows, (SPEAR_GRIP, 0)


SLUNG_LENGTH = 13


def slung_spear():
    """The spare spear on the back: shorter than the one in hand as it shows,
    the shaft a shade darker in the body's shadow, held a third of the way up, so
    most of it shows over the shoulder."""
    rows = [["." for _ in range(SLUNG_LENGTH)] for _ in range(1)]
    for x in range(SLUNG_LENGTH):
        t = x / (SLUNG_LENGTH - 1)
        if t > 0.85:
            k = "r"
        elif t > 0.75:
            k = "E"
        else:
            k = "m"
        rows[0][x] = k
    return rows, (SLUNG_LENGTH // 3, 0)
