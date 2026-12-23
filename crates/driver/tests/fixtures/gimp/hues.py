"""The cases of GIMP's Colors menu that turn, balance or replace colours, for `inside_gimp.py`, in
the form `tones.py` describes. `hues.byn` works out the same cases in the same order.
"""

SRGB = "R'G'B' float"
LIGHT = "RGB float"
HUE = "gimp:hue-saturation"
SOFT = {"range": "RED", "saturation": 0.6, "lightness": 0.4, "overlap": 0.5}

HUES = [
    (HUE, {"hue": 0.2}, SRGB),
    (HUE, {"hue": 0.1, "saturation": 0.3, "lightness": 0.2}, SRGB),
    (HUE, {"hue": -0.3, "saturation": -0.4, "lightness": -0.3}, SRGB),
    (HUE, SOFT, SRGB),
    (HUE, {"range": "CYAN", "hue": 1.0, "saturation": -0.6, "lightness": -0.4}, SRGB),
    ("gimp:colorize", {"color": (0.6, 0.2, 0.2)}, LIGHT),
    ("gimp:colorize", {"color": (0.1, 0.05, 0.02)}, LIGHT),
    ("gegl:hue-chroma", {"hue": 40.0}, LIGHT),
    ("gegl:hue-chroma", {"chroma": -20.0}, LIGHT),
    ("gegl:hue-chroma", {"hue": -30.0, "chroma": 10.0, "lightness": -10.0}, LIGHT),
    (
        "gegl:color-temperature",
        {"original-temperature": 6500.0, "intended-temperature": 4500.0},
        LIGHT,
    ),
    (
        "gegl:color-temperature",
        {"original-temperature": 5000.0, "intended-temperature": 9000.0},
        LIGHT,
    ),
]

GREEN = (0.2, 0.5, 0.1)  # in linear light, as every colour here
ALPHA = "gegl:color-to-alpha"
CLEAR = [
    (ALPHA, {"color": (1.0, 1.0, 1.0)}, "R'G'B'A float"),
    (ALPHA, {"color": GREEN}, "R'G'B'A float"),
    (
        ALPHA,
        {"color": GREEN, "transparency-threshold": 0.1, "opacity-threshold": 0.6},
        "R'G'B'A float",
    ),
]
