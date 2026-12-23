"""The cases of the adjustments of GIMP's Colors menu that look around each pixel, for
`inside_gimp.py`: GIMP's operation and its settings. Those in `SOFTS` are for `soft.png` and
those in `SPOTS`, which use the fast Gaussian or a threshold, for `spot.png`. `local.byn` works
out the same cases in the same order.
"""

RECOVER = "gegl:shadows-highlights"
THRESHOLD = "gegl:local-threshold"

SOFTS = [
    (RECOVER, {"radius": 0.8, "shadows": 50.0}),
    (RECOVER, {"radius": 0.8, "shadows": 60.0, "highlights": -90.0, "compress": 10.0}),
    (RECOVER, {"radius": 0.8, "shadows": -80.0, "highlights": 30.0, "shadows-ccorrect": 20.0}),
    (RECOVER, {"radius": 0.8, "highlights": 70.0, "highlights-ccorrect": 80.0}),
    (RECOVER, {"radius": 0.8, "shadows": 40.0, "highlights": -40.0, "whitepoint": 8.0}),
    (RECOVER, {"radius": 0.8, "shadows": 40.0, "highlights": -40.0, "whitepoint": -8.0}),
    (THRESHOLD, {"radius": 0.0, "low": 0.3, "high": 0.8}),
]
SPOTS = [
    (RECOVER, {"radius": 2.0, "shadows": 70.0, "highlights": -40.0}),
    (THRESHOLD, {"radius": 2.0, "low": 0.35, "high": 1.0}),
    (THRESHOLD, {"radius": 0.8, "low": 0.55, "high": 0.75}),
]
