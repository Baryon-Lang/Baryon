"""The cases of Alien Map and Hot for `inside_gimp.py`, all on `chart.png`: settings of the one, in
the form `tones.py` describes, and of the other. `signals.byn` works out the same cases in the same
order.
"""

ALIEN = "gegl:alien-map"
SRGB = "R'G'B' float"


def waves(frequency, phase, keep=(False, False, False), model="rgb"):
    """A case of Alien Map with three frequencies, three phases and what stays."""
    settings = {"color-model": model}
    for k in range(3):
        settings[f"cpn-{k + 1}-frequency"] = frequency[k]
        settings[f"cpn-{k + 1}-phaseshift"] = phase[k]
        settings[f"cpn-{k + 1}-keep"] = keep[k]
    return (ALIEN, settings, SRGB)


ALIENS = [
    waves((1.0, 1.0, 1.0), (0.0, 0.0, 0.0)),
    waves((0.3, 2.0, 7.5), (0.0, 90.0, 200.0)),
    waves((0.0, 0.7, 1.3), (30.0, 45.0, 360.0), (False, True, False)),
    waves((1.0, 1.0, 1.0), (0.0, 0.0, 0.0), model="hsl"),
    waves((0.6, 1.0, 1.0), (50.0, 0.0, 0.0), (False, True, True), "hsl"),
    waves((1.0, 2.0, 0.6), (0.0, 200.0, 50.0), (True, False, False), "hsl"),
]

# The television system, and what is done with a colour that is too strong for it.
HOTS = [
    (system, action)
    for system in ["ntsc", "pal"]
    for action in ["reduce-luminance", "reduce-saturation", "blacken"]
]
