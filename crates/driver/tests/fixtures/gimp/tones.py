"""The cases of GIMP's Colors menu, for `inside_gimp.py`: the operation, its settings by the names in
GIMP's public API, and the pixel format its result is kept in, sRGB numbers or linear light.
`tones.byn` works out the same cases in the same order.
"""

SRGB = "R'G'B' float"
LIGHT = "RGB float"
RANGE = {"low-input": 0.1, "high-input": 0.8, "gamma": 1.7, "low-output": 0.05, "high-output": 0.9}
MIX = {"rr-gain": 0.7, "rg-gain": 0.4, "rb-gain": -0.2, "gr-gain": 0.1, "gg-gain": 0.8}
MIX |= {"gb-gain": 0.3, "br-gain": 0.2, "bg-gain": -0.5, "bb-gain": 1.1}

TONES = [
    ("gimp:levels", RANGE | {"trc": "PERCEPTUAL"}, SRGB),
    ("gimp:levels", RANGE | {"trc": "LINEAR"}, LIGHT),
    ("gimp:levels", {"low-input": 0.8, "high-input": 0.2, "trc": "PERCEPTUAL"}, SRGB),
    ("gimp:brightness-contrast", {"brightness": 0.3, "contrast": 0.4}, LIGHT),
    ("gimp:brightness-contrast", {"brightness": -0.3, "contrast": -0.4}, LIGHT),
    ("gegl:exposure", {"black-level": 0.05, "exposure": 1.0}, LIGHT),
    ("gegl:exposure", {"black-level": -0.05, "exposure": -1.5}, LIGHT),
    ("gimp:posterize", {"levels": 3}, SRGB),
    ("gimp:posterize", {"levels": 8}, SRGB),
    ("gimp:threshold", {"low": 0.3, "high": 0.7, "channel": "VALUE"}, SRGB),
    ("gimp:threshold", {"low": 0.3, "high": 0.7, "channel": "LUMINANCE"}, SRGB),
    ("gimp:desaturate", {"mode": "LUMINANCE"}, LIGHT),
    ("gimp:desaturate", {"mode": "LUMA"}, SRGB),
    ("gimp:desaturate", {"mode": "LIGHTNESS"}, SRGB),
    ("gimp:desaturate", {"mode": "AVERAGE"}, SRGB),
    ("gimp:desaturate", {"mode": "VALUE"}, SRGB),
    ("gegl:invert-gamma", {}, SRGB),
    ("gegl:invert-linear", {}, LIGHT),
    ("gegl:value-invert", {}, SRGB),
    ("gegl:saturation", {"scale": 1.6}, LIGHT),
    ("gegl:saturation", {"scale": 0.3}, LIGHT),
    ("gegl:sepia", {"scale": 0.4}, SRGB),
    ("gegl:channel-mixer", MIX, LIGHT),
    ("gegl:channel-mixer", MIX | {"preserve-luminosity": True}, LIGHT),
    ("gegl:mono-mixer", {"red": 0.5, "green": 0.3, "blue": 0.4}, LIGHT),
    (
        "gegl:mono-mixer",
        {"red": 0.5, "green": -0.7, "blue": 0.1, "preserve-luminosity": True},
        LIGHT,
    ),
    ("gegl:rgb-clip", {"low-limit": 0.2, "high-limit": 0.7}, SRGB),
]

# The points are on GIMP's 256 places, which are 1/255 apart, so it does not move them.
CURVES = [
    [(0.2, 0.1), (0.8, 0.9)],
    [(0.0, 0.0), (0.4, 0.7), (1.0, 1.0)],
    [(0.0, 0.0), (0.2, 0.6), (0.4, 0.4), (0.8, 0.5), (1.0, 1.0)],
    [(0.0, 0.2), (0.2, 0.1), (0.8, 0.9), (1.0, 0.7)],
    [(0.0, 0.0), (0.4, 0.4), (0.6, 0.9), (1.0, 1.0)],
    [(0.2, 0.2), (0.4, 0.9), (0.8, 0.3)],
]
