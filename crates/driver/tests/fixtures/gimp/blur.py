"""The cases of the blurs, for `inside_gimp.py`: GIMP's operation and its settings. Those in
`BLURS`, in `SMOOTHS`, the blurs that keep edges, and in `LENSES`, those of a camera, are for
`soft.png`. Those in `RECURSIVE`, the fast Gaussian, are for `spot.png`, which is flat near its
edges because GIMP strays there. `blur.byn`, `smooth.byn` and `lens.byn` work out the same cases in
the same order.
"""

GAUSSIAN = "gegl:gaussian-blur"
MATRIX = "gegl:convolution-matrix"
PIXELIZE = "gegl:pixelize"
MEDIAN = "gegl:median-blur"
SELECTIVE = "gegl:gaussian-blur-selective"
CURVATURE = "gegl:mean-curvature-blur"
LENS = "gegl:lens-blur"
ZOOM = "gegl:motion-blur-zoom"
CIRCLE = "gegl:motion-blur-circular"
WEIGHTS = {"a1": 0.1, "a5": -0.2, "b2": 0.3, "b3": -1.0, "c1": 0.7, "c3": 2.0, "c4": 0.5}
WEIGHTS |= {"d3": -0.4, "e2": 0.6}

RECURSIVE = [
    (GAUSSIAN, {"std-dev-x": 1.0, "std-dev-y": 1.0}),
    (GAUSSIAN, {"std-dev-x": 1.8, "std-dev-y": 2.6}),
]
BLURS = [
    (GAUSSIAN, {"std-dev-x": 0.7, "std-dev-y": 0.9}),
    (GAUSSIAN, {"std-dev-x": 2.5, "std-dev-y": 0.0, "filter": "fir"}),
    ("gegl:box-blur", {"radius": 1}),
    ("gegl:box-blur", {"radius": 4}),
    ("gegl:motion-blur-linear", {"length": 5.0, "angle": 0.0}),
    ("gegl:motion-blur-linear", {"length": 7.5, "angle": 30.0}),
]
BLURS += [
    (MATRIX, WEIGHTS | {"normalize": False, "divisor": 2.0, "offset": 0.1} | more)
    for more in [
        {"border": "none"},
        {"border": "clamp", "alpha-weight": False},
        {"border": "loop"},
        {"border": "black"},
        {"border": "white"},
    ]
]
BLURS += [(MATRIX, WEIGHTS | {"c3": center, "normalize": True}) for center in [2.0, -3.0]]
BLURS += [
    (MATRIX, {"b3": -1.0, "c3": 1.0, "normalize": True}),
    (PIXELIZE, {"size-x": 5, "size-y": 4, "offset-x": 2, "offset-y": 1}),
]
BLURS += [
    (
        PIXELIZE,
        {"size-x": 9, "size-y": 8, "norm": norm, "ratio-x": 0.4, "ratio-y": 0.6},
    )
    for norm in ["square", "diamond", "round"]
]
BLURS += [(GAUSSIAN, {"std-dev-x": 0.8, "std-dev-y": 3.0, "filter": "fir"})]
SMOOTHS = [
    (MEDIAN, {"high-precision": True, "neighborhood": shape, "radius": radius} | more)
    for shape, radius, more in [
        ("square", 1, {}),
        ("square", 2, {"percentile": 20.0, "alpha-percentile": 70.0}),
        ("circle", 2, {}),
        ("diamond", 3, {}),
        ("square", 1, {"percentile": 0.0}),
    ]
]
SMOOTHS += [
    (SELECTIVE, {"blur-radius": 2.7, "max-delta": 1.0}),
    (SELECTIVE, {"blur-radius": 4.0, "max-delta": 0.15}),
    (CURVATURE, {"iterations": 1}),
    (CURVATURE, {"iterations": 6}),
]
HIGHLIGHT = {"highlight-factor": 0.6}
HIGHLIGHT |= {"highlight-threshold-low": 0.2, "highlight-threshold-high": 0.7}
LENSES = [
    (LENS, {"radius": 1.5}),
    (LENS, {"radius": 4.6}),
    (LENS, {"radius": 3.0} | HIGHLIGHT),
    (ZOOM, {"center-x": 0.5, "center-y": 0.5, "factor": 1.0}),
    (ZOOM, {"center-x": 0.3, "center-y": 0.8, "factor": 0.6}),
    (CIRCLE, {"center-x": 0.5, "center-y": 0.5, "angle": 30.0}),
    (CIRCLE, {"center-x": 0.1, "center-y": 0.7, "angle": 90.0}),
]
