"""The cases of the filters that sharpen or find edges, for `inside_gimp.py`: GIMP's operation and
its settings. Those in `EDGES` are for `soft.png`. Those in `SHARPENS`, which use the fast Gaussian,
are for `spot.png`. `edges.byn` works out the same cases in the same order.
"""

EDGE = "gegl:edge"
UNSHARP = "gegl:unsharp-mask"
HIGH_PASS = "gegl:high-pass"
SOBEL = "gegl:edge-sobel"
GRADIENT = "gegl:image-gradient"

EDGES = [
    (EDGE, {"algorithm": algorithm, "amount": amount, "border-behavior": border})
    for algorithm, amount, border in [
        ("sobel", 2.0, "clamp"),
        ("prewitt", 1.4, "clamp"),
        ("gradient", 2.0, "clamp"),
        ("roberts", 3.0, "clamp"),
        ("differential", 2.0, "clamp"),
        ("laplace", 1.4, "clamp"),
        ("sobel", 1.0, "loop"),
        ("sobel", 1.0, "white"),
    ]
]
EDGES += [
    (UNSHARP, {"std-dev": 0.8, "scale": 1.5}),
    (HIGH_PASS, {"std-dev": 0.8, "contrast": 1.0}),
    ("gegl:difference-of-gaussians", {"radius1": 0.6, "radius2": 0.9}),
    ("gegl:edge-laplace", {}),
    (SOBEL, {"horizontal": True, "vertical": True}),
    (SOBEL, {"horizontal": True, "vertical": False, "keep-sign": True}),
    (SOBEL, {"horizontal": False, "vertical": True, "keep-sign": False}),
    (GRADIENT, {"output-mode": "magnitude"}),
    (GRADIENT, {"output-mode": "direction"}),
]
SHARPENS = [
    (UNSHARP, {"std-dev": 2.0, "scale": 0.7}),
    (UNSHARP, {"std-dev": 0.6, "scale": 1.6, "threshold": 0.35}),
    (HIGH_PASS, {"std-dev": 2.0, "contrast": 2.5}),
]
