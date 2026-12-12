"""The game's one palette: 32 colors, keyed for the engine's text assets.

Every ground, plant, rock and prop is drawn from these, so the regions and the
village read as one game. `make_assets.py` writes them to assets/palette.txt.
"""

# key, name, color
COLORS = [
    ("k", "outline", "#1b1a1f"),
    # Greens, dark to light.
    ("a", "green0", "#1d3122"),
    ("b", "green1", "#2a472c"),
    ("c", "green2", "#3a5f33"),
    ("d", "green3", "#557a3a"),
    ("e", "green4", "#7b9b47"),
    ("f", "green5", "#a8bf63"),
    # Dry grass.
    ("g", "olive1", "#6d6f35"),
    ("h", "olive2", "#95904c"),
    # Earth and wood, dark to light.
    ("i", "earth0", "#2e2119"),
    ("j", "earth1", "#4a3426"),
    ("l", "earth2", "#6b4c34"),
    ("m", "earth3", "#8f6a45"),
    ("n", "sand1", "#b48d5e"),
    ("o", "sand2", "#d8b783"),
    # Rock, dark to light.
    ("p", "rock0", "#2b2b33"),
    ("q", "rock1", "#45454f"),
    ("r", "rock2", "#646470"),
    ("s", "rock3", "#8b8a93"),
    ("t", "rock4", "#b6b3b2"),
    # Red clay.
    ("u", "clay0", "#5b2f24"),
    ("v", "clay1", "#8b4b33"),
    ("w", "clay2", "#b66d47"),
    # Ash.
    ("x", "ash0", "#38332f"),
    ("y", "ash1", "#56504a"),
    # Water.
    ("z", "water0", "#1e3b4c"),
    ("A", "water1", "#3a6c7b"),
    ("B", "water2", "#7aa9a4"),
    # Fire, bone, berries.
    ("C", "ember", "#d8612a"),
    ("D", "flame", "#f2b237"),
    ("E", "bone", "#e9ddc0"),
    ("F", "berry", "#b23d3d"),
]

# Ramps, dark to light. A color's ramp is the first that holds it, so order
# matters: the engine darkens a shadow and edges an outline along it.
RAMPS = [
    ("green", "abcdef"),
    ("rock", "kpqrst"),
    ("earth", "ijlmnoE"),
    ("olive", "bgho"),
    ("clay", "iuvwn"),
    ("ash", "kxyst"),
    ("water", "kzAB"),
    ("fire", "uCDE"),
    ("berry", "uFw"),
]

GREEN = "abcdef"
ROCK = "kpqrst"
EARTH = "ijlmno"
OLIVE = "bgho"
CLAY = "iuvwn"
ASH = "kxyst"
WATER = "kzAB"
FIRE = "uCDE"

HEX = {key: color for key, _, color in COLORS}


def text():
    lines = [
        "# The game's one palette (art/palette.py writes it): every ground, plant,",
        "# rock and prop is drawn from these 32 colors, so the regions read as one game.",
    ]
    for key, name, color in COLORS:
        lines.append(f"{key} {name} {color}")
    lines.append("# Each material dark to light: shadows and outlines step along these.")
    for name, keys in RAMPS:
        lines.append("ramp " + name + " " + " ".join(keys))
    return "\n".join(lines) + "\n"
