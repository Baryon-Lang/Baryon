"""The stacks of layers that `inside_gimp.py` has GIMP put together, the lowest layer first.
`main.byn` works out the same cases in the same order.
"""

THROUGH = "PASS_THROUGH"
KINDS = ["UNION", "CLIP_TO_BACKDROP", "CLIP_TO_LAYER", "INTERSECTION"]


def item(what, mode="NORMAL", opacity=1.0, kind="AUTO", masked=False, shown=True):
    """One layer: `what` is the name of a picture, or the list of the layers of a group."""
    return {
        "what": what, "mode": mode, "opacity": opacity, "kind": kind, "masked": masked,
        "shown": shown,
    }


def pair():
    """The two layers that most of the groups hold."""
    return [item("above", opacity=0.7), item("third", "MULTIPLY")]


LOW = item("below")
HALF = item("third", opacity=0.5)
# The modes of GIMP 2.8 and before, all but Dissolve, which is random.
OLDER = [
    "NORMAL", "MULTIPLY", "SCREEN", "OVERLAY", "DIFFERENCE", "ADDITION", "SUBTRACT",
    "DARKEN_ONLY", "LIGHTEN_ONLY", "HSV_HUE", "HSV_SATURATION", "HSL_COLOR", "HSV_VALUE",
    "DIVIDE", "DODGE", "BURN", "HARDLIGHT", "SOFTLIGHT", "GRAIN_EXTRACT", "GRAIN_MERGE",
]

CASES = {
    "one": [LOW],
    "opacity": [LOW, item("above", opacity=0.7)],
    "mask": [LOW, item("above", opacity=0.7, masked=True)],
    "mask, multiply": [LOW, item("above", "MULTIPLY", masked=True)],
    "hidden": [LOW, item("above", shown=False), item("third", "SCREEN")],
}
for kind in KINDS:
    CASES["small, " + kind] = [LOW, item("small", opacity=0.8, kind=kind)]
    CASES["small multiply, " + kind] = [LOW, item("small", "MULTIPLY", 0.8, kind)]
    CASES["group, " + kind] = [LOW, item(pair(), opacity=0.8, kind=kind)]
for mode in ["NORMAL", "MULTIPLY", THROUGH]:
    CASES["group " + mode] = [LOW, item(pair(), mode), HALF]
    CASES["group at 60% " + mode] = [LOW, item(pair(), mode, 0.6), HALF]
    CASES["group with mask " + mode] = [LOW, item(pair(), mode, 0.6, masked=True), HALF]
CASES |= {
    "hidden group": [LOW, item(pair(), shown=False), HALF],
    "through in group": [LOW, item([HALF, item(pair(), THROUGH)], "MULTIPLY", 0.8)],
    "through in through": [LOW, item([HALF, item(pair(), THROUGH, 0.6)], THROUGH, 0.8)],
    "group in through": [LOW, item([HALF, item(pair(), "MULTIPLY", 0.6)], THROUGH, 0.8)],
    "lowest multiplies": [item("above", "MULTIPLY", 0.6), HALF],
    "lowest is hidden": [item("below", shown=False), item("above", "MULTIPLY", 0.7), HALF],
    "lowest in group": [LOW, item([item("above", "MULTIPLY", 0.7), HALF])],
    "lowest in through": [LOW, item([item("above", "MULTIPLY", 0.7), HALF], THROUGH)],
    "through is lowest": [item([item("above", "MULTIPLY", 0.7), HALF], THROUGH, 0.6)],
    "group is lowest": [item(pair(), "MULTIPLY", 0.7), HALF],
    "empty through, multiply": [item([], THROUGH), item("above", "MULTIPLY", 0.7)],
}
for mode in OLDER:
    CASES["older " + mode] = [LOW, item("above", mode + "_LEGACY")]
for mode in ["NORMAL_LEGACY", "MULTIPLY_LEGACY"]:
    CASES["masked " + mode] = [LOW, item("above", mode, 0.6, "CLIP_TO_LAYER", masked=True)]
    CASES["small " + mode] = [LOW, item("small", mode, 0.8, "INTERSECTION"), HALF]
    CASES["group " + mode] = [LOW, item([item("above", mode, 0.6), HALF], mode, 0.7)]
