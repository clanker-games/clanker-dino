"""The dinosaurs: each species built from rounded 3D shapes and drawn as pixel
art at 16 headings, lit from the top left in the palette's colors.

A species is a set of capsules and ellipsoids in its own frame: u forward, v to
its right, w up, in pixels at 4 a yard. They are joined smoothly, posed (still,
four steps of a walk, the crouch before a strike, slumped when stunned, and
dead on its side), and seen from above and a little from the south, as the
rest of the game is. Each pixel takes its shape's ramp, shaded by how its
surface faces the light, with patterns (stripes, dapples, plates) from where on
the body it lies. The engine draws a frame as it is: the outline is drawn here,
in the darkest shade of the color it rings, as `outline ramp k` would.

The shadows are separate frames of the same size: where the light from the top
left is blocked on the ground. The game draws them first, with the Darker blend.

Each species is one sprite in assets/dinos.png, its frames side by side, 16
headings of POSES frames each; its shadow is another, 16 headings of SHADOWS.
"""

import math

import numpy as np

import palette as P
from pixel import bayer

HEADINGS = 16
POSES = ["stand", "walk0", "walk1", "walk2", "walk3", "crouch", "slump", "dead"]
SHADOWS = ["stand", "crouch", "slump", "dead"]
# How far up the screen a pixel of height shows: the view leans to the north.
LEAN = 0.55
LIGHT = np.array([-0.55, -0.7, 1.0])
LIGHT = LIGHT / np.linalg.norm(LIGHT)
SUB = 3


# --- shapes ---------------------------------------------------------------

class Cap:
    """A capsule from a to b, its radius going from ra to rb."""

    def __init__(self, a, b, ra, rb, mat, hard=False):
        self.a = np.array(a, float)
        self.b = np.array(b, float)
        self.ra, self.rb, self.mat, self.hard = ra, rb, mat, hard
        self.leg = False

    def dist(self, p):
        ba = self.b - self.a
        pa = p - self.a
        h = np.clip(pa @ ba / max(ba @ ba, 1e-9), 0.0, 1.0)
        return np.linalg.norm(pa - h[:, None] * ba, axis=1) - (self.ra + (self.rb - self.ra) * h)

    def moved(self, f):
        c = Cap(f(self.a), f(self.b), self.ra, self.rb, self.mat, self.hard)
        c.leg = self.leg
        return c


class Ell:
    """An ellipsoid at c with radii r along u, v and w."""

    def __init__(self, c, r, mat, hard=False):
        self.c = np.array(c, float)
        self.r = np.array(r, float)
        self.mat, self.hard = mat, hard

    def dist(self, p):
        q = (p - self.c) / self.r
        k0 = np.linalg.norm(q, axis=1)
        k1 = np.linalg.norm(q / self.r, axis=1)
        return k0 * (k0 - 1.0) / np.maximum(k1, 1e-6)

    def moved(self, f, swap=False):
        r = self.r[[0, 2, 1]] if swap else self.r
        return Ell(f(self.c), r, self.mat, self.hard)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0.0, 1.0)
    return b + (a - b) * h - k * h * (1.0 - h)


class Body:
    def __init__(self, shapes, blend):
        self.shapes = shapes
        self.blend = blend

    def dist(self, p):
        soft = None
        hard = None
        for s in self.shapes:
            d = s.dist(p)
            if s.hard:
                hard = d if hard is None else np.minimum(hard, d)
            else:
                soft = d if soft is None else smin(soft, d, self.blend)
        if hard is None:
            return soft
        return np.minimum(soft, hard)

    def material(self, p):
        """Each point's shape: the nearest, small hard parts first."""
        ds = np.stack([s.dist(p) - ((0.12 if s.mat == "eye" else 0.3) if s.hard else 0.0) for s in self.shapes])
        return np.argmin(ds, axis=0)


# --- species --------------------------------------------------------------

# Materials: a ramp dark to light, and a pattern.
MATS = {
    "duck": ("ijlmno", "dapple"),
    "duck_belly": ("jlmno", None),
    "crest": ("iuvwC", None),
    "bill": ("ijlnoE", None),
    "raptor": ("iuvwn", "stripes"),
    "raptor_head": ("iuvwn", None),
    "snapper": ("jlnoE", "stripes"),
    "snapper_head": ("jlnoE", None),
    "claw": ("ijnoE", None),
    "horn": ("lnoEE", None),
    "hornface": ("ijlmn", "dapple"),
    "frill": ("iuvwC", "frill"),
    "club": ("kxpqrs", "plates"),
    "clubbone": ("kqrstE", None),
    "clubhead": ("kpqrs", None),
    "neck": ("pqrsB", "dapple_long"),
    "long": ("kpqrsB", "dapple_long"),
    "tyrant": ("kijlmn", "bands"),
    "tyrant_head": ("kijlmn", None),
    "eye": ("kD", None),
    "mouth": ("iuF", None),
}


def legs_biped(hip_u, hip_v, hip_w, foot_v, thigh, pose, ra=1.0, rb=0.6, knee_fwd=1.0, foot_len=1.4, mat="body"):
    """Two legs from the hips: thigh down and forward, shin back to the
    ankle, foot forward on the ground; a step swings and lifts them."""
    out = []
    for side, ph in ((-1, 0.0), (1, math.pi)):
        stride, lift = step(pose, ph, thigh)
        hip = (hip_u, side * hip_v, hip_w)
        ankle = (hip_u + stride - 0.2 * thigh, side * foot_v, 0.6 * ra + lift)
        knee = ((hip[0] + ankle[0]) / 2 + knee_fwd, side * (hip_v + foot_v) / 2, (hip_w + ankle[2]) / 2)
        toe = (ankle[0] + foot_len, side * foot_v, 0.35 * ra + lift * 0.6)
        out += [Cap(hip, knee, ra * 1.5, ra, mat), Cap(knee, ankle, ra, rb, mat), Cap(ankle, toe, rb, rb * 0.8, mat)]
    return legs(out)


def legs_quad(front_u, back_u, hip_v, foot_v, hip_w, pose, r_back, r_front, mat="body", splay=0.0):
    """Four legs, pillars or bent, the diagonal pairs stepping together."""
    out = []
    for u, r, ph0 in ((back_u, r_back, 0.0), (front_u, r_front, math.pi)):
        for side in (-1, 1):
            ph = ph0 + (0.0 if side < 0 else math.pi)
            stride, lift = step(pose, ph, hip_w)
            hip = (u, side * hip_v, hip_w)
            foot = (u + stride, side * (foot_v + splay), 0.4 * r + lift)
            knee = ((hip[0] + foot[0]) / 2 + 0.3 * r, side * (hip_v + foot_v + splay) / 2, (hip[2] + foot[2]) / 2)
            out += [Cap(hip, knee, r * 1.25, r, mat), Cap(knee, foot, r, r * 0.85, mat)]
    return legs(out)


def legs(caps):
    for c in caps:
        c.leg = True
    return caps


def step(pose, ph, size):
    """How far a foot is ahead of its hip and how high it is lifted."""
    if not pose.startswith("walk"):
        return 0.0, 0.0
    a = int(pose[-1]) * math.pi / 2 + ph
    return 0.55 * size * math.sin(a), max(0.0, math.cos(a)) * 0.3 * size


def bob(pose, size):
    if pose.startswith("walk"):
        return 0.06 * size * abs(math.cos(int(pose[-1]) * math.pi / 2))
    return 0.0


def sway(pose):
    if pose.startswith("walk"):
        return math.sin(int(pose[-1]) * math.pi / 2)
    return 0.0


def spine(points, mat_of):
    """A chain of capsules through (u, v, w, r) points, tail to head."""
    out = []
    for i in range(len(points) - 1):
        a, b = points[i], points[i + 1]
        out.append(Cap(a[:3], b[:3], a[3], b[3], mat_of(i)))
    return out


def tail_sway(points, pose, hip_u, amount):
    """Swings the tail's points to the side as the legs step."""
    s = sway(pose)
    out = []
    for u, v, w, r in points:
        if u < hip_u:
            v += amount * s * ((hip_u - u) / 10.0) ** 1.3
        out.append((u, v, w, r))
    return out


def raptor(pose):
    s = 0.9
    low = {"crouch": -1.2, "slump": -1.5}.get(pose, 0.0) + bob(pose, 5)
    head_dw = {"crouch": -0.8, "slump": -2.2}.get(pose, 0.0)
    tail = tail_sway([(-9.5, 0, 5.2, 0.35), (-6.5, 0, 5.4, 0.8), (-3.5, 0, 5.8, 1.4)], pose, -1.0, 1.2)
    pts = tail + [(-1.0, 0, 6.0 + low, 2.0), (2.0, 0, 6.2 + low, 1.8), (3.8, 0, 7.4 + low + head_dw * 0.5, 0.9)]
    head = (5.6, 0, 7.6 + low + head_dw)
    sh = [Cap(p[:3], q[:3], p[3], q[3], "raptor") for p, q in zip(pts, pts[1:])]
    sh += [
        Cap(pts[-1][:3], head, 0.9, 1.25, "raptor_head"),
        Cap(head, (8.2, 0, head[2] - 0.5), 1.1, 0.55, "raptor_head"),
        Ell((6.0, -0.85, head[2] + 0.55), (0.32, 0.32, 0.32), "eye", True),
        Ell((6.0, 0.85, head[2] + 0.55), (0.32, 0.32, 0.32), "eye", True),
    ]
    for side in (-1, 1):
        sh.append(Cap((2.4, side * 1.1, 5.4 + low), (3.8, side * 1.6, 4.0 + low), 0.45, 0.35, "raptor"))
        sh.append(Cap((3.8, side * 1.6, 4.0 + low), (4.6, side * 1.5, 4.6 + low), 0.3, 0.25, "claw", True))
    sh += legs_biped(-0.6, 1.3, 5.2 + low, 1.5, 4.4, pose, 0.85, 0.45, knee_fwd=1.0, foot_len=1.6, mat="raptor")
    return scale(sh, s), 1.0 * s


def snapper(pose):
    """A small raptor kin that hunts in pairs: long tail, low head, a crest."""
    s = 0.62
    low = {"crouch": -1.4, "slump": -1.6}.get(pose, 0.0) + bob(pose, 4)
    head_dw = {"crouch": -1.0, "slump": -2.4}.get(pose, 0.0)
    tail = tail_sway(
        [(-11.5, 0, 5.0, 0.3), (-8.0, 0, 5.2, 0.6), (-4.5, 0, 5.6, 1.1)], pose, -1.0, 1.6
    )
    pts = tail + [(-1.0, 0, 5.8 + low, 1.7), (2.0, 0, 5.9 + low, 1.5), (3.6, 0, 6.8 + low + head_dw * 0.5, 0.8)]
    head = (5.2, 0, 7.0 + low + head_dw)
    sh = [Cap(p[:3], q[:3], p[3], q[3], "snapper") for p, q in zip(pts, pts[1:])]
    sh += [
        Cap(pts[-1][:3], head, 0.8, 1.1, "snapper_head"),
        Cap(head, (8.0, 0, head[2] - 0.6), 1.0, 0.45, "snapper_head"),
        Cap((4.4, 0, head[2] + 1.0), (6.6, 0, head[2] + 0.9), 0.35, 0.25, "crest", True),
        Ell((5.7, -0.8, head[2] + 0.5), (0.3, 0.3, 0.3), "eye", True),
        Ell((5.7, 0.8, head[2] + 0.5), (0.3, 0.3, 0.3), "eye", True),
    ]
    for side in (-1, 1):
        sh.append(Cap((2.2, side * 1.0, 5.1 + low), (3.4, side * 1.4, 3.9 + low), 0.4, 0.3, "snapper"))
        sh.append(Cap((3.4, side * 1.4, 3.9 + low), (4.2, side * 1.3, 4.4 + low), 0.28, 0.22, "claw", True))
    sh += legs_biped(-0.6, 1.2, 5.0 + low, 1.4, 4.2, pose, 0.8, 0.42, knee_fwd=1.0, foot_len=1.5, mat="snapper")
    return scale(sh, s), 1.0 * s


def duckbill(pose):
    low = {"crouch": -1.0, "slump": -1.5}.get(pose, 0.0) + bob(pose, 7)
    head_dw = {"stand": -2.5, "crouch": 0.0, "slump": -4.0}.get(pose, 0.0)
    tail = tail_sway([(-11, 0, 6.0, 0.5), (-7.5, 0, 6.8, 1.5), (-4, 0, 7.4, 2.8)], pose, -2.0, 1.4)
    pts = tail + [(-1, 0, 8.0 + low, 3.6), (2.5, 0, 7.4 + low, 3.0), (5.0, 0, 8.2 + low + head_dw * 0.5, 1.5)]
    head = (6.8, 0, 8.8 + low + head_dw)
    sh = [Cap(p[:3], q[:3], p[3], q[3], "duck") for p, q in zip(pts, pts[1:])]
    sh += [
        Ell((0.0, 0, 6.6 + low), (4.8, 2.8, 2.6), "duck_belly"),
        Cap(pts[-1][:3], head, 1.5, 1.7, "duck"),
        Ell((head[0] + 2.3, 0, head[2] - 0.4), (1.9, 1.45, 0.75), "bill"),
        Cap((head[0] - 0.3, 0, head[2] + 1.0), (head[0] - 2.8, 0, head[2] + 2.6), 0.8, 0.45, "crest"),
        Ell((head[0] + 0.2, -1.25, head[2] + 0.5), (0.5, 0.5, 0.5), "eye", True),
        Ell((head[0] + 0.2, 1.25, head[2] + 0.5), (0.5, 0.5, 0.5), "eye", True),
    ]
    sh += legs_biped(-1.5, 2.2, 7.0 + low, 2.4, 5.5, pose, 1.3, 0.7, knee_fwd=0.6, foot_len=1.5, mat="duck")
    # Light forelimbs that touch the ground as it grazes.
    reach = 0.0 if pose in ("crouch",) else -0.6
    for side in (-1, 1):
        stride, lift = step(pose, math.pi / 2 if side < 0 else 3 * math.pi / 2, 4)
        sh.append(Cap((3.0, side * 1.8, 6.4 + low), (4.2 + stride, side * 2.0, 0.6 + lift - reach), 0.7, 0.45, "duck"))
    return sh, 1.0


def hornface(pose):
    low = {"crouch": -1.0, "slump": -1.5}.get(pose, 0.0) + bob(pose, 8)
    head_dw = {"crouch": -2.0, "slump": -2.5}.get(pose, 0.0)
    tail = tail_sway([(-14, 0, 5.0, 0.7), (-10.5, 0, 6.5, 2.0), (-7, 0, 8.0, 3.6)], pose, -5.0, 1.2)
    pts = tail + [(-3.5, 0, 9.0 + low, 5.6), (2.0, 0, 9.0 + low, 5.4), (5.5, 0, 8.0 + low, 4.0)]
    head = (8.5, 0, 7.6 + low + head_dw)
    sh = [Cap(p[:3], q[:3], p[3], q[3], "hornface") for p, q in zip(pts, pts[1:])]
    hw = head[2]
    sh += [
        Cap(pts[-1][:3], head, 3.6, 3.0, "hornface"),
        Cap(head, (12.5, 0, hw - 1.6), 2.6, 1.3, "hornface"),
        Ell((5.4, 0, hw + 3.2), (3.6, 7.0, 1.4), "frill"),
        Ell((7.4, 0, hw + 1.4), (1.6, 6.0, 2.6), "frill"),
        Cap((9.2, -1.7, hw + 2.0), (16.0, -2.6, hw + 3.4 - head_dw * 0.6), 1.05, 0.3, "horn", True),
        Cap((9.2, 1.7, hw + 2.0), (16.0, 2.6, hw + 3.4 - head_dw * 0.6), 1.05, 0.3, "horn", True),
        Cap((12.0, 0, hw + 0.4), (13.6, 0, hw + 2.0), 0.6, 0.2, "horn", True),
        Ell((9.6, -2.2, hw + 1.0), (0.5, 0.5, 0.5), "eye", True),
        Ell((9.6, 2.2, hw + 1.0), (0.5, 0.5, 0.5), "eye", True),
    ]
    sh += legs_quad(3.5, -4.5, 3.4, 4.0, 7.0 + low, pose, 1.9, 1.7, mat="hornface")
    return sh, 1.6


def clubtail(pose):
    low = {"crouch": -0.6, "slump": -1.0}.get(pose, 0.0) + bob(pose, 6)
    # The crouch before the swing curls the club to its left; the swing
    # itself is the walk's frames.
    curl = {"crouch": -1.0}.get(pose, 0.0)
    tail = [(-12.5, 0, 3.8, 0.9), (-9, 0, 4.4, 1.3), (-5.5, 0, 5.4, 2.6)]
    tail = tail_sway(tail, pose, -4.0, 1.5)
    if curl:
        tail = [(u + 2.5 * (1 - (u + 12.5) / 7), v - 6.5 * (1 - (u + 12.5) / 7) ** 1.4, w, r) for u, v, w, r in tail]
    club_at = tail[0][:3]
    sh = [Cap(p[:3], q[:3], p[3], q[3], "club") for p, q in zip(tail, tail[1:])]
    sh += [
        Ell((-1.0, 0, 5.6 + low), (7.8, 6.4, 3.6), "club"),
        Cap(tail[-1][:3], (-1.0, 0, 6.0 + low), 2.6, 3.0, "club"),
        Ell(club_at, (2.4, 3.0, 1.8), "clubbone"),
        Cap((5.5, 0, 5.2 + low), (8.2, 0, 4.4 + low), 2.6, 2.2, "clubhead"),
        Cap((8.2, 0, 4.4 + low), (10.2, 0, 4.0 + low), 2.2, 1.4, "clubhead"),
        Ell((8.4, -1.9, 5.4 + low), (0.45, 0.45, 0.45), "eye", True),
        Ell((8.4, 1.9, 5.4 + low), (0.45, 0.45, 0.45), "eye", True),
    ]
    # Spikes along its flanks.
    for u in (-6.0, -3.0, 0.0, 3.0):
        for side in (-1, 1):
            base = (u, side * 5.6, 5.2 + low)
            sh.append(Cap(base, (u - 0.6, side * 7.6, 4.6 + low), 0.7, 0.15, "clubbone", True))
    sh += legs_quad(3.6, -4.6, 3.8, 4.6, 4.6 + low, pose, 1.6, 1.4, mat="club")
    return sh, 1.4


def longneck(pose):
    low = {"crouch": 0.0, "slump": -1.5}.get(pose, 0.0) + bob(pose, 14)
    # Its strike stamps all round: it rears, the front of it lifted.
    rear = 5.0 if pose == "crouch" else 0.0
    head_dw = {"slump": -6.0, "stand": -1.0}.get(pose, 0.0)
    tail = tail_sway(
        [(-29, 0, 6.0, 0.6), (-23, 0, 8.4, 1.6), (-17, 0, 11.0, 3.2), (-11, 0, 13.0, 5.4)], pose, -8.0, 1.4
    )

    def up(u):
        return rear * max(0.0, (u + 6) / 12)

    body = [(-5, 0, 14.2 + low, 8.0), (3, 0, 14.0 + low + up(3), 7.6)]
    neck = [
        (9, 0, 16.0 + low + up(9), 4.6),
        (15, 0, 19.5 + low + up(15) + head_dw * 0.4, 3.0),
        (21, 0, 22.0 + low + up(21) + head_dw * 0.8, 2.2),
    ]
    head = (25.0, 0, 22.2 + low + up(25) + head_dw)
    pts = tail + body
    sh = [Cap(p[:3], q[:3], p[3], q[3], "long") for p, q in zip(pts, pts[1:])]
    npts = [body[-1]] + neck
    sh += [Cap(p[:3], q[:3], p[3], q[3], "neck") for p, q in zip(npts, npts[1:])]
    sh += [
        Cap(neck[-1][:3], head, 2.2, 2.3, "neck"),
        Cap(head, (27.6, 0, head[2] - 0.6), 2.0, 1.2, "neck"),
        Ell((25.6, -1.6, head[2] + 1.0), (0.55, 0.55, 0.55), "eye", True),
        Ell((25.6, 1.6, head[2] + 1.0), (0.55, 0.55, 0.55), "eye", True),
    ]
    legs = legs_quad(4.0, -6.0, 5.0, 5.6, 12.0 + low, pose, 3.0, 2.7, mat="long")
    if rear:
        legs = [
            c.moved(lambda p: p + np.array([0, 0, up(p[0]) * 0.8 if p[0] > 0 else 0.0])) if c.a[0] > 0 else c
            for c in legs
        ]
    sh += legs
    return sh, 2.2


def tyrant(pose):
    low = {"crouch": -2.0, "slump": -3.0}.get(pose, 0.0) + bob(pose, 12)
    head_dw = {"crouch": -2.0, "slump": -4.0}.get(pose, 0.0)
    jaw = 1.6 if pose == "crouch" else 0.0
    tail = tail_sway(
        [(-23, 0, 9.0, 0.4), (-17, 0, 10.8, 1.4), (-11, 0, 12.4, 2.8), (-6, 0, 13.2, 4.2)], pose, -4.0, 2.0
    )
    pts = tail + [(-1.5, 0, 13.6 + low, 4.8), (2.5, 0, 13.6 + low, 4.2), (6.0, 0, 15.0 + low + head_dw * 0.5, 2.8)]
    head = (10.0, 0, 15.4 + low + head_dw)
    hw = head[2]
    sh = [Cap(p[:3], q[:3], p[3], q[3], "tyrant") for p, q in zip(pts, pts[1:])]
    sh += [
        Ell((10.4, 0, hw + 0.4), (4.4, 3.3, 2.8), "tyrant_head"),
        Ell((14.4, 0, hw + 0.1 - jaw * 0.3), (3.2, 2.3, 1.8), "tyrant_head"),
        Ell((13.6, 0, hw - 1.7 - jaw), (3.0, 2.0, 1.0), "tyrant_head"),
        Ell((-1.5, -3.6, 11.8 + low), (3.6, 1.8, 3.4), "tyrant"),
        Ell((-1.5, 3.6, 11.8 + low), (3.6, 1.8, 3.4), "tyrant"),
        Ell((11.2, -2.7, hw + 1.9), (0.65, 0.65, 0.65), "eye", True),
        Ell((11.2, 2.7, hw + 1.9), (0.65, 0.65, 0.65), "eye", True),
    ]
    if jaw:
        sh.append(Ell((13.4, 0, hw - 0.7 - jaw * 0.5), (2.2, 1.4, 0.6), "mouth", True))
    for side in (-1, 1):
        sh.append(Cap((4.5, side * 2.8, 11.6 + low), (6.4, side * 3.0, 10.2 + low), 0.75, 0.55, "tyrant"))
        sh.append(Cap((6.4, side * 3.0, 10.2 + low), (7.2, side * 2.8, 10.8 + low), 0.4, 0.3, "claw", True))
    sh += legs_biped(-3.0, 3.6, 12.0 + low, 3.8, 10.0, pose, 2.4, 1.3, knee_fwd=2.4, foot_len=3.0, mat="tyrant")
    return sh, 2.0


SPECIES = {
    "duckbill": duckbill,
    "raptor": raptor,
    "hornface": hornface,
    "clubtail": clubtail,
    "longneck": longneck,
    "tyrant": tyrant,
    "snapper": snapper,
}


def scale(shapes, s):
    out = []
    for sh in shapes:
        if isinstance(sh, Cap):
            c = sh.moved(lambda p: p * s)
            c.leg = sh.leg
            c.ra *= s
            c.rb *= s
            out.append(c)
        else:
            e = sh.moved(lambda p: p * s)
            e.r = e.r * s
            out.append(e)
    return out


def posed(species, pose):
    """The species' shapes in a pose; dead, it lies on its right side."""
    if pose == "dead":
        shapes, blend = SPECIES[species]("stand")
        out = []
        for sh in shapes:
            # Roll a quarter turn about u: up becomes its right, its right
            # becomes down; then lay it on the ground.
            def roll(p):
                return np.array([p[0], p[2], -p[1]])

            if isinstance(sh, Cap):
                c = sh.moved(roll)
                if c.leg:
                    c.ra *= 0.7
                    c.rb *= 0.7
                out.append(c)
            else:
                out.append(sh.moved(roll, swap=True))
        lowest = min(shape_low(s) for s in out)
        for s in out:
            shift = np.array([0, 0, -lowest])
            if isinstance(s, Cap):
                s.a = s.a + shift
                s.b = s.b + shift
            else:
                s.c = s.c + shift
        for s in out:
            if s.mat == "eye":
                s.mat = "_closed"
        return Body([s for s in out if s.mat != "_closed"], blend)
    shapes, blend = SPECIES[species](pose)
    return Body(shapes, blend)


def shape_low(s):
    if isinstance(s, Cap):
        return min(s.a[2] - s.ra, s.b[2] - s.rb)
    return s.c[2] - s.r[2]


# --- drawing --------------------------------------------------------------

def to_local(xyz, angle):
    c, s = math.cos(angle), math.sin(angle)
    u = xyz[:, 0] * c + xyz[:, 1] * s
    v = -xyz[:, 0] * s + xyz[:, 1] * c
    return np.stack([u, v, xyz[:, 2]], axis=1)


def march(body, starts, direction, angle, limit, steps=80):
    """Sphere tracing from each start along `direction` (world). Returns the
    hit mask and the hit points (world)."""
    n = len(starts)
    t = np.zeros(n)
    hit = np.zeros(n, bool)
    alive = np.ones(n, bool)
    for _ in range(steps):
        idx = np.nonzero(alive)[0]
        if len(idx) == 0:
            break
        p = starts[idx] + t[idx, None] * direction
        d = body.dist(to_local(p, angle))
        got = d < 0.04
        hit[idx[got]] = True
        t[idx] += np.maximum(d * 0.85, 0.03)
        gone = got | (t[idx] > limit)
        alive[idx[gone]] = False
    return hit, starts + t[:, None] * direction


def normals(body, pw, angle):
    e = 0.05
    pl = to_local(pw, angle)
    g = []
    for k in range(3):
        dp = np.zeros(3)
        dp[k] = e
        g.append(body.dist(pl + dp) - body.dist(pl - dp))
    n = np.stack(g, axis=1)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    c, s = math.cos(angle), math.sin(angle)
    return np.stack([n[:, 0] * c - n[:, 1] * s, n[:, 0] * s + n[:, 1] * c, n[:, 2]], axis=1)


def pattern(kind, pl, height):
    """A shade offset from where on the body a point is."""
    u, v, w = pl[:, 0], pl[:, 1], pl[:, 2]
    top = np.clip((w - height * 0.45) / (height * 0.4), 0, 1)
    if kind == "stripes":
        return -0.32 * top * (np.sin(u * 1.25) > 0.35)
    if kind == "bands":
        return -0.22 * top * (np.sin(u * 0.75 + 1.0) > 0.45)
    if kind == "dapple":
        n = np.sin(u * 1.3 + v * 0.7) * np.sin(v * 1.7 - u * 0.4)
        return -0.18 * top * (n > 0.35)
    if kind == "dapple_long":
        n = np.sin(u * 0.9 + np.sin(v * 0.8) * 2.0) * np.sin(v * 1.1 - u * 0.3)
        return 0.16 * top * (n > 0.4) - 0.1 * top * (n < -0.6)
    if kind == "plates":
        n = np.sin(u * 1.6) * np.sin(v * 1.6)
        return 0.18 * (np.abs(n) > 0.55) - 0.12 * (np.abs(n) < 0.12)
    if kind == "frill":
        r = np.sqrt(v * v + (w - w.min()) ** 2) if len(w) else w
        return -0.25 * (np.sin(r * 1.3) > 0.6)
    return 0.0


def render(species, pose, angle, box):
    bright_eye = species in ("raptor", "tyrant", "snapper")
    """One frame: the keys of the dinosaur over `box` = (x0, y0, w, h) in
    pixels round its position, '.' where it is not."""
    body = posed(species, pose)
    x0, y0, w, h = box
    top = 34.0
    xs = x0 + (np.arange(w * SUB) + 0.5) / SUB
    ys = y0 + (np.arange(h * SUB) + 0.5) / SUB
    gx, gy = np.meshgrid(xs, ys)
    gx, gy = gx.ravel(), gy.ravel()
    # A screen point at (x, y) sees the world points (x, y + LEAN z, z).
    starts = np.stack([gx, gy + LEAN * top, np.full_like(gx, top)], axis=1)
    direction = np.array([0.0, -LEAN, -1.0])
    direction /= np.linalg.norm(direction)
    hit, pw = march(body, starts, direction, angle, limit=top * 1.3 + 4)
    keys = np.full((h * SUB, w * SUB), -1)
    vals = np.zeros((h * SUB, w * SUB))
    mats = list(MATS)
    mat_index = np.full((h * SUB, w * SUB), -1)
    if hit.any():
        idx = np.nonzero(hit)[0]
        p = pw[idx]
        n = normals(body, p, angle)
        lam = n @ LIGHT
        v = np.clip(0.42 + 0.58 * lam + 0.12 * np.clip(lam, 0, 1) ** 6, 0, 1)
        height = max((s.c[2] if isinstance(s, Ell) else max(s.a[2], s.b[2])) for s in body.shapes) + 0.01
        v = v * (0.62 + 0.38 * np.clip(p[:, 2] / (height * 0.6), 0, 1))
        pl = to_local(p, angle)
        m = body.material(pl)
        names = [body.shapes[i].mat for i in m]
        add = np.zeros(len(idx))
        for kind in set(names):
            sel = np.array([nm == kind for nm in names])
            pat = MATS[kind][1]
            if pat:
                add[sel] += pattern(pat, pl[sel], height)
        if pose == "dead":
            add -= 0.12
        v = v + add
        rr, cc = np.unravel_index(idx, keys.shape)
        vals[rr, cc] = v
        mat_index[rr, cc] = [mats.index(nm) for nm in names]
        keys[rr, cc] = 1
    # Down to whole pixels: covered if half the samples hit; small hard parts
    # (eyes) win their pixel when two samples see them.
    out = [["." for _ in range(w)] for _ in range(h)]
    eye = mats.index("eye")
    for y in range(h):
        for x in range(w):
            blk = keys[y * SUB:(y + 1) * SUB, x * SUB:(x + 1) * SUB]
            cover = (blk > 0).sum()
            if cover * 2 < SUB * SUB:
                continue
            mb = mat_index[y * SUB:(y + 1) * SUB, x * SUB:(x + 1) * SUB]
            vb = vals[y * SUB:(y + 1) * SUB, x * SUB:(x + 1) * SUB]
            if (mb == eye).sum() >= 3:
                out[y][x] = "D" if bright_eye and (mb == eye).sum() >= 4 else "k"
                continue
            got = mb[mb >= 0]
            mi = np.bincount(got).argmax()
            val = vb[mb == mi].mean()
            ramp = MATS[mats[mi]][0]
            out[y][x] = pick(ramp, val, x, y)
    return out


def pick(ramp, v, x, y):
    v = min(max(v, 0.0), 0.999)
    f = v * (len(ramp) - 1)
    i = int(f)
    t = f - i
    if i + 1 < len(ramp) and 0.44 < t < 0.56:
        return ramp[i + 1] if t > bayer(x, y) * 0.12 + 0.44 else ramp[i]
    return ramp[min(int(round(f)), len(ramp) - 1)]


def shadow(species, pose, angle, box):
    """Where the dinosaur shades the ground, from the top left."""
    body = posed(species, pose)
    x0, y0, w, h = box
    xs = x0 + np.arange(w) + 0.5
    ys = y0 + np.arange(h) + 0.5
    gx, gy = np.meshgrid(xs, ys)
    starts = np.stack([gx.ravel(), gy.ravel(), np.zeros(w * h)], axis=1)
    hit, _ = march(body, starts, LIGHT, angle, limit=60, steps=60)
    hit = hit.reshape(h, w)
    return [["k" if hit[y, x] else "." for x in range(w)] for y in range(h)]


RAMP_OF = {}
for _name, _ramp in P.RAMPS:
    for _k in _ramp:
        RAMP_OF.setdefault(_k, _ramp)


def outline(frame):
    """A pixel ring round the silhouette in the darkest shade of what it
    rings, as the engine's `outline ramp k` draws one."""
    h, w = len(frame), len(frame[0])
    out = [row[:] for row in frame]
    for y in range(h):
        for x in range(w):
            if frame[y][x] != ".":
                continue
            for dx, dy in ((0, -1), (0, 1), (-1, 0), (1, 0)):
                xx, yy = x + dx, y + dy
                if 0 <= xx < w and 0 <= yy < h and frame[yy][xx] != ".":
                    k = frame[yy][xx]
                    out[y][x] = RAMP_OF.get(k, "k")[0] if k != "D" else "k"
                    break
    return out


def build(species):
    """Every frame of a species and of its shadow, cropped to one size, and
    the origin: the pixel of the dinosaur's position."""
    big = (-72, -84, 144, 152) if species in ("longneck", "tyrant") else (-48, -64, 96, 112)
    frames = {}
    shadows = {}
    for hd in range(HEADINGS):
        angle = hd * 2 * math.pi / HEADINGS
        for pose in POSES:
            frames[(hd, pose)] = outline(render(species, pose, angle, big))
        for pose in SHADOWS:
            shadows[(hd, pose)] = shadow(species, pose, angle, big)
    x_lo, y_lo, x_hi, y_hi = 10 ** 6, 10 ** 6, -1, -1
    for f in list(frames.values()) + list(shadows.values()):
        for y, row in enumerate(f):
            for x, k in enumerate(row):
                if k != ".":
                    x_lo, y_lo = min(x_lo, x), min(y_lo, y)
                    x_hi, y_hi = max(x_hi, x), max(y_hi, y)
    assert x_lo > 0 and y_lo > 0 and x_hi < big[2] - 1 and y_hi < big[3] - 1, (species, x_lo, y_lo, x_hi, y_hi)

    def crop(f):
        return [row[x_lo:x_hi + 1] for row in f[y_lo:y_hi + 1]]

    body = [crop(frames[(hd, p)]) for hd in range(HEADINGS) for p in POSES]
    shade = [crop(shadows[(hd, p)]) for hd in range(HEADINGS) for p in SHADOWS]
    origin = (-big[0] - x_lo, -big[1] - y_lo)
    return body, shade, origin


def daze():
    """Three small stars that circle over a stunned dinosaur's head."""
    frames = []
    for f in range(4):
        rows = [["." for _ in range(13)] for _ in range(7)]
        for i in range(3):
            a = (f / 4 + i / 3) * 2 * math.pi
            x = 6 + round(5 * math.cos(a))
            y = 3 + round(2 * math.sin(a))
            front = math.sin(a) > 0
            c = "D" if front else "n"
            rows[y][x] = c
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if front and 0 <= x + dx < 13 and 0 <= y + dy < 7 and rows[y + dy][x + dx] == ".":
                    rows[y + dy][x + dx] = "C"
        frames.append(rows)
    return frames


SPEAR_SIZE = 21
SPEAR_ORIGIN = (10, 16)


def stuck_spears():
    """A spear stuck in a dinosaur's back, for each of the 16 headings and two
    leans (to the dinosaur's right, then its left): the shaft rises from the
    wound, leaning back toward the tail, a binding near its butt. Wood keys;
    the engine draws the outline."""
    frames = []
    for h in range(HEADINGS):
        a = h * 2 * math.pi / HEADINGS
        fx, fy = math.cos(a), math.sin(a)
        px, py = -fy, fx
        for lean in (1.0, -1.0):
            # Back along the body, out to one side, and up.
            dx = -0.4 * fx + 0.5 * lean * px
            dy = (-0.4 * fy + 0.5 * lean * py) * 0.6 - 1.0
            n = math.hypot(dx, dy)
            dx, dy = dx / n * 13.0, dy / n * 13.0
            rows = [["." for _ in range(SPEAR_SIZE)] for _ in range(SPEAR_SIZE)]
            ox, oy = SPEAR_ORIGIN
            steps = 24
            for i in range(steps + 1):
                t = i / steps
                x = int(round(ox + dx * t))
                y = int(round(oy + dy * t))
                if t < 0.15:
                    k = "m"
                elif 0.74 < t < 0.86:
                    k = "E"
                else:
                    k = "o" if t > 0.86 else "n"
                if 0 <= x < SPEAR_SIZE and 0 <= y < SPEAR_SIZE:
                    rows[y][x] = k
            frames.append(rows)
    return frames


LYING_SIZE = 15
LYING_ORIGIN = (7, 7)


def lying_spears():
    """A spear lying flat, on the ground or in flight, for each of the 16
    headings: the flint head at the front, a bone binding behind it, then the
    wooden shaft, lit on its upper edge. The engine draws the outline."""
    frames = []
    for h in range(HEADINGS):
        a = h * 2 * math.pi / HEADINGS
        fx, fy = math.cos(a), math.sin(a)
        rows = [["." for _ in range(LYING_SIZE)] for _ in range(LYING_SIZE)]
        ox, oy = LYING_ORIGIN
        half = 5.5
        steps = 30
        for i in range(steps + 1):
            t = i / steps
            x = int(round(ox + fx * half * (2 * t - 1)))
            y = int(round(oy + fy * half * (2 * t - 1)))
            if t > 0.86:
                k = "t"
            elif t > 0.78:
                k = "r"
            elif t > 0.68:
                k = "E"
            else:
                k = "n" if t > 0.25 else "m"
            if 0 <= x < LYING_SIZE and 0 <= y < LYING_SIZE:
                rows[y][x] = k
        frames.append(rows)
    return frames
