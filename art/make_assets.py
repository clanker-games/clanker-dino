"""Writes the game's art into assets/: the palette, the sprites and the maps.

    python3 art/make_assets.py

The sprites are drawn here from shapes and noise, shaded from the top left in
the palette's ramps; the engine outlines them. The maps hold the ground of
each region and the village: its kinds, how each is textured, edged, rimmed
and shadowed, and the small things scattered over them. The game sets each
map's cells from the region's tuning when it is drawn (src/terrain.rs).
Nothing here is random from run to run: the same script writes the same files.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(__file__))

import palette as P
from pixel import sprite_text
import plants
import small
import village_art

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")

# The valley is 240 by 135 yards, four pixels a yard, one cell a yard.
VALLEY = (240, 135)
VILLAGE = (160, 90)
CELL = 4


def frames(fn, n, *args, **kw):
    return [fn(s, *args, **kw) for s in range(n)]


def valley_sprites():
    out = ["# The valley's sprites (art/make_assets.py draws them). Each is seen from",
           "# above, lit from the top left, and outlined by the engine.", ""]
    G = P.GREEN
    # Ground scatter.
    out.append(sprite_text("tuft", frames(lambda s: small.tuft(s, "bcde"), 4), origin=(3, 5),
                           comment="Grass blades, on the green regions' grass.", outline=False))
    out.append(sprite_text("tuft_light", frames(lambda s: small.tuft(s + 10, "cdef"), 3), origin=(3, 5), outline=False))
    out.append(sprite_text("tuft_dry", frames(lambda s: small.tuft(s + 20, "jgho"), 4), origin=(3, 5), outline=False))
    out.append(sprite_text("tuft_ash", frames(lambda s: small.tuft(s + 30, "jlgh", 6, 5), 3), origin=(3, 4), outline=False))
    out.append(sprite_text("flower", [small.flower(s, k) for s, k in enumerate("DEFwDE")], origin=(3, 2),
                           comment="Blooms: yellow, white, red and orange.", outline=False))
    out.append(sprite_text("pebble_gray", frames(lambda s: small.pebbles(s, P.ROCK), 4), origin=(3, 2), outline=False))
    out.append(sprite_text("pebble_dark", frames(lambda s: small.pebbles(s + 5, "kpqr"), 4), origin=(3, 2), outline=False))
    out.append(sprite_text("pebble_sand", frames(lambda s: small.pebbles(s + 9, "jlmn"), 4), origin=(3, 2), outline=False))
    out.append(sprite_text("rubble_gray", frames(lambda s: small.rubble(s, P.ROCK), 4), origin=(5, 3),
                           comment="Rubble fallen at the foot of the rock."))
    out.append(sprite_text("rubble_moss", frames(lambda s: small.rubble(s + 4, "kpqrs"), 3), origin=(5, 3)))
    out.append(sprite_text("rubble_dark", frames(lambda s: small.rubble(s + 8, "kpqr"), 4), origin=(5, 3)))
    out.append(sprite_text("rubble_sand", frames(lambda s: small.rubble(s + 12, "jlmno"), 4), origin=(5, 3)))
    out.append(sprite_text("fernlet", frames(lambda s: small.fernlet(s), 4), origin=(4, 6)))
    out.append(sprite_text("reeds", frames(small.reeds, 3), origin=(3, 8), outline=False))
    out.append(sprite_text("lily", frames(small.lily, 2), origin=(2, 2), outline=False))
    out.append(sprite_text("cinder", frames(small.cinder, 4), origin=(2, 2), outline=False))
    out.append(sprite_text("twig", frames(small.twig, 3), origin=(4, 2), outline=False))
    out.append(sprite_text("crack_mud", frames(lambda s: small.crack(s, "ij"), 4), origin=(5, 3), outline=False))
    out.append(sprite_text("crack_ash", frames(lambda s: small.crack(s + 4, "kx"), 3), origin=(5, 3), outline=False))
    # Plants and rocks the game places itself, round the open ground.
    out.append(sprite_text("tree", [plants.canopy(34, 31, s, G, clumps=8) for s in range(3)], origin=(17, 16),
                           comment="A broadleaf crown, for the ravine and its woods."))
    out.append(sprite_text("tree_small", [plants.canopy(22, 20, s + 10, G, clumps=6) for s in range(3)], origin=(11, 10)))
    out.append(sprite_text("tree_dark", [plants.canopy(30, 28, s + 20, G, clumps=7, lo=0, hi=4) for s in range(3)], origin=(15, 14),
                           comment="A darker crown, for the wet woods of the Fern flats."))
    out.append(sprite_text("tree_fern", [plants.frond_star(30, 30, s, fronds=9) for s in range(3)], origin=(15, 15)))
    out.append(sprite_text("cycad", [plants.frond_star(19, 18, s + 5, fronds=10, ramp="bgcdeh", stiff=True) for s in range(3)], origin=(9, 9)))
    out.append(sprite_text("bush", [plants.canopy(15, 12, s + 30, G, clumps=5) for s in range(3)], origin=(7, 6)))
    out.append(sprite_text("bush_berry", [plants.canopy(15, 12, s + 40, G, clumps=5, berries="F") for s in range(2)], origin=(7, 6)))
    out.append(sprite_text("bush_dry", [plants.canopy(14, 11, s + 50, "jgho", clumps=5, lo=0, hi=3) for s in range(3)], origin=(7, 5)))
    out.append(sprite_text("dead_tree", [plants.dead_tree(26, 24, s) for s in range(3)], origin=(13, 12)))
    out.append(sprite_text("boulder_gray", [plants.boulder(17, 13, s) for s in range(3)], origin=(8, 7)))
    out.append(sprite_text("boulder_moss", [plants.boulder(17, 13, s + 3, moss="bcd") for s in range(3)], origin=(8, 7)))
    out.append(sprite_text("boulder_dark", [plants.boulder(17, 13, s + 6, ramp="kpqrs") for s in range(3)], origin=(8, 7)))
    out.append(sprite_text("boulder_sand", [plants.boulder(18, 13, s + 9, ramp="jlmno", strata="v") for s in range(3)], origin=(9, 7)))
    out.append(sprite_text("stone_gray", [plants.boulder(9, 7, s + 20) for s in range(3)], origin=(4, 4)))
    out.append(sprite_text("stone_dark", [plants.boulder(9, 7, s + 23, ramp="kpqrs") for s in range(3)], origin=(4, 4)))
    out.append(sprite_text("stone_sand", [plants.boulder(9, 7, s + 26, ramp="jlmno") for s in range(3)], origin=(4, 4)))
    out.append(sprite_text("log", [plants.log(24, 7, s) for s in range(2)], origin=(12, 3)))
    out.append(sprite_text("ribs", [plants.ribs(17, 11, s) for s in range(2)], origin=(8, 5)))
    out.append(sprite_text("skull", [plants.skull(0)], origin=(4, 4)))
    # The traps (src/traps.rs): a boulder of a pile, and the log a squad drops.
    out.append(sprite_text("trap_boulder", [plants.boulder(10, 9, s + 40) for s in range(3)], origin=(5, 4)))
    out.append(sprite_text("trap_log", [plants.log(44, 9, 3)], origin=(22, 4)))
    # The cliff faces.
    out.append(sprite_text("face_ravine", [small.face(64, 13, 1, "pqrst", "ravine")], outline=False,
                           comment="The cliff faces: the southern side of each region's rock,\n"
                                   "which the ground draws along the rock's southern edge."))
    out.append(sprite_text("face_flats", [small.face(64, 13, 2, "pqrs", "flats")], outline=False))
    out.append(sprite_text("face_ridge", [small.face(64, 15, 3, "kpqr", "ridge")], outline=False))
    out.append(sprite_text("face_basin", [small.face(64, 16, 4, "iuvwn", "basin")], outline=False))
    return "\n".join(out)


# Each region's ground, lowest first: (legend key, kind, ground line, scatter lines).
REGIONS = {
    "ravine": [
        ("_", "r_floor", "jlllm noise 4 edge 2 6", [
            "pebble_gray 45 spacing 8",
            "rubble_gray 40 spacing 9 near r_rock 5",
        ]),
        (".", "r_grass", "bcccc noise 14", [
            "tuft 45 spacing 9 clump 30",
            "flower 40 spacing 14 clump 60",
            "pebble_gray 10 spacing 18",
            "rubble_gray 35 spacing 9 near r_rock 5",
        ]),
        ("w", "r_woods", "abbbc noise 8 edge 2 6", ["twig 25 spacing 14", "fernlet 40 spacing 10"]),
        (":", "r_meadow", "ccccd noise 10 edge 2 6", ["tuft_light 50 spacing 8 clump 24", "flower 40 spacing 11 clump 40"]),
        ("=", "r_path", "jllm noise 5 edge 2 5", ["pebble_sand 20 spacing 10"]),
        ("#", "r_rock", "qqrrs noise 3 edge 2 6 rim topleft face face_ravine shadow 6 topleft", []),
    ],
    "flats": [
        ("~", "f_water", "zzA noise 12 edge 2 6", ["lily 30 spacing 10"]),
        ("_", "f_floor", "jllc noise 5 edge 2 6", [
            "pebble_gray 25 spacing 10",
            "rubble_moss 35 spacing 9 near f_rock 5",
        ]),
        (".", "f_grass", "abbbc noise 12", [
            "fernlet 30 spacing 13 clump 45",
            "tuft 15 spacing 14",
            "reeds 70 spacing 6 near f_water 4",
            "rubble_moss 35 spacing 9 near f_rock 5",
        ]),
        ("w", "f_woods", "aaab noise 8 edge 2 6", ["fernlet 50 spacing 9", "twig 20 spacing 14"]),
        (":", "f_meadow", "bcccc noise 10 edge 2 6", ["tuft_light 45 spacing 8 clump 26", "flower 30 spacing 13 clump 50"]),
        ("=", "f_path", "jllm noise 5 edge 2 5", []),
        ("#", "f_rock", "qqrrc noise 3 edge 2 6 rim topleft face face_flats shadow 6 topleft", []),
    ],
    "ridge": [
        ("_", "a_floor", "pqqqr noise 4 edge 2 6", [
            "pebble_dark 45 spacing 8",
            "rubble_dark 40 spacing 9 near a_rock 5",
        ]),
        ("%", "a_cinder", "kxxp noise 6 edge 2 6", ["cinder 55 spacing 8"]),
        (".", "a_ash", "xyyyq noise 12", [
            "tuft_ash 35 spacing 10 clump 30",
            "crack_ash 25 spacing 16",
            "pebble_dark 15 spacing 14",
            "rubble_dark 40 spacing 9 near a_rock 5",
        ]),
        (":", "a_meadow", "jgggh noise 8 edge 2 6", ["tuft_dry 55 spacing 7 clump 20"]),
        ("=", "a_path", "jlly noise 5 edge 2 5", []),
        ("#", "a_rock", "pqqqr noise 3 edge 2 6 rim topleft face face_ridge shadow 6 topleft", []),
    ],
    "basin": [
        ("_", "b_sand", "mnnno noise 6 edge 2 6", [
            "pebble_sand 35 spacing 9",
            "rubble_sand 40 spacing 9 near b_rock 5",
        ]),
        ("%", "b_mud", "jll cells 7 edge 2 6", ["crack_mud 25 spacing 13"]),
        (".", "b_clay", "lvvvm noise 12", [
            "tuft_dry 35 spacing 10 clump 30",
            "pebble_sand 15 spacing 14",
            "crack_mud 20 spacing 16",
            "rubble_sand 40 spacing 9 near b_rock 5",
        ]),
        (":", "b_meadow", "gggh noise 8 edge 2 6", ["tuft_dry 55 spacing 7 clump 18", "tuft 25 spacing 10"]),
        ("=", "b_path", "lmmn noise 5 edge 2 5", []),
        ("#", "b_rock", "llmmn noise 3 edge 2 6 rim topleft face face_basin shadow 6 topleft", []),
    ],
    "village": [
        (".", "v_grass", "bcccc noise 14", ["tuft 45 spacing 9 clump 30", "flower 35 spacing 14 clump 60"]),
        ("w", "v_woods", "abbbc noise 8 edge 2 6", ["fernlet 40 spacing 10", "twig 25 spacing 14"]),
        (":", "v_dirt", "jlllm noise 6 edge 2 6", ["pebble_sand 20 spacing 11", "twig 15 spacing 15"]),
        ("=", "v_path", "lmmn noise 5 edge 2 5", []),
    ],
}


def map_text():
    out = ["# The ground of each region and the village (art/make_assets.py writes this",
           "# file). Each kind is a ground: its keys, texture and edge; the rock rims its",
           "# edges, shows its cliff face along its south edge and shades the ground to",
           "# its bottom right. The rows are all the base ground: the game sets each",
           "# cell from the region's tuning (src/terrain.rs). Kinds are lowest first.", ""]
    for region, kinds in REGIONS.items():
        out.append(f"# {region}")
        for key, kind, ground, scatters in kinds:
            out.append(f"kind {kind}")
        for key, kind, ground, scatters in kinds:
            out.append(f"ground {kind} {ground}")
        for key, kind, ground, scatters in kinds:
            for s in scatters:
                out.append(f"scatter {kind} {s}")
        out.append("")
    for region, kinds in REGIONS.items():
        w, h = VILLAGE if region == "village" else VALLEY
        base = "."
        out.append(f"map {region}")
        out.append(f"cell {CELL} {CELL}")
        for key, kind, ground, scatters in kinds:
            out.append(f"legend {key} = {kind}")
        for _ in range(h):
            out.append(base * w)
        out.append("")
    return "\n".join(out)


def main():
    os.makedirs(ROOT, exist_ok=True)
    files = {
        "palette.txt": P.text(),
        "valley.sprites": valley_sprites(),
        "village.sprites": village_art.sprites(),
        "ground.map": map_text(),
    }
    for name, text in files.items():
        with open(os.path.join(ROOT, name), "w") as f:
            f.write(text)
        print("wrote", name)


if __name__ == "__main__":
    main()
