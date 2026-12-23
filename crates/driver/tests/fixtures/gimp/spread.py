"""The cases of GIMP's Colors menu that look at the whole picture, for `inside_gimp.py`: the name of
an operation and its settings, or of a method of GIMP's `Drawable` and what it takes; whether the
picture has 8 bits, or else float; and the pixel format the result is kept in, sRGB numbers or
linear light. `spread.byn` works out the same cases in the same order.
"""

SRGB = "R'G'B' float"
LIGHT = "RGB float"
STRETCH = "gegl:stretch-contrast"

SPREADS = [
    (STRETCH, {"keep-colors": True, "perceptual": False}, False, LIGHT),
    (STRETCH, {"keep-colors": False, "perceptual": False}, False, LIGHT),
    (STRETCH, {"keep-colors": True, "perceptual": True}, False, SRGB),
    (STRETCH, {"keep-colors": False, "perceptual": True}, False, SRGB),
    ("gegl:stretch-contrast-hsv", {}, False, SRGB),
    ("gegl:color-enhance", {}, False, LIGHT),
    ("levels_stretch", [], False, LIGHT),
    ("levels_stretch", [], True, SRGB),
    ("equalize", [False], True, SRGB),
]
