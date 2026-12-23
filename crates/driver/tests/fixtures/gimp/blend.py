"""The cases of GIMP's layer modes, for `inside_gimp.py`: each mode by its name in GIMP's public API
with the compositing GIMP picks for it, then two modes at 60% opacity with each kind of compositing.
`blend.byn` works out the same cases in the same order.
"""

MODES = [
    "NORMAL", "LIGHTEN_ONLY", "LUMA_LIGHTEN_ONLY", "SCREEN", "DODGE", "ADDITION",
    "DARKEN_ONLY", "LUMA_DARKEN_ONLY", "MULTIPLY", "BURN", "LINEAR_BURN", "OVERLAY",
    "SOFTLIGHT", "HARDLIGHT", "VIVID_LIGHT", "PIN_LIGHT", "LINEAR_LIGHT", "HARD_MIX",
    "DIFFERENCE", "EXCLUSION", "SUBTRACT", "GRAIN_EXTRACT", "GRAIN_MERGE", "DIVIDE", "HSV_HUE",
    "HSV_SATURATION", "HSL_COLOR", "HSV_VALUE", "LCH_HUE", "LCH_CHROMA", "LCH_COLOR",
    "LCH_LIGHTNESS", "LUMINANCE",
]
KINDS = ["UNION", "CLIP_TO_BACKDROP", "CLIP_TO_LAYER", "INTERSECTION"]

BLENDS = [(mode, 100.0, "AUTO") for mode in MODES]
BLENDS += [(mode, 60.0, kind) for kind in KINDS for mode in ["NORMAL", "MULTIPLY"]]
