"""The cases of the adjustment of GIMP's Colors menu that looks around each pixel, for
`inside_gimp.py`: GIMP's operation and its settings. Those in `SOFTS` are for `soft.png` and
those in `SPOTS`, which use the fast Gaussian or a threshold, for `spot.png`. `local.byn` works
out the same cases in the same order.
"""

THRESHOLD = "gegl:local-threshold"

SOFTS = [(THRESHOLD, {"radius": 0.0, "low": 0.3, "high": 0.8})]
SPOTS = [
    (THRESHOLD, {"radius": 2.0, "low": 0.35, "high": 1.0}),
    (THRESHOLD, {"radius": 0.8, "low": 0.55, "high": 0.75}),
]
